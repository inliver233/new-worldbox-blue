# I-05 探索报告：「活世界导演」——涌现叙事的编排、神话/宗教/传说的自动生成与观察者体验

> - 议题：I-05（天马行空实验室）| 阶段：exploration | 日期：2026-12-17
> - 范围：在现行蓝图 22（宏观历史与涌现叙事）、24（LLM 叙述层可选架构）、21（天气灾害与神话神力）、06（人类个体与家庭）、08（文明经济与政权）及 `CONTRACTS-R0.md` v0.3 之上，探索「让世界不仅会模拟、还会讲故事」的增量设计：导演（Director）调度层、神话/信仰/传说的文化内生演化、观察者视角与体验、可选 LLM 说书人边界；给出 A/B/C/D 备选路线、≥10 个概念卡、整合与变更提案、性能/成本推算、原型验证计划、风险与辩论题。
> - 资料：项目内部锚点写 `文件:行号`（`CONTRACTS-R0.md` 按表行 `〔R0:…〕` 引用）；网页来源见 `web_refs/idea-05/SOURCES.md`（WebFetch 只读抓取，2026-12-17；百科级二手来源，标 `[网页摘要 2026-12-17]`）；未核实处标 `[待验证]`；推断与估算分别标 `[推断]`/`[推算]`/`[估算]`/`[设计初值]`。
> - 术语：逻辑刻 tick、事实 Fact、叙事 Narrative、提案 Proposal、故事卡 StoryCard、故事线程 StoryThread、观察者投影 ObserverView、编年史 Chronicle、信仰 Faith、神恩 Favor、末日 Doom、传闻 Rumor/Belief（见 `synthesis/TERMINOLOGY_GLOSSARY.md`）。
> - 约束声明：本报告**不修改任何 R0 契约**；凡涉及新 `SystemId`/新阶段/新字段/新存档子块的建议，一律按 `CONTRACTS-R0.md:820-834` 的 `[CONTRACT-CHANGE]` 流程以“提议”形式给出，不写成既成事实。

---

## 0. 结论速览（先给判断，后文给证据）

### 0.1 一句话判断

现行蓝图已经让世界**会记账、会筛选、会写模板句**：22 章有 append-only 事实账本 `EventLog`、五级编年史、观察者投影、`StoryPattern → StoryThread → StoryCard` 自建 Story Sifting（`从零开始…/22-宏观历史与涌现叙事.md:7`、`:655-885`），24 章有受控可选 LLM 叙述层 `wb_narrative`（`从零开始…/24-LLM叙述层可选架构.md:7-13`、`:80-118`），21 章有 `Favor` 驱动的自动奇迹/天谴与末日脚本（`从零开始…/21-天气灾害与神话神力.md:877-944`）。因此 I-05 的增量**不是再造一个叙事引擎**，而是补上“从历史到体验”的三块缺口：

1. **编排缺口**：22 章的 `StoryCard` 是“按 salience 排序的列表”，没有“此刻该让观察者看到什么、按什么节奏看、哪些先埋线后揭晓”。这是 **Director（导演层）** 的位置——一个**只读、派生、可重建、绝不写世界**的呈现调度器。
2. **文化内生缺口**：`StoryPattern` 目前主要是“外部作者写好的 12 条模式”，而“文明自己造神话、记错历史、把灾难写进教义、把英雄诞辰定为节日、把谣传越传越歪”还没有数据形态。这部分应尽量落在 `story_patterns.ron` / `chronicles.ron` / `festivals.ron` / `Belief` 等**既有载体**上，少量新内容字段按变更流程申请。
3. **观察者体验缺口**：同一事件对“世界事实 / 官方史 / 民间口传 / 敌国叙事 / 信徒叙事 / 当事人所知”应是不同文本与不同可见集。06 章已有 `Belief`/`ObserverView` 的 1 跳投影与“读取时按观察者重写”（`06-人类个体与家庭.md:876-899`、`:1009-1026`），22 章有 `ObserverView`（`22-…md:498-584`），但“多文化/多信仰视角的叙事重写”还停留在结构层、缺可用的内容与呈现规格。

### 0.2 四条路线（A/B/C/D）

| 路线 | 内容 | 与现行蓝图的关系 | 成本量级 `[估算]` | 主要风险 | 建议 |
|---|---|---|---|---|---|
| **A 纯数据 StoryPattern + 模板呈现** | 把“故事”继续做成数据：`story_patterns.ron` 扩到 30–50 条、`chronicles.ron`/`stories.ron` 模板扩充、`ObserverView` 视角模板、可选的“纪念日”内容 | 完全落在 22 章 §6/§7 与 `CONTENT_WORLD_LORE` §5.3/§5.4 既有 schema；**零 R0 改动** | 1–2 人周内容 + 模板/夹具；运行期摊销 ≤ 22 章既有 SIFT 预算（≤0.01–0.05 ms/tick）`[推算]` | 内容量不足则“没故事”；模板同质化 | **值得做（P0，立即）** |
| **B 加「导演」调度层（Director）** | 在 A 之上加只读的“呈现导演”：节奏（张弛/静默期/高潮）、悬念（埋线—揭晓—回收）、聚焦（给哪位观察者/哪个聚落/哪条线）、镜头-事件选择（高光片段、聚焦镜头建议而不控制模拟） | 不改 8 阶段、无新 `SystemId` 亦可（纯视图/14C 派生，见 §2.3）；若需周期扫描再按 R0 变更流程申请 `0x0095 DIRECTOR`（保留区，仅视图类） | 首版只读排序 + 配置：1–2 人周原型；零模拟预算，只占视图/UI 预算（≤1 ms）`[估算]` | 变成“剧情脚本”破坏涌现；通知疲劳；与相机/UI 耦合 | **值得做（B-lite，P1）**；B-full（影响模拟的节奏调控）**驳回** |
| **C LLM 戏剧化改写（受控、可回放、可选）** | 在 24 章 `wb_narrative` 内新增/启用“说书人”岗位：史诗、碑文、史官口吻、编年史摘要增强；只读 `StoryCard`/`HistoryEvent`，产出进段 21，录制回放，模板 fallback | 完全在 24 章既有三层（Fact/Narrative/Proposal）、`effects_enabled=false`、`NarrativeCmd` 展示性变体、默认关、D11 回放框架内 | 24 章既有估算：≈82 次/年、≈72k tokens/年（F=200），占 400 次/300k tokens 预算 20–25%；远程 API 年成本 ≈$0.007–$0.34 `[推算]`（`ext-research-llm-narrative-local.md:284-296`） | 幻觉、模型漂移、成本失控、延迟、AI 文本污染历史 | **可选项按 24 章既定路线做（P2，默认关）**；不做“LLM 当导演” |
| **D 文化内生的神话/信仰演化的深度模拟** | D-lite：纪念日、教义/圣典化、神话记错、多视角叙事、预言→应验闭环、传闻扭曲、传奇/圣遗物声望、童谣谶语——尽量由既有系统（21 `FAITH`/`DOOM`、06 `Belief`/`RUMOR`、08 `Culture`/`Chronicle`）承载；D-deep：新增权威字段（圣典条目、神话变体、声望等级、记忆失真）并让它们**参与模拟** | D-lite 可纯数据 + 派生（不改 R0 或仅内容字段）；D-deep 需新字段/新子块/可能新系统，须走 R0 变更并做预算/确定性原型 | D-lite 1–3 人周原型；D-deep 4–8 人周起 `[估算]`，且长期内容维护成本高 | 叙事“记错”与事实层冲突；新增状态膨胀存档/哈希；真实感与性能难两全 | **D-lite 值得做（P1–P2）；D-deep 延后（先原型 §4 验证）** |

### 0.3 推荐路线（一句话）

**以 A 为骨、B-lite 为眼、D-lite 为魂、C 为可选之声：**

- **现在做**：A（StoryPattern 12→30–50 + 模板 + 视角重写数据 + 测试夹具）；
- **紧接着做**：B-lite（Director 仅做只读派生排序/推送/节奏配置与“故事流”UI 模型，不写世界、不改 `world_hash`、不进 8 阶段；首版**不新增 `SystemId`**）；
- **并行做**：D-lite（纪念日挂 `festivals.ron` 扩展；神话记错/多视角用“派生的失真视图 + 模板”表达而不改事实；预言→应验用 `StoryPattern`；传闻扭曲复用 06 `Belief`/`RUMOR` 衰减规则并数据化失真模板）；
- **按 24 章既定路线保留**：C（`wb_narrative` 既有任务注册表内按需加“说书人”风格任务，默认关、`--no-llm`、录制回放、模板 fallback）；
- **延后/驳回**：Director 干预模拟事件概率或结果、LLM 充当 Director 或裁决者、每 tick LLM、`Narrative` 入 `world_hash`、把神话失真写回事实账本、D-deep 的权威新状态（圣典/声望/神话变体）——等 §4 原型与预算实测后再议。

### 0.4 为什么不是“全都要”或“都不要”

- 不做 A/B，22 章的 Story Sifting 只是“后台有故事、玩家看不到”——**价值浪费**；
- 做 B-full（让导演调节事件概率制造戏剧谷底/高潮），等于让“呈现层”反向写模拟：与 D-02 确定性、`world_hash` 不变量、联机锁步、涌现真实感全部冲突，且 22/21 已明确“事实由规则产生、叙事只读事件”——**驳回**；
- 做 C 全量（LLM 每事件扩写、LLM 决定剧情）已被 24 章与 R-MM 否决（`24-…md:900-910`）——**不做**；
- 做 D-deep 先行（先建圣典/神话权威状态/失真模拟）属于“先建平台后找需求”，违反 I-01/I-03 裁决教训与合理最优原则——**延后**，先用 §4 原型问“玩家是否真的需要/看得懂/值得这个预算”。

---

## 1. 奇思妙想概念（14 个）

> 统一约定：每条给「想法 / 为何酷 / 玩法价值 / 最小可行实现（MVI）/ 与 R0·22·24 接口 / 成本 / 风险 / 可测试性」。成本统一用相对单位：S（<0.5 人周）、M（0.5–2 人周）、L（2–5 人周）、XL（>5 人周）`[估算]`；所有数字均为设计推算，不是实测。

### C-01 世界导演（Director）：只推送「值得看的事件」

- **想法**：在 22 章 `StoryCard` 派生表之上加一个只读“导演”：它按 `salience`、新鲜度、因果闭合度、涉及主体的“主角度”、玩家当前观察对象与近期已推送内容，计算“此刻最有观看价值的 N 张故事卡”，并给出节奏档（铺垫/推进/高潮/回味/静默）。它只决定**展示什么、何时展示、以什么视角展示**，不创建事件、不修改事件、不掷骰决定世界。
- **为何酷**：DF/RimWorld 的“故事”是玩家自己考古出来的；L4D 的 Director 证明“节奏与强度”可以被系统调度（`[网页摘要 2026-12-17]`：dynamic system for game dramatics, pacing and difficulty；通过 VFX/动态音乐/角色台词调气氛）；RimWorld 的故事讲述者会“按当前局势挑最有叙事价值的事件”（`[网页摘要 2026-12-17]`）。我们把它做成**只读版本**：既不破坏涌现（不生成事件），又能让玩家“一抬头就看见好故事”。
- **玩法价值**：解决“沙盒看久了不知道看什么”；给“观察者模式/上帝旁观”一个天然的注意力入口；让新玩家 30 秒内遇见第一个故事；让老玩家按“人物/家族/国家/信仰”订阅故事线。
- **MVI**：在 14C `history_view` 派生区加 `DirectorState { seen_cards: BTreeSet<StoryCardId>, pinned_subjects, last_emit_tick, pace_phase }`（可重建、不入 `world_hash`）；纯函数 `director_pick(cards, state, observer_ctx, tick, seed) -> SmallVec<DirectorPick, 5>`；排序键 = `salience_q12` 加权 + 新鲜度衰减 + 主体相关度（玩家选中/最近查看）+ 去重冷却（同 `(pattern, subject)` 2000 tick 不重复，对齐 22 §5.3）+ 因果完整度（有 `cause_event_id` 且链可展开加分）；样式参数放 `director.ron`（内容，`validate()`）。
- **接口**：读 22 `StoryCard`/`EventLog`/`ObserverView`；读 11 的当前选中对象（只读）；写 14C 派生区或 UI 会话状态；不写 16D/16A；不调 24（可为 `StoryCard` 选 `text_source`）。
- **成本**：M（纯函数 + 视图模型 + 单测 + UI 卡片流接 11 章）；运行期零模拟预算（见 §3.3）。
- **风险**：① 与相机/选中对象耦合 → 必须在文档写明“Director 读视图上下文，但绝不把相机写进模拟”；② 推送过量 → 每 tick 最多 1 条、同屏 ≤5 条、可一键静默；③ 排序不公 → 权重全数据化，可被 Mod overlay 覆盖。
- **可测试性**：`director_readonly_worldhash_unchanged`（调用前后 `world_hash` 相等）；`director_deterministic_replay`（同种子同事件流 → 输出哈希一致）；`director_no_duplicate_within_cooldown`；`director_respects_cap`（≤5 条/次、≤1 条/tick）；`director_ignores_camera`（改动相机/选中不应改变模拟状态，仅改变展示顺序）。

### C-02 因果链可溯源叙事（Causality Explorer）

- **想法**：每张故事卡/每条编年史都带“为什么”按钮：从 `EventId` 沿 `cause_event_id`（主因链）与 `cause_ids`（全部证据）展开因果树；同一事件的“近因 / 远因 / 触发条件”分三栏呈现（如 `Drought → HarvestFailed → GreatFamine → Migrate → Death`，22 章 §2.1 已给典型链 `22-…md:270-278`）。UI 把“命运感”变成可点击的因果树，而不是一段不可追问的文本。
- **为何酷**：这是“每个生物/人都有自己的理由，可点开查一生”（`SHARED_CONTEXT.md:14`）从个体扩到文明级；“谁害了谁、为什么亡国”有据可查，天然生成“哦原来如此”的叙事快感；也为 LLM 提供严格的可引用事实（`cited_fact_ids`）。
- **玩法价值**：玩家能顺着因果链逆向行动（提前赈灾、阻断贸易、刺杀关键人物）——把“看故事”变成“干预故事的因”。
- **MVI**：不新增存储（`EventLog.children` 反向索引 + 06 `cause_ids` 已在 22 §2.1）；只加只读查询 `cause_tree(log, root, max_depth, budget)`（22 §2.1 已列 API 形状 `22-…md:282-284`）+ 11 章 UI 组件 `CausalityTreeView` + 模板 `story.cause.*`。限制深度 ≤8、单次 ≤64 节点、带 `QueryBudget`。
- **接口**：22 `cause_tree`/`ancestors`；06 `Event.cause_ids`/`parent_event_id`；08 `ChronicleEntry.parent_id`；11 面板；24 可选（`StoryExtend` 只读 `event_ids`，不得引用不在链上的 id）。
- **成本**：S–M（查询已设计，主要是 UI + 测试）。
- **风险**：① 因果稀疏（很多事件 `cause_event_id=None`）→ 用“相关先导事件”弱链接只做补充、明确标注非因果；② 树爆炸 → 深度/节点预算；③ 把相关性误画成因果 → 图例区分主因/证据/先导。
- **可测试性**：`cause_tree_no_cycle`、`cause_tree_depth_cap`、`cause_tree_dangling_cause_audit`（22 T-HS-04 已有）、`causality_ui_node_cap`。

### C-03 英雄/反派/王朝/预言自动生成（Prophecy→Fulfillment 闭环）

- **想法**：让“预言”成为正式事件与故事模式：`Prophesy`（06 事件）由先知/祭司/梦境/天象产生，内容含有**可检验的条件**（如“寒霜之年，白鹿现于北岭，则王冠易主”）；后续世界若真的发生对应事件，`StoryPattern` 匹配 `Prophesy → 对应事件`，生成“应验”故事卡；若未发生而超过窗口，生成“预言落空/误传”卡（可与 C-04 记错联动）。王朝/英雄/反派则由 22 章既有 12 模式（`rise_from_nothing`、`the_kinslayer`、`dynasty_turnover`、`hero_slays_dragon` 等 `22-…md:824-841`）加上“称号/头衔”（06 `NameRecord.titles` 只追加 `06-…md:982-991`）自然长出。
- **为何酷**：预言—应验是跨年尺度的“埋线—回收”，比单次事件更有戏剧弧线；玩家会记住“当年那个疯子说对了”。DF 的生成期历史与 legends 证明“历史事件集合 + 可查人物/遗址/神器”能产生大量可讲述的因果（`[网页摘要 2026-12-17]`；`ext-research-worldsim-projects.md:209-232`）；CK3 的 “legends” 用来建立王朝合法性（`[网页摘要 2026-12-17]`）。
- **玩法价值**：给长线玩家“追更”的理由；给玩家可干预的“预言对抗”（保护/破坏条件）；给信仰系统（21）一个低成本的行为理由（祭司发布预言 → 信徒践行/朝圣 → 事件发生或落空）。
- **MVI**：(a) 内容：`prophecies.ron`（预言语义/条件用闭集谓词枚举，如 `EventOccurs{kind, within_ticks, place?}`、`FactionSurvives{realm, years}`、`DeityFavorAtLeast{faith, value}`），不写自由脚本；(b) 匹配：一条 `prophecy_fulfilled` + 一条 `prophecy_failed` StoryPattern（`window_ticks` 取预言时效）；(c) 事实：`Prophesy` 已是非 P0 的 LifeEvent（06 §5.4 外），首版可由故事模式从“祭司/先知”行为生成；若需权威状态，则 `Prophesy` 写 `Fact`（走 06 `EventKind` 追加，06 已用 `#[non_exhaustive]` 建议 `22-…md:1015`）；(d) 是否让预言影响行为：**首版只做“事后匹配 + 展示”**；若要让信徒因预言而行动（如迁往圣地），只能通过 21 `FAITH` 的既有议案/`Favor` 路径，且作为独立变更评估。
- **接口**：06 `Event`/`LifeEvent`；21 `FAITH`/`DOOM`（`DoomOmen` 已有“预兆”事实，`21-…md:929-944`）；22 `StoryPattern`/`StoryCard`；24 只读；不新增 `SystemId`。
- **成本**：M（数据 + 2 条模式 + 匹配夹具；若要“预言影响行为”升 L–XL）。
- **风险**：① 预言太准=宿命论、破坏涌现 → 预言默认模糊/多解，落空率可调（内容参数）；② 预言条件若可被 AI 读取并“故意满足”，会变成隐式导演 → 首版禁止 AI 读预言做决策；③ 自由文本预言难以验证 → 全部条件枚举化，模板渲染。
- **可测试性**：`prophecy_fulfilled_positive/negative/boundary`（22 章要求每条模式都有正/反/边界夹具）；`prophecy_never_read_by_ai`（源码检索决策层不读预言表）；`prophecy_failed_after_window`。

### C-04 神话会「记错」（口传失真 vs 史实）

- **想法**：同一事件保留两条线：**事实**（`EventLog`，权威、入 `world_hash`）与**口传/记忆**（`Belief`/派生“传说条目”，可失真、可过期、不入 `world_hash`）。传说在传播/代际复制中按数据化规则失真：数字夸大（`dead × 1.5`、取整到“十/百/千”）、归因偏移（凶手/英雄换人）、神格化（凡人→半神→神祇）、细节丢失、时代错置（把两件事缝成一件）。UI 明确标注“民间传说（与史实不符）”，可点开对照“史实版本”。
- **为何酷**：这是“活世界”的灵魂——历史不是冷档案，而是会被误记、被美化、被利用的传说；DF 的 “myths”/Forgotten Beasts/神器与历史人物（`[网页摘要 2026-12-17]`）说明玩家爱的是“半真半假的传说”；也给“考古”玩法：玩家可去圣地/遗迹“考证”，发现某个神话其实是某年一场瘟疫的误传。
- **玩法价值**：让观察者自己判断“信哪一个版本”；给宗教/政治操纵叙事的空间（国教宣传/异端翻案）；给“[C-05 圣典化]”“[C-06 纪念日]”“[C-07 视角重写]”提供原料；给“历史学家/考古”类成就与收藏。
- **MVI**：**派生层**——不新增权威状态。输入 = `HistoryEvent` + 06 `Belief`（已有 1 跳/多跳衰减：置信 90/70、每跳 ×0.6、下限 20、TTL 表 `06-…md:1009-1026`，`RUMOR 0x008F` 周期 10 `〔R0:C-02/SYS-008F〕`）；输出 = `LegendEntry { source_event_ids, subject, distortion_kind, generation, confidence, text_key+args }`，保存在 14C 派生区（可重建）；失真规则放 `legend_distortion.ron`（`validate()`）；确定性随机只用于“是否失真/选哪种失真/夸大幅档”，用 `stream(seed, RUMOR, subject, tick, SALT_LEGEND)`（固定 salt，不消耗全局流）；渲染走模板 `legend.*`，可选 24 章 LLM 润色。**事实账本永不被改写**。
- **接口**：06 `Belief`/`RUMOR`；22 `ObserverView`/`HistoryEvent`；21 `FAITH`（神格化影响 `favor` 时只读传说 confidence）；24 可选；11 双版本对照 UI；不新增 `SystemId`（若需周期“代际失真”扫描，可挂 `RUMOR` 既有周期或 14C 派生）。
- **成本**：M–L（内容规则 + 派生表 + 双版本 UI + 测试；首版不做“影响模拟”）。
- **风险**：① 与事实混淆 → 全程 `is_fact=false` 标记、UI 强制水印、任何规则/决策/事件不得读传说；② 失真规则无趣/冒犯 → 词表化、开关可关；③ 内存/存档膨胀 → 14C 上限（如 5,000 条）+ 只保留 `importance≥40` 的源头；
- **可测试性**：`legend_never_in_world_hash`（清空 14C 后 `world_hash` 不变）；`legend_fact_immutable`（生成传说后 `HistoryEvent` 字段/哈希不变）；`legend_deterministic_same_seed`；`legend_confidence_bounded`；`legend_no_rule_read`（决策/结算代码不引用 `LegendEntry`）。
### C-05 宗教教义由事件历史「圣典化」（Scripture Canonization）

- **想法**：信仰（21/08 的 `Faith`）在经历重大神迹、灾难、英雄/先知事件后，把相关事件“圣典化”为教义/诫命/圣训条目（`ScriptureEntry { faith_id, source_event_ids, tenet_key, canon_tick, tier }`），例如“我们不再伐圣林，因那年大火烧了三天”（实际可能是玩家放的野火/自然雷击）。教义可由后续事实“印证/推翻”（连圣典也分正典/伪经/异端注疏）。
- **为何酷**：宗教不是静态的 12 张表，而是“由历史长出来的”；DF 的神祇/宗教与历史人物在生成期历史中一起演化（`ext-research-worldsim-projects.md:209-232`；`[网页摘要 2026-12-17]`）；Façade/交互叙事的 drama manager 用“story beats 选择+排序+修补矛盾”维持戏剧连贯（`[网页摘要 2026-12-17]`）——圣典化就是文明自己给自己写“剧本文”。
- **玩法价值**：玩家能“造神”——用神力制造神迹/灾难，被信徒写成教义；能制造/利用分裂（21 已有 `SchismOccurred`/`Heresy` 生命周期 `21-…md:890-899`）；给外交提供 `CasusBelli::HolyWar` 的内容理由（08 §4.2 已有 `HolyWar` 引用 `08-…md:549-553`）。
- **MVI**：**数据 + 既有 `tenets` 槽**——`Faith.tenets: SmallVec<TenetId, 4>` 已存在（`08-…md:534-540`）；新增 `scripture_rules.ron`：事件类别 → 候选教义模板（带触发权重/冷却/上限 4 条）；圣典条目写为 `Fact::ScriptureCanonized`（需 06/21 在 `EventKind` 追加，走内容/变更流程），`FaithWorld` 加 `scripture: BTreeMap<FaithId, SmallVec<ScriptureEntry, 4>>`（16D 权威、入 `world_hash` —— **这是新增权威状态，须走 R0 变更**）；若不想动 16D，首版可只做派生展示（14C）并在 UI 标注“教义（展示）”，不参与数值。
- **接口**：08 `Faith.tenets`/`forms`；21 `FAITH`（`favor` 结算 owner）、`NewFaith` 生成流程；22 编年史/故事模板；24 只读；11 信仰面板；若加字段需 `[CONTRACT-CHANGE][C-03][SAVE-16D]`。
- **成本**：L（权威版）/ M（派生展示版）。
- **风险**：① 教义影响数值（如“禁伐林”改变生产）= 新规则要测试是否锁死经济 → 首版只做小幅度 `Modifier` 或纯展示；② 与既有 `tenets` 上限 4 条冲突 → 满了按“最旧/最低权重”替换；③ 文本歧义 → 模板化。
- **可测试性**：`scripture_cap_4`、`scripture_deterministic`、`scripture_tenet_refs_resolve`、`scripture_only_from_fact`（引用事件存在且 `visibility=Fact`）、`scripture_save_roundtrip`（若入 16D）。

### C-06 节日/仪式跟随历史事件（纪念日，History-Keyed Festivals）

- **想法**：节日不再只是 16 张固定表（`CONTENT_WORLD_LORE.md:683-707`），而是可以由历史事件“生成”纪念日：开国日、大捷日、大疫结束日、先祖受难日、英雄诞辰/忌日、神迹日、迁都日。纪念日活动按“事件周年”触发：当日举行祭祀（`favor +k`）、`Thought`（心情/认同）、市场短期需求、编年史 Minor 条目、可能的 `LifeEvent`（朝圣/集会）。
- **为何酷**：让“历史活在当下”——每年玩家都会看到“又到 X 日”；文明认同由共同记忆而非抽象文化值产生；与 C-04/C-05 天然联动（记错的那天也被纪念）。
- **玩法价值**：周期性“世界心跳”（玩家可期待每年几个固定惊喜日）；给玩家可破坏/可创建的仪式目标；给“文化传播”一个可见载体（征服者改掉被征服者的纪念日 = 文化同化）。
- **MVI**：`festivals.ron` 现有 schema 加可选字段 `origin: Static | Memorial { source_event_kind, min_importance, anniversary_of: Start | End }`（内容 schema 扩展，需 20/22 owner 同意 + `validate()` 新规则）；festival 实例 `MemorialFestival { faith?, culture?, event_id, at: seasonal_slot }` 存 16D 或 14C 派生（若影响 `favor`/`Thought` 需权威存 16D → 走 R0 变更；纯展示 + 已有 08/06 节日钩子可先做派生）；上限（每文化/信仰 ≤4 个纪念日）；固定槽位规则（`at = season*100+ke*10`，避免撞日）。
- **接口**：21 `FAITH`（周期 40/季相位检查节日，`08-…md:549-553`、`CONTENT_WORLD_LORE.md:685`）；06 `Thought`/`LifeEvent`；08 `Culture`/`Market`；22 `ChronicleEntry`；11 日历面板。
- **成本**：M（数据 + 挂钩点 + 测试）；权威版需 R0 变更。
- **风险**：① 与固定 16 节日冲突/叠加过多 → 每个聚落每年最多生效 N 个；② 纪念日来源事件被 `ColdFold` → 存 `event_id + 摘要哈希`，事件不可被折叠或保留摘要；③ 被征服后纪念日是否取消 → 规则数据化（征服同化 400 tick 后按概率/强制改）。
- **可测试性**：`memorial_fires_on_anniversary_tick`、`memorial_cap_and_slot_unique`、`memorial_favor_delta_bounded`、`memorial_survives_save_load`、`memorial_disabled_by_default_flag`（如内容开关）。

### C-07 不同文化/观察者视角叙事重写（Multi-Perspective Retelling）

- **想法**：同一事件，不同观察者读到不同“说法”：世界事实（中性史官体）、某政权官方史（功绩化/讳败）、民间口传（夸张/迷信）、敌国叙事（贬损/嫁祸）、信徒叙事（神意解释）、当事人（“你得知 X 被 Y 所杀”，06 已有读取时重写 `06-…md:1023`）。由 `ObserverView` 的 `ObserverId`（22 §4.2 `22-…md:511-560`）选择模板族；同一事件的 `cited_event_ids` 不变，只换 `text_key/args` 与措辞参数；若开启 LLM，则作为“口吻/立场”参数传给说书人任务。
- **为何酷**：这是“观察者体验”最便宜也最有冲击力的部分——零新模拟、零新状态（纯视图派生），却让世界立刻显得“有立场、有文化、有偏见”。CK3 的 “procedural narratives” 被批评“引擎不转时行动僵硬”（`[网页摘要 2026-12-17]`），提醒我们文本层要有立场变化，否则重复感强。
- **玩法价值**：玩家可“兼听则明”，在不同叙事间找真相（配合 C-02 因果树）；可做“控制舆论/改官方史”的玩法；让联盟/战争的理由有差异化表达（08 `CasusBelli`）。
- **MVI**：数据集 `perspective_templates.ron`：`Perspective { id, applies_to: World | Realm | Culture | Faith | EnemyOf | Witness, tone: Neutral | Glorify | Vilify | Piety | Grief }`；每个 `text_key` 可配 1–6 个 `tone` 变体（`stories.ron` 扩展 `variants`，22 已有 `variants 1..=4` 上限 `22-…md:785`）；渲染函数 `render_event(ev, observer) -> (text_key, args, tone)` 纯函数；派生的“视角文本”不进 `world_hash`；不改 `EventLog`。
- **接口**：22 `ObserverView`；06 `Belief`/`Cultural` 归属；08 `Culture`/`Realm`/`Faith`；11 观察器双栏（世界事实 / 他所知 `22-…md:1045`）；24 可选（把 `tone` 与 `observer` 作为风格参数）。
- **成本**：S–M（纯内容 + 渲染函数 + 测试）；若每个模板都写 6 种变体，内容量 ×6 → 控制：先对 20% 高频模板做多视角，其余 fallback 中性。
- **风险**：① 偏见文本冒犯 → 词表审核、可关；② 翻译/本地化成本 ×N → 首版简中，`tone` 用少量可组合修饰；③ 与 06 “读取时重写”重复实现 → 统一到同一个 render 入口，避免两套。
- **可测试性**：`render_tone_varies_by_observer`、`render_cited_ids_unchanged`、`perspective_fallback_neutral`、`observerview_no_event_copy`（不复制事件对象，仅引用）。

### C-08 LLM 只做「说书人」声音（诗歌 / 碑文 / 史官口吻）

- **想法**：在 24 章 `wb_narrative` 的任务注册表内增加“风格化输出”任务（或扩 `StoryExtend` 的 `tone` 参数）：史诗段落、碑文、墓志铭、童谣/谶语、史官点评、年鉴导语。输入只读 `StoryCard`/`HistoryEvent`（`event_id + text_key + args`）与风格包；输出只进 `NarrativeLog`（段 21），`cited_fact_ids ⊆` 输入事件 id；`source ∈ {Llm, Replay, Template, TestFallback}`；默认关，模板 fallback 永远可读；`effects_enabled=false`（不予任何世界效果）。
- **为何酷**：模板文风是“能读”，LLM 是“好听”；但“说书人”不碰规则/事实，只负责声音——保留 24 章“LLM = 被严格约束的提案者、演员与写手”的定位（`24-…md:7`）。Façade 的 drama manager 与交互叙事研究说明“张力—释放”需要“呈现层的编排”（`[网页摘要 2026-12-17]`），LLM 在这里只做台词/文风，不当导演。
- **玩法价值**：让“值得看的故事”被写成玩家愿意截图分享的文本；给 Mod/内容包提供风格扩展；对直播/分享传播友好。
- **MVI**：新增 `LlmTaskKind::StoryVoice`（或 `StoryExtend` 的 `style_id` 扩展）：候选输入 = 1 张 `StoryCard` + 最多 4 个 `cited_event_ids`；风格由 `style_pack.ron`（`style_id`，归类到消息 1 system 风格位，防注入）；输出 ≤280 字、纯文本、必带 `cited_fact_ids`；复用 24 §5 录制/回放（`recording_key` 含 `style_id` 与 `template_hash`）；模板 fallback = `stories.ron` 的 `story.<id>.style.*`。**预算**：沿用每世界 400 次/300k tokens 窗口 + 信号量 4 + 熔断；概率触发（仅对 `salience ≥ 阈值` 的卡，例如 top 20/年）。
- **接口**：24 全量（`TaskSpec`/`Adjudicator`/`NarrativeLog`/`ExternalInput`）；22 `StoryCard` 只读；12 D11 回放；21/06 无接口；23 主机统一调用并广播 `NarrativeRecord`（`SHARED_CONTEXT.md:104` M-08-4）。
- **成本**：M（新增任务定义 + 模板 + 录制回放测试 + 风格包）；运行期按 24 预算，新增调用量见 §3.5 `[推算]`。
- **风险**：① 风格漂移/审查风险 → 默认关 + 每世界预算 + 可单条隐藏/重生成（24 §7.6）；② `cited_fact_ids` 幻觉 → Adjudicator 强制 `⊆`（24 §4.2/LLM-T09）；③ 成本/延迟 → 仅高频重大故事、后台线程、模板 fallback。
- **可测试性**：`story_voice_cited_subset`、`story_voice_not_in_world_hash`、`story_voice_replay_strict`、`story_voice_template_fallback`、`story_voice_style_not_in_format_message`（双 System 隔离）。

### C-09 回放剪辑 / 编年史影像（与时间机器 I-06 呼应）

- **想法**：Director 在“值得看的故事”之外，能为每张 `StoryCard` 生成**回放剪辑脚本**（不是视频文件，而是一个只读的“镜头/时间/事件/字幕”清单）：`HighlightReel { card_id, spans: [{tick_from, tick_to, focus: Cell | EntityRef, caption_key, cause_event_id}], duration_ticks }`。由 `wb_headless replay` 可重跑出同样的事件时间线；视图层按清单做镜头跳转/慢放/定格 + 叠字幕（模板或 24 章 Narrative）。与 I-06“时间机器”（回放/历史浏览基础设施）天然对接：时间机器负责“能回到任意 tick 重放”，导演负责“回到哪几段、为什么”。
- **为何酷**：多数沙盒只能“讲给你听”，无法“放给你看”；有了只读回放剪辑，玩家可一键回看“那年大疫”“弑龙现场”“王国最后一日”；对分享/传播极友好；且因为清单只是 `(tick, focus)`，**零新模拟状态、零视频渲染依赖**。
- **玩法价值**：编年史从“文字列表”变“可播放的记忆”；可做“年度高光 60 秒”；可做“文明墓志铭回放”。
- **MVI**：数据结构仅存 14C 派生（可重建）：`HighlightReel` 由 `StoryCard.event_ids` 的 `tick/place/actors` 生成（每个事件取 `place` 或主角位置为 `focus`，跨度 `tick±k`，≤6 段，总时长 ≤600 tick `[设计初值]`）；`wb_headless` 校验：按 `seed + 命令日志` 重放到这些 tick 时，事件/实体仍存在/可定位（若已消亡则降级为“地图定格 + 字幕”）；UI 侧调用回放浏览接口（不归本报告定义）。
- **接口**：22 `StoryCard`/`HistoryEvent`（`tick`/`place`/`actors`）；12 回放（D11）；I-06 时间机器（回放跳转 API）；24 可选字幕；11 UI；不写 16D/`world_hash`。
- **成本**：M（清单生成 + headless 校验 + UI 跳转）；完整“视频/动图导出”为 XL（不在蓝图范围）。
- **风险**：① 剪辑点指向已消亡实体 → 降级策略；② 回放跨版本/跨 `rule_hash` → 只在同构建/同数据下可用；③ 与 I-06 职责重叠 → 明确“I-06 提供时间轴能力，I-05 只给清单与选择”。
- **可测试性**：`reel_spans_within_card_events`、`reel_rebuildable_from_ledger`、`reel_replay_position_stable`、`reel_cap_spans6`、`reel_degraded_when_focus_gone`。
### C-10 玩家神力行为被世界「解读」为神迹/诅咒并传播

- **想法**：玩家放雷、降雨、赐福、降灾、召唤神话生物，不再只是“地图上发生了一件事”，而是被附近/同信仰的文明**解读**：对应神祇的 `favored_powers` 加分、`hated_powers` 减分（21 章已定义 `Favor` 变化表 `21-…md:879-888`），目睹者写入 `Fact::MiracleWitnessed`（`21-…md:799`、`:883`）；信徒按 `miracle_permille` 改信/传播（`21-…md:901`）；`ObserverView` 生成“神迹叙事”；`StoryPattern` 可命中 `prophet_rises`/`miracle_witnessed` 类故事。
- **为何酷**：玩家=上帝，但“上帝的行为”要经过凡人的信仰滤镜才成为“神迹”——玩家在 A 国降雨是“丰穰之神显灵”，在 B 国却是“Storm father 的愤怒”；同一操作在不同信仰下被解读成不同故事，天然产生“神学争议”和“造神/毁神”的乐趣。
- **玩法价值**：让“神力”有社会后果（不只是数值）；引导玩家用“神迹”培养/打击信仰；给 21 章 `Favor` 自动奇迹/天谴一个可叙事的因果；给 22 章 `story_patterns` 提供玩家驱动的高 salience 事件源。
- **MVI**：**几乎全是既有**——21 §5.3 的 `Favor` 变化、`MiracleWitnessed`、自动奇迹/天谴；本概念新增：(a) `ObserverView` 模板（按 `Faith.deity` 的 `domains`/`favored_powers` 选“神意解释”文本）；(b) `story_patterns.ron` 增 `divine_sign` 类模式（`PowerUsed → MiracleWitnessed ×N → FaithFounded/Schism/HolyWar`）；(c) `PowerUsed` 事实已存在（`22-…md:1043`）；(d) 可选 24 章“神谕/祭司口吻”补充。
- **接口**：21 `PowerOp`/`PowerSystem`/`FAITH`；06 `Belief`/`ConvertFaith`；22 `EventLog`/`StoryPattern`/`ObserverView`；24 只读；11 神力回执（已存在“不可用原因”`21-…md:125`）。
- **成本**：S–M（模板 + 2–3 条模式 + 夹具；无新系统）。
- **风险**：① `Favor` 被玩家刷分（重复放雷）→ 21 已有 `auto_cooldown_ticks`/冷却/限额（`21-…md:700-724`、`:818`）；② “解读”变成另一种系统提示 → 只影响展示/文字，`Favor` 变化仍按 21 公式；③ 无神论/无信仰聚落 → 模板兜底“天降异象，众说纷纭”。
- **可测试性**：`power_used_emits_miracle_fact_only_near_faithful`、`favor_delta_per_tabled_power`、`divine_sign_pattern_positive/negative`、`miracle_template_uses_deity_domains`。

### C-11 末日预言的渐进仪式链（Doom → 对抗 → 落空/应验）

- **想法**：把 21 章末日脚本（`Doom { requires, stages, omen_ticks, end_after_last, counterplay }` `21-…md:929-944`）与 22 章 `doom_foretold` 模式（`DoomOmen → DoomStarted → DoomEnded | DoomAverted`，窗口 12000 tick `22-…md:836`）升级成“**可被文明感知与回应的仪式链**”：预兆出现后，祭司/国王可以按数据化“应对脚本”（献祭/朝圣/改信/结盟/讨伐神使）累积“对抗进度”；进度达标触发 `DoomAverted`（已有 `Fact::DoomAverted`，`21-…md:935`），失败则进入下一阶段。每条应对/失败都产出 `HistoryEvent` → 编年史与故事卡。
- **为何酷**：末日不再是“玩家点一下就放完的过场”，而是全文明共同参与的“最后一章”；`prophecy_counterplay`（21 已有开关 `world_rule.prophecy_counterplay` `21-…md:935`）有了叙事外壳；DF 的生成期历史与末日/灾变模板（`dooms.ron` 5 条）说明“世界级威胁”是长期记忆点。
- **玩法价值**：终局内容（中后期目标）；给玩家“救世/看戏”两种玩法；给联机/直播“全服事件”。
- **MVI**：(a) 内容：`doom_rites.ron`——每个 `DoomId` 配 2–4 条 `Rite { fn: 既有事件/议案集合, per_unit_progress, cap, flavor_key }`，只引用既有机制（祭祀=07 `custody` 实物消耗；朝圣=06 `LifeEvent::Pilgrimage`；改信=21 `Converted`；讨伐=08 `WarDeclared`/击杀 `avatar`）；(b) 进度存 `DoomRun` 扩展字段（16D 权威、入 `world_hash` → 走 R0 变更）或首版派生（14C，仅展示进度）；(c) `StoryPattern`：`doom_rites_sequence`（`DoomOmen → RiteCompleted ×N → DoomAverted | DoomStage`）；(d) 事件：`Fact::RiteCompleted`（需 21/06 追加 `EventKind`）。
- **接口**：21 `DOOM 0x0091`（周期 40，`IdMod` `〔R0:C-02/SYS-0091〕`）、`DoomRun`、`power::apply`；08 议案/战争；06 朝圣/改信；22 编年史/故事；24 可选（预兆文本 `omen_text_zh` 已有 `21-…md:842`）。
- **成本**：L（若做权威 `DoomRun` 扩展 + 议案钩子）；M（仅展示/派生进度 + 引用既有事件）。
- **风险**：① 末日进行中 `Undo` 被拒（21 已有 `Refused(NotAllowedInState)` `21-…md:934`）→ 仪式链不能提供回滚口子；② 对抗进度影响平衡 → 参数表可调、默认只影响 `DoomAverted` 条件；③ 与 21 `counterplay` 两套判定冲突 → 统一以 21 为 owner，本概念只是把 counterplay 的“输入事件”结构化展示。
- **可测试性**：`doom_rite_progress_only_from_events`、`doom_averted_once`、`doom_rites_do_not_bypass_power_channel`（所有效果仍走 `PowerOp`）、`doom_replay_deterministic`（21 T-MY-11/14 类似）。

### C-12 传闻（RUMOR 0x008F）驱动的故事传播与扭曲

- **想法**：把 06 章的 1 跳传播与衰减规则（亲密边权重 90/70、置信 ×0.6/跳、下限 20、TTL 表 `06-…md:1009-1026`；`RUMOR 0x008F` 周期 10 `〔R0:C-02/SYS-008F〕`；22 §4.3 的 `ObservationRow` 1 跳投影 `22-…md:560-577`）正式用于“故事传播”：一个事件在人群/聚落/商路之间扩散时，**每跳可能产生一次失真**（见 C-04），置信度下降、范围扩大；`salience` 可加“传播度/知晓人数”项；故事卡显示“世人皆知 / 仅少数人知 / 已失传”。多跳走异步衰减队列，不进每 tick 热路径（06 已规定 `06-…md:899`、`:1024`）。
- **为何酷**：叙事不是“全世界同时知道”，而是像真实历史一样靠人传；谣言变成 orbis 级“信息疫情”；「三人成虎」有了数值含义；玩家可观察一场战役如何被传成“神罚”。
- **玩法价值**：可做“信息战”（散布真/假消息）；让“观察者视角”有传播学依据；给 06 `Belief` 系统增加玩家可见的回报（否则 `Belief` 只是内部决策数据）。
- **MVI**：(a) 复用 `RUMOR` 流与 `BeliefStore`（有界 16 条）；(b) 新增派生“故事知晓集” `StoryReach { card_id, settlements: SmallVec<SettlementId>, reach_q12 }` 存 14C；按聚落聚合 `faith_share` 式派生（不逐人）；(c) 失真配置在 `legend_distortion.ron`（与 C-04 共用）；(d) 多跳上限 3、每跳上限每季 N 次、仅 `importance≥40` 事件进入传播队列（与 22 §4.3 的 `ObservationRow` 一致）。
- **接口**：06 `Belief`/`RUMOR`；22 `ObserverView`/`SIFT`；21 无；14/13 预算：`RUMOR` 已在 `BUD-CYC` 周期表 `〔R0:C-02/SYS-008F〕`；11 地图/面板显示传播范围；24 无。
- **成本**：M（派生聚合 + 测试；不动权威状态）。
- **风险**：① 每 tick 扫全员 → 禁止，只按事件/季度抽样（06/08 已有“每聚落每季抽 ≤64 对”模式 `08-…md:496`）；② `BeliefStore` 16 条满 → 06 已有淘汰键；③ 传播与 C-04 重复实现 → 共用 `legend_distortion.ron` 与同一 `render_legend`。
- **可测试性**：`reach_monotonic_until_ttl`、`reach_no_per_tick_scan`（性能守卫）、`rumor_hop_cap_3`、`rumor_deterministic_stream_key`（键取双方较小 ID，`21-…md:901` 同款）、`reach_not_in_world_hash`。

### C-13 传奇生物 / 圣遗物的声望演化（Renown / Legend Tier）

- **想法**：神话生物（05/20/21 的龙、海怪、独眼巨人、鹏等）与神器（21 `RelicInstance { relic, holder, durability, curse_active }` `21-…md:866`、`:920`）随“被目击/击杀/持有/守护/带来灾祸”累积**声望**，升格为“传说”（如“北岭黑龙” → “炎翼·灭城者” → “古龙之祖”），并进入编年史/故事卡/传闻文本；死亡或失去后声望“封圣”（成为传说，不再变化）；同一件圣遗物在不同信仰眼里是“圣物/邪物”。
- **为何酷**：让世界拥有“名人堂/神话谱系”；玩家会追猎/保护某只“有名有姓的龙”；RP 与截图价值高；与 C-04/C-08 联动（后世记得的“英雄/恶龙”可能已非其真身）。
- **玩法价值**：长期世界的“收藏/追猎”目标；给神话生物从“一次性事件”变成“角色”；让玩家行为（喂食/击杀/放生）产生持久记忆。
- **MVI**：(a) 数据：`renown_rules.ron`（事件 → 声望增量/阈值/称号前缀/后缀）；(b) 状态：`Renown { entity: PermId|RelicId, score: u16, tier: u8, titles: SmallVec<TitleId,3>, last_tick }`——若参与模拟（影响 `favor`/怪物 `max_active`/掉落）需入 16D 与 `world_hash`（R0 变更）；首版可仅派生展示（14C），不参与规则；(c) 事件：`MythDeed`/`RelicWielded` 等（可复用 05 的 `Event::Myth` 与 21 `Fact::RelicFound`，追加 `EventKind` 走 06/21）；(d) `StoryPattern`：`legend_rises`、`legend_falls`（可在 12 条之外新增）。
- **接口**：05 神话状态机/`Event::Myth`（`21-…md:796`、`:914`）；20 神话物种；21 `RelicInstance`/`RelicFound`/`RelicLost`；22；24 可选；11 铭牌/词条。
- **成本**：L（权威版：新表 + 入档 + 哈希 + 与 05/21 对接）；S–M（派生展示版）。
- **风险**：① 声望系统变成“刷数值”→ 每实体每日上限 + 冷却；② 新权威状态增加存档/哈希面 → 必须走 R0 变更并做读档等价测试；③ 与 06 `NameRecord.titles` 重复 → 复用 `Title` 或独立 `EpithetId` 二选一要定清。
- **可测试性**：`renown_increments_only_on_fact`、`renown_cap_and_tier_monotonic`、`renown_not_in_world_hash`（派生版）/`renown_save_equiv`（权威版）、`renown_title_refs_resolve`。

### C-14 民间童谣 / 谶语（Rhyme Omens）

- **想法**：把重大事实转写成短小、押韵、可复述的“童谣/谶语”，由 10–40 字的模板/规则生成（如“白鹿过北岭，老王换新姓；三日不见火，十家九家空”），以 `ObserverView` 文本或 24 章 LLM 生成（可选），贴在地图/面板的“市井流言”栏，带有 `cite_event_ids`；内容可能是 C-04 的失真版本。纯展示，不进规则。
- **为何酷**：提供“历史被浓缩成文化基因”的质感；成本极低；与“诗人/吟游诗人/童谣”氛围统一；可做彩蛋/收集；适合直播与社媒传播。
- **玩法价值**：让玩家“从童谣猜发生了什么”，增加探索欲；在低 UI 占用下维持世界“活着”的感觉。
- **MVI**：`rhyme_templates.ron`（事件类别 + 关键词槽 + 韵脚/字数约束；`templates` 每类 3–5 条）；生成纯函数（模板 + `args`，可选 24 章 `StoryVoice` 润色）；来源 = `StoryCard` 或重大 `HistoryEvent`；存 14C 派生或 `NarrativeLog`（若 LLM）；不进 `world_hash`。
- **接口**：22 `StoryCard`/模板；24 可选；11 市井栏；06 `Belief`（可选：把童谣作为 `BeliefSubject::Event` 的 Rumor 文本）；06/08 无改动。
- **成本**：S（内容 + 小函数 + 测试）。
- **风险**：① 中文押韵质量 → 模板手写/审校 + LLM 可选；② 文化语境/本地化 → 按 locale 拆表；③ 被当成系统提示误导玩家 → UI 标注“市井传言”。
- **可测试性**：`rhyme_args_filled_no_empty_slot`、`rhyme_cites_existing_event`、`rhyme_not_in_world_hash`、`rhyme_deterministic_variant`。

### 概念小结表（优先级 / 路线归属 / 是否需 R0 变更）

| # | 概念 | 路线 | 优先级建议 | 最小可行实现是否需要 R0 变更 | 依赖既有系统 |
|---:|---|---|---|---|---|
| C-01 | 世界导演 Director | B-lite | P1 | 否（纯视图/14C 派生；若要系统号另议） | 22、11、14C |
| C-02 | 因果链可溯源 | A | P0 | 否（22 已设计 API） | 22、06、08、11 |
| C-03 | 预言→应验 | A+D-lite | P1 | 否（首版纯匹配）；若要预言影响行为则需 | 06、21、22 |
| C-04 | 神话记错 | D-lite | P1–P2 | 否（派生 14C） | 06、22 |
| C-05 | 圣典化 | D-deep | P3（延后） | 是（16D + 新 Fact/kind） | 08、21、22 |
| C-06 | 纪念日 | D-lite | P1 | 权威版需（16D）；仅展示版否 | 21、06、08、22 |
| C-07 | 多视角重写 | A | P0 | 否（纯模板/视图） | 22、06、08、11 |
| C-08 | LLM 说书人 | C | P2（默认关） | 否（24 已定义任务注册表） | 24、22 |
| C-09 | 回放剪辑 | B+（后续） | P3 | 否（派生 14C） | 22、12、I-06、11 |
| C-10 | 神力被解读为神迹 | A+D-lite | P1 | 否（模板 + 故事模式） | 21、06、22 |
| C-11 | 末日仪式链 | D-deep | P2–P3 | 权威进度需（`DoomRun` 扩展）；展示版否 | 21、08、06、22 |
| C-12 | 传闻传播与扭曲 | D-lite | P1–P2 | 否（派生 StoryReach） | 06、22 |
| C-13 | 传奇/圣遗物声望 | D-deep | P2–P3 | 权威版需；展示版否 | 05、20、21、22 |
| C-14 | 童谣/谶语 | A / C | P2 | 否 | 22、24（可选）、11 |
<!--NEXT-->

