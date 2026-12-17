# I-05 议题辩论记录：「活世界导演」——涌现叙事的编排、神话/宗教/传说的自动生成与观察者体验

> - 议题：I-05（天马行空实验室）｜阶段：debate（结构化正反辩论 + 裁判结论建议，供主进程裁决）
> - 日期：2026-12-17｜主持与裁判：I-05 辩论主持子进程（中立）
> - 主要依据：`synthesis/ideas/I-05-living-world-director/exploration.md`（约 1.7 万汉字，下称“探索报告”，引用写作 `探索 §x.y`）；`web_refs/idea-05/SOURCES.md`（2026-12-17 网页快照清单）；`synthesis/blueprint/CONTRACTS-R0.md` **v0.3.1**（下称 R0）；`synthesis/blueprint/SHARED_CONTEXT.md` §5–§14（重点 §11 M-08、§12 M-09）；`synthesis/CONFLICT_ADJUDICATION.md`（§A–§F）；`从零开始的全新worldbox文档大全（也是最初的草案）/` 的 22（R1 初融稿）、24（R1 初融稿）、21（R1 初融稿）、06、08、11、16、26、27 章；`synthesis/ideas/I-01-scriptable-creature-api/verdict.md` 与 `debate.md`、`I-02-tiny-decision-models/debate.md`、`I-03-content-api-system/debate.md`；`synthesis/ideas/I-06-world-time-machine/exploration.md`（边界参照）；`synthesis/blueprint/ext-research-llm-narrative-local.md`（§4.1–§4.4）；`synthesis/blueprint/R1_CHAPTER_BRIEFS.md`。
> - 口径：只使用有来源锚点的论据；数字按 DR-04 六档状态戳与 `[推断]/[归纳]/[设计]/[设计估算]/[设计初值]/[推算]/[待验证]/[网页摘要 2026-12-17]` 标注；R0 冻结数字标 `【设计冻结】`；原型实测标 `【原型实测·开发机】[原型未迁移]`；外部网页均为百科级二手摘要（2026-12-17 抓取），只作“机制存在性与常见术语”佐证，不用于性能/实现细节断言（DR-07）。本辩论**未运行任何新原型**，未新增联网抓取。
> - 立场安排：正反两方均为“最强论据”陈述，不代表裁判结论；裁判结论见 §6。
> - 编号说明：路线 A/B/C/D 按本辩论任务书定义（A 纯数据 StoryPattern + 模板呈现；B 导演调度层，再分 B-lite 只读派生 / B-full 影响模拟；C 受控可选 LLM 说书人；D 文化内生神话/信仰演化，再分 D-lite 派生展示 / D-deep 权威新状态）；14 道辩题 D-1…D-14 沿用 `探索 §6`；概念 C-01…C-14 沿用 `探索 §1`。

---

## 0. 裁判速览

1. **推荐裁决**：建议主进程裁决为 **`adopted`（分阶段 P0/P1/P2，方案 A 为骨、B-lite 为眼、D-lite 为魂、C 为可选之声）**；**B-full（导演影响事件概率/节奏）`rejected`**；**D-deep（圣典/纪念日/末日仪式/声望/称号等权威新状态）`deferred`（逐项单独立项）**；**C（LLM 说书人）`deferred`（条件触发、默认关、在 24 章既有框架内）**。分档表述：
   - **P0（现在，随内容批与 22 章 R2 执行）**：A 的纯数据与呈现部分——先把 `story_patterns.ron` 补齐到 12/12、`chronicles.ron` 补齐到 27/27（22 章 O-22-12/O-22-14 已指出现样例仅 10/12、8/27），再扩到 **热路径默认启用 ≤24–30 条、总表上限 50 条（其余 `enabled=false` 或面板/离线重算）**；`stories.ron` 变体与 `tone` 视角模板（C-07）；因果树只消费 22 章 `cause_chain` API 与 I-06 TM-03 的 UI，不另建查询；不新增 `SystemId`、不新增存档段、不新增 crate、不改 `world_hash`。
   - **P1（P0 原型通过后）**：B-lite（Director 纯函数、只读、派生、可重建；不写世界、不进 8 阶段、不占 `SystemId`、不入 `world_hash`；故事流面板默认开、主动推送/弹窗默认关或极低频、一键静默）+ D-lite 派生展示（神话记错/民间传说、多视角重写、神力被解读为神迹的模板与故事模式、预言事后匹配、`StoryReach` 派生、纪念日仅日历/编年史展示、童谣 P2）；全部 `is_fact=false`、强制水印、任何规则/决策/事件不得读取；事实账本不可改写。
   - **P2（条件触发）**：C 的 `StoryVoice`（24 章任务注册表内新增/扩展，默认关、模板 fallback、录制回放、`cited_fact_ids ⊆ StoryCard.event_ids`、预算熔断）；童谣/谶语（纯模板）；`HighlightReel` 回放剪辑清单（仅当 I-06 时间机器落地并给出回放跳转 API；不做视频编码）。D-deep 各项只有在派生展示玩家价值验证、R0 `[CONTRACT-CHANGE]` 通过、21/08/06 owner 会签与存档/迁移/确定性/平衡测试通过后，才允许单独立项。
2. **最强正方论据**：22 章已把“事实账本 → 编年史 → 观察者投影 → Story Sifting → 模板/LLM 扩写”的骨架搭好（`22 §0`、`§6`），但 `StoryCard` 只是按 `salience` 排序的列表，**后台有故事、玩家看不到**；22 §8.6 也把“值得一看的故事”指向 `StoryCard` 列表（`22:1041-1049`），11 章要求任何模拟状态 ≤3 次点击可定位到 tick/位置/当事人/因果链（`11:23`、`11:250-252`）。I-05 补的是“从历史到体验”的编排缺口、文化内生缺口、多视角体验缺口，而不是再造叙事引擎（`探索 §0.1`）。A 几乎零架构风险、可逆、无 R0 改动；B-lite 用纯函数把“此刻该让玩家看到什么”做成确定、可测、可关的视图派生；D-lite 用 14C 派生 + 模板让世界“活”起来而不碰事实层；C 完全落在 24 章六层阀门与回放框架内；外部先例（L4D AI Director、RimWorld Storyteller、DF Legends、CK3 legends、Façade drama manager）说明“节奏/呈现/传说”确有价值（`SOURCES.md` §1–§7，均为 `[网页摘要 2026-12-17]`，`[待验证]`）。
3. **最强反方论据**：22 章已经覆盖 Story Sifting、ObserverView、模板、LLM 边界；24 章已有受控 LLM 叙述层；21 章已有 `Favor`/自动奇迹/末日/神器；06 章已有 `Belief`/`RUMOR` 1 跳传播与衰减；08 章已有 `Faith`/`tenets`/`Chronicle`/节庆；11 章已有时间线/观察器双栏/事件跳转。I-05 的 14 个概念里，多数是**内容与 UI**，不是架构增量；若不加减法，容易变成“第二套叙事引擎/第二个导演/第二次内容债”。Director 即使只读，也会通过“选择展示什么”塑造玩家注意力，存在把涌现变成隐性脚本、通知疲劳、与相机/选中对象耦合的风险；B-full 更是直接违反 D-02 确定性、`world_hash`、联机锁步、公平与“事实由规则产生”的归属边界。D-deep 的圣典/纪念日/末日仪式/声望/称号都要动 16D、`world_hash`、存档迁移、平衡与 06 铁律 4（决策只读 `Belief`），且与 21/08/06 既有 owner 重叠。内容模板成本（探索 §3.6 估算 P0–P2 合计约 28–94 人日 `[估算]`，不含 D-deep）、模板同质化、LLM 价格 `[待验证]`/模型漂移/幻觉/注入/合规、范围蔓延与资源竞争，都是真实风险；外部证据仅为百科级二手摘要，Story Sifting 在 42 份材料中零实现（`22 §6.1`），没有玩家价值实测。
4. **核心冲突与裁判判定**：① **“22 章已有是否等于不需要”**——22 有“筛选与投影”，缺“编排与体验”；裁判判定“增量成立但必须减法：I-05 = 数据 + 派生视图 + 一个 24 任务，不建新引擎、不新 `SystemId`/crate/存档段”。② **Director 边界**——裁判判定“B-lite 只读派生采纳；B-full 驳回；若未来要做节奏化事件投放，须归 06/08/21 owner 作为新模拟机制，走 R0 变更、确定性/公平/预算/回放评审”。③ **文化内生**——裁判判定“D-lite 派生展示采纳（P1–P2）；D-deep 延后，逐项单独立项”。④ **LLM**——裁判判定“C 延后且默认关；仅在 24 章框架内新增/扩展说书人任务；不做 LLM 当导演/裁决者；不做每 tick LLM”。⑤ **R0**——**暂不需要 R0 v0.4**：不新增 `SystemId`（0x0095 保留不动）、不新增存档段、不新增 16D 字段；唯一待确认的是 12 章对段 14C 派生子块的接受（22 章 O-22-03，`22:1364`），若 12 不接受则读档后重建（功能等价、首帧慢），仍不改 R0 表。
5. **与既有裁决的一致性**：I-01 裁决 B（数据 DSL + Mod 数据 overlay + 类型/文档级端口预留）`adopted`、C-lite `deferred`、不建 `wb_script`（`I-01 verdict.md:3-18`；`CONFLICT_ADJUDICATION.md:76`、`:92`）；I-02 裁决 B0（离线调参 → 可读参数/线性权重表，纯 Rust 确定性求值，无新 crate）`adopted`、B1/C `deferred`、D `rejected`（`CONFLICT_ADJUDICATION.md:82`、`:94`）；I-03 裁决 B 分阶段 `adopted`（P0 校验/诊断/稳定 ID/hash；P1 生成物/Mod overlay；P2 lint/迁移链/SafeFields 原型；P3 编辑器后置；`wb_data` 不改名；不实现脚本层；`CONFLICT_ADJUDICATION.md:84`、`:93`）。I-05 遵循同一口径：**先内容/数据与纯函数原型，后可选运行时与权威状态；不建空 crate、不建空系统、不提前承诺平台**。
6. **M-08 同步**：`Narrative` 不进 `world_hash`（段 21/22 进 `file_hash` 不进 `world_hash`，R0 `SAVE-21/22`、GATE-06；`SHARED_CONTEXT.md:102` M-08-2 区分 `StateHash` 50 tick 与全图 `world_hash` 低频）；`NarrativeCmd` 效果性变体首发默认关闭（`effects_enabled=false`，M-08-5，`SHARED_CONTEXT.md:105`）；`NarrativeCmd` 归 24 章定义、主机统一调用并广播 `NarrativeRecord`（M-08-4，`SHARED_CONTEXT.md:104`）。I-05 的 StoryVoice 只产出叙述/记录，不产出 `NarrativeCmd` 效果性变体，不与 M-08-5 冲突；任何未来“叙事影响外交/经济”的提案仍须另过 M-08-5 重访条件。
7. **DR-04 / DR-06**：本辩论所有成本/耗时/容量均为 `[推算]/[估算]/[设计初值]` 或 `【推算】`，不是实测；引用蓝图数字带锚点与状态戳；外部网页带 `[网页摘要 2026-12-17]` 与 `[待验证]`；原型结论在迁移前标 `[原型未迁移]`（DR-06，`CONFLICT_ADJUDICATION.md:48-50`）。
8. **给主进程的建议裁决（一句话）**：**I-05 采纳 A（P0）+ B-lite（P1）+ D-lite（P1–P2）+ C（P2 条件、默认关）；B-full 驳回；D-deep 延后；不新增 crate/SystemId/存档段；R0 暂不需要 v0.4；先做原型一（Director + StoryCard 十年回归），按 §7 的 go/no-go 指标放行 P1/P2。**
9. **成本口径**：P0 约 8–20 人日 `[估算]`（补齐 12/12 + 27/27 + 扩到 24–30 启用 + 视角模板 + 夹具，复用 22/I-06 的因果树）；P1 约 10–30 人日 `[估算]`（原型一 1–2 人周 + Director/故事流/因果树/双栏 UI 5–15 + D-lite 内容与测试 3–8）；P2 约 6–20 人日 `[估算]`（24 任务 + 风格包 + 测试 3–8；童谣 2–4；回放清单 2–5）；P0–P2 合计约 24–70 人日 `[估算]`（与探索 §3.6 的 28–94 人日 `[估算]` 同量级，含重叠与 ±50% 不确定度）；D-deep 每项 4–8 人周起 `[估算]`，不排期。所有数字不是实测，不得写成承诺。

---

## 1. 议题重述与范围

### 1.1 原始设想

`workspace/state/ideas.json` 对 I-05 的登记是：**“活世界导演：涌现叙事/神话与宗教自然生成/观察者体验”**，状态 `exploration_done`，目录 `synthesis/ideas/I-05-living-world-director/`（`workspace/state/ideas.json:45-50`）。`synthesis/ideas/IDEAS_REGISTRY.md` 目前只列 I-01…I-03（`:5-7`），尚未补 I-04/I-05/I-06 行；建议主进程在裁决时同步登记表（见 §8.6）。

探索报告把它拆成三块缺口：**编排缺口**（22 章 `StoryCard` 是按 `salience` 排序的列表，没有“此刻让观察者看什么、按什么节奏看、哪些先埋线后揭晓”）、**文化内生缺口**（“文明自己造神话、记错历史、把灾难写进教义、把英雄诞辰定为节日、把谣传越传越歪”还没有数据形态）、**观察者体验缺口**（同一事件对世界事实/官方史/民间口传/敌国叙事/信徒叙事/当事人应是不同文本与不同可见集），并在其上提出 14 个概念 C-01…C-14、四条路线 A/B/C/D 与 14 道辩论题（`探索 §0–§6`）。本辩论沿用这些概念与辩题，不重开内容设计，只裁决“做不做、怎么做、做到哪一层、何时做、如何验收”。

### 1.2 拆成七个可分别裁决的子问题

与 I-01 辩论拆 Q1/Q2/Q3、I-03 辩论拆 Q1–Q6 的做法一致，本文把 I-05 拆成七个可以独立定价、独立分期、独立退出的问题：

- **Q1（呈现编排 / Director）**：是否做 Director？做 B-lite（只读派生排序/推送/节奏配置 + 故事流 UI）还是 B-full（影响事件概率/节奏）？是否申请 `SystemId` `0x0095 DIRECTOR` 并进阶段表？默认开还是默认关？与相机/选中对象如何解耦？
- **Q2（故事内容与呈现）**：`story_patterns.ron` 从 12 扩到多少条（24/30/50）？`stories.ron`/`chronicles.ron` 模板、`tone` 多视角变体、因果树 UI 做到什么程度？内容成本与热路径预算如何平衡？
- **Q3（文化内生 D-lite：派生展示）**：神话记错（C-04）、多视角重写（C-07）、神力被解读为神迹（C-10）、预言事后匹配（C-03）、传闻/知晓度派生（C-12）、纪念日仅展示（C-06）、童谣/谶语（C-14）——是否全部走 14C 派生 + 模板、`is_fact=false`、不参与规则/决策？
- **Q4（文化内生 D-deep：权威新状态）**：圣典化（C-05）、纪念日参与 `favor`/心情/市场（C-06 权威版）、末日仪式进度（C-11）、传奇/圣遗物声望（C-13）、称号进 `NameRecord.titles`（C-13/D-13）、预言影响 AI 决策（C-03/D-3）——是否现在做？哪些延后？哪些驳回？
- **Q5（LLM 说书人 C）**：在 24 章 `wb_narrative` 内新增独立任务 `StoryVoice` 还是扩展 `StoryExtend` 的 `tone/style_id`？默认关、预算、录制回放、`cited_fact_ids ⊆`、模板 fallback、安全合规如何落？
- **Q6（回放/时间机器边界）**：`HighlightReel`（C-09）是否属于本作范围？与 I-06 时间机器如何分工？因果树（C-02）与 I-06 TM-03 因果聚光灯是否重复？
- **Q7（R0 与存档/哈希）**：是否需要 R0 v0.4（新 `SystemId`、新存档段/子块、新 16D 字段）？14C 派生子块（O-22-03）是否接受？`Narrative` 不进 `world_hash`、`effects_enabled` 默认关、I-01 数据 DSL 等约束如何贯穿？

裁判在 §6 的建议是：**Q1 采纳 B-lite、驳回 B-full、暂不申请 `SystemId`；Q2 采纳 A（先补 12/12 + 27/27，再扩到 24–30 启用/50 上限）；Q3 采纳 D-lite（P1–P2，派生展示）；Q4 全部延后（逐项立项），预言读 AI 驳回、B-full 驳回；Q5 延后、条件触发、默认关、优先独立任务；Q6 因果树复用 22/I-06，回放清单延后并依赖 I-06；Q7 不需要 R0 v0.4，14C 由 12 确认或读档重建。**

### 1.3 议题边界与不在本辩论范围的事项

- **不讨论**：另造一套叙事引擎/第二个编年史/第二套 `EventLog`；LLM 当导演、LLM 当裁决者、LLM 决定事件、每 tick/每实体调用 LLM；`Narrative` 入 `world_hash`；把神话失真写回事实账本；让 AI/文明读取预言并自我实现（首版）；每 tick 全量重筛/全量 5,000 卡排序；`StoryCard` 进入规则记忆；把 `wb_script` 当叙事脚本 VM（I-01 裁决 B，`CONFLICT_ADJUDICATION.md:76`）；新建 crate、空 trait、空 `SystemId`；视频编码/内嵌媒体编码器；修改 22/24/21/06/08 的既有字段定义与 owner；新增网络消息类型；修改 R0 冻结行号/数值/段号。
- **不重复造轮子**：22 章的 `EventLog`/`ChronicleEntry`/`ObserverView`/`StoryPattern`/`StoryThread`/`StoryCard`/`cause_tree`（`22 §1–§6`、`§2.1`）直接复用；24 章的 `wb_narrative`/`TaskSpec`/`Adjudicator`/录制回放/预算/安全（`24 §0–§10`）直接复用；21 章的 `Favor`/`MiracleWitnessed`/`DoomRun`/`RelicInstance`（`21 §5`）直接复用；06 章的 `Belief`/`BeliefStore`/`RUMOR` 直接复用；08 章的 `Faith`/`tenets`/`ChronicleEntry`/`festivals` 直接复用；11 章的只读窗口/命令通道/≤3 次点击/双栏/时间线直接复用；I-06 的时间轴/回放会话/TM-03 因果聚光灯直接复用；I-03 的内容加载校验/`ContentDiagnostic` 直接复用。
- **D-deep 的“做法”不在本轮展开**：圣典、权威纪念日、末日仪式进度、声望权威版、称号权威版只给“延后 + 触发条件 + 必须走的流程”，不设计字段细节（那将分别走 `[CONTRACT-CHANGE]` 与原型）。

### 1.4 已冻结前提与硬约束

1. **事实/叙事分离（铁律）**：`HistoryEvent`/`ChronicleEntry` 索引等 `Fact` 进 `world_hash`；`NarrativeLog`（段 21）与 `external_inputs`（段 22）**不进 `world_hash`**、进 `file_hash`（R0 `C-03/SAVE-21`、`SAVE-22`，`CONTRACTS-R0.md:617-618`；`C-04/GATE-06`，`:750`）；`StoryThread`/`StoryCard`/`SiftState`/`ObservationRow` 属段 14C 派生、可重建、不入 `world_hash`（`22 §10.3`，`22:1144-1162`；`T-HS-15/39`，`22:1204-1247`）。`Narrative` 永不进 `world_hash`、永不回写事件（`22 §8.5`，`22:1034-1040`；`24 §1`，`24:16-66`）。
2. **确定性**：首版硬门禁 `DetL1`（同构建×同平台×同种子×同命令×同线程数逐字节一致；`CONFLICT_ADJUDICATION.md:64` D-02；R0 `GATE-03`、`GATE-14` 裁决路径无浮点/无 `HashMap` 迭代序）。模拟不读墙钟、不读相机；LOD 档位由持久模拟状态决定，不得由渲染相机决定（`CONFLICT_ADJUDICATION.md:58` C-03；R0 `C-04/RENDER-05`）。随机统一 `stream(seed, SystemId, entity, tick, salt)`（R0 `C-02/HASH-01`；`22 §9.6`，`22:1112-1122`）；模板变体等派生选择用固定 `SaltTag`，不消耗全局流。
3. **8 阶段 + `Publish` 子步冻结**：不新增 Phase（R0 `C-02/STAGE`，`CONTRACTS-R0.md:169-187`）；`SystemId` 总表 74 行冻结，保留区 `0x0095–0x009F` 只能由主进程按变更流程分配（R0 `CONTRACTS-R0.md:270`）；`STORY_SIFT 0x0089` 阶段 8 只读、事件驱动/400、`BUD-EVT`（`:256`）；`RUMOR 0x008F` 阶段 7、周期 10、`BUD-CYC`（`:262`）；`NARRATIVE 0x0084` 阶段 8 外部提案、事件驱动、`BUD-EVT`、不进 `world_hash`（`:251`）；`FAITH 0x006E` 阶段 7、周期 40、`IdMod(faith_id)`、`BUD-CYC`、owner 21（`:236`）；`DOOM 0x0091` 阶段 7、周期 40（`:264`）；`STATS 0x0085` 仅视图 25 帧、`BUD-VIEW`（`:252`）；`DIAGNOSTIC 0x008A` 仅视图/调试、`BUD-VIEW`（`:257`）。
4. **存档段 0–22 冻结**：不新增段号（R0 `CONTRACTS-R0.md:589-621`）；段 14 `facts` 含 14A/14B/14C 子块提案（`22 §10.1`，`22:1125-1135`），其中 14C `history_view` 派生（`ObservationRow`/`SiftState`/`StoryThread`/`StoryCard`/`NameTaken`/`ReportCursor`）待 12 章确认（O-22-03，`22:1364`）；若 12 不接受 14C，则删除 14C 并在读档后重建（功能等价、面板首帧慢）。段 16 `world_state` 子区 16A–16E：16C 天气/灾害（`WeatherState`/`WeatherCell[]`/`Hazards`/`Embers`/`ScheduledOp`/`PowerState`），16D 信仰与神话（`FaithState`/`Modifiers`/`Relics`/`Ruins`/`DoomRun`），owner 08/21/12（R0 `SAVE-16`，`CONTRACTS-R0.md:612`）。新 16D 字段须走 `[CONTRACT-CHANGE]`（`CONTRACTS-R0.md:820-834`）。
5. **性能预算**：默认档 1024² 单步 P95 ≤4.00 ms、P99 ≤8 ms（常规 2.32 ms，R0 `C-04/TIER-02`、`STG-SUM`）；`BUD-EVT` 1024² 常规 0.10 ms / 峰值 0.15 ms（R0 `C-04/BUD-EVT`，`:705`）；`STORY_SIFT` 子分配 ≤0.01–0.05 ms/tick 均摊、峰值 ≤0.08 ms（`22 §9.3`，`22:1083-1095`，`[设计估算]`）；`BUD-VIEW` 25 帧更新、UI ≤1 ms（R0 `C-04/BUD-VIEW`，`:708`）；`GATE-11` 存档体积 512² ≤2 MiB、1024² ≤8 MiB、2048² ≤32 MiB、压力档 ≤64 MiB（`:755`）；`GATE-15` 回放 `world_hash` 与 `NarrativeLog` 哈希一致（`:759`）。任何降级不得静默丢步/丢事件（R0 `C-04/DEG-*`，`:673-684`）。
6. **LLM 边界（24 章）**：`wb_narrative` 是可选 crate，feature `narrative` 默认关闭、`--no-llm` 默认（`24 §0`，`24:5-15`）；三层 `Fact/Narrative/Proposal·ExternalInput` 分离；唯一通路 `NarrativeProposal → Adjudicator（纯函数）→ NarrativeLog / NarrativeCmd（白名单 Command，`Issuer::Narrative`）`；模板 fallback 永远存在；录制键 `blake3(task ‖ schema ‖ template ‖ canonical(context) ‖ model ‖ params)`；回放等式 `seed + rule_hash + data_hash + Command 日志 + ExternalInput 日志`（`24 §0`、`§5`，`24:603-674`）；7 个已注册任务（`StoryExtend`/`ChronicleSummary`/`DiplomacyReply`/`DiplomacyJudge`/`LoreRewrite`/`NameSuggest`/`PolicyPropose`）；每世界窗口 `max_calls=400`、`max_tokens=300_000`、并发 4、候选 ≤20、双 System 隔离（`24 §6`，`24:675-780`）；`effects_enabled=false` 默认（M-08-5，`SHARED_CONTEXT.md:105`）；`NarrativeCmd` 归 24 章定义、主机统一调用并广播 `NarrativeRecord`（M-08-4，`SHARED_CONTEXT.md:104`）；24 章不写世界、不裁决、不每 tick/每实体调用、不替代 22 章 Story Sifting（`24 §10.4`，`24:900-911`）。
7. **06 铁律 4 与 Belief/RUMOR**：决策层只读 `Belief`，禁止读 `history.events`（`06 §5.2`，`06:876-900`；`22 §4.1`）；`BeliefStore` ≤16 条/人、满时按 `(confidence, learned_at, subject)` 淘汰、`belief_ttl.ron` TTL 表（谋杀 3600 / 死亡 1200 / 偷窃 360 tick `[设计初值]`）、1 跳亲密权重 90/70、每跳 ×0.6、下限 20、同 `(subject, kind)` 合并（`06 §6.2`，`06:1009-1020`）；1 跳传播在阶段 8 异步，多跳用衰减队列、不进每 tick 热路径（`06 §6.3`，`06:1021-1029`；`22 §4.3`，`22:560-566`）；`Rumor` 只出现在 `BeliefStore` 的“他所知”栏，不出现在 `ObserverView` 事实面（`22 §4.2`，`22:511-559`）。
8. **21 章 Favor/神话/末日**：`FaithWorld`（16D，入 `world_hash`）含 `favor: BTreeMap<FaithId, i16>`（-100..=100）、`last_ritual_season`、`last_miracle_season`、`alive`（`21 §5.2`，`21:801-876`）；`Favor` 变化来自神迹目睹（`+2..+10`，按 `favored_powers`/`hated_powers` 与 `strength/1000` 插值）、灾难、祭祀、忽视、异端/背教、自动奇迹/天谴（`favor ≥ miracle_threshold` 或 `< neglect_curse`，受 `auto_cooldown_ticks` 约束，免费 `PowerOp` 经 `ScheduledOp` → `PowerOp` 通道、`origin=Faith{faith}`）（`21 §5.3`，`21:877-905`）；末日 `DoomRun{doom, stage, next_tick, cancelled, started_tick}` 入 16D 与 `world_hash`，同时至多 1 个，进行中 `Undo` 被拒，`prophecy_counterplay` 满足可 `DoomAverted`（`21 §5.7`，`21:929-945`）；`Fact` 列表含 `FaithFounded`/`Converted`/`MiracleWitnessed`/`Miracle`/`CurseSent`/`ModifierEnded`/`RelicFound`/`RelicLost`/`HolySiteMoved`/`SchismOccurred`/`DoomOmen`/`DoomStarted`/`DoomStage`/`DoomEnded`/`DoomAverted`（`21 §5.1`，`21:792-800`）。`FAITH` 结算 owner=21（R0-DEC-06，`CONFLICT_ADJUDICATION.md:99`）。
9. **I-01/I-02/I-03 先例**：I-01 B `adopted`（数据 DSL + Mod 数据 overlay + 类型/文档级端口预留；不建 `wb_script`、不公开 ABI；`I-01 verdict.md:9-18`）；I-02 B0 `adopted`（离线调参 → 可读参数/线性权重表，纯 Rust 确定性求值，无新 crate；`CONFLICT_ADJUDICATION.md:82`、`:94`）；I-03 B 分阶段 `adopted`（P0 校验/诊断/稳定 ID/hash；P1 生成物/Mod overlay；P2 lint/迁移链/SafeFields 原型；P3 编辑器后置；`wb_data` 不改名；不实现脚本层；`CONFLICT_ADJUDICATION.md:84`、`:93`）。三者共同教训：**先内容/数据与最小契约，后可选运行时/平台；不建空 crate/空 trait/空系统；每阶段可退出。**
10. **原则**：`SHARED_CONTEXT.md` §0“合理最优：优先保证整体架构、核心循环、可玩闭环、性能基线、美术一致性；小部件不钻牛角尖”；`ideas/README.md:13`“不为‘新奇’而采纳；必须回答‘它让游戏更好玩/更可扩展/更好维护吗？成本上限是什么？不损害核心性能与确定性吗？’”；T-30 明确联机/Mod/LLM 维持 SHOULD/可选（Mod 数据驱动按 I-01/I-03 进主线；LLM 仅可选叙述层；`SHARED_CONTEXT.md:142`）；T-17 首批 P0 `LifeEvent` 仅 12 个（`SHARED_CONTEXT.md:129`）；T-26 V0b 只交付 1 个示范神话 `dragon`（`:138`）。

---

## 2. 正方陈述：把「历史到体验」的三块缺口补上，但只做数据、派生视图与受控可选层

**正方立场**：接受方案 A 作为 P0、B-lite 作为 P1、D-lite 作为 P1–P2、C 作为 P2 条件可选；反对 B-full、LLM 当导演、D-deep 先行。I-05 的增量不是“再造一个叙事引擎”，而是让 22/24/21/06/08 已有的历史、投影、信仰、LLM 能力**被玩家看见、被文化消化、被多视角讲述**。理由如下。

### P1 22 章“有故事”但玩家“看不到”：编排缺口是真实存在的

- 22 章把“历史”拆成三层：append-only 事实层 `EventLog` → 面向阅读的 `Chronicle` 索引层 → 只读投影与叙事层（`ObserverView`、自建 Story Sifting 的 `StoryPattern → StoryThread → StoryCard`、24 章 `NarrativeLog`）（`22 §0`，`22:5-33`）。Story Sifting 在 42 份材料中零实现，22 章自建三层（模式 DSL、`salience`、模板/LLM 只读）（`22 §6.1`，`22:657-663`）；`StoryCard` 存在 14C 派生表，按 `salience` 排序展示（`22 §6.2`，`22:664-684`）。
- 但“按 `salience` 排序的列表”回答的是“哪些故事重要”，没有回答“**此刻**该让观察者看到什么、以什么节奏看、先埋线还是先揭晓、给哪位观察者/哪个聚落/哪条线看”。探索报告把它称为编排缺口（`探索 §0.1`）。22 §8.6 把 11 章的“值得一看的故事”直接指向 `StoryCard` 列表（`22:1041-1049`），11 章又要求任何模拟状态 ≤3 次点击可定位到 tick/位置/当事人/因果链（`11:23`、`11:250-252`）；如果没有 Director/故事流/因果树/视角对照的呈现层，22 章的故事能力就停留在“后台有故事、玩家考古才发现”的状态。
- 产品核心卖点是“每个生物/人都有自己的理由，可点开查一生”（`SHARED_CONTEXT.md:14`）。这句话在个体层已经由 06/11 兑现（经历时间线、事件跳转、因果链上游高亮，`11:250-252`），但在文明/历史层缺少入口：新玩家 30 秒内看到什么？老玩家如何订阅“某家族/某国/某信仰”的故事线？导演 + 故事流正是把“可点开查一生”扩展到“可点开看一个时代”。

### P2 方案 A 几乎零架构风险、完全可逆、可立即做

- A 的全部内容是数据与呈现：`story_patterns.ron` 从 12 扩到 24–30 条启用（总表上限 50 条）、`stories.ron` 变体与 `tone` 视角模板、`chronicles.ron` 补齐、`perspective_templates.ron`/`legend_distortion.ron` 等 RON 文件；这些归 `wb_data` 加载校验与 `ContentDiagnostic`（I-03 P0/P1；`CONFLICT_ADJUDICATION.md:84`、`:93`），不新增 `SystemId`、不新增存档段、不改 `world_hash`、不改 8 阶段。22 章 §6.3 已定义 `StoryPatternDef`（`match_clauses ≤6`、`aggregate`、`salience`、`text_key`、`variants ∈ 1..=4`）与 `StoryCard` 字段（`22:685-741`）；`validate()` 的 LORE-V08 规则已存在（`22 §6.4`，`22:742-787`）；模式正/反/边界夹具的测试框架 `T-HS-16` 已在 22 章登记（`22 §11.2`，`22:1204-1247`）。
- 需要先承认一个事实：22 章的样例内容并不完整——`lore.sample.ron` 现含 10/12 条故事模式、8/12 命名套件、8/27 编年史模板（O-22-12，`22:1373`；O-22-14，`22:1375`）。所以 P0 的第一步不是“12→50”，而是**把 12/12 模式、27/27 编年史模板、12/12 故事模板补齐并通过 `validate()`**；第二步才是扩到 24–30 条启用。这样既尊重“内容即产品”，又避免“在没补齐基线前堆量”。
- 因果树（C-02）不是新造：22 §2.1 已列 `cause_tree`/`ancestors`/`consequences` API 形状与 `QueryBudget`（`22:250-298`），`ObserverView::cause_chain` 已在 22 §4.2（`22:511-559`）；I-06 探索报告 TM-03 已把因果链聚光灯列为时间轴/编年史的 UI 能力（`I-06 exploration.md` §0、TM-03）。I-05 只需声明“消费 22 `cause_chain` + I-06 TM-03 UI”，不重复实现查询与连线。
- 成本：探索 §3.6 估算新增 StoryPattern +18–38 条需 3–14 人日、模板 +40–120 条需 3–15 人日、规则文件 4–8 个需 8–20 人日、UI 3–5 个需 8–25 人日、测试 60–120 条需 6–20 人日，P0–P2 合计约 28–94 人日 `[估算]`；分期后 P0 约 8–20 人日 `[估算]`，远低于 I-01 C-lite 的 6–9 人周、I-03 P0 的 18–28 人日。运行期摊销在 22 章 `STORY_SIFT` 既有预算（≤0.01–0.05 ms/tick，`[设计估算]`，`22 §9.3`），不占模拟新阶段预算。

### P3 B-lite（Director 只读派生）既解决“看什么”，又不破坏涌现

- **设计要点**：`director_pick(cards, state, observer_ctx, tick, seed) -> SmallVec<DirectorPick, 5>` 是纯函数；输入 = 22 章 `StoryCard`（派生）、`EventLog`（已提交事实）、`seed`、`tick`、观察者上下文；输出 = “此刻最有观看价值的 N 张卡”及节奏档（铺垫/推进/高潮/回味/静默）。排序键 = `salience_q12` 加权 + 新鲜度衰减 + 主体相关度（玩家选中/最近查看）+ 去重冷却（同 `(pattern, subject)` 2000 tick 不重复，对齐 `22 §6.8`）+ 因果完整度（有 `cause_event_id` 且链可展开加分）；权重/上限/静默期放 `director.ron`（内容，`validate()`）；`DirectorState` 仅存会话/14C 派生（`seen_cards`、`pinned_subjects`、`last_emit_tick`、`pace_phase`），可重建，不入 `world_hash`（`探索 §1 C-01`）。
- **只读边界**：Director 只决定**展示什么、何时展示、以什么视角展示**；不创建事件、不修改事件、不掷骰决定世界、不写 16D/16A、不调 24（可为 `StoryCard` 选 `text_source` 但不生成文本）。它读 11 章的当前选中对象只作为**视图上下文**，绝不把相机/选中写进模拟；`director_ignores_camera` 测试保证“改相机/选中不改变模拟状态，仅改变展示顺序”（`探索 §1 C-01`）。这与 C-03“LOD 档位不得由相机决定”不冲突，因为 Director 不改变模拟 LOD、不改变任何模拟状态。
- **可测性**：`director_readonly_worldhash_unchanged`（调用前后 `world_hash` 相等）、`director_deterministic_replay`（同种子同事件流 → 输出哈希一致）、`director_no_duplicate_within_cooldown`、`director_respects_cap`（≤5 条/次、≤1 条/tick）、`director_ignores_camera`、`director_quiet_mode`（静默期/一键静默）、`director_replay_equal`（同一账本重算同一顺序）。这些测试全部可在 `wb_headless scenario` 中跑，不需要新系统号。
- **先例**：L4D 的 AI Director 是“动态处境→敌人/物品投放→保持张力、每局不同”，并通过 VFX/动态音乐/角色交流调气氛；Valve 称其为 procedural narrative（`SOURCES.md` §1，`[网页摘要 2026-12-17]`，`[待验证]`）。RimWorld 的 storyteller 会“分析玩家当前处境，按它判断最有叙事价值的事件选择”，三种预设 Cassandra（张弛）/Phoebe（更多 downtime）/Randy（随机刺激）（`SOURCES.md` §2，`[网页摘要 2026-12-17]`）。Façade 的 drama manager 用“选择与排序 story beats、跟踪故事世界变量、修补矛盾”维持张力（`SOURCES.md` §6–§7，`[网页摘要 2026-12-17]`）。正方承认 L4D/RimWorld 的 Director 是**模拟侧**系统，Façade 是**强编排**；我们只取“节奏/呈现/排序”的思想，做成**只读弱版本**，避免破坏涌现。这正是“先例可迁移”与“边界清晰”的结合。
- **价值**：让新玩家 30 秒内遇见第一个故事；让老玩家按人物/家族/国家/信仰订阅故事线；让“观察者模式/上帝旁观”有天然注意力入口；让直播/分享有可截图的故事卡与高光。探索报告认为“不做 A/B，22 章的 Story Sifting 只是后台有故事、玩家看不到——价值浪费”（`探索 §0.4`）。正方同意这个判断，但强调“价值”不等于“必须默认强推送”：故事流面板默认开、主动弹窗/推送默认关或极低频、一键静默，既让玩家看见，又不制造通知疲劳。

### P4 D-lite（文化内生，派生展示）让世界“活”起来，且不碰事实层与决策层

- **神话记错（C-04）**：同一事件保留两条线——事实（`EventLog`，权威、入 `world_hash`）与口传/记忆（`Belief`/派生“传说条目”，可失真、可过期、不入 `world_hash`）。传说在传播/代际复制中按 `legend_distortion.ron` 的数据化规则失真：数字夸大（×1.5/×2/取整到“十/百/千”）、归因偏移、神格化、细节丢失、时代错置；UI 明确标注“民间传说（与史实不符）”，可点开对照“史实版本”（`探索 §1 C-04`）。输入 = `HistoryEvent` + 06 `Belief`（已有 1 跳/多跳衰减：置信 90/70、每跳 ×0.6、下限 20、TTL 表，`06 §6.2`）；输出 = `LegendEntry` 存 14C 派生区；确定性随机只用 `stream(seed, RUMOR, subject, tick, SALT_LEGEND)`（固定 salt，不消耗全局流）；**事实账本永不被改写**。
- **多视角重写（C-07）**：同一事件，不同观察者读到不同“说法”：世界事实（中性史官体）、某政权官方史（功绩化/讳败）、民间口传（夸张/迷信）、敌国叙事（贬损/嫁祸）、信徒叙事（神意解释）、当事人（“你得知 X 被 Y 所杀”）。22 §4.2 的 `RenderedText` 已有 `Template { text_key, args, locale }` 或 `Observed { template_key, perspective }` 结构（`22:511-559`），06 §6.3 已有读取时重写（`06:1021-1029`）；I-05 只需补 `perspective_templates.ron`/`stories.ron` 的 `tone` 变体（闭集 `Neutral/Glorify/Vilify/Piety/Grief`）与 `render_event(ev, observer)` 纯函数，统一 06/22 的渲染入口，避免两套实现；同一事件 `cited_event_ids` 不变，只换 `text_key/args` 与措辞参数（`探索 §1 C-07`）。
- **神力被解读为神迹（C-10）**：玩家放雷、降雨、赐福、降灾、召唤神话生物，被附近/同信仰文明解读为神迹/诅咒——21 章已有 `Favor` 变化表（`+2..+10`，按 `favored_powers`/`hated_powers`）、`Fact::MiracleWitnessed`、`PowerUsed`、自动奇迹/天谴、`auto_cooldown_ticks`（`21 §5.3`，`21:877-905`）；I-05 只新增“神意解释”模板（按 `Faith.deity` 的 `domains`/`favored_powers` 选文本）与 2–3 条 `StoryPattern`（`divine_sign` 类：`PowerUsed → MiracleWitnessed ×N → FaithFounded/Schism/HolyWarDeclared`），不改 21 的数值与规则（`探索 §1 C-10`）。
- **预言事后匹配（C-03 首版）**：`Prophesy` 由先知/祭司/梦境/天象产生，内容含可检验的条件（闭集谓词枚举，如 `EventOccurs{kind, within_ticks, place?}`、`FactionSurvives{realm, years}`、`DeityFavorAtLeast{faith, value}`）；后续世界若真的发生对应事件，`StoryPattern` 匹配 `Prophesy → 对应事件` 生成“应验”卡；超过窗口未发生则生成“落空/误传”卡。**首版只做事后匹配 + 展示，AI 不读预言做决策**（避免隐式导演/宿命论，`探索 §1 C-03`；`22 §6.6` 已有 `prophet_rises` 模式，`22:824-842`）。
- **传闻/知晓度派生（C-12）**：复用 06 `RUMOR 0x008F`（阶段 7、周期 10、`BUD-CYC`，R0 `CONTRACTS-R0.md:262`）与 `BeliefStore`（≤16 条/人），按聚落聚合派生 `StoryReach { card_id, settlements, reach_q12 }` 存 14C；多跳上限 3、每聚落每季抽样 ≤64 对（仿 08 模式）；不逐人每 tick 扫描、不进 `BeliefStore`、不进决策路径（`探索 §1 C-12`）。
- **纪念日仅展示（C-06 首版）**：`festivals.ron` 现有 16 个固定节日（`CONTENT_WORLD_LORE.md` §5.2/§5.3），可扩可选字段 `origin: Static | Memorial { source_event_kind, min_importance, anniversary_of }`；首版只在日历/编年史 Minor/UI 展示周年，不改 `favor`/心情/市场/库存，不写 16D；每文化/信仰 ≤4 个纪念日、固定槽位避免撞日、事件被 `ColdFold` 后保留 `event_id + 摘要哈希`（`探索 §1 C-06`）。
- **童谣/谶语（C-14，P2）**：`rhyme_templates.ron` 把重大事实转写成 10–40 字可复述短句，带 `cite_event_ids`，纯展示、不进 `world_hash`、不参与规则（`探索 §1 C-14`）。
- **共同底线**：以上全部 `is_fact=false`、UI 强制水印、规则/决策/事件不读传说/童谣/知晓度（`legend_no_rule_read` 源码检索）；清空 14C 后 `world_hash` 不变（`legend_never_in_world_hash`）；生成传说后 `HistoryEvent` 字段/哈希不变（`legend_fact_immutable`）。这直接满足 06 铁律 4 与“Narrative 不进 `world_hash`”。

### P5 C（LLM 说书人）在 24 章框架内是“低增量、低风险”的可选项

- 24 章已经定义 `wb_narrative`（feature 默认关、`--no-llm` 默认）、7 个任务、`Adjudicator` 纯函数、候选 ≤20、双 System 隔离、录制/回放、六层阀门、每世界 `max_calls=400`/`max_tokens=300_000`、`effects_enabled=false`、`NarrativeNotice` 不入 `world_hash`（`24 §0`、`§4`、`§6`、`§7`、`§10.4`）。I-05 的 C-08 只是在任务注册表内新增一个“风格化输出”任务（或扩 `StoryExtend` 的 `tone/style_id`）：输入只读 1 张 `StoryCard` + 最多 4 个 `cited_event_ids` + `style_pack.ron` 风格；输出 ≤280 字、纯文本、必带 `cited_fact_ids ⊆ StoryCard.event_ids`；写段 21 `NarrativeLog`；默认关、模板 fallback 永远可读（`探索 §1 C-08`）。
- **预算**：24 章基线（F=200 重大 Fact/年）≈82 次/年、≈72k tokens/年，占 400 次/300k tokens 窗口的 20–25%（`24 §6.5`，`24:733-748`，`[设计估算]`，`[待实测]`）；`StoryVoice` 仅对 `salience ≥ 阈值` 的 top 20 故事/年触发，+≤20 次/年、每次输入 ≈1,200 + 输出 300 tokens → ≈30k tokens/年 `[推算]`；合计 ≈102 次/年、≈102k tokens/年，仍 <30% 调用、~34% token 预算（`探索 §3.5`）。远程 API 年成本按 24 章 82 次/年、47.5k 输入 + 24.6k 输出估算：≈$0.007（Qwen3.5-9B）–$0.34（Claude Sonnet 5.5）`[推算]`（价格 2026-12-17 抓取，`ext-research-llm-narrative-local.md:261-296`，`[待验证]`）；增量 ×1.25–1.4 同量级。成本不是主要障碍；真正成本是内容制作/质量审校/默认关闭下的维护，所以 C 必须默认关、模板 fallback 完备、先 `narrative-dry-run` 实测（O-24-05，`24:747`，`[未运行]`）。
- **安全**：完全沿用 24 §7——提示注入隔离（玩家/Mod 文本不可信；格式契约在独立引擎消息；`render_style(user_text)` 不含格式契约子串）、模型只能从候选集选、Key 只存环境变量/钥匙串、数据最小化、内容安全、可撤销/可重生成、Mod 不能注册新 LLM 写规则路径、AI 生成内容标识（`24 §7`，`24:781-804`）。I-05 不新增风险面。
- **边界**：LLM 只做“说书人声音”（诗歌/碑文/史官口吻/童谣润色），**不做导演、不做裁决、不写事实、不进 `world_hash`、不进规则记忆、不每 tick/每事件调用**（`24 §10.4`）。

### P6 D-deep 不是永远不做，而是“先证明需要、再单独立项”

- 圣典化（C-05）、纪念日权威版（C-06）、末日仪式进度（C-11）、传奇/圣遗物声望（C-13）、称号进 `NameRecord.titles`（D-13）确实可能让“传说有后果”：教义驱动战争/改信/朝圣、纪念日影响 `favor`/心情/市场、末日仪式链给文明共同参与感、声望让神话生物/神器成为长期角色。CK3 的 legends 用来建立王朝合法性、DF 的生成期历史 + Legends 让玩家考古（`SOURCES.md` §3–§5，`[网页摘要 2026-12-17]`）。正方承认这些价值，但主张：**先用 D-lite 证明“玩家看得懂、愿意看、会分享”**；如果派生展示已经足够，就不必为“有后果”支付 16D/存档/哈希/迁移/平衡的长期成本；如果不够，再逐项走 `[CONTRACT-CHANGE]` + 原型 + owner 会签。这是 I-01/I-02/I-03 的共同教训（先数据/内容，后运行时/平台）。

### P7 与既有架构/裁决的兼容性

- **22 章**：I-05 消费 `EventLog`/`StoryCard`/`ObserverView`/`cause_chain`，不新增第二套账本/编年史/投影；`StoryCard` 可选派生字段（`tone`/`reach_q12`/`reel_id`）只放 14C，不动 `HistoryEvent`（`22 §6.3`、`§10.3`）。
- **24 章**：C 完全在 `wb_narrative` 任务注册表/录制回放/预算/安全内；不改 24 的“LLM 不写世界/不裁决/不替代 Story Sifting”（`24 §10.4`）。
- **21 章**：C-10/C-03/C-06/C-11/C-13 只消费既有 `Fact`/`Favor`/`DoomRun`/`RelicInstance`，不改 21 规则；任何新 `EventKind` 由 21/06/08 owner 落枚举并登记 `event_categories.ron`（`22 §8.6`，`22:1041-1049`；O-22-06，`22:1367`）。
- **06/08 章**：`BeliefStore`/`RUMOR`/`Faith`/`tenets`/`festivals`/`ChronicleEntry` 不重定义；D-lite 不写 `BeliefStore`、不进决策；06 铁律 4 保持（`06 §5.2`、`§6.2`）。
- **11 章**：故事流/年度高光/订阅/静默/因果树/双栏视角/市井童谣/日历纪念日全部是只读视图模型；UI 状态不进模拟；≤1 ms；AI 文本标注；≤3 次点击定位（`11 §1`、`§3.3`）。
- **16/26 章**：M8 文化/宗教/历史下增加“故事流/导演只读”验收项；V2 长跑用 S0–S4 回归“导演输出可复现”；26 登记 `T-HS-41…`/场景/截图；不新增与 C6（LLM 可选后置）冲突的 MUST（`16:30`、`16:44`、`16:64`；`26:31`、`26:122`、`26:124`）。
- **12/13 章**：14C 派生（若 12 接受）或读档重建；不新增段号；`world_hash` 排除派生/叙事；`StateHash` 节奏不变（M-08-2）；13 只加可选观测指标，不加模拟阶段预算（`22 §9.3`、`§10.3`）。
- **20/23 章**：新 RON 文件进 `wb_data` 校验/`ContentDiagnostic`（I-03 P0/P1）；Mod 可 overlay 新内容；Director/派生权重可被 Mod 改但不得写世界；联机不新增 `NetMsg`，主机按 M-08-4 广播 `NarrativeRecord`（`24 §8`、`23 §2.5`）。

### P8 成本可控、可分期、可退出

- P0 约 8–20 人日 `[估算]`、P1 约 10–30 人日 `[估算]`、P2 约 6–20 人日 `[估算]`，合计约 24–70 人日 `[估算]`；每一阶段都有“关闭即回到上一阶段”的退出路径：不做 Director 仍有故事卡列表与模板；不做 LLM 仍有模板；不做 D-lite 仍有 A；不做 D-deep 不影响 P0–P2。没有新 crate、新 `SystemId`、新存档段、新模拟阶段预算；不占用 `BUD-EVT` 之外的模拟预算（Director 在视图/派生；LLM 在 24 章后台线程，`24 §6.7`）。
- 与 I-01/I-02/I-03 的裁决一致：I-01 B（数据 DSL）adopted、C-lite deferred；I-02 B0（数据权重表）adopted、B1/C deferred；I-03 B 分阶段 adopted、P3 后置。I-05 同样把“现在能做的数据/派生/视图”与“未来可选的运行时/权威状态”分开，符合“合理最优、不为小部件牺牲整体”。

### 正方让步（供交叉）

正方明确接受：① 不做 B-full（Director 影响事件概率/节奏）；② 不做 LLM 当导演/裁决者、不做每 tick/每事件 LLM；③ 不把 `Narrative` 写进 `world_hash`；④ 不把神话失真写回事实账本；⑤ 首版禁止 AI/文明读取预言并自我实现；⑥ D-deep 全部延后，不现在申请新 16D 字段/新 `SystemId`/新存档段/新 crate；⑦ P0 先把 12/12 模式与 27/27 编年史模板补齐，再扩到 24–30 条启用（总表 50 条上限），不一次性全开 50 条；⑧ Director 故事流面板默认开但主动推送/弹窗默认关或极低频，一键静默；⑨ 神话记错/童谣/多视角文本只做“标注清楚的民间传说/立场文本”，始终一键可看“史实版本”；⑩ C 仅当 24 owner 同意、O-24-03 类型登记与 `narrative-dry-run` 完成、且预算/回放/安全测试通过后才做，默认关；⑪ `HighlightReel` 依赖 I-06，I-06 不落地则不做；⑫ 因果树不另建，消费 22 `cause_chain` 与 I-06 TM-03。

---

## 3. 反方陈述（红队）：先承认 A 的低风险，但反对“把内容/视图说成架构”、反对 B-full、反对 D-deep 先行与范围蔓延

**反方立场**：承认 A 的纯数据部分（补齐 12/12 + 27/27、视角 `tone` 模板、因果树复用 22/I-06）风险低、与 22 章一致，可作为 P0；承认 B-lite 若严格只读、可关、不持久化到世界、只在视图线程，可作为 P1 原型；承认 D-lite 派生展示与 C 默认关可作为 P1–P2 内容增强。但反对：把 I-05 包装成“大架构增量”；B-full；LLM 当导演；D-deep 先行；30–50 条模式一次性铺开；新 `SystemId`/新 16D/新存档段/新 crate；把展示层当模拟层；以及在没有玩家价值实测与原型数据前承诺成本/收益。理由如下。

### N1 过度设计与重复造轮：22/24/21/06/08 已经覆盖了大部分“叙事能力”

- 22 章已经定义：append-only `EventLog`（热 2 年/温 20 年/冷按年 + `ColdFold`、`cause_event_id`/`cause_ids`、`facts_hash`、`importance` 0–100、`EventCategory` 32 类，`22 §1`、`§10.5`）；五级范围三级 tier 的 `ChronicleEntry`（`22 §3`；`08 §9.3`）；`ObserverView`（`ObserverId {World, Person, Household, Settlement, Realm, Faith, Spectator}`、`PropagationKind`、`ObservationRow`、读取时重写、不复制事件、1 跳传播 90/70，`22 §4`，`22:498-585`）；Story Sifting（`StoryPatternDef`、`match_clauses ≤6`、`aggregate`、`salience`、12 条模式、`StoryThread`/`StoryCard`、准入 2458/0.60 或 top20/年、去重 2000 tick、重叠 ≥80%、5,000 卡上限 `[设计初值]`、增量匹配、`sift_backlog`、模板 + LLM 边界，`22 §6`，`22:655-888`）；`NarrativeLog`/`NarrativeRecord` 与段 21/22（`22 §8.5`、`§10.2`）。24 章已有 `wb_narrative`、7 个任务、录制回放、预算/熔断/安全/`effects_enabled=false`（`24 §0–§10`）。21 章已有 `Favor`/`MiracleWitnessed`/`DoomRun`/`RelicInstance`（`21 §5`）。06 章已有 `Belief`/`BeliefStore`/`RUMOR` 1 跳传播/衰减/TTL（`06 §5.2`、`§6.2`）。08 章已有 `Faith`/`tenets`/`ChronicleEntry`/节庆（`08 §4.2`、`§9.3`）。11 章已有时间线/事件跳转/观察器双栏/字体规范（`11 §3.1`、`§3.3`、`:624`）。
- 在这个基础上，I-05 的 14 个概念里：C-02 因果树是 22 已有 API + I-06 TM-03；C-07 多视角是 22 `RenderedText::Observed`/06 读取时重写的**内容填充**；C-10 神力被解读是 21 `Favor`/`MiracleWitnessed` 的**模板 + 故事模式**；C-03 预言是 22 `prophet_rises`/21 `DoomOmen` 的**匹配/模板**；C-06 纪念日是 `festivals.ron` 的**内容扩展**；C-14 童谣是**模板**；C-01 Director 是**视图排序**；C-04/C-12 是**派生展示**；C-05/C-11/C-13 是**需要新权威状态的延后项**。真正的新东西只有“数据文件 + 派生视图 + 一个 24 任务”，不是新架构。反方担心：探索报告使用“导演层/神话演化/观察者体验”等大词，容易让排期与审校把它当成“新子系统”，进而催生新 crate、新 `SystemId`、新存档段、新 RON 文件族（探索 §2.2 列了 12 个内容文件：`story_patterns`、`stories`、`chronicles`、`festivals`、`legend_distortion`、`perspective_templates`、`director`、`prophecies`、`doom_rites`、`renown_rules`、`rhyme_templates`、`scripture_rules`）。这就是范围蔓延的入口。
- **内容基线尚未补齐**：22 章 O-22-12/O-22-14 明说样例只有 10/12 故事模式、8/12 命名套件、8/27 编年史模板（`22:1373`、`22:1375`）；`blood_feud`/`forbidden_love` 在样例里缺失（`22 §6.5`，`22:788-823`）。I-05 却提出“12→30–50 条”；在 12/12 都没补齐前谈 50 条，是“先堆量后补基”。反方要求：P0 先完成 12/12 + 27/27，并给出内容制作人日与夹具清单，再谈扩展。

### N2 Director 的风险：即使只读，也可能把涌现变成“隐性脚本”与“注意力垄断”

- **B-full 直接越界**：如果 Director 影响事件生成概率/节奏，它就从“呈现层”变成“模拟层”。这违反：D-02 确定性（`CONFLICT_ADJUDICATION.md:64`）、`world_hash` 事实覆盖（R0 `GATE-06`）、P2 主机排序锁步（D-04，`CONFLICT_ADJUDICATION.md:66`）、22/21 “事件由规则/owner 产生、叙事只读事件”的归属边界（`22 §0`、`§6.1`；`21 §5.1`）、公平与涌现（“事实由规则产生，叙事只读事件”，`探索 §0.4`）。L4D/RimWorld 的 Director/Storyteller 是**模拟侧**系统（它们直接生成敌人/物品/事件），Façade 是**强编排**（drama manager 选择/排序 story beats 并引导到结局）；把它们照搬到“呈现层反向写模拟”是范畴错误。若未来真要做“节奏化事件投放”，它应是 06/08/21 owner 的新模拟机制，走 R0 变更、确定性派生种子、`world_hash` 等价、公平性、预算与回放评审；不是 I-05 的 B-lite。
- **只读 Director 的隐性影响**：即使只排序/推送，选择“展示什么”也会改变玩家注意力——被选中的故事被反复看到，没被选中的故事变得“不存在”；玩家可能追着 Director 的 picks 玩，而不是探索世界。这会侵蚀“涌现叙事 = 事件史 + 事后筛选”的本意（`synthesis/themes/16-social-simulation-narrative.md` 的定义，见 `探索 附录 A` 第 8 条）。节奏档（铺垫/推进/高潮/回味/静默）若做成“自动推进剧情”的体验，也可能让玩家觉得世界在“演剧本”。反方要求：Director 必须**默认不主动弹窗/不抢焦点**，只作为可折叠的故事流/可选订阅；提供“关闭 Director/纯列表模式”；节奏档只是排序/静默参数，不产生事件；每 tick ≤1、每次 ≤5、同 `(pattern, subject)` 冷却、静默期；`director.ron` 权重可被 Mod 覆盖；必须有玩家测试证明“不关掉、不困惑、不觉得被牵着走”。
- **与相机/选中对象耦合**：Director 读玩家当前选中对象/镜头作为“主体相关度”，这是 UI 会话状态，不是模拟状态。若实现时不小心把它写进 14C 持久化或让 `director_pick` 的输出参与任何模拟判断，就会违反“UI 状态不得进入模拟”（`11 §1`，`11:14`）与 C-03“LOD 不得由相机决定”（`CONFLICT_ADJUDICATION.md:58`）。反方要求：`director_pick` 的输入显式分为“只读账本/卡”和“观察者上下文（仅视图）”；`DirectorState` 只放会话/UI 侧或可重建 14C；`director_ignores_camera` 与 `director_readonly_worldhash_unchanged` 必须进 CI；回放/无头场景只允许显式传入 observer 上下文，不读真实相机。
- **通知疲劳**：探索报告自己也列了 R2“玩家被牵着走/通知疲劳”（`探索 §5.1`），并给出缓解“每 tick ≤1、每次 ≤5、静默期/静默模式、订阅主题、可完全关掉”。反方认为这些缓解是必要的，但也说明默认开“强推送”不可接受；建议故事流面板默认开、主动 toast/弹窗默认关或“每年最多 N 条”的极低频。

### N3 确定性/回放/存档：14C 派生数据与 `GATE-11` 的压力被低估

- 22 章自身已经指出：100 年 1024² 事件账本的冷段压缩后约 5.8–11.5 MiB `【推算】`，**超过默认档存档门禁 8 MiB**，需要 `ColdFold` 或高存储模式（`22 §9.2`，`22:1066-1082`；`22 §10.5`，`22:1170-1187`）；`GATE-11` 1024² ≤8 MiB（R0 `CONTRACTS-R0.md:755`）。在这个背景下，I-05 还要在 14C 增加 `LegendEntry`（上限 5,000 条）、`StoryReach`（聚落级 `SmallVec`）、`DirectorState`、`HighlightReel`、`MemorialFestival` 等派生数据。探索报告估算 `LegendEntry` ≤5,000 条 ≈160 KiB 元数据 + 文本表 `[推算]`、`BeliefStore` 32,000 条 ≈0.5–0.8 MiB `[推算]`（`探索 §3.4`），但这些是**单看**的数字；叠加 5,000 张 `StoryCard`（`22 §10.1` 首版上限 5,000 卡 `[设计初值]`）、`SiftState` 游标/partial、`StoryReach`、`HighlightReel`、`NameTaken` 之后，14C 可能成为存档的显著增量。反方要求：所有 I-05 派生条目必须有硬上限/淘汰策略（如 legend 仅保留 `importance≥40` 源头、上限 5,000；reach 仅聚落级、最多 3 跳、每季抽样 ≤64 对；reel ≤6 段/≤600 tick；DirectorState 仅会话态），并在原型中测 14C 体积与读档重建时间；若 12 拒绝 14C（O-22-03，`22:1364`），必须能在读档后 ≤100 ms `[设计初值]` 重建，否则砍掉非必要派生。
- **`sift_backlog` 与 `BUD-EVT` 的紧度**：22 §9.3 给 `STORY_SIFT` 的子分配是 ≤0.01–0.05 ms/tick 均摊、峰值 ≤0.08 ms `[设计估算]`（`22:1083-1095`），而 `BUD-EVT` 1024² 常规 0.10 / 峰值 0.15 ms 是冻结值（R0 `C-04/BUD-EVT`，`CONTRACTS-R0.md:705`）。探索 §3.2 推算：12 条模式 0.015–0.06 ms/tick、30–50 条模式 0.03–0.12 ms/tick；突发 200 事件/tick 时 0.2–0.8 ms，**超 `BUD-EVT` 峰值 0.15 ms** `[推算]`；必须靠 kind/category 位图预筛、活跃 partial 只遍历、游标停在耗尽处、`sift_backlog` 续跑。反方认为：这些数字虽是 `[推算]`，但方向明确——**30–50 条模式全开在热路径不可接受**；P0 必须默认启用 ≤24–30 条，其余 `enabled=false` 或面板/离线重算；原型必须注入 200 事件/tick 突发夹具，证明 `sift_backlog` 能归零、不丢事件；若 24 条都超，就砍到 ≤16 条或把扩展模式移到离线/面板。
- **回放/联机**：Director 输出不参与回放等式（`24 §0`；D11 外部输入回放，`CONFLICT_ADJUDICATION.md:96`），但必须可从同一账本重算出同一顺序；联机下各端同账本同 `StoryCard` 派生一致，但若 Mod/内容/可见集不同，各端故事流可能不同；若未来要做“共享故事流/主机广播 Director 选择”，就会新增 `NetMsg`，超出 I-05。反方要求：不新增网络消息；各端本地派生；`NarrativeRecord` 仍按 M-08-4 由主机广播；联机验收只断言 `world_hash`/`StateHash` 一致与 `net_two_instance_equal`，不承诺跨端故事流逐条一致；Mod 差异走“本地可见故事”降级。
- **`StateHash` vs `world_hash`**：M-08-2 明确 `StateHash`（轻量每 50 tick）≠ `world_hash`（全图事实哈希，默认 400 tick/命令驱动，1024² 约 23.2 ms、2048² 约 93.7 ms `【原型实测·开发机】[原型未迁移]`；`SHARED_CONTEXT.md:102`；R0 `SYS-0086`）。I-05 的“Narrative 不进 `world_hash`”断言要按两者各自口径写测试，不能把 `StateHash` 当全图哈希；`NarrativeLog` 仍进 `file_hash`。反方提醒：不要因为“不进 `world_hash`”就以为“零成本”——`file_hash`/存档体积/读档重建/回放一致性都是成本。

### N4 RUMOR/信仰额外状态与存档段：D-deep 的账不能只算“新字段”

- 探索报告自己列了 D-deep 需要的新权威状态：C-05 圣典（`FaithWorld.scripture: BTreeMap<FaithId, SmallVec<ScriptureEntry, 4>>`、新 `Fact::ScriptureCanonized`、`Faith.tenets` 上限 4 条的替换规则）；C-06 权威纪念日（`FaithWorld.memorials` 或 16D 扩展）；C-11 末日仪式进度（`DoomRun` 扩展字段、`Fact::RiteCompleted`）；C-13 声望权威版（`Renown` 表、新 `EventKind`/`Title`）；D-13 称号进 `NameRecord.titles`（06 权威、`world_hash`、命名显示回归）；C-03 预言影响 AI（06 `BeliefKind` 新类型 + 决策读取）；C-12 传说进入 `BeliefStore`（若做）。每一项都意味着：16D/06 新字段 + `world_hash` 覆盖 + 存档迁移 + 旧档/金样 + 确定性/回放测试 + 平衡测试 + 跨章 owner 会签 + 内容维护。探索报告估计 D-deep 4–8 人周起 `[估算]`（`探索 §0.2`），且“长期内容维护成本高”。
- **与 21 章重叠/冲突**：`FaithWorld`（16D，入 `world_hash`）已有 `favor`/`last_ritual_season`/`last_miracle_season`/`alive`（`21 §5.2`）；`Faith.tenets` 上限 4 条（`08 §4.2`，`08:529-554`）；`DoomRun` 已有 `doom/stage/next_tick/cancelled/started_tick`，`DOOM 0x0091` 每 40 tick 检查 `requires`，`counterplay` 已存在（`21 §5.7`，`21:929-945`）；`RelicInstance` 已有 `relic/holder/durability/curse_active`（`21 §5.5`，`21:916-921`）；`NameRecord.titles` 只追加（`06 §5.6`，`06:979-991`）。I-05 若再建 `scripture`/`memorials`/`renown`/`rite`，必须说清与 21/08/06 既有字段的 owner 关系，否则就是“第二套信仰状态”。探索报告建议“首版只做派生展示；权威版单独立项”，反方完全同意，并补充：**任何权威版不得绕过 21 `FAITH`/`DOOM`、08 `CULTURE`/`Faith`、06 `Belief`/`NameRecord` 的 owner；不得破坏 06 铁律 4；不得让 `favor` 被双重计数**。
- **06 铁律 4**：决策层只读 `Belief`，禁止读 `history.events`（`06 §5.2`，`06:876-900`）。如果传说/童谣/知晓度要影响个人行为，必须作为 06 的独立 `BeliefKind` 变更并过评审；首版明确不做（`探索 §2.4` 第 6 条）。反方要求：在测试里加静态扫描 `legend_no_rule_read`/`decision_never_reads_history`，防止实现时“顺手”把传说塞进 `BeliefStore`。
- **神话“记错”与事实混淆**：玩家/新玩家可能把传说当事实；UI 必须强制水印“民间传说（与史实不符）”+ 一键对照史实；如果测试显示困惑率高，默认关（D-12）。对历史/宗教题材的虚构文本还要避免现实指涉与冒犯（`探索 §5.1` R9；`24 §7` 内容治理）。

### N5 内容模板成本与同质化：30–50 条模式 + 6 种 tone + 12 个 RON 文件不是小数目

- 探索 §3.6 估算 P0–P2 合计约 28–94 人日 `[估算]`，其中：新增 StoryPattern +18–38 条 3–14 人日；模板 +40–120 条 3–15 人日；规则文件 4–8 个 8–20 人日；UI 3–5 个 8–25 人日；测试 60–120 条 6–20 人日。反方认为这组数字**可能低估**：① 每条 StoryPattern 要正/反/边界夹具（`T-HS-16`，`22 §11.2`），要 `validate()`（LORE-V08），要调 `salience`/`window`/`cooldown`；② `tone` 变体只对高频模板做（探索自己也说“先对 20% 高频模板做多视角，其余 fallback 中性”，`探索 §1 C-07`），但“高频”定义、6 种 tone 的中文写作/审校/本地化（zh-CN/en）是长期维护；③ 12 个 RON 文件中只有 `story_patterns`/`stories`/`chronicles`/`festivals` 是既有文件，其余 8 个是新文件，每个都要 `validate()`、`ContentDiagnostic` 错误码、Mod overlay 规则、测试；④ 内容团队同时要做 300–600 物种、20k–50k 规则（`SHARED_CONTEXT.md:84` M-01；`22 §9.2`）、27 条编年史模板、12 条故事模式——带宽稀缺。
- **边际收益递减**：探索 §6 D-5 自己问“12→50 值不值？还是 20 条 + 组合式模板更划算？”反方认为：12 条模式覆盖“崛起/弑亲/王朝/屠龙/瘟疫/世家/遗民/先知/末日/幸存/血仇/禁忌之恋”，已经覆盖大多数历史母题；新增 18–38 条中很多是“换皮/变体”（如 `long_winter`、`relic_quest`、`legend_rises/falls`、`divine_sign`、`doom_rites_sequence`）；在 `salience` 公式固定（1434/819/614/410/410/410，`22 §5.3`）与准入 2458/top20 下，更多模式不等于更多“可读好故事”，可能只是更多低 salience 卡/重叠卡/重复卡。CK3 的 “procedural narratives” 被评“故事引擎不转时行动僵硬”（`SOURCES.md` §5，`[网页摘要 2026-12-17]`），说明模板/事件池的边际收益会递减；DF 的 Legends 证明“事件集合 + 可查人物/遗址/神器 + 玩家社区叙事”本身就能产生大量故事（`SOURCES.md` §3，`[网页摘要 2026-12-17]`），不一定需要 50 条模式。
- **反方建议**：P0 先 12/12 + 27/27；然后用原型一对比 12 vs 24 vs 30 vs 50 的“每年可读故事数/人工 rubric/SIFT 耗时/内容人日”，接受边际递减拐点；默认启用 ≤24–30 条，总表 50 条只作内容池（`enabled=false` 或离线/面板）；新增模式必须带正/反/边界夹具与“不与既有模式 ≥80% 重叠”的校验；不追求“每个概念一个 RON 文件”，能合并到 `stories.ron`/`perspective_templates.ron`/`director.ron` 的合并，减少文件族与维护面。

### N6 LLM 的成本/安全/质量：默认关意味着“多数玩家看不到”，开了又面临价格/漂移/幻觉/合规

- 24 章基线 F=200 时 ≈82 次/年、72k tokens/年（占 20–25% 调用、~24% token，`24 §6.5`，`[设计估算]`，`[待实测]`）；I-05 加 `StoryVoice` +≤20 次/年、≈30k tokens/年 → ≈102 次/年、102k tokens/年（<30% 调用、~34% token，`探索 §3.5` `[推算]`）。反方指出：F 是 `[待实测]` 的未知量（`24 §6.5` 明说 F 为未知量）；如果 F 更大或玩家频繁外交（`DiplomacyReply`/`DiplomacyJudge` 按玩家），400 次/300k 窗口会被更快消耗，`StoryVoice` 可能被 `ChronicleSummary`/外交挤掉；`narrative-dry-run` 尚未运行（O-24-05，`24:747`，`[未运行]`）；价格表是 2026-12-17 抓取的 `[待验证]`，年成本 $0.007–$0.34 只是 `[推算]`（`ext-research-llm-narrative-local.md:261-296`）。反方不反对“成本分币级”这个量级，但反对把“成本不是障碍”当作“值得做”的理由——24 章明确说默认关闭的理由是**隐私、离线、质量、确定性**，不是省钱（`ext-research-llm-narrative-local.md:18`、`:296`）。
- **质量/漂移/幻觉/注入**：模型漂移会让旧录制不可用（`24 §5` 录制键含 model/params，回放 miss 按 `ReplayPolicy` 处理）；LLM 可能编造 `cited_fact_ids`（必须 `⊆ StoryCard.event_ids` + `Adjudicator` 拒绝）；玩家/Mod 文本可能提示注入（24 §4.4 双 System 隔离、`render_style(user_text)` 不含格式契约）；输出可能不适/冒犯/与现实指涉（24 §7 内容治理）；`ui_label_llm_text=true` 必须显式标注“AI 生成文本”；公开部署需合规标识（24 §7.8）。反方认为：这些 24 章都已设计，但“已设计”不等于“已实测”；在 24 章本身尚未实现、`narrative-dry-run` 未跑、O-24-03 段 21 侧车/类型登记未决（`24:122`、`24:496`）的情况下，I-05 再加一个任务会扩大未验证面。**反方建议：C 延后到 24 章主干落地且 dry-run 通过之后；默认关；优先独立任务还是扩 `StoryExtend` 由 24 owner 按维护成本决定；不新增 crate；不把 LLM 当导演/裁决者；不做每 tick/每事件 LLM；模板 fallback 永远可读。**
- **“默认关 = 没人看到”**：如果 C 是“活世界”的核心卖点，但默认关，大多数玩家不会打开；如果默认开，又面临成本/隐私/质量/合规。反方认为：C 是“锦上添花”的可选声音，不是核心；A/B-lite/D-lite 才是默认可见的价值；不要把 C 写成卖点承诺。

### N7 与 21 Favor/神话/末日、08 文化/信仰/节日、06 Belief/RUMOR 的重叠与 owner 边界

- C-10“神力被解读为神迹”：21 章已经有 `Favor` 变化表、`MiracleWitnessed`、自动奇迹/天谴、`PowerUsed`（`21 §5.3`）；I-05 的“神意解释模板 + `divine_sign` 故事模式”是**展示增量**，不是新规则。反方同意展示增量，但反对任何“反向修改 08 稳定度/合法性”的提案（D-11）：08 的稳定度/忠诚/合法性公式 owner=08（`08 §5`），21 的 `Favor`→自动奇迹/天谴→`Modifier`/灾害已有链；再加一链会影响平衡与预算。若要做，只能走 21/08 既有 `Fact`/`Modifier` 通道 + 数值表 + 平衡测试（`探索 §6 D-11`）。
- C-11“末日仪式链”：21 章 `DoomRun` + `DOOM 0x0091` + `counterplay` + `DoomAverted` 已存在（`21 §5.7`）；I-05 若加“仪式进度”并写 `DoomRun` 扩展字段，就是改 21 owner 的权威状态 + 新 `Fact::RiteCompleted` + 16D/`world_hash` 变更。反方认为：首版只做“展示派生进度”（读 `DoomRun` + 既有事件，不写入），任何写入都延后；否则会与 21 `counterplay` 两套判定冲突。
- C-06“纪念日”：`CONTENT_WORLD_LORE.md` 已有 16 个固定节日（`§5.2/§5.3`），21 `FAITH` 已有每季仪式（`ritual.period_seasons`/`favor_gain`，`21 §5.2`），08 `CULTURE` 已有节庆（`08 §4.2`）。再加纪念日若影响 `favor`/心情/市场，就是新权威状态 + 与固定节日叠加/冲突；首版只展示（日历/编年史 Minor），不改数值。
- C-05“圣典化”：`Faith.tenets` 上限 4 条（`08 §4.2`，`08:529-554`）；`FaithWorld` 16D 已有 `favor`/`last_ritual`/`last_miracle`/`alive`（`21 §5.2`）。圣典化要新 `Fact::ScriptureCanonized`、新 `FaithWorld.scripture`、满 4 条替换规则、与 21 `FAITH`/08 `Faith` 的 owner 协调；这是 D-deep 的典型，应延后。
- C-13“声望/称号”：06 `NameRecord.titles` 只追加（`06 §5.6`，`06:979-991`）；21 `RelicInstance` 已有 `relic/holder/durability/curse_active`（`21 §5.5`）；再加 `Renown` 表/`TitleId` 会与 06/21 重叠；首版只做派生展示（故事卡/UI 称号/铭牌），权威版延后。
- C-03“预言”：22 已有 `prophet_rises` 模式（`Prophesy → FaithFounded → MiracleWitnessed → HolyWarDeclared`，`22 §6.6`）；21 已有 `DoomOmen`/`DoomStarted`/`DoomEnded`/`DoomAverted`；06 的 `EventKind` 列表（`06 §5.1`）与 22 O-22-06（`22:1367`）指出 `Prophesy` 等 story-visible 词汇仍需 06/07/08/21 落枚举。首版只做事后匹配 + 展示；若要让预言影响 AI 行为（D-3），必须作为 06 的 `BeliefKind` 新类型 + 显式规则 + 可关闭，否则等于隐式导演/宿命论，违反 06 铁律 4。
- **反方结论**：I-05 不能成为 21/08/06 之外的“第二 owner”；任何数值效果必须复用 21/08/06 的既有接口与事务，任何新权威状态必须走 `[CONTRACT-CHANGE]` + owner 会签；首版只做派生展示与模板。

### N8 范围蔓延、时机与资源竞争：14 个概念、12 个 RON 文件、3–5 个 UI 面板、60–120 个测试

- 探索报告列了 14 个概念、4 条路线、14 道辩题、12 个内容文件、3–5 个 UI 面板（故事流/因果树/视角对照/童谣栏/日历纪念日/回放剪辑入口）、60–120 个测试用例（`探索 §2.2`、`§3.6`、`§4`）。P0–P2 合计 28–94 人日 `[估算]`，D-deep 4–8 人周起 `[估算]`；此外还有长期维护（内容/本地化/审校/LLM 质量）。反方认为：当前主线优先级是 V0b 垂直切片（16 章 M9 后、C1 前，`16:30`、`16:58-64`）、核心玩法闭环、性能基线、内容量产（300–600 物种/20k–50k 规则，`SHARED_CONTEXT.md:84`）、R1/R2 审校与实现 I0–I6；`DEMO_VALIDATION_PLAN` 的 V0–V4 尚未全部跑通；`render-demo`、`script-bench` 等原型仍在推进；32 槽位并发下，I-05 的 P1/P2 会与 22/24/21/08/11/26 章的 R2 修订、I-06 时间机器、I-04 多尺度、I-03 内容 API P1 争资源。I-01/I-02/I-03 的裁决都强调“先内容/玩法闭环与数据 DSL，可选运行时/平台后置”；I-05 不应在 V0b 前铺开 B/D/C 全量。
- 反方建议：**P0 只做 A 的“补齐 + 视角模板 + 因果树复用 + 故事流数据模型”，不新建 UI 大面板；P1 只在原型一通过后做 Director-lite + 最小故事流/双栏 UI；P2 全部条件触发；D-deep 不排期；不建新 crate/SystemId/存档段；不把 12 个 RON 文件一次性全建，按 P0/P1/P2 分批。**

### N9 外部证据弱、数字不可靠：不要把百科摘要当实现依据

- 外部来源全部是百科级二手摘要（2026-12-17 抓取）：L4D 的 AI Director 一手 PDF 被内容策略拦截（HTTP 400）、James Ryan 的 Story Sifting 学术站 TLS 失败、Versu 404、arXiv API 无输出（`SOURCES.md` §11；`探索 附录 A` 第 10 条）。DF 的 Wikipedia 页面未单列 “myths”，CK3 只提到 “legends”，Wildermyth 的“漫画分镜”是 Wikipedia 描述，Bad North 被明确列为负结果（`SOURCES.md` §3–§5、§10）。这些只足以说明“机制存在/术语常见”，不足以支撑“必须做/这样做一定有效”（DR-07，`CONFLICT_ADJUDICATION.md:51`）。
- 探索 §3 的所有耗时/成本都是 `[推算]/[估算]/[设计初值]`，不是实测；`StoryPattern` 匹配成本参照 EV-P32（20,000 规则下 100 随机查询 median 44.6 µs、P95 195.7 µs；1,000 规则 median 7.30 µs、P95 30.4 µs，`evidence-ledger.md:459`）是不同工作负载，不能直接当 30 条模式的实测；`sift_backlog`/`director_picks_per_year`/`legend_entries` 等指标尚未进 13 章/CI；`wb_headless scenario story_director_demo` 尚未存在。反方要求：所有“收益”主张必须由原型一/二/三给出数据；在迁移前按 DR-06 标 `[原型未迁移]`，不得把探索报告数字写成蓝图承诺或验收阈值。
- 玩家价值未验证：没有“Director 是否提升留存/理解/分享”“传说记错是否让玩家困惑”“多视角模板是否足够有趣”的玩家测试；CK3 的“故事引擎不转时行动僵硬”提醒“有模板不等于好玩”；“叙事作为卖点”可能被高估。反方要求：P1 前做 5 人 30 分钟可理解性测试；P2 前做 2 人盲评（模板 vs LLM，可读性/区分度 ≥7/10）；若不过，砍掉相应部分。

### N10 产品/观感/伦理风险

- “民间传说（与史实不符）”“官方史/敌国叙事/信徒叙事”可能被新玩家误读为“游戏在骗我/历史不可信”；需要强制水印、一键看史实、默认折叠/可关；如果困惑率高，默认关（D-12）。
- “AI 生成文本”需要显式标注（`24 §6.6` `narrative.ui_label_llm_text=true`），否则玩家可能把 LLM 文本当事实/官方设定；公开部署需合规标识（`24 §7.8`）。
- “Director 推送”可能被视为“游戏教我该看什么/教我感动”；需要可关、可静默、纯列表模式；不要把“导演”做成“编剧”。
- 文化/宗教文本限定在虚构世界，不生成现实群体/人物指涉；词表审校；可关；公开部署遵循 24 §7（`探索 §5.1` R9）。
- 本地化/无障碍：中文模板/童谣/视角变体在其它 locale 缺失或质量差；key+args 与 locale 分离、缺 locale 回退 zh-CN 并在 UI 标注（`探索 §5.1` R12；11 章字体规范 `11:624`）。反方要求：P0 只做 zh-CN，en 留 key；不要承诺多语言质量。

### 反方让步（供交叉）

反方承认：① A 的纯数据部分（补齐 12/12 + 27/27、视角 `tone` 模板、因果树复用 22/I-06）风险低、与 22 章一致，可作为 P0；② B-lite 若严格只读、默认不主动弹窗、可一键静默、不持久化到世界、只在视图线程/派生层，则风险可控，可作为 P1 原型（但必须先过 `director_readonly_worldhash_unchanged`/`director_ignores_camera`/`director_respects_cap`/`director_deterministic_replay`）；③ D-lite 派生展示（标注非事实、不参与规则、不写回账本、不进 `BeliefStore`）可作为 P1–P2 内容增强；④ C 若在 24 框架内默认关、有预算/回放/fallback/安全，可作为 P2 条件项；⑤ 探索报告自己的“不做清单”（B-full、LLM 当导演、每 tick LLM、`Narrative` 入 `world_hash`、神话失真写回事实、D-deep 先行）反方完全同意，并认为应写进裁决的硬约束。反方反对的是：把 I-05 说成架构大增量；B-full；LLM 当导演；D-deep 先行；30–50 条一次性铺开；新 `SystemId`/新 16D/新存档段/新 crate；在 V0b 前铺开 3–5 个 UI 大面板；用未实测的数字/百科摘要当承诺。

---

## 4. 逐项交锋（5 轮）

### 交锋轮 1：定位之争——I-05 是“补缺口”还是“重复造轮子”？

- **正方**：22 章有“筛选与投影”，但没有“编排与体验”：`StoryCard` 只是按 `salience` 排序的列表（`22 §6.2`，`22:664-684`），没有“此刻看什么/节奏/埋线-揭晓”；`ObserverView` 有 1 跳投影与读取时重写，但多文化/多信仰视角的**内容与呈现规格**还没落（`22 §4`，`22:498-585`；`22 §8.6`，`22:1041-1049`）；文化内生（记错/圣典/纪念日/预言/童谣）还没有数据形态。I-05 补的是三块缺口，且严格不造第二套引擎（`探索 §0.1`）。
- **反方**：22 章已覆盖 Story Sifting（12 条模式、`StoryPatternDef`、`StoryThread`/`StoryCard`、salience/cooldown/去重/模板/LLM 边界）、`ObserverView`（六类观察者、1 跳、读取时重写）、`ChronicleEntry`（五级范围、三级 tier、十年裁剪）；24 章已有受控 LLM 叙述层；21 章已有 `Favor`/奇迹/末日/神器；06 章已有 `Belief`/`RUMOR`；08 章已有 `Faith`/`tenets`/节庆；11 章已有时间线/事件跳转/双栏。I-05 的 14 个概念里多数是内容与 UI；探索 §2.2 列了 12 个 RON 文件，容易变成“第二套内容平台”；而且 22 章的样例只有 10/12 模式、8/27 编年史模板（O-22-12/O-22-14，`22:1373`、`22:1375`），先补基线再谈扩展。
- **裁判判定**：**增量成立，但必须做减法**。I-05 的定位写成一句话：**“数据 + 派生视图 + 一个 24 章可选任务”**；不建新叙事引擎、不建新 crate、不申请新 `SystemId`、不新增存档段、不改 8 阶段。P0 的范围收窄为：补齐 12/12 模式 + 27/27 编年史模板 + `stories.ron` 变体/`tone` 视角模板 + 因果树消费 22 `cause_chain`/I-06 TM-03；`story_patterns` 扩到 **默认启用 ≤24–30 条、总表上限 50 条**（其余 `enabled=false` 或离线/面板）；新 RON 文件能合并的合并（`perspective_templates` 可并入 `stories.ron` 的 `tone` 字段；`legend_distortion`/`director` 各自独立），不一次性建 12 个文件。P1/P2 按原型 gate 放行。

### 交锋轮 2：Director——只读派生 vs B-full；默认开/关；与相机/选择的耦合

- **正方**：L4D AI Director 证明“节奏与强度”可以被系统调度；RimWorld storyteller 会“分析玩家处境，选择最有叙事价值的事件”；Façade drama manager 用“选择/排序 story beats、跟踪世界变量、修补矛盾”维持张力（`SOURCES.md` §1–§2、§6–§7，`[网页摘要 2026-12-17]`）。纯只读可能“有故事但不好看”，所以 B-full 也有价值；如果只读，至少要用 Director 把故事流做成“此刻最值得看的 N 张卡”，并允许节奏档（铺垫/推进/高潮/回味/静默）。
- **反方**：① L4D/RimWorld 的 Director 是**模拟侧**系统（直接生成敌人/物品/事件），Façade 是**强编排**；照搬到“呈现层反向写模拟”是范畴错误。② B-full 直接违反 D-02 确定性（`CONFLICT_ADJUDICATION.md:64`）、`world_hash` 事实覆盖（R0 `GATE-06`）、P2 锁步（D-04，`CONFLICT_ADJUDICATION.md:66`）、22/21 的“事件由 owner 产生、叙事只读”边界（`22 §0`、`§6.1`；`21 §5.1`）、公平与涌现（`探索 §0.4`）。③ 只读 Director 也会通过“选择展示什么”塑造注意力，可能让玩家追着 picks 玩、忽视其他事件，形成隐性脚本；节奏档若自动推进，更像“编剧”。④ 读相机/选中对象若不小心写进 14C 或参与模拟判断，会违反 `11 §1`（UI 状态不进模拟）与 C-03（LOD 不得由相机决定，`CONFLICT_ADJUDICATION.md:58`）。⑤ 通知疲劳是真实风险（探索 §5.1 R2）；默认强推送不可接受。⑥ 外部证据只是百科摘要，L4D 一手 PDF 未取得（`SOURCES.md` §11），不能当实现依据。
- **裁判判定**：**B-lite 采纳（P1，原型通过后）；B-full 驳回（本轮不做）**。B-lite 的硬边界：① 纯函数 `director_pick`，输入只读 `EventLog`/`StoryCard`/`DirectorState` + 显式 observer 上下文；② 不写世界、不写 16D/16A、不写 `EventLog`、不生成事件、不改概率、不掷骰；③ 不进 8 阶段、不占 `SystemId`（首版不申请 `0x0095`；若需周期扫描，挂 `STORY_SIFT` 既有 400 variant 或视图线程 25 帧 `BUD-VIEW`）；④ 不入 `world_hash`；`DirectorState` 只存会话/UI 侧或可重建 14C；⑤ 读相机/选中只作视图上下文，`director_ignores_camera` 测试保证“改相机不改模拟”；⑥ 上限：每次 ≤5 条、每 tick ≤1 条、同 `(pattern, subject)` 冷却、静默期、一键静默、纯列表模式；⑦ **故事流面板默认开，主动推送/弹窗默认关或极低频（如每年 ≤N 条）**；⑧ 5,000 卡上限，不在每 tick 模拟路径做全量 5,000 卡排序（视图线程/增量 top-K）；⑨ `director.ron` 权重数据化、可被 Mod overlay 覆盖，但 Mod 不得让它写世界；⑩ 若未来要做 B-full，必须作为 06/08/21 owner 的新模拟机制，走 R0 `[CONTRACT-CHANGE]`、确定性派生种子、`world_hash` 等价、公平/预算/回放评审；I-05 不承接。B-lite 的默认档与阈值由原型一与 5 人测试决定（见 §7）。

### 交锋轮 3：文化内生——派生展示（D-lite） vs 权威状态（D-deep）；预言/AI、Favor/稳定度、纪念日/末日/圣典/声望

- **正方**：只有影响规则，传说才“有后果”：CK3 的 legends 用来建立王朝合法性，DF 的生成期历史 + Legends 让玩家考古（`SOURCES.md` §3–§5）；圣典/教义能驱动战争/改信/朝圣；纪念日参与 `favor`/心情/市场才“活着”；末日仪式链让全文明共同参与；声望让神话生物/神器成为长期角色；预言若被 AI/文明读取并促成自我实现，戏剧性更强（“他们因为相信而去做”）；神力被解读为神迹应影响王权合法性/稳定度（D-11）；传说记错应有后果（D-4）。如果全做派生展示，可能“只是文本”，玩家不觉得世界真的相信。
- **反方**：① 每一项权威版都是新 16D/06 字段 + `world_hash` + 存档迁移 + 确定性/回放 + 平衡 + 内容维护 + owner 会签；D-deep 4–8 人周起 `[估算]`，且长期维护高（`探索 §0.2`）。② 与 21/08/06 既有 owner 重叠：`FaithWorld` 已有 `favor`/`last_ritual`/`last_miracle`/`alive`；`Faith.tenets` 上限 4；`DoomRun` 已有 `doom/stage/next_tick/cancelled/started_tick` + `counterplay`；`RelicInstance` 已有 `relic/holder/durability/curse_active`；`NameRecord.titles` 只追加。再建 `scripture`/`memorials`/`renown`/`rite` 就是第二套信仰状态；`favor` 可能被双重计数；末日仪式进度与 21 `counterplay` 两套判定冲突。③ 06 铁律 4：决策只读 `Belief`，禁止读 `history.events`（`06 §5.2`）；传说若进 `BeliefStore`/决策，必须 06 独立 `BeliefKind` 变更并评审；首版不做。④ 预言被 AI 读取并自我实现 = 隐式导演/宿命论，违反铁律 4，可能被玩家/内容利用制造必成事件（D-3）。⑤ 神话“记错”写回事实账本会污染 `world_hash`/事件结算，必须禁止；只做派生展示 + 水印 + 史实对照。⑥ 内容模板/多视角/本地化成本被低估（探索 §3.6 的 28–94 人日 `[估算]` 不含 D-deep）；CK3 “故事引擎不转时行动僵硬”警示“有模板不等于好玩”（`SOURCES.md` §5）。⑦ 外部证据弱（百科摘要），玩家价值未验证。
- **裁判判定**：**D-lite 采纳（P1–P2，派生展示）；D-deep 延后（逐项单独立项）；预言读 AI 驳回；B-full 驳回**。具体：
  - **C-04 神话记错**：派生 14C（`LegendEntry`），`is_fact=false`、水印、史实对照；规则/决策/事件不读；`legend_distortion.ron` 闭集规则；确定性流 `stream(seed, RUMOR, subject, tick, SALT_LEGEND)`；上限 5,000、只保留 `importance≥40` 源头；事实账本零改动。P1–P2。
  - **C-07 多视角**：模板 + `tone` 闭集；统一 06/22 渲染入口；`cited_ids` 不变；高频模板做多 tone，其余 fallback Neutral；2 人盲评 ≥7/10 才全量；P0/P1。
  - **C-10 神力被解读**：只消费 21 既有 `Favor`/`MiracleWitnessed`/`PowerUsed`；模板 + `divine_sign` 故事模式；不改 21 数值；不改 08 稳定度/合法性（D-11 本轮驳回）；P1。
  - **C-03 预言**：首版只做事后匹配 + 展示；`prophecies.ron` 闭集谓词；AI 不读预言；`Prophesy` EventKind 由 06 按 `#[non_exhaustive]` 追加并登记 `event_categories.ron`（O-22-06，`22:1367`）；若要 AI 读取，06 新 `BeliefKind` + 显式规则 + 可关闭 + 单独评审；P2。
  - **C-12 传闻/知晓度**：复用 06 `RUMOR 0x008F`（周期 10、`BUD-CYC`）与 `BeliefStore`；`StoryReach` 仅派生（聚落级、≤3 跳、每季抽样 ≤64 对）；不写 `BeliefStore`、不进决策、不进每 tick 热路径；P1–P2。
  - **C-06 纪念日**：首版仅展示（日历/编年史 Minor/UI）；`festivals.ron` 可选 `origin: Memorial`（schema 扩展需 08/21/20 会签 + `validate()`）；每文化/信仰 ≤4、固定槽位、事件被 `ColdFold` 后保留 `event_id + 摘要哈希`；不改 `favor`/心情/市场/库存、不写 16D；权威版（若做）延后到 P2/P3，需原型二 + `[CONTRACT-CHANGE]`（16D）+ 08/21 owner 会签 + 平衡测试。
  - **C-13 声望/称号**：首版仅派生展示（故事卡/UI 称号/铭牌）；权威版（`Renown` 表/`TitleId`/`NameRecord.titles` 扩展）延后到 P2/P3，需 06/21 owner 会签 + `[CONTRACT-CHANGE]`（若动 16D/`world_hash`）+ 存档/命名显示回归 + 平衡测试。
  - **C-05 圣典化 / C-11 末日仪式权威进度**：延后到 P3/单独立项；C-11 首版只做展示派生进度（读 `DoomRun` + 既有事件，不写入）；C-05 首版不做（`Faith.tenets` 上限 4 的替换规则、`FaithWorld.scripture`、新 `Fact::ScriptureCanonized` 都要单独评审）。
  - **D-deep 统一门槛**：① 派生展示的玩家价值证据（如 ≥2/3 测试者明确说“传说没有后果所以不在意” `[设计]`）；② R0 `[CONTRACT-CHANGE]` 通过（16D/06 字段/新 Fact）；③ 21/08/06 owner 会签；④ 存档/迁移/确定性/回放测试；⑤ 平衡测试（`favor`/心情/经济不锁死、不漂移）；⑥ 06 铁律 4 保持（若传说进 `Belief`，必须 06 独立 `BeliefKind` + 可关闭 + 单独评审）；⑦ 内容维护预算。任一不满足 → 不立项。

### 交锋轮 4：成本、确定性、存档、LLM 与安全

- **正方**：① 成本：P0–P2 合计约 24–70 人日 `[估算]`（探索 §3.6 为 28–94 人日 `[估算]`），分三期、每期可退出；无新 crate/`SystemId`/存档段/模拟阶段预算。② 确定性：Director/失真/模板/视角全是纯函数 + `BTreeMap`/排序 `Vec` + 固定 salt 派生流；不读墙钟/相机/渲染帧/LLM 文本；`world_hash` 不变测试；`StateHash` 节奏不变（M-08-2）。③ 存档：14C 派生可重建；若 12 接受 14C 则入 14C（不进 `world_hash`、进 `file_hash`）；若拒绝则读档重建；上限/淘汰（卡 5,000、传说 5,000、reach ≤3 跳、reel ≤6 段、memorial ≤4）；不把大文本存 14C（只存 key+args）。④ LLM：完全在 24 章框架内；默认关、模板 fallback、录制回放、`cited_fact_ids ⊆`、预算 400/300k、并发 4、候选 ≤20、双 System、`effects_enabled=false`；`StoryVoice` +≤20 次/年、+≈30k tokens/年，合计 ≈102 次/102k tokens/年（<30% 调用、~34% token）`[推算]`；年成本 $0.007–$0.34 `[推算]`（`[待验证]` 价格）；安全按 24 §7。⑤ 指标：13 章只加可选观测指标（`director_picks_per_year`、`legend_entries`、`story_reach_bytes`），不加模拟阶段预算。
- **反方**：① 内容成本可能被低估（12 个 RON 文件、60–120 测试、6 tone 本地化、每模式夹具、维护）；② `STORY_SIFT` 子预算 ≤0.01–0.05 ms/tick `[设计估算]`，30–50 条模式可能 0.03–0.12 ms/tick `[推算]`，突发 200 事件/tick 0.2–0.8 ms 超 `BUD-EVT` 峰值 0.15 ms `[推算]`；默认启用必须 ≤24–30，最好先 16–24；③ 14C 叠加 5,000 卡 + 5,000 传说 + reach + reel + `SiftState` 可能把 1024² 存档推向/超过 `GATE-11` 8 MiB（22 §9.2 冷段 5.8–11.5 MiB `【推算】` 已超）；O-22-03 未决；重建时间未测；④ LLM 价格 `[待验证]`、F 未知、`narrative-dry-run` 未运行（O-24-05）、O-24-03 侧车/类型未决；模型漂移、幻觉、注入、隐私、合规、AI 标注、默认关无人用；⑤ 指标/门禁未进 13/14；无玩家价值测试；外部证据弱；⑥ 资源竞争 V0b/内容量产/I-06/I-04/I-03/R2；32 槽位。
- **裁判判定**：**按正方分期、按反方纪律**。① P0 内容上限：先 12/12 + 27/27；扩到 24–30 启用/50 总表；每模式必须有正/反/边界夹具与“不与既有 ≥80% 重叠”校验；新 RON 文件能合并的合并（先 `perspective` 并入 `stories.ron`；`legend_distortion`/`director`/`prophecies`/`rhyme_templates` 按阶段需要再建；`doom_rites`/`renown_rules`/`scripture_rules` 在 D-deep 延后期间不建）。② 性能：原型一必须注入 12,000 事件/年 + 200 事件/tick 突发，测 SIFT 摊销/峰值/`sift_backlog` 归零；若 24 条超 ≤0.05 ms/tick 或 `BUD-EVT` 峰值，降到 ≤16 条启用或把扩展模式移到离线/面板；不得把全量 5,000 卡排序放模拟路径。③ 存档：14C 由 12 确认（O-22-03）；所有派生条目硬上限 + 只存 key+args；原型测 14C 体积与重建时间；若 1024² 存档超 `GATE-11` 80% 或重建 >100 ms `[设计初值]`，砍掉非必要派生（reel/reach 可先不做）或改读档重建。④ LLM：C 延后到 24 章主干落地 + `narrative-dry-run` 通过 + O-24-03 类型登记；默认关；优先独立 `StoryVoice` 任务（若 24 owner 认为维护成本高，可退化为 `StoryExtend` 的 `style_id` 可选参数）；预算/回放/注入/合规测试通过才进；不新增 crate。⑤ 成本/收益：所有数字标 `[估算]/[推算]/[设计初值]`；DR-06 原型迁移门前不得写成蓝图承诺；P1 前 5 人测试、P2 前 2 人盲评；若不过，砍掉对应部分。⑥ 指标：13 章可选观测指标（不占预算）；14 章登记 `T-HS-41…`/`T-LEG-*`/`T-DIR-*`（归 22 的 `T-HS-*` 族或 26 登记，不新造冲突前缀）；26 登记场景 `story_director_demo`/`legend_demo`。

### 交锋轮 5：联机/Mod/回放/时间机器边界与范围蔓延

- **正方**：① 联机：Director 是只读派生，各端用同一 `EventLog`/`StoryCard` 重算即可一致；不新增网络消息；若某端内容/可见集不同（Mod），各端只展示本地可见故事；`NarrativeRecord` 仍由主机按 M-08-4 统一调用并广播（`SHARED_CONTEXT.md:104`）；不影响锁步与 `world_hash`。② Mod：新内容文件走 I-03/23 的 overlay（append/override/remove 闭集）；Director 权重可被 Mod 覆盖但不得写世界；Mod 不能注册新 LLM 写规则路径（`24 §7.7`）。③ 回放/时间机器：I-06 提供时间轴/回放会话/TM-03 因果聚光灯；I-05 只给 `HighlightReel` 清单（≤6 段、≤600 tick、focus/caption），不做视频、不做编码；因果树消费 22 `cause_chain` + I-06 TM-03，不另建查询。④ 范围：P0/P1/P2 分期，每期可退出；不建新 crate/`SystemId`/存档段；不抢 V0b/内容量产资源。
- **反方**：① 联机下 Mod/内容/可见集不同 → 各端故事流不同；若未来要“共享故事流/主机广播 Director 选择”，就要新 `NetMsg`/新协议，超出 I-05；不要在蓝图里承诺“联机共享故事流”。② Director 状态若持久化/同步，可能被误当锁步状态；必须明确“本地会话/可重建派生”，不写锁步；`NarrativeRecord` 广播只解决 LLM 文本，不解决 Director 选择。③ `HighlightReel` 依赖 I-06，而 I-06 目前只有 exploration（`synthesis/ideas/I-06-world-time-machine/exploration.md`，尚未 verdict/原型）；I-06 的 C-lite 是“因果高亮 + 静帧/相册 + PNG 帧序列/短片导出，不做完整剪辑器、不内嵌视频编码器”；若 I-06 延后，C-09 应砍掉或延后，不要让它拖住 P1。④ C-02 因果树与 I-06 TM-03 重叠；I-05 若另建 `CausalityTreeView` 会重复造轮；应明确“22 `cause_chain` 是唯一查询，I-06 TM-03 是唯一聚光灯 UI，I-05 只消费”。⑤ 14 个概念 + 12 个 RON 文件 + 3–5 个 UI 面板 + 60–120 测试，范围蔓延风险真实；32 槽位/资源竞争真实；I-05 不应在 V0b 前铺开 B/D/C 全量。
- **裁判判定**：**采纳反方收紧**。① 联机：各端本地派生；不新增 `NetMsg`；不承诺跨端故事流逐条一致；Mod 差异走本地可见故事；`NarrativeRecord` 按 M-08-4；联机验收只断言 `world_hash`/`StateHash` 一致与 `net_two_instance_equal`；未来若要做共享故事流，另立 23 章变更。② Mod：新内容文件走 I-03/23 overlay；Director/派生权重可 Mod 但不得写世界；Mod 不能注册 LLM 写规则路径。③ 回放/时间机器：C-02 因果树不另建查询/UI，消费 22 `cause_chain` + I-06 TM-03；C-09 `HighlightReel` 延后到 P2/P3，**仅当 I-06 落地并给出回放跳转 API**；不做视频编码；I-06 不落地则删 C-09；`HighlightReel` 仅 14C 派生清单（≤6 段/≤600 tick），不写 16D/`world_hash`。④ 范围：P0 只做 A 的补齐/视角模板/因果树复用/故事流数据模型；P1 只在原型一通过后做 Director-lite + 最小故事流/双栏 UI；P2 条件触发；D-deep 不排期；不建新 crate/`SystemId`/存档段；新 RON 文件按阶段需要再建；不抢 V0b/内容量产资源。⑤ 原型三（截图验收）在 P1/P2 做，不在 P0 阻塞。

---

## 5. 十四道辩题逐条裁决建议

> 说明：每题给“正/反最强论点 + 建议 + 前置实验”。建议均为给主进程的裁决建议，不是既成裁决；前置实验未做前不得把相关数字写成验收阈值。

### D-1：Director 应作为只读视图派生，还是正式 `SystemId`（`0x0095 DIRECTOR`）并进阶段表？

- **正方**：正式系统号便于统一调度/存档/测试/Mod；可挂 400 tick 与 `BUD-VIEW`；`freq.ron` 一致性检查可保证它被登记（R0 `C-02/SYNC`，`CONTRACTS-R0.md:292-309`）。
- **反方**：只读派生无需系统号；`0x0095` 属保留区，走 R0 变更（`CONTRACTS-R0.md:820-834`）有成本；视图线程/`STORY_SIFT` 后置即可；少一个契约面；`SystemId` 是给“每 tick 推进世界状态的系统”用的（R0 8 阶段表，`CONTRACTS-R0.md:175-187`），Director 不写世界、不消费模拟随机、不进 `world_hash`；`STATS 0x0085`/`DIAGNOSTIC 0x008A` 是仅视图/调试，但 Director 完全可以在 `wb_app`/`wb_headless`/14C 派生层以纯函数实现（`探索 §2.3`）。
- **建议**：**采纳反方——首版不申请 `SystemId`，不新增阶段**；Director 纯函数放只读派生模块（`wb_sim::history::director` 或 `wb_api` 纯类型 + `wb_app` 视图模型；不建新 crate；`wb_sim` 不依赖 `wb_narrative`）；若需周期扫描，挂 `STORY_SIFT 0x0089` 既有 400 variant 或视图线程 25 帧（`BUD-VIEW`）；`DirectorState` 会话/14C 派生；不入 `world_hash`。**若未来主进程坚持要系统号**，只能从保留区 `0x0095` 走 `[CONTRACT-CHANGE]`，并须 11/12/22 owner 会签；当前不申请。
- **前置实验**：原型一证明“纯函数 + 视图线程/派生层”能满足 5,000 卡上限、回放一致与 ≤1 ms 视图预算；由 R0 owner 确认“仅视图类无需号”。

### D-2：Director（或任何叙事层）能否影响事件生成的概率/节奏（B-full）？

- **正方**：L4D/RimWorld 的 Director/Storyteller 都调强度与事件；纯只读可能“有故事但不好看”；Façade 的 drama manager 通过选择/排序 beats 维持张力（`SOURCES.md` §1–§2、§6–§7，`[网页摘要 2026-12-17]`）。
- **反方**：会让呈现层反向写模拟，破坏 D-02 确定性（`CONFLICT_ADJUDICATION.md:64`）、`world_hash`、P2 锁步（D-04，`:66`）、公平与涌现；且需新增系统/预算/内容；22/21 已把“谁来产生事件”归 owner 章（`22 §0`、`§6.1`；`21 §5.1`）；L4D/RimWorld 是模拟侧系统，不能照搬；外部证据是百科摘要，`[待验证]`。
- **建议**：**驳回（本轮不做）**；I-05 不承接 B-full。若未来要做“节奏化事件投放”，必须作为 06/08/21 owner 的新模拟机制，走 `[CONTRACT-CHANGE]`、确定性派生种子、`world_hash` 等价、公平性/预算/回放测试、内容与平衡评审；不得由呈现层/视图层/LLM 决定。
- **前置实验**：本轮不授权任何 B-full 实验；若未来提案，须先给出确定性实现（只用派生种子、不破坏 `world_hash` 等价）与回放测试，否则直接驳回。

### D-3：预言（Prophecy）是否允许被 AI/文明读取并促使其自我实现？

- **正方**：真实历史里预言会驱动人行动，戏剧性更强（“他们因为相信而去做”）；21 章已有 `Favor`/`DoomOmen`/`prophecy_counterplay`，22 章已有 `prophet_rises` 模式（`21 §5.7`；`22 §6.6`）。
- **反方**：等于隐式导演/宿命论；需要让决策层读 `EventLog` 以外的数据，违反 06 铁律 4（决策只读 `Belief`，`06 §5.2`）；可能被玩家/内容利用制造必成事件；`Prophesy` 的 EventKind 尚未落枚举（O-22-06，`22:1367`）；若要做，必须作为 06 的 `BeliefKind` 新类型 + 显式规则 + 可关闭，且只能经 06/21 既有通道。
- **建议**：**首版驳回“AI 读取并自我实现”；采纳“事后匹配 + 展示”**：`prophecies.ron` 闭集谓词；`StoryPattern` 匹配 `Prophesy → 对应事件` 生成应验/落空卡；AI 决策层不读预言表（静态检索 `prophecy_never_read_by_ai`）；预言影响行为若未来要做，必须 06 新 `BeliefKind` + 显式规则 + 可关闭 + 单独评审，且不得破坏确定性。
- **前置实验**：无需实验（本轮不做 AI 读取）；若未来 06 提案，需“决策只读 Belief”回归 + 可关闭开关 + 确定性/回放测试。

### D-4：神话“记错”应是纯派生展示，还是写入权威（如 `Faith.tenets`/圣典表）并影响规则？

- **正方**：只有影响规则，传说才“有后果”；圣典/教义能驱动战争、改信、朝圣；CK3 legends 建立王朝合法性、DF 生成期历史 + Legends 让玩家考古（`SOURCES.md` §3–§5）。
- **反方**：新增权威状态 = 新字段/入档/哈希/迁移/平衡/测试；易与事实混淆；`Faith.tenets` 上限 4 条、`FaithWorld` 已有 `favor`/`last_ritual`/`last_miracle`/`alive`（`08 §4.2`；`21 §5.2`）；06 铁律 4 禁止传说进决策；展示层已能提供大部分乐趣；D-deep 4–8 人周起 `[估算]`。
- **建议**：**采纳 D-lite 派生展示（P1–P2）**：`LegendEntry` 存 14C、`is_fact=false`、强制水印、史实对照、规则/决策/事件不读、事实账本零改动；**权威版（C-05 圣典/`Faith.tenets`/`FaithWorld.scripture`）延后到 P3/单独立项**，须 R0 `[CONTRACT-CHANGE]`（16D）+ 新 `Fact::ScriptureCanonized`（06/21 落枚举）+ 08/21 owner 会签 + 存档/迁移/确定性/平衡测试 + 玩家价值证据；若传说要进 `Belief`，必须 06 独立 `BeliefKind` + 可关闭 + 单独评审。
- **前置实验**：原型二（RUMOR/信仰/神话派生演化）验证派生版确定性/有界/不膨胀/事实不变；若提议权威版，另做 16D 字段原型 + 存档体积/迁移/平衡测试。

### D-5：`StoryPattern` 从 12 扩到 50 条值不值？还是 20 条 + 组合式模板更划算？

- **正方**：更多模式 = 更多可识别叙事；内容即产品；`CONTENT_WORLD_LORE` §5.4 已列 P2 候选 6 条（`探索 §2.2`）。
- **反方**：每条要夹具/验证/调参；热路径预算紧（22 §9.3 子分配 ≤0.01–0.05 ms/tick；30–50 条推算 0.03–0.12 ms/tick，突发 0.2–0.8 ms 超 `BUD-EVT` 峰值 0.15 ms `[推算]`）；同质化“换皮模式”边际收益低；CK3 “故事引擎不转时行动僵硬”；样例只有 10/12 模式、8/27 模板（O-22-12/O-22-14）；内容团队带宽被 300–600 物种/20k–50k 规则占用。
- **建议**：**部分采纳——P0 先补 12/12 + 27/27；扩到默认启用 ≤24–30 条、总表上限 50 条（其余 `enabled=false`/离线/面板）；不一次性全开 50 条**；按原型一的“每年可读故事数/人工 rubric/SIFT 耗时/内容人日”找边际递减拐点；新增模式须有正/反/边界夹具 + 不与既有 ≥80% 重叠校验；接受拐点即停（可能 24 或 30，不必到 50）。
- **前置实验**：原型一对比 12 vs 24 vs 30 vs 50 的每年可读故事数、rubric、SIFT 摊销/峰值/`sift_backlog`、内容人日；若 24 条已超 ≤0.05 ms/tick，降到 ≤16 条启用或把扩展模式移到离线/面板。

### D-6：LLM 说书人（C-08）应新增独立任务，还是扩展现有 `StoryExtend` 的 `tone` 参数？

- **正方（独立任务）**：风格/长度/输入不同（输入是 `StoryCard` + 风格包，不是单条 `Fact`），便于单独预算、录制、回放与测试；`recording_key` 含 task 名，独立任务不改 `StoryExtend` 的既有触发/录制语义。
- **反方（扩展）**：少一个任务少一份维护与 schema；`StoryExtend` 已有 `cited_fact_ids` 约束、候选 ≤20、录制/回放；24 章任务表已 7 项（`24 §6.2`，`24:686-700`）；O-24-03 类型登记/段 21 侧车未决（`24:122`、`24:496`）。
- **建议**：**延后到 P2（条件触发、默认关）；触发时优先独立 `StoryVoice` 任务**（同一 `wb_narrative` crate、同一网关/`Adjudicator`/录制回放，只增一个 `LlmTaskKind` 变体 + `TaskSpec.style_id`）；若 24 owner 认为注册表维护成本高，可退化为 `StoryExtend` 的可选 `style_id` 参数（不改 `StoryExtend` 既有默认行为）；两种方案都必须：`cited_fact_ids ⊆ StoryCard.event_ids`、模板 fallback、录制回放、预算熔断、安全测试、O-24-03 类型登记、`narrative-dry-run`；不新增 crate、不新增 `SystemId`。
- **前置实验**：24 章主干落地 + `narrative-dry-run`（O-24-05）+ O-24-03 类型登记；预算/回放/注入/合规测试；top 20 故事/年触发量实测。

### D-7：纪念日（C-06）首版应只是“日历展示”，还是立刻参与 `favor`/心情/市场？

- **正方（参与）**：纪念日不参与经济/信仰就只是文本；`festivals.ron` 已有 16 个固定节日先例（`CONTENT_WORLD_LORE.md` §5.2/§5.3）；21 `FAITH` 已有每季仪式/favor_gain（`21 §5.2`）。
- **反方（仅展示）**：任何数值影响都需权威存储（16D）+ 读档/哈希 + 平衡；固定 16 节日 + 21 仪式 + 08 节庆已够；与 `FAITH`/`CULTURE`/`ChronicleEntry` 重叠；首版仅展示即可让“历史活在当下”。
- **建议**：**采纳反方——首版仅展示**：`festivals.ron` 扩可选 `origin: Memorial { source_event_kind, min_importance, anniversary_of }`（内容 schema 扩展需 08/21/20 会签 + `validate()`）；日历/编年史 Minor/UI 展示周年；每文化/信仰 ≤4、固定槽位避免撞日、事件被 `ColdFold` 后保留 `event_id + 摘要哈希`；不改 `favor`/心情/市场/库存、不写 16D。**权威版（若做）延后到 P2/P3**：需原型二测 `favor`/`Thought` 增量是否漂移/失衡 + 16D 变更 + 08/21 owner 会签 + 存档体积测试。
- **前置实验**：展示版只需内容校验 + 周年触发测试；权威版若提议，先做原型二（favor/Thought 漂移、存档体积、平衡）。

### D-8：多视角叙事重写（C-07）是否必须 LLM 才能有质量，模板能否达到可接受？

- **正方（LLM）**：不同文化的口吻/立场需要自然语言生成；模板容易生硬/同质化。
- **反方（模板）**：24 章默认关闭；模板可组合 `tone`（中性/歌颂/贬损/虔敬/哀悼）+ 关键 args 足够；LLM 只做增益；22 `RenderedText::Observed`/06 读取时重写已有结构（`22:511-559`；`06:1021-1029`）；模板可审校、可本地化、零成本。
- **建议**：**采纳反方——模板优先**：`perspective_templates.ron`（或并入 `stories.ron` 的 `tone` 字段）；`tone` 闭集 `{Neutral, Glorify, Vilify, Piety, Grief}`；`ObserverId` 类型 → 默认 `tone` 规则；高频模板做多 tone，其余 fallback `Neutral`；统一 06/22 渲染入口，`cited_ids` 不变；LLM 仅可选润色（P2，默认关）。若盲评不达标，也只在 LLM 开启时增强，不把 LLM 设为默认依赖。
- **前置实验**：同一事件生成 6 种 tone 模板文本，2 人盲评可读性/区分度 ≥7/10（10 分制）才接受纯模板；否则缩小多视角范围（仅 3 种 tone）或把 LLM 润色列为可选。

### D-9：回放剪辑（C-09）是否属于本作范围？与 I-06 时间机器如何分工？

- **正方**：高光回放是传播与回顾的杀手锏；清单式实现成本可控（`HighlightReel` 只存 `(tick, focus, caption_key)`，≤6 段/≤600 tick，不存视频）。
- **反方**：依赖回放浏览体验、焦点实体死亡/迁移、跨版本不可用；可能是“锦上添花”而非核心；I-06 目前只有 exploration，尚未 verdict/原型（`I-06 exploration.md` §0 的 A/B/C-lite 路线）；I-06 C-lite 已含“因果高亮 + 静帧/相册 + PNG 帧序列/短片导出”；I-05 再做剪辑会与 I-06 重叠/抢资源。
- **建议**：**延后到 P2/P3，仅当 I-06 落地并给出回放跳转 API**；I-05 只提供 `HighlightReel` 清单（14C 派生，≤6 段/≤600 tick，focus/caption_key，不写 16D/`world_hash`，不做视频/编码）；I-06 负责时间轴/回放会话/跳转；若 I-06 延后或砍掉，则删 C-09，不阻塞 P0/P1。与 I-06 的分工写成：“I-06 提供时间轴能力，I-05 只给清单与选择”（`探索 §1 C-09`）。
- **前置实验**：原型：1 张卡的 3 段清单 + `wb_headless` 校验（按 `seed + 命令日志` 重放到这些 tick 时事件/实体仍存在/可定位；已消亡则降级为“地图定格 + 字幕”）；评估与 I-06 UI 复用率；I-06 verdict 后再决定。

### D-10：联机下 Director 输出是各端确定性派生，还是主机广播？

- **正方（各端派生）**：零新网络消息；同账本同结果；自然；与 D-04 锁步兼容（各端同 `EventLog`/`StoryCard` 重算）；不增加主机负担。
- **反方（主机广播）**：可处理 Mod/内容差异；各端可见集不同时更一致；但需新 `NetMsg`/协议扩展，超出 I-05；`NarrativeRecord` 已有主机广播（M-08-4，`SHARED_CONTEXT.md:104`），但那是 LLM 文本，不是 Director 选择。
- **建议**：**采纳正方——各端确定性派生**：不新增 `NetMsg`；Director 状态仅本地会话/可重建派生；各端同账本同 `StoryCard` 派生一致；若 Mod/内容/可见集不同，各端只展示本地可见故事（不承诺跨端逐条一致）；`NarrativeRecord` 仍按 M-08-4 由主机统一调用并广播；联机验收只断言 `world_hash`/`StateHash` 一致与 `net_two_instance_equal`；未来若要做“共享故事流”，另立 23 章变更。
- **前置实验**：联机 P2 落地时，扩展 `net_two_instance_equal` 断言两实例 `StoryCard`/Director 输出哈希一致（同内容同可见集）；`world_hash` 不受 Director 影响；`director_readonly_worldhash_unchanged` 在联机双实例跑。

### D-11：“玩家神力行为被解读为神迹”（C-10）是否应反向修改 `Favor` 之外的规则（如稳定度/合法性）？

- **正方**：神力应该像“天意”，影响王权合法性（08 稳定度/忠诚）；21 已有 `Favor`→自动奇迹/天谴→`Modifier`/灾害，可以再加一链。
- **反方**：21 已有 `Favor` 变化表/`MiracleWitnessed`/自动奇迹/天谴/`Modifier`（`21 §5.3`）；再加一链会影响平衡与预算；08 稳定度/忠诚/合法性公式 owner=08（`08 §5`）；`Favor` 可能被玩家刷分（21 已有 `auto_cooldown_ticks`/冷却/限额）；外部证据弱。
- **建议**：**本轮驳回“修改稳定度/合法性”**；C-10 只消费 21 既有 `Favor` 表 + `MiracleWitnessed`/`PowerUsed` + 模板 + `divine_sign` 故事模式；不改 21 数值、不改 08 稳定度。若未来要做，只能通过 21/08 既有 `Fact`/`Modifier` 通道 + 数值表 + 平衡测试 + 08 owner 会签，且作为独立变更；I-05 不承接。
- **前置实验**：本轮无需；若未来提案，做数值表 + 平衡测试（`Favor`/稳定度漂移、经济/外交无副作用）+ 21/08 owner 评审。

### D-12：叙事扭曲/多版本是否应默认开启，还是作为“高叙事模式”开关？

- **正方（默认开）**：活世界的核心特色，默认关等于没人看到；派生展示不碰规则，风险低；水印 + 史实对照可避免误导。
- **反方（开关）**：失真文本可能误导/困惑新玩家；与“史实可查”承诺有张力；新玩家 5 分钟测试可能把传说当事实；文化/宗教文本需审校；默认开可能引发投诉。
- **建议**：**折中——默认开“标注清楚的非权威传说侧栏”**：故事流/观察者双栏中的“民间传说”侧栏默认显示，但强制水印“民间传说（与史实不符）”、一键看“史实版本”、可折叠/可关；**绝不替换事实视图**；内容开关 `legend.enabled` 可关；若 5 分钟新手测试困惑率 >30% 或 >30% 用户关掉故事流，则改为默认关并在设置中推荐开启；LLM 文本必须标“AI 生成文本”（`24 §6.6` `ui_label_llm_text=true`）。童谣/谶语同理标“市井传言”。
- **前置实验**：原型三/5 人 5 分钟理解测试（区分传说 vs 史实；困惑率 ≤30% 才默认开）；UI 水印可见性截图；若困惑率高，默认关。

### D-13：贵族/英雄“称号”是由 06 `NameRecord.titles` 扩展，还是 22 故事卡临时显示？

- **正方（06 权威）**：称号应进入 `NameRecord`、`world_hash` 与命名显示；06 §5.6 已有 `NameRecord.titles: SmallVec<(Tick, Title), 4>` 只追加与封闭枚举 `Title { Chief, Elder, Captain, Founder, WarLeader, Priest }`（`06:979-991`）；但“头衔/爵位后缀不进权威名，仅显示层铭牌”（同节），动态绰号/称号（如“龙杀手”）是否进权威枚举是新问题。
- **反方（22 派生）**：避免改 06/哈希；故事卡显示“故事中的称呼”即可；06 权威扩展会牵动命名显示/存档/哈希/`NAMING 0x0083` 流；与 C-13 声望权威版同属 D-deep；内容维护（称号前缀/后缀/本地化）。
- **建议**：**首版采纳派生展示**：故事卡/UI 铭牌/词条显示“故事中的称呼/绰号”（14C/视图），不改 `NameRecord.titles` 封闭枚举、不进 `world_hash`；**动态称号权威版延后到 P2/P3**：需 06 owner 会签 + 若扩 `Title` 枚举/06 字段则 `[CONTRACT-CHANGE]`（若仅显示层铭牌则按 06 §5.6 既有规则）+ 存档/命名显示回归 + 确定性/回放测试 + 内容校验（`renown_rules.ron`/`TitleId` 唯一、日上限/冷却）；避免与 `NAMING 0x0083` 流冲突；与 C-13 一并评估。
- **前置实验**：本轮无需；若提议权威版，先做 06 字段原型 + 存档/命名显示回归 + 平衡测试；派生展示只需 UI/故事卡夹具。

### D-14：是否应把“故事知晓度”纳入 `salience` 的正式公式？

- **正方**：传播广的故事更值得看，符合 salience“波及人数”已有项；`StoryReach` 派生可提供 `reach_q12`。
- **反方**：22 §5.3 公式已冻结（1434/819/614/410/410/410，`22:586-654`）；改公式影响回归与既有夹具（`T-HS-14`/`T-HS-16`）；可由 Director 加权而不改公式；`StoryReach` 本身是派生展示、传播度是“事后”信息，可能与“事件当时的重要性”混淆。
- **建议**：**采纳反方——不改 22 §5.3 公式**；`StoryReach.reach_q12` 只作为 Director 视图层排序的加权项（`director.ron` 可配），不改 `salience_q12`、不改 `StoryCard` 准入/去重/夹具；若原型一对比显示“改公式 vs Director 加权”差异显著且收益明确，再由 22 owner 走数据/公式变更 + 夹具更新 + 回归；本轮不改。
- **前置实验**：原型一对比“改公式 vs Director 加权”的排序差异与每年 top-10 质量；若无显著收益，维持公式不变。

---

## 6. 路线 A/B/C/D 评估与最终推荐

### 6.1 评估矩阵

| 维度 | A：纯数据 StoryPattern + 模板呈现 | B-lite：只读派生 Director（推荐） | B-full：影响事件概率/节奏 | C：受控可选 LLM 说书人 | D-lite：派生展示的文化内生 | D-deep：权威新状态的文化内生 |
|---|---|---|---|---|---|---|
| 内容 | 补齐 12/12 模式 + 27/27 编年史模板；扩到 24–30 启用/50 总表；`stories.ron` 变体 + `tone` 视角模板；因果树消费 22/I-06；`director.ron` 内容 | 纯函数 `director_pick` + `director.ron`（权重/上限/静默/节奏档）+ 故事流 UI 模型；`DirectorState` 会话/14C 派生；不建新引擎/不新 `SystemId` | 在 06/08/21 模拟层加“事件投放/节奏”机制（L4D/RimWorld 式），需新系统/预算/内容/确定性设计 | 24 章任务注册表内 `StoryVoice`（或 `StoryExtend` 的 `style_id`）+ `style_pack.ron`；默认关；模板 fallback；录制回放；`cited_fact_ids ⊆ StoryCard.event_ids` | 神话记错 `LegendEntry`（14C）；`StoryReach`（14C）；神力神意解释模板 + `divine_sign` 模式；预言事后匹配；纪念日仅展示；童谣（P2）；全部 `is_fact=false`、水印、规则/决策不读 | 圣典（`FaithWorld.scripture`/`Faith.tenets`）、权威纪念日（16D）、末日仪式进度（`DoomRun` 扩展）、声望（`Renown`/`TitleId`）、称号进 `NameRecord.titles`、传说进 `Belief`、预言影响 AI；需 16D/06 新字段 + 新 `Fact`/`EventKind` + `world_hash` + 存档迁移 + 平衡 |
| 价值 | 高：直接让 22 章故事可读、可看、可查；补内容基线；零风险 | 高：解决“此刻看什么/节奏/订阅/新玩家 30 秒见故事”；让 22 章 SIFT 价值被看见 | 中高但不可接受：会把涌现变成脚本；与项目“事实由规则产生、叙事只读”卖点冲突 | 中：让“值得看的故事”更好听/更愿分享；默认关则多数玩家看不到；是锦上添花 | 高：“活世界”的灵魂——记错/多视角/神迹解读/预言/知晓度；让 06/21/22 数据被文化消化；零事实风险 | 高（若做对）：传说有后果、教义驱动战争/改信、纪念日影响 favor/心情、声望长期角色；但收益未证、风险高 |
| 成本 `[估算]` | P0 约 8–20 人日；运行期摊销在 22 `STORY_SIFT` 预算（≤0.01–0.05 ms/tick `[设计估算]`） | P1 约 10–30 人日（原型一 1–2 人周 + 故事流/因果树/双栏 UI 5–15 + 测试 3–8）；视图预算 ≤1 ms；无模拟预算 | 未估算但 ≥数人周–人月 + 新系统/预算/确定性/平衡评审；会挤占 4 ms 预算与内容带宽 | P2 约 3–8 人日（任务 + 风格包 + 测试）；运行期 ≤20 次/年、≈30k tokens/年 `[推算]`；远程年成本 $0.007–$0.34 基线 ×1.25–1.4 `[推算]`（价格 `[待验证]`） | P1–P2 约 8–20 人日 `[估算]`（规则文件 + 派生表 + 双版本 UI + 测试；童谣 2–4） | 每项 4–8 人周起 `[估算]` + 长期内容维护；合计可能 >20 人周 |
| 风险 | 内容量不足/同质化；30–50 条可能超 `STORY_SIFT` 子预算；模板维护/本地化；O-22-12/O-22-14 基线未齐 | 排序偏见/注意力垄断/隐性脚本；读相机耦合；通知疲劳；14C 体积/重建；与 Mod/联机差异；外部证据弱 | 违反 D-02/`world_hash`/锁步/公平/涌现/owner 边界；需要新 R0 变更；可能被玩家/内容利用 | 价格/模型漂移/幻觉/注入/隐私/合规/AI 标注；默认关无人用；24 章 O-24-03/O-24-05 未决；F 未知；预算被外交挤占 | 与事实混淆/误导新玩家；文化/宗教文本审校；14C 体积/重建；与 06/21/22 渲染/传播重复；内容维护 | 16D/`world_hash`/存档迁移/平衡/铁律 4；与 21/08/06 owner 重叠/双重计数；内容维护；玩家价值未证 |
| 可逆性 | 极高：数据/模板可关/回退；无状态/哈希变化 | 高：纯函数 + 配置；关掉 Director 回到 22 列表；无世界状态 | 低：一旦影响事件生成，回放/存档/平衡/内容全受影响；难回退 | 高：默认关；模板 fallback；关掉 feature 回到模板；录制可删 | 高：派生展示可关；清空 14C 后 `world_hash` 不变；事实账本零改动 | 低：新权威状态入档/入哈希，迁移/回滚成本高 |
| 与 R0 兼容 | 完全兼容：无新 `SystemId`/存档段/16D/阶段；仅内容 schema + 视图 | 兼容：无新 `SystemId`/存档段/16D/阶段；14C 待 12 确认（O-22-03）或读档重建；不入 `world_hash` | 不兼容：需新系统/新阶段/预算/内容/`[CONTRACT-CHANGE]`；可能改 `world_hash` 语义 | 兼容：在 24 章既有 crate/任务/段 21/22/预算内；O-24-03 类型登记/侧车待 R2；不改 R0 表 | 兼容：14C 派生 + 内容文件；无新 `SystemId`/16D/阶段；纪念日仅展示不写 16D；预言 EventKind 由 06 落枚举（非 R0 表） | 不兼容：需 16D/06 字段/新 Fact/`[CONTRACT-CHANGE]`/可能新 `EventKind`/`world_hash` 覆盖/迁移 |
| 对确定性/存档/性能影响 | 无模拟状态变化；`world_hash` 不变；SIFT 摊销在既有预算；需测 24–30 条与突发 | `world_hash` 不变；Director 输出可从账本重算；视图 ≤1 ms；14C 增量（上限/淘汰）；不读相机/墙钟 | 高风险：新随机/新状态/新阶段；必须确定性派生种子 + `world_hash` 等价 + 回放测试 | 不进模拟 tick；`Narrative` 不进 `world_hash`；段 21/22 进 `file_hash`；录制回放；预算熔断 | `world_hash` 不变；清空 14C 不变；确定性流；不读传说；`file_hash` 增量；上限/淘汰 | 入 `world_hash`/16D；存档体积/迁移/旧档金样；读档一致性；平衡 |
| 时机 | **现在（P0）** | **P1（原型一通过后）** | **不做（驳回）** | **P2（条件触发，默认关）** | **P1–P2** | **延后（逐项单独立项，P3+）** |
| 判定 | **采纳（P0，范围收窄：先 12/12 + 27/27）** | **采纳（P1）** | **驳回** | **延后/条件采纳（P2，默认关）** | **采纳（P1–P2，派生展示）** | **延后（不排期）** |

### 6.2 最终推荐（对探索报告的修正）

**结论一句话**：**以 A 为骨、B-lite 为眼、D-lite 为魂、C 为可选之声；B-full 驳回、D-deep 延后；先内容与纯函数原型，后可选 LLM 与权威状态。** 与探索报告的推荐一致，但本辩论做以下修正/收紧：

1. **P0 先补基线再扩量**：先把 12/12 故事模式、27/27 编年史模板、12/12 故事模板补齐并通过 `validate()`；再扩到 24–30 条启用/50 条总表；不直接“12→50”。
2. **Director 默认“故事流面板开、主动推送关”**：故事流面板默认开（可折叠/可关），主动弹窗/推送默认关或极低频（如每年 ≤N 条）；一键静默/纯列表模式；`director.ron` 权重可 Mod；不读相机写模拟。
3. **C 优先独立 `StoryVoice` 任务**：若 24 owner 认为任务注册表维护成本高，才退化为 `StoryExtend` 的 `style_id`；两者都默认关、模板 fallback、`cited_fact_ids ⊆ StoryCard.event_ids`、录制回放、预算熔断、O-24-03 类型登记、`narrative-dry-run`；不新增 crate/`SystemId`。
4. **因果树与回放剪辑不另起炉灶**：C-02 因果树消费 22 `cause_chain` + I-06 TM-03；C-09 `HighlightReel` 延后到 P2/P3，仅当 I-06 落地并给出回放 API；I-06 不落地则删 C-09。
5. **D-deep 统一门槛**：每项单独 `[CONTRACT-CHANGE]` + 原型 + 21/08/06 owner 会签 + 存档/迁移/确定性/平衡测试 + 玩家价值证据；不打包、不先行。
6. **R0 暂不需要 v0.4**：不新增 `SystemId`（0x0095 保留）、不新增存档段、不新增 16D 字段、不新增 crate；14C 由 12 确认（O-22-03）或读档重建；若未来批准 D-1 系统号或 D-deep 16D 字段，才走 R0 变更（届时可能是 v0.4，但不是现在）。
7. **加 go/no-go 与 kill criteria**（§7）：每阶段有明确放行/回退指标；原型迁移门（DR-06）前不把数字写成蓝图承诺。
8. **成本口径**：P0–P2 合计约 24–70 人日 `[估算]`（探索 §3.6 为 28–94 人日 `[估算]`，含重叠/±50%）；D-deep 每项 4–8 人周起 `[估算]`，不排期；所有数字不是实测。
9. **与 22/24/21/06/08/11/16/26/27 的落点**：见 §8.3；I-05 只做“数据 + 派生视图 + 一个 24 任务”，不抢 owner、不造第二引擎。

### 6.3 路线 B 的内部拆分（B-lite / B-full）

- **B-lite（采纳，P1）**：只读派生排序/推送/节奏配置 + 故事流 UI 模型；纯函数 `director_pick`；`DirectorState` 会话/14C 派生；不写世界、不进 8 阶段、不占 `SystemId`、不入 `world_hash`；上限 ≤5/次、≤1/tick、冷却、静默期、一键静默、纯列表模式；故事流面板默认开、主动推送默认关；视图 ≤1 ms；5,000 卡上限；不在模拟路径做全量 5,000 卡排序。
- **B-full（驳回）**：让 Director 影响事件生成概率/节奏/结果；属于新模拟机制，归 06/08/21 owner，需 `[CONTRACT-CHANGE]` + 确定性派生种子 + `world_hash` 等价 + 公平/预算/回放评审；I-05 不承接。

### 6.4 路线 D 的内部拆分（D-lite / D-deep）

- **D-lite（采纳，P1–P2）**：派生展示 + 模板；全部 `is_fact=false`、强制水印、史实对照、规则/决策/事件不读；事实账本零改动；清空 14C 后 `world_hash` 不变；确定性流；上限/淘汰；P1 做神话记错/多视角/神力解读/预言事后匹配/StoryReach/纪念日展示；P2 做童谣/（可选）回放清单；不写 16D、不进 `BeliefStore`、不进决策路径。
- **D-deep（延后，逐项）**：C-05 圣典、C-06 权威纪念日、C-11 末日仪式权威进度、C-13 声望权威版、D-13 称号权威版、C-03 预言影响 AI、传说进 `Belief`；每项单独 `[CONTRACT-CHANGE]` + 原型 + 21/08/06 owner 会签 + 存档/迁移/确定性/平衡测试 + 玩家价值证据；不打包、不先行、不排期。

---

## 7. Kill criteria / go-no-go 指标

> 口径：以下阈值均为 `[设计初值]/[设计估算]/[推算]`，不是实测；正式验收以原型一/二/三与 `wb_headless bench` 出数为准（DR-06：迁移前标 `[原型未迁移]`，不得写成蓝图承诺）。每个阶段“go”=全部硬指标通过；“no-go/kill”=任一 kill 条件命中即停止/回退，不进入下一阶段。

### 7.1 P0（A：内容 + 视角模板 + 因果树复用）go/no-go

| 类别 | 指标 | 阈值/判据 | 验证方式 | 状态 |
|---|---|---|---|---|
| 内容门 | 12/12 故事模式 + 27/27 编年史模板 + 12/12 故事模板 | `wb_data validate()` 零错误；每条模式有正/反/边界夹具（`T-HS-16`）；LORE-V08 通过 | `wb_headless content validate` + 夹具 | `[未运行]` |
| 内容门 | 扩到 24–30 启用 / 50 总表 | 启用模式均有夹具；新增模式与既有重叠 <80%；其余 `enabled=false` | 内容校验 + 重叠统计 | `[未运行]` |
| 确定性 | `world_hash` 不变 | SIFT/StoryCard/模板/视角渲染前后 `world_hash` 逐字节相等；清空 14C 重建后不变 | `T-HS-15`/`T-HS-39` 扩展；`story_director_demo` | `[未运行]` |
| 确定性 | 同种子同输出 | 种子 135/136/3271 各跑一次，SIFT/StoryCard 输出哈希一致；无浮点/无 `HashMap` 迭代序（GATE-14） | 双跑/多线程 1 vs 8 | `[未运行]` |
| 性能 | SIFT 摊销 | ≤0.05 ms/tick @1024²，≤24–30 启用模式，12,000 事件/年合成流 `[设计估算]` | `wb_headless bench`/原型一计时 | `[未运行]` |
| 性能 | 突发与游标 | 注入 200 事件/tick 突发：不丢事件；`sift_backlog` 在 400 tick 内归零；不超 `BUD-EVT` 常规 0.10/峰值 0.15 ms（R0 `C-04/BUD-EVT`）`【设计冻结】` | 原型一突发夹具 + bench | `[未运行]` |
| 质量 | 可读性 rubric | 每年 top-10：2 人盲评平均 ≥7/10；≥6/10 卡“可读、因果完整、引用事件存在”；Top 5 模式占比 ≤70% | 原型一 `stories_top10_seed3271.md` + 盲评 | `[未运行]` |
| 去重/冷却 | 重复/重叠 | 同 `(pattern, subject)` 冷却期内不重复；重叠 ≥80% 只留高 salience；0 违规 | 原型一断言 + 统计 | `[未运行]` |
| 存档 | 14C 体积/重建 | 若 12 接受 14C：1024² 存档 ≤8 MiB（`GATE-11`），派生部分 ≤0.5 MiB `[设计初值]`；若拒绝：读档重建 ≤100 ms `[设计初值]` | 原型一/存档 bench | `[未运行]` |

**P0 kill criteria（任一命中即停止/回退）**：① 降到 ≤16 条启用仍超 ≤0.05 ms/tick 或突发 `sift_backlog` 无法在 400 tick 归零；② `world_hash`/确定性/回放任一失败；③ rubric <7/10 或 top-5 模式占比 >70% 且调整后仍不达标；④ 12/12 + 27/27 + 24–30 启用内容制作 >20 人日 `[设计初值]` 或无法补齐 12/12；⑤ `validate()` 错误无法清零或夹具无法覆盖；⑥ 14C 导致 1024² 存档超 `GATE-11` 80% 且无法通过上限/淘汰/读档重建解决。**降级路径**：先降到 ≤16 条启用/把扩展模式移到离线/面板；仍失败则只保留 12/12 基线，不做扩展。

### 7.2 P1（B-lite + D-lite 派生展示）go/no-go

| 类别 | 指标 | 阈值/判据 | 验证方式 | 状态 |
|---|---|---|---|---|
| Director 确定性 | 同账本同输出 | 同 `EventLog`/`StoryCard` + 显式 observer 上下文 → 输出哈希一致；`director_deterministic_replay`；`director_replay_equal` | 原型一/`wb_headless` | `[未运行]` |
| Director 只读 | 不改世界 | `director_readonly_worldhash_unchanged`；改相机/选中不改变模拟与 SIFT；`director_ignores_camera`；`world_hash` 不变 | 单测 + 静态扫描 | `[未运行]` |
| Director 上限 | 节流/静默 | 每次 ≤5 条、每 tick ≤1 条；`director_respects_cap`；`director_no_duplicate_within_cooldown`；静默期/一键静默/纯列表模式可用 | 配置断言 + 场景 | `[未运行]` |
| Director 性能 | 视图预算 | 视图线程 ≤1 ms（`BUD-VIEW`，25 帧）；5,000 卡上限；不在模拟路径做全量排序 | `wb_headless bench`/截图测试 | `[未运行]` |
| Director 价值 | 5 人测试 | 5 人 30 分钟：≥4/5 能解释 1 张故事卡；>30% 用户关掉故事流或 rubric <7/10 → 重新设计或默认关 | 人工测试记录 | `[未做]` |
| D-lite 安全 | 事实不变/规则不读 | 生成传说后 `HistoryEvent` 字段/哈希不变；清空 14C 后 `world_hash` 不变；`legend_no_rule_read` 静态扫描 0 命中；置信度有界；确定性；5,000 条上限；元数据 ≤160 KiB `[推算]` | 原型二 + 静态扫描 | `[未运行]` |
| D-lite 理解 | 新手 5 分钟测试 | 能区分“民间传说”与“史实版本”；困惑率 ≤30%；水印可见；一键史实对照可用 | 原型三/5 人测试 | `[未做]` |
| D-lite 性能 | 不进热路径 | 失真/传播/纪念日展示不进每 tick 热路径；`RUMOR` 周期 10 摊销 ≤0.02 ms/tick `[推算]`；只按事件/季度聚合 | 原型二计时 | `[未运行]` |
| UI 截图 | 可读/无溢出 | `wb_app --screenshot` 故事流 + 因果树 + 双栏视角：中文不溢出；因果树 ≤64 节点；AI 文本标注可见（若开）；静默按钮可用；截图前后 `world_hash` 不变 | 截图回归 + 人工 rubric | `[未运行]` |
| 存档 | 体积/重建 | 1024² 存档 ≤8 MiB（`GATE-11`）；派生部分在预算内；重建 ≤100 ms `[设计初值]` | 原型二/存档 bench | `[未运行]` |

**P1 kill/degrade criteria（任一命中即回退/降级）**：① 任何规则/决策/事件读取传说/童谣/知晓度（静态扫描失败）→ 立即回退；② Director 导致 `world_hash`/SIFT 变化或相机耦合 → 立即回退；③ 视图 >1 ms 或信息过载/截图 rubric 不通过 → 简化 UI/默认关；④ >30% 用户关掉故事流或 5 人测试 rubric <7/10 → 默认关或重新设计；⑤ 新手困惑率 >30% → 传说侧栏默认关；⑥ 1024² 存档超 `GATE-11` 80% 或重建 >100 ms → 砍掉非必要派生（reel/reach 可先不做）或读档重建；⑦ D-lite 任何条目进入 `BeliefStore`/决策路径 → 立即回退（06 铁律 4）。

### 7.3 P2（C 可选 LLM + 童谣 + 回放清单）go/no-go

| 类别 | 指标 | 阈值/判据 | 验证方式 | 状态 |
|---|---|---|---|---|
| LLM 默认关 | 关闭即模板 | feature 关/`--no-llm`/无 Key/超时/预算熔断 → 100% 模板 fallback；`world_hash` 不变；`NarrativeLog` 哈希一致（GATE-15） | `LLM-T*` + `--llm-replay` | `[未运行]` |
| LLM 预算 | 调用/token | `narrative-dry-run`：`StoryVoice` ≤20 次/年、≤30k tokens/年；合计 ≤30% 调用（400）/≤34% token（300k）窗口；F 实测后复核；熔断可用 | dry-run（O-24-05）+ 审计 JSONL | `[未运行]` |
| LLM 引用 | 不幻觉 | `cited_fact_ids ⊆ StoryCard.event_ids` 100%；`Adjudicator` 拒绝非法/候选外；`StoryVoice` 输出 ≤280 字纯文本 | 单测 + 夹具 | `[未运行]` |
| LLM 回放 | 严格一致 | 同录制键回放 `NarrativeLog` 哈希一致；miss 按 `ReplayPolicy`；`source ∈ {Llm, Replay, Template, TestFallback}` | `LLM-T*`/回放测试 | `[未运行]` |
| LLM 安全 | 注入/隐私/合规 | 双 System 隔离测试；`render_style(user_text)` 不含格式契约；Key 不入档/日志/git；数据最小化；AI 文本标注；公开部署合规登记 | 安全测试 + 审校 | `[未运行]` |
| LLM 成本 | 远程年成本 | 基线 $0.007–$0.34/年 ×1.25–1.4 `[推算]`（价格 2026-12-17 `[待验证]`）；本地档 $0 API + 电费；不把价格写进录制键/`world_hash` | 成本核算 + `pricing.ron`（as_of） | `[推算]` |
| 童谣 | 模板/安全 | 槽位非空；引用存在事件；确定性变体；不进 `world_hash`；无规则读取；长度 10–40 字 | 单测 + 静态扫描 | `[未运行]` |
| 回放清单 | 依赖 I-06 | `HighlightReel` ≤6 段/≤600 tick；span 在卡事件内；可重建；回放定位稳定；焦点消亡降级；仅 14C | 原型 + `wb_headless` 校验 | `[未运行]` |

**P2 kill criteria（任一命中即停止/回退）**：① 任何幻觉引用被 `Adjudicator` 接受或 `cited_fact_ids ⊄ StoryCard.event_ids`；② 回放严格模式不一致或模型漂移导致录制不可用；③ dry-run 超预算（>20 次/年或 >30k tokens/年增量，或合计 >30% 调用/>34% token）；④ 注入/隐私/合规测试失败；⑤ 模板 fallback 不完整（关闭/无 Key/超时/熔断任一不降级）；⑥ I-06 未落地 → 删 C-09，不阻塞其他；⑦ 成本/延迟/质量导致玩家关闭或投诉 → 保持默认关或砍掉任务。

### 7.4 D-deep 立项前门槛（全部满足才允许原型，任一不满足即不立项）

1. **玩家价值证据**：派生展示已上线并有测试数据；≥2/3 测试者明确表示“传说/神话没有机械后果所以不在意”或等价证据 `[设计]`；否则先优化 D-lite，不进入 D-deep。
2. **R0 `[CONTRACT-CHANGE]` 通过**：16D/06 字段、新 `Fact`/`EventKind`、`world_hash` 覆盖、存档迁移、`file_hash`/`StateHash` 口径写清；12/23/24/21/08/06 owner 会签。
3. **原型**：16D 字段原型 + 存档体积（1024² ≤8 MiB，`GATE-11`）+ 旧档迁移金样 + 读档一致性 + 确定性/回放（`DetL1`，种子 135/136/3271）+ 平衡测试（`favor`/心情/经济不锁死、不漂移；无双重计数）。
4. **铁律 4**：若传说/预言进入 `Belief`/决策，必须 06 独立 `BeliefKind` + 显式规则 + 可关闭 + 单独评审；否则只做展示。
5. **内容/维护预算**：每项内容制作/本地化/审校/长期维护人周明确，不挤占主线内容量产与性能基线。
6. **降级/回滚**：新字段可关闭/回退；旧档可迁移；回放/联机不兼容时回退到 D-lite。

### 7.5 全局 kill（任一命中即停止并回退）

- 任何 `world_hash`/`DetL1`/回放/`StateHash` 失败；任何新 crate/新 `SystemId`/新存档段/新 16D 字段未走 R0 变更；任何 06 铁律 4 违反（决策读 `history.events`/传说进 `BeliefStore`）；任何 `Narrative` 进入 `world_hash`；任何 B-full 影响事件生成；任何 LLM 写世界/裁决/每 tick 调用；任何未经 owner 会签的 21/08/06 规则修改；任何把 `[估算]/[推算]` 写成实测/承诺。

---

## 8. 对主进程的裁决建议（可执行）

### 8.1 建议裁决措辞

> **I-05 采纳分阶段方案：A（P0，纯数据 StoryPattern + 模板 + 视角重写 + 因果树复用）立即做；B-lite（P1，只读派生 Director + 故事流 UI）在原型一通过后做；D-lite（P1–P2，派生展示的神话记错/多视角/神力解读/预言事后匹配/StoryReach/纪念日展示/童谣）做；C（P2，24 章内可选 LLM 说书人 `StoryVoice`，默认关）条件触发；B-full 驳回；D-deep（圣典/权威纪念日/末日仪式权威进度/声望/称号权威版/预言影响 AI）延后，逐项单独立项。不新增 crate、不新增 `SystemId`（`0x0095` 保留不动）、不新增存档段、不新增 16D 字段；R0 暂不需要 v0.4；14C 派生子块由 12 章确认（O-22-03）或读档重建；不新增 `NetMsg`；不修改 22/24/21/06/08 的 owner 字段；所有数字按 DR-04 带状态戳，原型迁移前按 DR-06 标 `[原型未迁移]`。I-05 登记状态改为 `adopted`（P0 立即；P1/P2 带触发条件与 go/no-go）。**

### 8.2 分期与交付物

- **P0（现在，随内容批与 22 章 R2）**：
  1. 内容：补齐 `story_patterns.ron` 12/12（含 `blood_feud`/`forbidden_love`）、`chronicles.ron` 27/27、`stories.ron` 12/12 及变体；扩到 24–30 条启用/50 总表（其余 `enabled=false`/离线/面板）；每条模式正/反/边界夹具；`validate()` 零错误；`ContentDiagnostic` 接入（I-03 P0/P1）。
  2. 视角：`perspective_templates.ron`（或并入 `stories.ron` 的 `tone` 字段）；`tone` 闭集 `{Neutral, Glorify, Vilify, Piety, Grief}`；`ObserverId → tone` 默认规则；高频模板多 tone，其余 fallback Neutral；统一 06/22 渲染入口；`cited_ids` 不变；`render_tone_varies_by_observer`/`render_cited_ids_unchanged`/`perspective_fallback_neutral` 测试。
  3. 因果树：消费 22 `cause_chain`/`ancestors` + I-06 TM-03 UI；不另建查询/视图；深度 ≤8、节点 ≤64、`QueryBudget`；图例区分主因/证据/先导（`22 §2.1`；`探索 §1 C-02`）。
  4. 22 章接口注记：§6.8 增“Director 只读消费 `StoryCard`”说明；`StoryCard` 可选派生字段（`tone`/`reach_q12`/`reel_id`）只放 14C；§8.5 与 24 对齐 `source` 四值（`22:1034-1040`）。
  5. 测试/登记：26 章登记 `T-HS-41…`（归 22 `T-HS-*` 族，不新造冲突前缀）；场景 `story_director_demo`/`legend_demo` 预留；27 章术语（Director/DirectorPick/PacePhase/LegendEntry/StoryReach/HighlightReel/Perspective/Tone/MemorialFestival/StoryVoice/LegendDistortion）。
  6. 成本：约 8–20 人日 `[估算]`；无新 crate/`SystemId`/存档段/16D。
- **P1（P0 原型通过后）**：
  1. 原型一：Director + StoryCard 十年故事回归（见 §8.4）；先纯函数/无头，后最小 UI。
  2. Director-lite：`director_pick` 纯函数 + `director.ron` + 故事流 UI 模型；`DirectorState` 会话/14C 派生；上限/冷却/静默/纯列表；故事流面板默认开、主动推送默认关；`director_*` 测试；视图 ≤1 ms；5,000 卡上限。
  3. D-lite：神话记错（`LegendEntry`/`legend_distortion.ron`/双版本 UI/水印）；`StoryReach`（14C 聚合、≤3 跳、每季抽样 ≤64 对）；神力神意解释模板 + `divine_sign` 模式（只消费 21 既有 `Fact`/`Favor`）；预言事后匹配（`prophecies.ron`，AI 不读）；纪念日展示（`festivals.ron` `origin: Memorial`，不改数值、不写 16D）。
  4. 11 章 UI：故事流/年度高光/订阅/静默/因果树/双栏视角/日历纪念日；只读；≤1 ms；AI 文本标注；≤3 次点击定位。
  5. 26 章：场景 `story_director_demo`/`legend_demo`；截图验收（故事流 + 因果树 + 双栏）；`T-HS-41…`/`T-DIR-*`/`T-LEG-*` 登记（或归 `T-HS-*` 族）。
  6. 13 章：可选观测指标 `director_picks_per_year`/`legend_entries`/`story_reach_bytes`（不占预算）；接纳 22 已提的 `sift_threads_added`/`sift_backlog`/`ledger_cold_bytes`（O-22-07，`22:1368`）。
  7. 12 章：确认 14C 子块（O-22-03）；若接受，登记 I-05 派生条目与上限；若拒绝，读档重建（≤100 ms `[设计初值]`）；`world_hash` 排除、`file_hash` 包含；`StateHash` 节奏不变（M-08-2）。
  8. 16 章：M8 下增加“故事流/导演只读”验收项；V2 用 S0–S4 回归“导演输出可复现”；不新增与 C6 冲突的 MUST（`16:30`、`16:44`、`16:64`）。
  9. 23 章：新内容文件走 Mod overlay（append/override/remove 闭集）；Director/派生权重可 Mod 但不得写世界；不新增 `NetMsg`；`NarrativeRecord` 按 M-08-4。
  10. 成本：约 10–30 人日 `[估算]`。
- **P2（条件触发）**：
  1. C：24 章 `StoryVoice` 任务（或 `StoryExtend` `style_id`）；默认关；模板 fallback；录制回放；`cited_fact_ids ⊆ StoryCard.event_ids`；预算/安全测试；O-24-03 类型登记 + `narrative-dry-run`；不新增 crate/`SystemId`。
  2. 童谣/谶语：`rhyme_templates.ron`；纯展示；不进 `world_hash`；无规则读取。
  3. `HighlightReel`：仅当 I-06 落地并给出回放 API；14C 派生清单（≤6 段/≤600 tick）；不做视频；I-06 不落地则删。
  4. D-deep：逐项 `[CONTRACT-CHANGE]` + 原型 + owner 会签；不打包。
  5. 成本：约 6–20 人日 `[估算]`（D-deep 另计，不排期）。

### 8.3 落点章与改动清单（只给主进程回填；子进程不改其他文件）

| 章 | 回填/改动（建议） | 依据/约束 |
|---|---|---|
| **22 宏观历史与涌现叙事**（owner） | P0：§6.8 增“Director 只读消费 `StoryCard`”接口说明；`StoryCard` 可选派生字段（`tone`/`reach_q12`/`reel_id`）只放 14C；§8.5 与 24 对齐 `source` 四值；O-22-12/O-22-14 内容补齐；O-22-06 `Prophesy` 等 `EventKind` 由 06/21 落枚举；O-22-13 5,000 卡上限/DSL 待实现；O-22-15 `ObserverView` 可见边界与 06/08/11/21 联调。P1：故事流/双栏/因果树消费；O-22-09 多跳传闻仍 P2；O-22-03 14C 由 12 确认。 | `22 §6.3/§6.8/§8.5/§10.1/§10.3`；R0 `SAVE-14/21/22`；`SHARED_CONTEXT.md:102` |
| **24 LLM 叙述层**（owner） | P2：`task_registry.ron` 增 `StoryVoice`（或 `StoryExtend` `style_id`）；`cited_fact_ids ⊆ StoryCard.event_ids`；模板 fallback；§6.2 任务表加一行；§6.5 调用量加一列；§8 接口表加 Director 只读消费；O-24-03 类型登记/段 21 侧车先决；O-24-05 dry-run；不新增 crate；不写世界/不裁决/不替代 22 Sifting。 | `24 §0/§2.3/§5/§6.2/§6.5/§7/§10.4`；M-08-4/5；`CONFLICT_ADJUDICATION.md:104-105` |
| **21 天气灾害与神话神力**（owner） | P1：C-10 只消费既有 `Favor`/`MiracleWitnessed`/`PowerUsed` + 模板 + `divine_sign` 模式，不改规则；C-03 用既有 `DoomOmen`/`Prophesy`（EventKind 由 06/21 落）；C-06 展示版不写 `FaithWorld`；C-11 展示版只读 `DoomRun`；C-13 派生版不改 21；任何权威版（纪念日/末日进度/圣典）需 16D `[CONTRACT-CHANGE]` + 21/08 owner 会签；不改 `Favor` 表/`DoomRun` 语义；不改 08 稳定度。 | `21 §5.2/§5.3/§5.5/§5.7`；R0 `SYS-006E/0091`、`SAVE-16D`；`R0-DEC-06` |
| **06 人类个体与家庭**（owner） | P0/P1：`BeliefStore`/`RUMOR` 不变；传说/童谣/知晓度是派生展示，不写 `BeliefStore`、不进决策（铁律 4）；`Prophesy` 若做 C-03，由 06 按 `#[non_exhaustive]` 追加 `EventKind` 并登记 `event_categories.ron`（O-22-06）；`NameRecord.titles` 权威扩展延后；`belief_ttl.ron`/1 跳 90/70/×0.6/下限 20 不变。 | `06 §5.1/§5.2/§5.6/§6.2/§6.3`；`22 §8.2`；铁律 4 |
| **08 文明经济与政权**（owner） | P0/P1：`Faith.tenets` 上限 4 不变；`festivals.ron` 扩 `origin: Memorial`（内容 schema 扩展需 08/21/20 会签 + `validate()`）；编年史模板新增由 08 §9.3 登记；首版纪念日不改市场/库存/稳定度；权威纪念日/圣典需 16D 变更 + 08/21 会签；`ChronicleEntry` 不重定义。 | `08 §4.2/§9.3`；`CONTENT_WORLD_LORE.md` §5.2/§5.3；R0 `SAVE-16` |
| **11 UI 与图标设计规范**（owner） | P1：故事流/年度高光/订阅/静默/纯列表/因果树（复用 I-06 TM-03）/双栏视角/日历纪念日/市井童谣栏；只读；UI 状态不进模拟；≤1 ms；`ui_label_llm_text`；≤3 次点击定位；字体按 11 章（像素 UI Fusion Pixel 12/24 px；长文本 Noto Sans SC 13/16 px 子集化）；截图验收。 | `11 §1/§3.1/§3.3`、`11:14`、`11:23`、`11:250-252`、`11:624`；R0 `BUD-VIEW` |
| **16 里程碑路线图**（owner） | P1：M8 下增加“故事流/导演只读”验收项；V2 长跑用 S0–S4 回归“导演输出可复现”；不新增与 C6（LLM 可选后置）冲突的 MUST；V0b 前不铺开 B/D/C 全量。 | `16:30`、`16:44`、`16:58-64`；M-08-1 |
| **26 Demo 与验证用例集**（owner） | P0/P1：登记 `T-HS-41…`（或 `T-DIR-*`/`T-LEG-*`，不新造冲突前缀）；场景 `story_director_demo`/`legend_demo`（`wb_headless scenario`）；截图用例（故事流 + 因果树 + 双栏）；V0–V4 映射按 M-08-1；`LLM-T*` 归 24；`S-01…S-05` 不改。 | `26:31`、`26:122`、`26:124`、`26:253`、`26:255`；`DEMO_VALIDATION_PLAN.md` §0.2 |
| **27 术语与决策索引**（owner） | P0/P1：术语 `Director`/`DirectorPick`/`PacePhase`/`LegendEntry`/`StoryReach`/`HighlightReel`/`Perspective`/`Tone`/`MemorialFestival`/`StoryVoice`/`LegendDistortion`/`Prophesy`/`ProphecyFulfilled`/`ProphecyFailed`；决策记录 I-05 A/B-lite/D-lite 采纳、B-full 驳回、C 条件延后、D-deep 延后、不新增 crate/`SystemId`/存档段、R0 暂不 v0.4。 | `27`；`TERMINOLOGY_GLOSSARY.md` |
| **12 确定性存档与重放**（owner） | P1：确认 14C 子块（O-22-03）；若接受，登记 `LegendEntry`/`StoryReach`/`DirectorState`/`HighlightReel` 派生条目与上限；若拒绝，读档重建；不新增段号；`world_hash` 排除、`file_hash` 包含；`StateHash` 节奏不变（M-08-2）；回放/联机测试 `net_two_instance_equal` 扩展。 | R0 `SAVE-14/21/22`、`GATE-06/11/15`；`SHARED_CONTEXT.md:102` |
| **13 性能工程与基准**（owner） | P1：可选观测指标 `director_picks_per_year`/`legend_entries`/`story_reach_bytes`（不占预算）；接纳 22 的 `sift_threads_added`/`sift_backlog`/`ledger_cold_bytes`（O-22-07）；新增基准 `bench_sift_incremental`/`bench_story_director`（提案）；不新增模拟阶段预算；Director 在 `BUD-VIEW`/离线。 | `22 §9.3`、`§9.5`；R0 `C-04/BUD-EVT/BUD-VIEW`；O-22-07 |
| **20 内容数据**（owner） | P0/P1：新 RON 文件（`perspective_templates`/`legend_distortion`/`director`/`prophecies`/`rhyme_templates`；`festivals.ron` 扩展）进 `wb_data` 加载校验与 `ContentDiagnostic`；`story_patterns.ron` 扩到 24–30 启用/50 总表；内容制作人日登记；不改 `CreatureDef`/规则 DSL 主线。 | I-03 P0/P1；`CONFLICT_ADJUDICATION.md:84`；`20` |
| **23 多人联机与 Mod**（owner） | P1：新内容文件支持 Mod overlay（append/override/remove 闭集）；Director/派生权重可 Mod 但不得写世界；不新增 `NetMsg`；主机按 M-08-4 广播 `NarrativeRecord`；联机验收只断言 `world_hash`/`StateHash` 一致。 | `24 §8`；`23 §2.5/§2.8/§5.1`；M-08-4 |
| **02 技术栈与架构**（owner） | 注记：不新增 crate；`wb_narrative` 仍可选 L3 crate；`wb_script` 保留不建；Director 纯函数放只读派生模块/`wb_api` 纯类型；`wb_sim` 不依赖 `wb_narrative`；新公共类型按 02 登记簿追加（实现时）。 | D-03/D-09；R0 `CRATE-*`；I-01 |
| **14 测试与验证**（owner） | P0/P1：`T-HS-41…`/`T-DIR-*`/`T-LEG-*` 归 T0–T9 层；确定性门禁（种子 135/136/3271）；`world_hash` 不变/回放/双实例；截图回归；DR-06 原型迁移门；不新起编号家族。 | `22 §11`；`26`；DR-06 |

> 附注：`01-需求与约束` 的 X8 仍维持“LLM/Mod/联机 SHOULD/可选”（T-30），I-05 不把 C 写成 MUST；`17-参考资料` 可补 SOURCES.md 条目（可选）；`10/25` 仅需在 UI 故事流/文本显示上引用 11 章字体与截图规范，不改渲染管线；`I-06` 时间机器负责回放/时间轴/TM-03，I-05 只消费；`I-04` 多尺度与 I-05 无直接接口，若故事流在缩放远景显示需遵循 I-04/10 章 LOD（不影响模拟）。

### 8.4 原型/实验计划（产出写 `experiment.md`，未迁移前不得写成蓝图承诺）

**原型一（P0，优先）：`Director + StoryCard` 十年故事回归**

- **形态**：Rust 小 crate 或 `wb_headless scenario` 雏形；输入 = 确定性事件流（合成生成器：10 年=4,000 tick、约 12,000 条 `HistoryEvent`，含 12 条模式命中序列与噪声；可选接入 `prototype/sim-core` 或已有 demo 事件导出）；加载 `story_patterns.ron`（12 → 24/30/50 对比）+ `stories.ron` + `director.ron`。
- **流程**：按事件升序跑增量 `SiftEngine` → `StoryThread`/`StoryCard` → `director_pick` 每 100 tick/每次新卡 → 输出 `metrics.json`（SIFT 耗时分布、每 tick 新卡数、每年 top-10、Director 选取列表、`sift_backlog`、内存峰值、确定性哈希）；输出 `stories_top10_seed3271.md`（人工可读 10 张卡）；`experiment.md` 含基线对比（只有 SIFT 无 Director vs 有 Director 的选取列表）。
- **指标与验收**：见 §7.1；另加 `director_readonly_worldhash_unchanged`/`director_deterministic_replay`/`director_no_duplicate_within_cooldown`/`director_respects_cap`/`director_ignores_camera`；记录主机/构建/`data_hash`/种子（135/136/3271）；计时用 `std::time::Instant` 仅基准，不进模拟逻辑。
- **交付**：`metrics.json`、`stories_top10_seed3271.md`、`experiment.md`；DR-06 迁移门（fixture+test+差异说明或 `[原型未迁移]`）。

**原型二（P1）：`RUMOR / 信仰 / 神话` 派生演化**

- **形态**：在 06 `BeliefStore`/`RUMOR` 与 21 `FAITH`/`Favor` 简化模型上跑 10 年：2,000 具名、12 信仰、12 条故事模式、1,000 条 `importance≥40` 事件；开启 C-04 失真派生、C-12 `StoryReach`、C-06 纪念日展示；输出 `metrics.json`/`experiment.md`。
- **指标**：`BeliefStore` 有界 ≤16/人；1 跳 90/70；每跳 ×0.6、下限 20；多跳（派生）≤3；TTL 生效；失真率可调/确定性/事实账本零改动；纪念日周年触发/每文化信仰 ≤4/无撞槽/不改 favor；性能 `RUMOR` 周期 10 摊销 ≤0.02 ms/tick `[推算]`；回放同 seed+事件流两次运行 `BeliefStore`/`StoryReach`/`MemorialFestival` 哈希一致；决策隔离静态扫描 `legend_no_rule_read` 0 命中；`legend_never_in_world_hash`/`legend_fact_immutable`。

**原型三（P2，可选）：`wb_app --screenshot` 故事流界面验收**

- **形态**：在 `wb_app` 既有截图测试上增加“故事流 + 因果树 + 双栏视角”截图；输入固定 `metrics.json` 的 top-5 故事；断言：中文不溢出、AI 文本标注可见（若开）、因果树节点 ≤64、静默按钮可用、截图前后 `world_hash` 不变；人工 rubric：可读、重点突出、无信息过载。

**专题实验（按需）**

- **E-D5（12 vs 24 vs 30 vs 50）**：原型一对比每年可读故事数、rubric、SIFT 摊销/峰值、`sift_backlog`、内容人日；找边际拐点。
- **E-D8（模板 vs LLM 多视角）**：同一事件 6 种 tone 模板，2 人盲评可读性/区分度 ≥7/10；不过则缩小 tone 或 LLM 仅可选。
- **E-D14（公式 vs Director 加权）**：原型一对比“改 salience 公式 vs Director 加权”的排序差异与 top-10 质量；无显著收益则维持公式。
- **E-D7（纪念日数值）**：仅当权威版提议时，原型二测 favor/Thought 增量漂移、存档体积、平衡。
- **E-D1（SystemId）**：原型一证明纯函数 + 视图线程/派生层满足 5,000 卡/回放/≤1 ms；R0 owner 确认无需号。
- **E-D9（回放清单）**：仅当 I-06 verdict 通过并给 API 时，1 张卡 3 段清单 + `wb_headless` 校验。

### 8.5 若采纳后的同步动作（供主进程，不由子进程执行）

1. 写 `synthesis/ideas/I-05-living-world-director/verdict.md`；把 `workspace/state/ideas.json` 的 I-05 状态改为 `adopted`（P0 立即；P1/P2 带触发条件）；在 `synthesis/ideas/IDEAS_REGISTRY.md` 补 I-04/I-05/I-06 行（当前只有 I-01…I-03，`IDEAS_REGISTRY.md:5-7`），I-05 状态 `adopted`（P0 立即；P1/P2 条件）。
2. 在 `CONFLICT_ADJUDICATION.md` §E 记录 I-05 裁决；在 `SHARED_CONTEXT.md` §5 增加摘要；在 `INBOX.md` 通知 22/24/21/06/08/11/12/13/14/16/20/23/26/27 章 owner（含“不新增 crate/`SystemId`/存档段；R0 暂不 v0.4；14C 由 12 确认；Director 故事流面板默认开/主动推送默认关；C 默认关、优先独立任务；D-deep 延后”）。
3. 让 R1/R2 章节 owner 按 §8.3 回填；R1 任务书 22/24/21/06/08/11/16/26/27 章增补 I-05 结论与 go/no-go；13/12/14/20/23 章增补观测指标/14C/测试/内容文件/Mod 约束。
4. 把 §8.4 的原型一/二/三登记为 `experiment.md` 候选（P0 原型一优先；P1 原型二；P2 原型三）；不阻塞 P0 内容补齐。
5. 在 13/22/26 登记 go/no-go 指标与 kill criteria；在 27 章登记术语与决策记录；在 15 章若需可记一条教训（“展示层不得反向写模拟；权威文化状态须单独立项”）。
6. 若主进程决定改走 R0 v0.4（例如批准 D-1 系统号或 D-deep 16D 字段），须按 `CONTRACTS-R0.md:820-834` 的 `[CONTRACT-CHANGE]` 流程并 12/23/24/21/08/06 owner 会签；本辩论建议当前不启动。

### 8.6 对主进程的提醒（发现的不一致/待办）

- `synthesis/ideas/IDEAS_REGISTRY.md` 只有 I-01…I-03（`:5-7`），而 `workspace/state/ideas.json` 已有 I-01…I-06（`:1-60`）；建议补齐登记表并统一状态字段。
- 探索报告引用 R0 v0.3/部分旧行号（如 `22-…md:655-885`）；本辩论已按 R0 v0.3.1 与 R1 初融稿现行行号核对（如 `22 §6` 为 `22:655-888`、`24 §6` 为 `24:675-780`、`21 §5.3` 为 `21:877-905`、`06 §6.2` 为 `06:1009-1020`）；若后续 R2 改动行号，以 R0/各章最新为准。
- 22 章 O-22-03（14C 子块）、O-22-06（`Prophesy` 等 EventKind）、O-22-07（指标/基准）、O-22-09（多跳传闻 P2）、O-22-12/O-22-14（内容补齐）、O-22-13（5,000 卡/DSL 细节）与 24 章 O-24-03（段 21 侧车/类型登记）、O-24-05（dry-run）都是 I-05 P0/P1/P2 的前置或并行项；建议主进程在 R2 一并收口。
- `ext-research-llm-narrative-local.md` 的价格表（`:261-296`）为 2026-12-17 抓取、`[待验证]`；若 P2 启动，需按当时价格更新 `pricing.ron`（as_of），不要把旧价格写进录制键/`world_hash`。

---

## 9. 反对意见保留（即使采纳也保留，供重访）

> 以下为反方最强论点的保留清单；采纳不等于这些担忧消失，而是“用分期、默认关、只读派生、kill criteria 控制风险”。每条附“什么会改变我们/重访触发”。

1. **I-05 可能是“80% 内容/UX、20% 架构”，不是架构级增量**：22/24/21/06/08 已覆盖大部分能力；I-05 的多数概念是数据/模板/派生视图。若内容团队带宽被 300–600 物种/20k–50k 规则占用，P0 可能延期或质量不足。**重访触发**：内容制作超 20 人日 `[设计初值]` 或 12/12 基线未补齐 → 砍到只做 12/12 + 视角模板 + 因果树复用。
2. **Director 的注意力垄断/隐性脚本**：即使只读，排序也会改变玩家看到什么；玩家可能追 picks 而非探索；节奏档可能被感知为“编剧”。**重访触发**：>30% 用户关掉故事流、5 人测试 rubric <7/10、或出现“像看剧本”的反馈 → 默认关/纯列表模式/砍掉节奏档。
3. **确定性/回放/相机耦合**：Director 读选中/相机若被误写入模拟或 14C 持久化，会破坏“UI 不进模拟”与 C-03；各端 Mod/可见集差异导致故事流不一致。**重访触发**：`director_ignores_camera`/`director_readonly_worldhash_unchanged` 失败；联机/回放测试失败 → 立即回退。
4. **14C/存档体积与重建**：5,000 卡 + 5,000 传说 + `StoryReach` + `HighlightReel` + `SiftState` 叠加可能把 1024² 存档推向 `GATE-11` 8 MiB（22 §9.2 冷段 5.8–11.5 MiB `【推算】` 已超）；O-22-03 未决；重建时间未测。**重访触发**：存档超 `GATE-11` 80% 或重建 >100 ms `[设计初值]` → 砍非必要派生/读档重建。
5. **`STORY_SIFT` 热路径预算**：30–50 条模式可能 0.03–0.12 ms/tick、突发 0.2–0.8 ms `[推算]`，超 `STORY_SIFT` 子分配 ≤0.01–0.05 ms/tick 与 `BUD-EVT` 峰值 0.15 ms。**重访触发**：原型一 24 条超 ≤0.05 ms/tick 或 `sift_backlog` 无法归零 → 降到 ≤16 条启用/离线重算/砍扩展。
6. **D-deep 的权威状态成本与 owner 重叠**：圣典/纪念日/末日仪式/声望/称号/预言读 AI/传说进 `Belief` 都要 16D/06 字段 + `world_hash` + 迁移 + 平衡 + 21/08/06 会签；与 `FaithWorld`/`Faith.tenets`/`DoomRun`/`RelicInstance`/`NameRecord.titles` 重叠/双重计数；06 铁律 4。**重访触发**：派生展示玩家价值证据不足 → 不做；若做，必须逐项 `[CONTRACT-CHANGE]` + 原型 + 会签 + 存档/迁移/确定性/平衡测试。
7. **内容模板成本/同质化/本地化**：12 个 RON 文件、60–120 测试、6 tone 变体、每条模式夹具、长期维护；CK3 “故事引擎不转时行动僵硬”；“换皮模式”边际递减。**重访触发**：E-D5 显示 24 条后边际收益 <10% `[设计]` 或内容人日超预算 → 停在 24 条/合并文件/砍 tone。
8. **LLM 成本/安全/质量/默认关**：价格 `[待验证]`、F 未知、`narrative-dry-run` 未跑、O-24-03 未决；模型漂移/幻觉/注入/隐私/合规/AI 标注；默认关多数玩家看不到。**重访触发**：dry-run 超预算、回放不一致、注入/合规失败、24 章主干未落地 → 保持默认关或不做；不把 C 当卖点。
9. **外部证据弱、玩家价值未证**：所有外部来源是百科二手摘要（2026-12-17）；L4D 一手 PDF 未取得、James Ryan 未取得、Versu 404；无玩家留存/理解/分享数据；探索数字是 `[推算]/[估算]/[设计初值]`。**重访触发**：原型/玩家测试不达标 → 砍相应部分；不把探索数字写成蓝图承诺。
10. **范围蔓延与资源竞争**：14 概念 + 12 RON + 3–5 UI + 60–120 测试；V0b 未关、内容量产、I-06/I-04/I-03/R2 都在抢 32 槽位；I-01/I-02/I-03 教训是先内容/数据、后可选运行时/平台。**重访触发**：排期冲突/资源不足 → 只做 P0，P1/P2 全部延后。
11. **产品/伦理/本地化**：传说“记错”可能误导新玩家；“AI 生成文本”需标注；文化/宗教文本需审校、避免现实指涉；多语言/无障碍成本。**重访触发**：新手困惑率 >30%、投诉/审核风险 → 默认关/词表审校/只做 zh-CN。
12. **C-09 依赖 I-06**：I-06 目前只有 exploration，尚未 verdict/原型；若 I-06 延后或砍掉，C-09 应删，不要拖住 P1。**重访触发**：I-06 verdict 出来再评估；不做视频/编码器。

---

## 10. 证据锚点索引（精选）与局限声明

### 10.1 本项目锚点

| 锚点 | 用途 |
|---|---|
| `synthesis/ideas/I-05-living-world-director/exploration.md` §0–§6、附录 A/B/C | 14 概念、路线、成本/原型计划、14 辩题、外部案例（本辩论的事实清单） |
| `web_refs/idea-05/SOURCES.md` §1–§12 | L4D/RimWorld/DF/Wildermyth/CK3/Façade/Interactive storytelling/Emergent narrative/Bad North/失败抓取/证据等级（均 `[网页摘要 2026-12-17]`，`[待验证]`） |
| `CONTRACTS-R0.md` v0.3.1：`C-02/STAGE`（`:175-187`）、`SYS-0084/0089/008F/006E/0091/0085/008A`（`:251-264`）、保留区（`:270`）、`SAVE-14/16/21/22`（`:610-618`）、`BUD-EVT`（`:705`）、`BUD-VIEW`（`:708`）、`GATE-11/14/15`（`:755-759`）、变更流程（`:820-834`） | 8 阶段、SystemId、存档段、预算、门禁、变更流程 |
| `SHARED_CONTEXT.md` §0（`:9`）、`:14`（卖点）、`:84`（M-01 内容规模）、§11 M-08（`:99-109`，M-08-2 `:102`、M-08-4 `:104`、M-08-5 `:105`）、§12 M-09（`:110-145`，T-17 `:129`、T-26 `:138`、T-30 `:142`）、§13 M-10（`:147-152`）、§14 M-11（`:154-166`） | 原则、卖点、内容规模、哈希节奏、NarrativeCmd、effects_enabled、可选层级、多尺度边界 |
| `CONFLICT_ADJUDICATION.md` §A–§D（`:5-72`；DR-04 `:48`、DR-06 `:50`、DR-07 `:51`、C-04 `:59`、D-02 `:64`、D-03 `:65`、D-04 `:66`、D-09 `:71`、D-10 `:72`）、§E（`:74-84`）、§F（`:86-116`；F-03 `:92`、F-04 `:93`、F-05 `:94`、F-10 `:99`） | 确定性、内核/crate、脚本五约束、I-01/I-02/I-03 裁决、R0 裁决 |
| 草案 `22-宏观历史与涌现叙事.md`：§0（`:5-33`）、§4（`:498-585`）、§6（`:655-888`）、§6.3（`:685-741`）、§6.4（`:742-787`）、§6.5（`:788-823`）、§6.6（`:824-842`）、§6.7（`:843-866`）、§6.8（`:867-873`）、§6.9（`:874-888`）、§8.5（`:1034-1040`）、§8.6（`:1041-1049`）、§9.1–9.6（`:1054-1122`）、§10.1/10.3/10.5（`:1125-1187`）、§11.2–11.3（`:1204-1262`）、O-22-03/06/07/09/12/13/14/15（`:1364-1376`） | EventLog/编年史/ObserverView/Story Sifting/模板/LLM 边界/14C/预算/测试/开放问题 |
| 草案 `24-LLM叙述层可选架构.md`：§0（`:5-15`）、§1（`:16-66`）、§2.1–2.3（`:69-410`）、§4（`:541-602`）、§5（`:603-674`）、§6.1–6.7（`:675-780`）、§7（`:781-804`）、§8（`:805-821`）、§10.4（`:900-911`）、§14（`:996-1012`） | LLM 三层/任务/录制回放/预算/安全/不做什么/开放问题（O-24-03 `:122`/`:496`、O-24-05 `:747`） |
| 草案 `21-天气灾害与神话神力.md`：§5.1（`:792-800`）、§5.2（`:801-876`）、§5.3（`:877-905`）、§5.4–5.7（`:906-945`）、§5.8（`:946-949`） | FaithWorld/Favor/自动奇迹/神话/遗迹/末日/测试 |
| 草案 `06-人类个体与家庭.md`：§5.1（`:850-875`）、§5.2（`:876-900`）、§5.6（`:979-991`）、§6.2（`:1009-1020`）、§6.3（`:1021-1029`） | EventKind/Belief/铁律 4/BeliefStore 有界/TTL/1 跳/多跳 |
| 草案 `08-文明经济与政权.md`：§4.2（`:529-554`）、§9.3（`:1019-1046`） | Faith/tenets/FaithState/编年史/裁剪/Story Sifting 预留/LLM 外挂 |
| 草案 `11-UI与图标设计规范.md`：§1（`:14`）、§3.1（`:223-265`）、§3.3（`:250-252`）、字体（`:624`） | 只读窗口/≤3 次点击/事件跳转/时间线/双栏/字体 |
| 草案 `16-里程碑路线图.md`：M8（`:30`）、C6（`:44`）、V0–V4（`:58-64`）；`26-Demo与逻辑验证用例集.md`：V2（`:31`）、测试族（`:113-126`）、22/24（`:253-255`） | 里程碑/验收/测试编号/LLM 可选 |
| `ext-research-llm-narrative-local.md` §4.1–§4.4（`:261-310`） | 价格表（2026-12-17，`[待验证]`）、年成本 `[推算]`、速率/超时/重试/熔断、隐私/合规 |
| `I-01 verdict.md`（`:9-18`）、`I-02 debate.md`/`I-03 debate.md`、`I-06 exploration.md` §0/TM-03 | I-01 B adopted/C-lite deferred；I-02 B0；I-03 B 分阶段；I-06 时间轴/TM-03/C-lite 边界 |
| `workspace/state/ideas.json:45-50`、`synthesis/ideas/IDEAS_REGISTRY.md:5-7`、`synthesis/ideas/README.md:7-13` | I-05 登记/流程/原则 |

### 10.2 外部锚点（均为 2026-12-17 抓取，`web_refs/idea-05/SOURCES.md`）

- L4D/AI Director（Wikipedia，`[网页摘要 2026-12-17]`；一手 PDF 被拦，`[待验证]`）：动态处境→敌人/物品投放→张力/每局不同；VFX/动态音乐/角色交流；Valve 称 procedural narrative（`SOURCES.md` §1）。
- RimWorld/AI Storyteller（Wikipedia）：story generator；storyteller 分析处境选择“最有叙事价值”的事件；Cassandra/Phoebe/Randy（`SOURCES.md` §2）。
- DF/Legends（Wikipedia + `ext-research-worldsim-projects.md:209-232`）：世界生成→程序化历史→Legends 可查人物/遗址/地区/文明、可导出 XML；Wikipedia 未单列 myths（`SOURCES.md` §3）。
- Wildermyth（Wikipedia）：手工+程序混合；战斗与个性/关系生成漫画分镜（`SOURCES.md` §4）。
- CK3（Wikipedia）：Event Packs、特质/压力、王朝/Renown、legends 建立合法性；GameSpot 评 “procedural narratives” 但“故事引擎不转时行动僵硬”（`SOURCES.md` §5）。
- Façade（Wikipedia）：drama manager + A Behaviour Language；安排故事事件并引导张力/结局；三种结局（`SOURCES.md` §6）。
- Interactive storytelling（Wikipedia）：drama manager 是三大组件之一；选择/排序 story beats、跟踪变量、修补矛盾；系统列表与文献（`SOURCES.md` §7）。
- Emergent narrative（Wikipedia 重定向到 Nonlinear gameplay）：无独立定义；本项目定义沿用专题 16“事件史 + 事后筛选 + 模板/LLM 只读扩写”（`SOURCES.md` §8；`探索 附录 A` 第 8 条）。
- Bad North（Wikipedia）：无 emergent narrative 描述，负结果（`SOURCES.md` §10）。
- 未取得：James Ryan 站点 TLS 失败、Versu 404、arXiv 无输出、Booth L4D PDF HTTP 400（`SOURCES.md` §11）。

### 10.3 局限声明

1. 本辩论**未运行任何原型**；§3/§6/§7 的所有耗时/成本/容量/阈值均为 `[推算]/[估算]/[设计初值]` 或引用探索报告/蓝图的 `【推算】/【设计估算】/【设计冻结】`，不是实测；必须由原型一/二/三与 `wb_headless bench` 实测，不得把本辩论数字当验收阈值。
2. 外部案例仅取得百科级二手摘要（2026-12-17）；L4D AI Director 一手 PDF、James Ryan Story Sifting 论文、Versu 条目均未取得原文，标 `[待验证]`；不依据它们做实现细节断言（DR-07）。
3. 本辩论不修改任何蓝图正文与 R0 契约；§8.3 所列“落点/改动”均为对 22/24/21/06/08/11/12/13/14/16/20/23/26/27 章 owner 的**建议**，需主进程裁决与各章 R2 采纳；涉及新字段/新 `SystemId`/新存档子块/新 crate 的，一律走 `CONTRACTS-R0.md:820-834` 的 `[CONTRACT-CHANGE]`；本辩论建议当前**不启动 R0 v0.4**。
4. 本辩论未展开“多语言本地化”“Mod 内容分发/版权”“公开部署审核”“LLM 供应商合规细节”；这些属 23/24 章与发行阶段事项（`探索 附录 C` 第 4 条）。
5. 本辩论未做玩家测试/盲评；§7 的 5 人测试、2 人盲评、困惑率阈值均为 `[设计初值]`，需 P1/P2 前执行。
6. 所有“推荐/驳回/延后”仅为本辩论子进程的建议，最终由主进程裁决（`verdict.md`）为准；I-05 的 `IDEAS_REGISTRY.md` 登记行与状态由主进程同步。

> 结语：本辩论记录只陈述论据与裁判建议，不替代主进程裁决。建议主进程据 §8.1 给出 `verdict.md`，按 §8.2/§8.3 分期回填，按 §7 登记 go/no-go 与 kill criteria，按 §8.4 先做原型一；`IDEAS_REGISTRY.md`/`ideas.json`/`CONFLICT_ADJUDICATION.md`/`SHARED_CONTEXT.md`/`INBOX.md` 的同步由主进程执行。子进程不修改其他文件。

