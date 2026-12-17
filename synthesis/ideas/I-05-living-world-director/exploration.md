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
---

## 2. 与现行蓝图的整合

### 2.1 底座盘点（哪些已经存在、不要重造）

| 能力 | 现行 owner / 位置 | 已有内容（I-05 直接复用） | I-05 不做什么 |
|---|---|---|---|
| 事实账本 `EventLog`/`HistoryEvent` | 22 §1（`22-…md:34-246`） | append-only 三段（热 2 年/温 20 年/冷按年+`ColdFold`）、`cause_event_id`/`cause_ids`、`facts_hash`、`importance` 0–100、`EventCategory` 32 类 | 不改 `HistoryEvent` 字段；不把叙事写进账本；不把 `Rumor` 当 `Fact` |
| 编年史 `ChronicleEntry` | 08 §9.3 + 22 §3（`08-…md:1019-1045`、`22-…md:361-497`） | 五级范围、三级 tier、十年裁剪（Permanent/Important 不丢；Minor 桶 600/政权、2000 全局）、`text_key+args`、`parent_id` | 不新增第二套编年史；不存渲染后的句子 |
| 观察者投影 `ObserverView` | 22 §4（`22-…md:498-584`）；06 §5.2/§6（`06-…md:876-899`、`:1009-1026`） | `ObserverId`、1 跳传播 90/70、`BeliefStore` 有界 16、置信 ×0.6/跳、TTL 表、读取时按观察者重写 | 不复制记忆数组；不逐 tick 广播 |
| Story Sifting | 22 §6（`22-…md:655-885`） | `SiftEngine`、`StoryPatternDef`（`match_clauses` ≤6、聚合、`Salience` Q12）、12 条模式、`StoryThread`/`StoryCard` 派生表（14C）、准入 2458/0.60 或 top20/年、去重 2000 tick、重叠 80% | 不做在线全量重筛；不给 SIFT 加随机（除模板变体）；不让 LLM 参与筛选 |
| 模板叙事 | 22 §6.8 + `CONTENT_WORLD_LORE` §5.3/§5.4（`:709-803`） | 27 条 `chronicles.ron` 模板、12 条故事卡模板、`text_key + args`、`variants ≤4` | 不把可读句子写进规则表/代码 |
| LLM 叙述层（可选） | 24 全章（`24-…md:7-13`、`:80-118`、`:541-779`） | `wb_narrative`（12 号 active crate，L3，默认 feature 关）、`TaskSpec` 注册表（7 个任务）、`Adjudicator` 纯函数、候选 ≤20、双 System 隔离、录制/回放 D11、段 21/22、`effects_enabled=false`、六层阀门、`NarrativeNotice` | 不新增 LLM 写世界通路；不让 LLM 当导演；不把 LLM 文本当事实；不默认开启 |
| 信仰/神恩/末日 | 21 §5.3/§5.6/§5.7（`21-…md:877-944`）；08 §4.2（`08-…md:529-553`） | `Faith`（12 信仰/14 神祇）、`FaithWorld.favor`（-100..100）、圣典容量 `tenets ≤4`、仪式/忽视/自动奇迹/天谴阈值、`Modifier` 扩散、`DoomRun`/`DoomOmen`/`DoomAverted`、`counterplay` | 不定义第二套 `Faith`/`Favor`；自动奇迹仍只走 `ScheduledOp → PowerOp` 通道 |
| 节日/历法/命名 | `CONTENT_WORLD_LORE` §5.2/§5.3/§6（`:665-707`、`:807-840`） | 16 个固定节日、7 套历法、`Meaning × NameBase` 两步法、`NAMING 0x0083` 独立随机流 | 不改 `tick` 权威；不让多历法进入模拟裁决 |
| 存档/哈希/回放 | 12 章 + R0 C-03（`CONTRACTS-R0.md:594-621`） | 段 0–22；段 14 `facts`（14A/14B/14C 子块）；段 21 `narrative_log`；段 22 `external_inputs`；`world_hash` 排除 Narrative；`StateHash` 50 tick 轻量 vs 全图 `world_hash` 低频（M-08-2 `SHARED_CONTEXT.md:102`） | 不新增段号；不把叙事/派生/通知置入 `world_hash` |
| 性能预算 | R0 C-04 / `PERF_BUDGET` / `evidence-ledger` | `BUD-EVT`（1024² 常规 0.10 ms/峰值 0.15 ms `22-…md:1058`）、单步 P95≤4 ms（常规 2.32/峰值 4.00）、UI≤1 ms、`BUD-VIEW`；EV-P01/P15/P29–P32 实测 | 不造第二套预算；不把 Director 算进模拟步预算 |

**结论**：I-05 的“新东西”应当集中在 ① 数据（模式/模板/失真规则/导演配置）；② 派生层（14C 的 `LegendEntry`/`StoryReach`/`DirectorState`/`HighlightReel`，可重建）；③ 视图层（11 的故事流/因果树/视角对照/童谣栏）；④ 24 章内按需追加的 1–2 个说书人任务。**凡是需要“权威新状态”的（C-05 圣典、C-06 权威纪念日、C-11 仪式进度、C-13 声望），一律先做派生展示版，权威版单独立项走 R0 变更。**

### 2.2 完全可数据驱动的部分（RON 内容清单）

| 文件（提案，归 `wb_data` 内容加载校验） | owner 建议 | 内容 | 校验（`validate()` 新规则示例） | 是否需改 R0 |
|---|---|---|---|---|
| `story_patterns.ron`（已有，扩充） | 22 | 12 → 30–50 条：补 `blood_feud`/`forbidden_love` 正式落盘，新增 `prophecy_fulfilled`、`prophecy_failed`、`divine_sign`、`doom_rites_sequence`、`legend_rises`、`legend_falls`、`long_winter`、`relic_quest` 等（`CONTENT_WORLD_LORE.md:803` 已列 P2 候选 6 条） | `validate()` 沿用 LORE-V08：`kind` 可解析、变量首现绑定、`match_clauses ≤6`、`window/cooldown>0`、`salience ≤4096`、`variants ∈ 1..=4`、`text_key` 存在；新增：`caused_by` 仅可引用前序绑定变量 | 否 |
| `stories.ron`（已有） | 22/20 | 每条模式 1–4 个变体 + 可选 `tone` 变体（C-07） | 占位符与 `args_schema` 一致；`tone ∈ 闭集`；无空槽 | 否 |
| `chronicles.ron`（已有） | 08/22 | 27 条模板 + 新增（预言/仪式/纪念日/视角） | tier 合法、`kind` 在 `ChronKind`、arg 名一致 | 否 |
| `festivals.ron`（已有，扩展） | 21/08 | `origin: Static \| Memorial { source_event_kind, min_importance, anniversary_of }`；新增 `memorial_*` 模板 | `at` 落在对应季 0–99；`faith` 存在；memorial 的槽位冲突规则；每文化/信仰上限 | 内容 schema 扩展需 20/22/21 会签；权威存 16D 需 C-03 变更 |
| `legend_distortion.ron`（新） | 22 | 失真规则：夸大系数档位（×1.5/×2/取整）、归因偏移表、神格化阈值、丢失/缝合规则；每类事件的允许失真集合 | 闭集枚举；数值整数/千分比；引用的事件类别存在；无脚本 | 否（14C 派生） |
| `perspective_templates.ron`（新，或并入 `stories.ron` 的 `tone` 字段） | 22/11 | `Perspective`/`tone` → 模板键映射；`ObserverId` 类型 → tone 的默认选择规则 | `tone`/`kind` 闭集；模板键存在；回退 `Neutral` 必配 | 否 |
| `director.ron`（新） | 11/22 | 节奏档、`salience` 加权系数（Q12 整数）、冷却、每 tick/每屏上限、订阅主题权重、静默期参数 | 权重和归一（Q12）；上限 ≤5；冷却 ≥0；不得引用相机字段 | 否（视图层配置；入 `data_hash` 可配） |
| `prophecies.ron`（新，若做 C-03） | 06/21 | 预言条件闭集谓词、时效、文本模板、可多解标记 | 谓词闭集；引用事件 kind 合法；`window_ticks` 范围 | 否（首版纯匹配）；若写 `Fact::Prophesy` 需 06 追加 kind |
| `doom_rites.ron`（新，若做 C-11） | 21 | 每个 `DoomId` 的 `Rite` 列表（引用既有事件/议案）、单位进度、上限、触发键 | 引用的 `PowerOp`/事件/议案存在；进度整数；`DoomId` 存在 | 权威进度需 C-03 变更（`DoomRun` 扩展字段） |
| `renown_rules.ron`（新，若做 C-13） | 05/21 | 事件 → 声望增量、档位阈值、称号前后缀、日上限 | 阈值单调；称号唯一；日上限 >0 | 权威版需；派生版否 |
| `rhyme_templates.ron`（新，若做 C-14） | 22 | 童谣模板（关键词槽 + 韵脚/字数约束） | 槽位非空；长度上限；`locale` 字段 | 否 |
| `scripture_rules.ron`（新，若做 C-05） | 21/08 | 事件类别 → 教义模板、触发权重、冷却、上限（≤4） | `TenetId` 存在；上限 ≤4；冷却>0 | 权威版需（16D 扩展 + 新 Fact kind） |

**原则**：所有新内容文件都必须走 `wb_data` 阶段 0–5 加载校验（I-03 裁决 P0 `synthesis/ideas/I-03-content-api-system/verdict.md:9-16`）与 `ContentDiagnostic` 统一报错；任何“效果性”字段（影响 `favor`/`Thought`/市场/库存）必须复用 21/08/06 的既有接口与事务，不得由叙事/导演层直接写。

### 2.3 `Director` 是否需要新 `SystemId` / 新阶段？

**结论：首版不需要，也不建议现在申请。**

- **不是模拟系统**：`SystemId`/`freq.ron` 是给“每 tick 推进世界状态的系统”用的（R0 的 8 阶段表，`CONTRACTS-R0.md:196-267`）。Director 只读 `EventLog`/`StoryCard`/`ObserverView` 并输出展示顺序，不写权威状态、不消费模拟随机、不进 `world_hash`——它属于“仅视图/派生”类，与 `STATS 0x0085`（仅视图，25 帧，`〔R0:C-02/SYS-0085〕`）、`DIAGNOSTIC 0x008A`（仅视图/调试，`〔R0:C-02/SYS-008A〕`）同类，但**完全可以在 `wb_app`/`wb_headless`/14C 派生层里以纯函数实现**，无需占用 `SystemId`。
- **建议的落点**：
  - 纯选择函数放 `wb_api`（或 `wb_sim::history::director` 的只读模块，仅暴露纯函数，不做写操作；`wb_sim` 不依赖 `wb_narrative`，符合 `C-03/CRATE-15`）；
  - 若需可复现的 headless 输出：`wb_headless scenario --scenario story_director_demo` 直接对 `EventLog` 调纯函数（与 22 的 SIFT 类似，但**不新增阶段 8 的系统号**）；
  - 若未来需要“周期性扫描/保存导演状态”：优先挂 22 `STORY_SIFT` 的既有 variant 400 tick（`〔R0:C-02/SYS-0089〕` `CONTRACTS-R0.md:256`、`:424-425`），或在 11/视图线程按 25 帧（`BUD-VIEW`）更新；仍不占模拟阶段预算。
- **若将来坚持要正式系统号，提议（仅提议，未申请）**：`0x0095`（保留区 `0x0095–0x009F`，`CONTRACTS-R0.md:270`）→ `DIRECTOR`，阶段列“仅视图/派生”，周期 `0`（事件驱动）或 400 tick，预算键 `BUD-VIEW`，确定性说明“只读派生；不写权威状态；不进 `world_hash`；不取模拟随机（模板变体用 14C 派生流）”，owner 22/11。**必须按 `CONTRACTS-R0.md:820-834` 走 `[CONTRACT-CHANGE]`**：
  1. 在 `synthesis/blueprint/INBOX.md` 追加 `[CONTRACT-CHANGE][C-02][0x0095]`（提议者/日期/问题与证据（本报告 §2.3/§3.3）/建议新增/影响章与迁移方式/替代方案）；
  2. 主进程裁决（涉及视图/存档需 11/12/22 owner 会签）；
  3. 接受则 R0 递增版本（minor：新增保留号），写入变更记录与 `CONTRACTS-R0-SUMMARY.md`，同步 `SHARED_CONTEXT.md`；
  4. 任何情况下**不新增 `Phase`**：8 阶段 + `Publish` I/O 子步是冻结契约（`CONTRACTS-R0.md:15`、`:304-305`）。
- **禁止**：把 Director 做成阶段 7/8 的“写事实系统”（如“导演生成新事件/改概率/破坏事件”）；若要做“节奏化事件投放”（像 L4D/RimWorld 那样调概率），那是**新的模拟机制**，须归 21/08/06 的 owner 系统，并重新过确定性、公平性、内容与预算评审——本报告建议**驳回**（见 §0.2、§5、§6 辩论题 2）。

### 2.4 确定性、`world_hash` 与回放约束

1. **`Narrative` 永不进 `world_hash`**：22 §10.3（`22-…md:1144-1161`）与 R0 已锁定——`NarrativeLog`/`NarrativeRecord`（段 21）进 `file_hash` 不进 `world_hash`；`StoryThread`/`StoryCard`/`SiftState`/`ObservationRow`（14C）派生、可重建、不入 `world_hash`；`NarrativeNotice` 不写 `Fact`（M-08-4/5、D-24-08）。I-05 新增的所有派生数据（`LegendEntry`、`StoryReach`、`DirectorState`、`HighlightReel`）同属 14C，**一律不入 `world_hash`**，但入 `file_hash`（防读档后展示翻变）；若 14C 不可用（12 章不接受子块），则读档后重建（`22-…md:1134`）。
2. **确定性**：Director、失真、声望、视角重写全部是**纯函数**：输入 = `EventLog`（已提交事实）+ `StoryCard`（派生）+ `seed` + `tick` + 观察者上下文；输出确定。**不读墙钟、不读相机、不读渲染帧、不读 LLM 文本**；需要随机（变体选择、是否失真、 distortion 档位）只能用 `stream(seed, SystemId::STORY_SIFT / RUMOR / NAMING, entity, tick, SALT_*)`（固定 `SaltTag`，非计数器；`〔R0:C-02/HASH-01〕`；22 §9.6 `22-…md:1115`）。同 `(system, entity, tick, salt)` 随机消耗与分支无关（R0 硬规则③）。
3. **回放等式（D11）**：`Replay = seed + rule_hash + data_hash + Command 日志 + ExternalInput 日志`（`24-…md:643`）；启用 LLM 时 `world_hash` 与 `NarrativeLog` 哈希逐字节一致（`GATE-15` `CONTRACTS-R0.md:759`）；Director 输出不参与回放等式，但必须**可从同一账本重算出同一顺序**（`director_replay_equal` 测试）；`--no-llm` 为默认，模板层永远可读。
4. **联机**：锁步下世界写入只由排序者产生；Director 是只读派生，各端用同一 `EventLog`/`StoryCard` 重算即可一致；若某端内容/可见集不同（Mod），由主机广播 `StoryCard` 摘要或各端只展示本地可见故事（不写世界、不影响锁步）；`NarrativeRecord` 由主机统一调用并广播（M-08-4 `SHARED_CONTEXT.md:104`）。**不新增网络消息类型**；若未来要做“共享故事流”，按 23 章 `NetMsg::Narrative` 扩展流程走。
5. **LLM 边界（沿用 24 章，不越线）**：默认关（feature + `narrative.enabled=false` + `--no-llm`）；只读 `HistoryEvent`/`StoryCard`/`ChronicleEntry`；`cited_fact_ids ⊆` 输入；候选 ≤20；`Adjudicator` 纯函数；`effects_enabled=false`（M-08-5：首发只启用叙述/记录）；录制/回放四种策略（`strict`/`if-miss`/`off`/`template`）；调用量按每世界窗口 `max_calls=400`/`max_tokens=300_000` 熔断；`NarrativeNotice` 不入 `world_hash`；失败必须模板 fallback 且可见（`24-…md:675-779`、`:900-910`）。
6. **不破坏铁律 4（决策只读 Belief、不读历史）**：C-04/C-12 的传说/传播数据**不得**进入 06 决策层的 `BeliefStore` 或任何 `consideration` 读取路径；若未来要“个人因相信传说而行动”，必须作为 06 的独立 `BeliefKind` 变更并过“决策只读 Belief”评审——首版明确不做。

### 2.5 各章接口与改动点（提议清单；均不直接改文件）

| 章 | I-05 消费 | I-05 需要对方配合/改动（提议） | 是否改 R0 |
|---|---|---|---|
| **22 宏观历史与涌现叙事** | `EventLog`/`HistoryEvent`、`StoryPattern`/`StoryThread`/`StoryCard`、`ObserverView`、`Salience`、`cause_tree` API、14C 派生区 | ① R2 把 `story_patterns.ron` 扩到 30–50 条并把 `blood_feud`/`forbidden_love` 正式落盘（`22-…md:822`）；② `StoryCard` 增加可选派生字段（`tone`/`reach_q12`/`reel_id`）——只放 14C，不动 `HistoryEvent`；③ §6.8 增加“Director 只读消费 StoryCard”的接口说明；④ §8.5 与 24 章对齐 `source` 四值 | 否（仅在 22 章内扩派生视图/文档） |
| **24 LLM 叙述层** | `NarrativeLog`、录制/回放、`Adjudicator`、`TaskSpec`、`NarrativeNotice` | ① 在 `task_registry.ron` 内按需注册 `StoryVoice`（或扩 `StoryExtend` 的 `tone`），配 `template_fallback` 与 `test_fallback`；② `StoryVoice` 的 `cited_fact_ids` 须 `⊆ StoryCard.event_ids`；③ 复用 §6 的预算表（`max_calls=400`/`max_tokens=300k`）并在 §6.5 加“说书人任务调用量”一列；④ 更新 §8 接口表加入 `Director` 只读消费 | 否（24 章内新增任务定义，经 24 owner） |
| **21 天气灾害与神话神力** | `PowerOp`/`PowerUsed`、`MiracleWitnessed`、`Favor`、`Faith`、`Modifier`、`DoomRun`/`DoomOmen`/`DoomAverted`、`RelicInstance` | ① C-10 仅消费既有 `Fact`，增加“神意解释”模板不改规则；② C-06 纪念日权威版需在 16D 加 `FaithWorld.memorials`（走 C-03 变更）；③ C-11 仪式链首版只读 `DoomRun` + 既有事件，不做写入；④ C-13 声望派生版不改 21 | 权威版需 `[CONTRACT-CHANGE]`；派生版否 |
| **06 人类个体与家庭** | `Event`/`EventKind`/`Role`、`Belief`/`BeliefStore`、`RUMOR` 流、`NameRecord.titles`、`LifeEvent`/`Prophesy`/`Pilgrimage` | ① `Prophesy`/`RiteCompleted`/`ScriptureCanonized` 等新 `EventKind` 由 06 追加（`#[non_exhaustive]` 建议 `22-…md:1015`）；② 06 §5.2/§6 补充“传说/童谣是派生展示，不写入 `BeliefStore`”；③ C-12 复用 `RUMOR` 周期与 `belief_ttl.ron`，不另起流 | 否（06 章内追加枚举/文档） |
| **08 文明经济与政权** | `Faith`/`FaithState`/`Culture`/`ChronicleEntry`/`Realm`/`Market`/`CasusBelli` | ① `Faith.tenets` 上限 4 条是 C-05 的硬约束，圣典化需决定“满 4 条如何替换”；② C-06 纪念日若影响市场/稳定需在 08 侧给“节日钩子”白名单；③ 编年史模板新增条目由 08 §9.3 登记 | 权威版需；派生版否 |
| **11 UI 与图标设计** | 读 14C/22 派生视图；展示故事流、因果树、双栏视角、市井童谣、回放剪辑入口 | ① 新增“故事流/年度高光/订阅”视图模型（只读）；② 通知去重与静默；③ 明确“AI 生成文本”标注（`ui_label_llm_text`，24 §6.6）；④ `BUD-VIEW` 25 帧内完成排序 | 否 |
| **16 里程碑路线图** | `M8`（文化/宗教/历史）、`V2` 长跑、`V1` demo、`C4` 内容 | ① 建议在 `M8` 下增加“故事流/导演只读”验收项；② 在 `V2` 用 S0–S4 回归验收“导演输出可复现”；③ 不新增与 `C6`（LLM 可选后置）冲突的 MUST | 否 |
| **26 Demo 与验证用例** | `T-HS-*`、`S-01…S-05`、`EV-DEMO` | ① 登记 `T-DIR-*`/`T-LEG-*` 用例（见 §4）；② `wb_headless scenario `story_director_demo`/`legend_demo` 命令形状与断言文件；③ 与 `M-08-1` 的 V0–V4 编号对齐（只用 V0–V4 引用） | 否 |
| **12 存档与重放** | 段 14/21/22、`world_hash`/`file_hash`、`HashCadence`、D11 | ① 确认 14C 子块可容纳 `LegendEntry`/`StoryReach`/`DirectorState`/`HighlightReel`（或读档重建）；② 若新增 16D 字段，走段 16 子区变更；③ 保持“派生不入 `world_hash`” | 只在权威版 |
| **13 性能与基准** | `BUD-EVT`/`BUD-VIEW`、`FD-*`、指标 | ① 新增可选指标 `director_picks_per_year`、`legend_entries`、`story_reach_bytes`（仅观测，不占预算）；② 接纳 22 已提的 `sift_threads_added`/`sift_backlog`/`ledger_cold_bytes`（`22-…md:1064`）；③ 不新增模拟阶段预算项 | 否 |
| **14 测试与验证** | `GATE-*`、`DetL1`、回归种子 135/136/3271 | ① I-05 测试归入 `T0–T9` 层（不新起编号家族）；② 确定性门禁：`story_director_demo` 在 135/136/3271 同输出；③ 可选回归 `R-25` 下加“启用叙事层”的录制回放用例 | 否 |
| **20 内容数据** | 内容表 schema、`validate()`、`TagId`/`EventKind`/`StoryPatternDef` | ① 新 RON 文件纳入 `wb_data` 加载校验与 `ContentDiagnostic`；② `story_patterns.ron` 从 12 扩 30–50 条的内容工作量登记；③ 不改 `CreatureDef`/规则 DSL 主线 | 否 |
| **23 联机与 Mod** | `Issuer::Narrative`、`CommandBatch`、`Mod` overlay、H18 钩子 | ① 新内容文件支持 Mod overlay（append/override/remove 闭集 Patch）；② 明确 Director/派生层可被 Mod 改权重但不得写世界；③ 联机下主机广播 `NarrativeRecord` 既有约定不变（M-08-4） | 否 |

### 2.6 分期建议（与 I0–I6 实现阶段并行/后置）

- **I-05-P0（内容与呈现，零架构改动）**：C-02 因果树消费、C-07 多视角模板、StoryPattern 12→30–50、`stories.ron` 变体扩充、`director.ron` 内容；全部可在 `wb_sim`/命中已有 22 派生区 + 11 UI 完成；验收 = 14C 派生 + 视图，不碰 `world_hash`。
- **I-05-P1（导演只读 + D-lite）**：C-01 Director-lite 纯函数 + 故事流 UI；C-04 神话记错派生；C-06 纪念日（先展示版）；C-10 神迹解读模板；C-12 `StoryReach` 派生；以上全部读 14C/22/06 数据。
- **I-05-P2（可选 LLM 与内容扩展）**：C-08 `StoryVoice`（默认关）；C-03 预言闭环（若 06 接受 `Prophesy` 事实）；C-14 童谣；视 24 章 dry-run 结果决定默认预算分配。
- **I-05-P3（权威新状态；先原型后立项）**：C-05 圣典化、C-11 末日仪式链权威进度、C-13 声望权威版、C-09 回放剪辑完整版——每一项单独走 `[CONTRACT-CHANGE]` + 预算/determinism 原型。
---

## 3. 性能 / 成本模型

> 口径：以下全部为 `[推算]`/`[估算]`/`[设计初值]`，**不是实测**；唯一权威数字来自 `CONTRACTS-R0.md` C-04、`PERF_BUDGET.md`、`evidence-ledger.md`（本报告只引用，不另造阈值）。默认档 1024²、具名个体 ≤2,000、10 tick/s、400 tick/年；`BUD-EVT` 1024² 常规 0.10 ms/峰值 0.15 ms（`22-…md:1058`、`〔R0:C-04/BUD-EVT〕`）；整步 P95 ≤4 ms / P99 ≤8 ms（常规 2.32/峰值 4.00 ms，`〔R0:C-04/STG-SUM〕`）；UI ≤1 ms（`〔R0:C-04/BUD-VIEW〕`）；`STORY_SIFT` 子分配 ≤0.01–0.05 ms/tick 均摊、峰值 ≤0.08 ms（`22-…md:1090` `[设计估算]`）。

### 3.1 事件量级（输入侧）

| 量 | 512²（≤500 具名） | 1024²（≤2,000 具名） | 2048²（≤8,000 具名） | 依据/戳 |
|---|---:|---:|---:|---|
| 事件/年（1.5/季/人 × 4 季） | ≈3,000 | ≈12,000 | ≈48,000 | 22 §9.2 `【推算】`（`22-…md:1070-1078`） |
| 事件/tick 均值（÷400） | ≈7.5 | ≈30 | ≈120 | `[推算]`（12,000÷400；非均匀，季/年末聚集） |
| 100 年事件总数（40,000 tick） | ≈30 万 | ≈120 万 | ≈480 万 | 22 §9.2 `【推算】` |
| 热段（2 年=800 tick）条数 | ≈6,000 | ≈24,000 | ≈96,000 | 22 §9.2 `【推算】` |
| `importance ≥40` 占比假设 | 10–20% | 10–20% | 5–15% | `[设计初值]`，待 S0–S4 校准（22 O-22-05） |
| 每年进编年史（晋升）条数假设 | 数百 | 1,000–2,400 | 2,400–7,200 | `[推算]`（按 10–20% 上限估） |

**关键含义**：① 均值 30 事件/tick 下，Story Sifting 要守住 ≤0.05 ms/tick，等价于**每事件 ≤1.7 µs**（`0.05 ms ÷ 30`）`[推算]`——必须靠 kind/category 位图预筛（22 §6.7 已设计），不能每个模式都全量跑谓词；② 年末/季末（100/400 tick 对齐）事件会突发（可能 5–10 倍于均值，即 150–300 事件/tick），**峰值会超过 `BUD-EVT` 峰值 0.15 ms 的单步余量** → 必须有预算游标 + `sift_backlog` 续跑（22 §6.7/§9.4 已规定：游标停在耗尽处、不丢事件），且不允许静默丢步。

### 3.2 `StoryPattern` 匹配成本

| 项 | 12 条模式 `[推算]` | 30–50 条模式 `[推算]` | 说明 |
|---|---:|---:|---|
| 子句数（每模式 `match_clauses ≤6`） | 约 30–40 个 | 约 80–160 个 | 22 §6.4 硬上限 6 子句/模式 |
| 每事件预筛命中（位图过滤后） | 1–4 个候选（模式, 子句） | 2–6 个 | 按 kind/category 位图，O(1) 查表 |
| 单事件增量匹配成本 | 0.5–2 µs | 1–4 µs | `[推算]`；量级参照 EV-P32：20,000 规则下 100 随机查询 median 44.6 µs（P95 195.7），1,000 规则 median 7.30 µs（P95 30.4）（`evidence-ledger.md:459`）——我们的模式数是其 1/400–1/1000，且是增量事件驱动而非全表查询 |
| 30 事件/tick 均摊 | 0.015–0.06 ms/tick | 0.03–0.12 ms/tick | 与 22 §9.3 子分配 ≤0.01–0.05 ms/tick 基本同量级；50 条时可能超 → 应压到 ≤30 条在热路径 + 其余离线/面板（或靠预筛优化） |
| 突发 200 事件/tick | 0.1–0.4 ms | 0.2–0.8 ms | **超 `BUD-EVT` 峰值 0.15 ms** → 游标续跑/分帧；预算内处理约 40–150 事件即停 |
| 全量重算（离线/面板） | O(E log E) | 同 | 仅面板/`wb_headless` 离线跑，不进模拟 tick（22 §6.7） |

**优化建议**（不改契约）：① `prefilter` 位图按 `EventCategory` 32 类 + `EventKind` 两级；② 同一事件只遍历“当前活跃 partial”的 `(pattern, subject)`，不遍历全部模式；③ `where` 表达式编译为紧凑枚举/字节码（复用 EV-P32 的位集+`when` 漏斗经验：候选 ~1400→位集 824→`when` 108→命中 59 `evidence-ledger.md:459`）；④ 新增模式先默认 `enabled=false`，由内容包/数据集按需开启，避免热路径膨胀。

### 3.3 Director 调度成本

| 项 | 方案 | 成本 `[推算]` | 预算归属 |
|---|---|---|---|
| 周期判定“是否有新卡” | 事件驱动：`STORY_SIFT` 产出新 `StoryCard` 时触发一次（或 400 tick 年度汇总） | 与 SIFT 同一次调用内完成：≤0.005 ms/次 | 复用 `BUD-EVT` 余量 |
| 候选排序（`≤5,000` 张卡上限 `22-…md:1131` `[设计初值]`） | 维护 top-K 小顶堆（K=5）增量更新，或每次对“最近 1 年”候选（≤200 张）排序 | 200 张排序 ≈ ≤20 µs；5,000 全排序 ≈ 0.3–0.8 ms（一次性，视图线程） | 若在视图线程：`BUD-VIEW`（25 帧，≤1 ms）；若在模拟线程仅做 O(最近卡) 选择：≤0.01 ms/次 |
| 输出 dump/JSON | headless 场景导出 | 可忽略（每 400 tick 一次，<0.1 ms） | 离线 |
| 渲染/推送 | UI 卡片流 | 占 11 章 UI 预算（≤1 ms/帧），每帧新增 ≤1 张 | 视图 |

**结论**：Director **不占模拟步预算**，最好放在视图线程或“SIFT 产出后的 O(1) 选择”；若未来在 `wb_headless` 里需要“每秒重算一次”，也只是每 400 tick 的 ≤0.8 ms 一次性成本，属可接受离线开销 `[推算]`。**关键红线**：不得把“全量 5,000 卡排序”放进每 tick 模拟路径。

### 3.4 RUMOR / 传闻与记忆传播成本

| 项 | 值/估算 | 依据 |
|---|---|---|
| `RUMOR` 调度 | `0x008F`，阶段 7，周期 10，`Hash` 错相，`BUD-CYC` | `〔R0:C-02/SYS-008F〕`、`CONTRACTS-R0.md:412` |
| `BeliefStore` 规模 | ≤16 条/人 × 2,000 具名 = 32,000 条；每条 ~16–24 B → ≈0.5–0.8 MiB | 06 §6.2 `06-…md:1011-1019`；内存储算 `[推算]` |
| 1 跳传播触发条件 | 仅 `importance ≥40` 的事件（22 §4.3/06 §5.2）；按 10–20% 占比 = 1,200–2,400 事件/年 = 3–6 事件/tick | `22-…md:560-577`、`06-…md:899` |
| 每事件 1 跳亲密边数 | 假设 5–10 条（父母/子女/配偶/师徒…）| `[设计初值]`；06 权重 90/70 |
| 1 跳写入量 | 3–6 事件/tick × 5–10 = 15–60 次插入/tick；每次含容量检查（≤16 线性淘汰）≈ 50–200 ns → **≤0.01 ms/tick** | `[推算]` |
| 多跳（C-04/C-12 派生） | 仅派生层、按季/按聚落聚合（不逐人）；`StoryReach` 只存聚落级 `SmallVec`；上限每事件 3 跳、每聚落每季 ≤64 次抽样（仿 08 `08-…md:496`） | `[推算]`；不进入每 tick 热路径（06 §6.3 已规定多跳走异步衰减队列 `06-…md:1024`） |
| 失真（C-04） | 每条 `LegendEntry` 生成一次、后续低频更新（每 400 tick 或事件驱动）；每条 ≤32 B 元数据 + 模板引用；上限 5,000 条 → ≈160 KiB 元数据 + 文本表 | `[推算]` |

**结论**：RUMOR 的 1 跳传播已在 06/22 预算内；I-05 的新增（失真/传播度）应严格停在派生层并按季聚合，**不得**给 06 决策层或每 tick 热路径加工作。

### 3.5 LLM 可选成本（沿用 24 章估算 + I-05 增量）

| 项 | 24 章基线（一游戏年） | I-05 增量（若开 C-08 `StoryVoice`） | 说明 |
|---|---:|---:|---|
| 重大 `Fact` 数 F | F=200（示例假设，`[待实测]`） | 同 | `24-…md:735-747` |
| `StoryExtend`（战斗 0.4/关系 0.6/社交 0.08） | 32 + 24 + 7 = 63 次 | — | 同上 |
| `ChronicleSummary` | 4 次 | — | 同上 |
| `NameSuggest` | ≤10 次 | — | 同上 |
| `PolicyPropose`（若开） | ≈5 次 | — | 同上 |
| **基线合计** | **≈82 次/年、≈72k tokens/年** | — | 占 400 次/300k tokens 窗口的 20–25% `[设计估算]` |
| `StoryVoice`（仅 top 20 故事/年） | — | +≤20 次/年；每次输入 ≈1,200 + 输出 300 tokens → ≈30k tokens/年 | `[推算]`（按 24 §6.2 的 StoryExtend 档位估算）；合计 ≈102 次/年、≈102k tokens/年 → 仍 <30% 调用、~34% token 预算 |
| 年度成本（远程 API `[推算]`） | ≈$0.007（Qwen3.5-9B）–$0.34（Claude Sonnet 5.5） | 同量级 ×1.25–1.4 | 价格来自 `ext-research-llm-narrative-local.md:284-296`（2026-12-17 抓取，`[待验证]`） |
| 本地模型 | $0 API + 电费；Qwen3.5-0.8B/4B 可在本地 | 延迟更高（CPU 单槽串行） | `ext-research-llm-narrative-local.md:141-190`、`:300-305` |

**结论**：成本不是主要障碍（分币级到几毛美元/游戏年，`[推算]`）；真正的成本是 ① 内容制作（30–50 条模式 + 模板 + 失真规则 + 测试夹具）；② 质量审校（视角/失真文本的歧义与冒犯）；③ 默认关闭下的“无人维护”——所以必须把 C 限定为可选、模板 fallback 完备，且用 `narrative-dry-run`（24 §6.5 O-24-05）先实测再决定默认预算。

### 3.6 内容制作成本（粗略）

| 项 | 数量 | 单位成本 `[估算]` | 合计 `[估算]` | 备注 |
|---|---:|---:|---:|---|
| 新增 StoryPattern（12→30–50） | +18–38 | 1–3 人时/条（含正/反/边界夹具） | 3–14 人日 | 22 LORE-V08 校验 + 夹具 |
| 新增/扩充模板（故事/编年史/童谣/视角） | +40–120 条 | 0.5–1 人时/条 | 3–15 人日 | 简中先；`tone` 变体只对高频模板 |
| 失真/纪念日/预言/仪式等内容规则 | 4–8 个 RON 文件 | 1–3 人日/文件 | 8–20 人日 | 需 `validate()` 与测试 |
| UI（故事流/因果树/视角对照/童谣栏） | 3–5 个面板/组件 | 2–5 人日/个 | 8–25 人日 | 11 章；截图验收 |
| 测试夹具与场景 | 60–120 用例 | 0.5–2 人时/条 | 6–20 人日 | 26 章登记；headless |
| **合计（P0–P2）** | — | — | **≈28–94 人日 `[估算]`** | 不含 D-deep 权威新状态 |

### 3.7 风险边界（成本侧的“不做”）

- 不为 Director 在模拟阶段新增预算项；若实测超 `BUD-EVT`，先降级为 `BUD-VIEW`/离线。
- 不把 50 条模式全开在热路径：默认启用 ≤30 条，其余 `enabled=false` 或在面板/离线重算。
- 不做“每事件 LLM 扩写”；不在每 tick 调用 LLM；不做 5,000 卡全排序每 tick。
- 不做 D-deep 权威状态直到 §4 原型通过且拿到预算/存档实测。

---

## 4. 原型验证计划

> 目标：用最小可跑代码回答三个问题——① “导演 + 故事卡”是否真的让观察体验更好且**零副作用**；② “神话记错/传闻/信仰”派生演化是否可确定性复现且不膨胀；③ 预算是否守得住。原型放 `prototype/idea-05/`（或 `prototype/sim-core` 旁的小 crate），**不改** `repos/`、`web_refs/`、其它蓝图文件；产出 `synthesis/ideas/I-05-living-world-director/experiment.md`（若做）。

### 4.1 原型一：`Director + StoryCard` 十年故事回归（P0，优先）

- **形态**：Rust 小 crate / `wb_headless scenario` 雏形；输入 = 确定性事件流（两种来源：① 用 22 章夹具/合成生成器产出 10 年=4,000 tick、约 12,000 条 `HistoryEvent`（含 12 条模式命中序列与噪声）；② 可选接入 `prototype/sim-core` 或已有 demo 事件导出）。加载 `story_patterns.ron`（12 条 → 试 30 条）+ `stories.ron` 模板 + `director.ron`。
- **流程**：按事件升序跑增量 `SiftEngine` → 产出 `StoryThread`/`StoryCard` → `director_pick` 每 100 tick / 每次新卡 → 输出 `metrics.json`（SIFT 耗时分布、每 tick 新卡数、每年 top-10、Director 选取列表、`sift_backlog`、内存峰值、确定性哈希）。
- **指标与验收**：

| 指标 | 目标/阈值 | 方法 |
|---|---|---|
| `world_hash` 不变 | 调用前后逐字节相等 | 内存快照或账本哈希；`director_readonly_worldhash_unchanged` |
| 确定性 | 同输入两次运行输出 JSON 哈希一致；种子 135/136/3271 各跑一次并记录 | `director_deterministic_replay` |
| SIFT 摊销耗时 | ≤0.05 ms/tick（1024² 量级）或按 12,000 事件/年折算事件成本 ≤1.7 µs/事件 `[推算]` | 计时统计（用 `std::time::Instant` 仅基准，不进模拟逻辑） |
| 峰值/游标 | 突发 tick 不丢事件（`sift_backlog` 归零或可续跑完成）；不超预算 | 注入 200 事件/tick 突发夹具 |
| 故事质量（人工 rubric） | 每年 top-10 中 ≥6 条“可读、因果完整、引用事件存在”（2 人盲评 10 分制 ≥7） | 模板渲染文本 + `cited_event_ids` 校验 |
| 去重/冷却 | 同 `(pattern, subject)` 2000 tick 内不重复；重叠 ≥80% 只留高 salience | 断言 + 统计重复率 |
| 故事卡上限 | ≤5,000 卡；超限按 `salience`/时间淘汰（派生表） | 长跑（40,000 tick 可选） |
| Director 输出 | 每次 ≤5 条；每 tick ≤1 条；静默期生效；题材分布不偏科（Top 5 模式占比 ≤70%） | 配置断言 + 分布统计 |
| 性能隔离 | 不在 8 阶段内；总耗时（含解析/渲染）仅作参考，不设模拟预算 | 记录 `host`/`data_hash`/种子 |

- **交付**：`metrics.json`、`stories_top10_seed3271.md`（人工可读的 10 张卡）、`experiment.md`（含对比基线：只有 SIFT 无 Director vs 有 Director 的选取列表）。

### 4.2 原型二：`RUMOR / 信仰 / 神话` 派生演化（P1）

- **形态**：在 06 `BeliefStore`/`RUMOR` 与 21 `FAITH`/`Favor` 的简化模型上跑 10 年：2,000 具名个体、12 信仰、12 条故事模式、1,000 条 `importance≥40` 事件；额外开启 C-04 失真派生、C-12 `StoryReach`、C-06 纪念日（展示版）。
- **指标与验收**：

| 指标 | 目标/阈值 | 说明 |
|---|---|---|
| `BeliefStore` 有界 | 每人 ≤16 条；满时按 `(confidence, learned_at, subject)` 淘汰 | 06 §6.2 规则 |
| 传播衰减 | 1 跳 90/70；每跳 ×0.6、下限 20；多跳 ≤3；TTL 生效 | 06/22 规则 |
| 失真率可调 | 每跳失真概率与档位来自 `legend_distortion.ron`；同种子确定性；事实账本零改动 | `legend_fact_immutable` |
| 纪念日 | 到周年 tick 触发；每文化/信仰 ≤4；无撞槽；`favor` 变化在阈值内 | `memorial_fires_on_anniversary_tick` |
| 性能 | 传播/失真/纪念日全部不进每 tick 热路径；RUMOR 周期 10 摊销 ≤0.02 ms/tick `[推算]` | 计时统计 |
| 回放 | 同 seed+事件流两次运行 `BeliefStore`/`StoryReach`/`MemorialFestival` 哈希一致 | 确定性 |
| 与决策隔离 | 决策代码不读 `LegendEntry`/`StoryReach`（源码检索） | `legend_no_rule_read` |

### 4.3 原型三（可选）：`wb_app --screenshot` 故事流界面验收

- **形态**：在 `wb_app` 既有截图测试上增加一张“故事流 + 因果树 + 视角对照”截图；输入固定 `metrics.json` 的 top-5 故事；断言：中文不溢出、AI 文本标注可见（若开）、因果树节点 ≤64、静默按钮可用。
- **验收**：截图对比通过（人工 rubric：可读、重点突出、无信息过载）；不写模拟状态（截图前后 `world_hash` 不变）。

### 4.4 原型与主线的衔接

- 原型通过后，把纯函数与数据结构（`director_pick`、`legend_distort`、`StoryReach` 聚合、`memorial_check`）迁入 `wb_api`/`wb_sim::history` 派生模块（只读），由 22/11/26 章以正式章节+V0–V4 用例验收；**未迁移前不得把原型数字写成蓝图承诺**（按 `SHARED_CONTEXT.md:58` 原型迁移门，标 `[原型未迁移]`）。
---

## 5. 开放问题与风险

### 5.1 设计层风险

| # | 问题/风险 | 表现 | 缓解 | 重访/裁决触发条件 |
|---:|---|---|---|---|
| R1 | **叙事过度介入破坏涌现** | Director 为了让故事“好看”而选择/放大/压制事件，世界变成脚本剧 | Director 只读、只排序/推送；绝不改事件概率、不改事实、不改随机；所有“效果性”东西走 21/08/06 的 owner 通道并单独立项 | 任何“让导演影响事件生成”的提案出现时 |
| R2 | **玩家被牵着走 / 通知疲劳** | 故事流推送太多、太吵，观察变成任务 | 每 tick ≤1、每次 ≤5；静默期/静默模式；订阅主题；玩家可完全关掉 Director（默认模板层仍可读） | 用户测试中“关掉故事流”比例 >30% |
| R3 | **“记错”与事实冲突** | 玩家/规则把传说当事实，或传说污染 `world_hash`/事件结算 | 派生层 `is_fact=false`；UI 强制“传说/市井传言”水印；规则/决策/事件不读传说；清空 14C 后 `world_hash` 不变（测试） | 若任何系统需要读传说（例如 06 `BeliefKind::Legend`），必须单独变更评审 |
| R4 | **确定性/回放被破坏** | Director/失真/模板用了墙钟、相机、HashMap 顺序、全局随机 | 全部纯函数 + `BTreeMap`/排序 `Vec` + 固定 salt 的派生流；SMOKE 测试 135/136/3271；不读相机（D-02/C-03） | 任一 `det` 测试失败 |
| R5 | **内容量成本失控** | 30–50 条模式 + 视角变体 + 模板 ×6 tone 维护不起 | 分层：高频模板多 tone，其余中性；新模式默认 `enabled=false`；每模式必须带夹具；内容 lint | 内容制作超过 §3.6 估算 2 倍 |
| R6 | **存档/内存膨胀** | 14C 派生表（卡 5,000 + 传说 5,000 + 传播度 + 剪辑）占存档体积；`GATE-11` 1024² ≤8 MiB 压力 | 14C 可重建（读档重建可接受首帧慢）；上限 + 淘汰；压缩；不把大文本存 14C（只存 key+args） | 存档实测超 `GATE-11` 80% |
| R7 | **D-deep 新权威状态引入复杂度** | 圣典/纪念日/仪式/声望进 16D + `world_hash` + 读档迁移，牵动 12/21/08/06/13 | 一律先做派生展示版；权威版单独立项 + R0 变更 + 预算/确定性原型 + 迁移器 | 原型二/玩家需求验证后 |
| R8 | **LLM 幻觉/漂移/成本/隐私** | 说书人编造事件、模型升级后录制不可用、Key 成本或外发风险 | 24 章全套：默认关、候选闭集、`cited_fact_ids ⊆`、录制回放 D11、模板 fallback、预算熔断、本地优先、`redact_names`、UI 标注 | 24 章既定（O-24-*），I-05 不新增风险面 |
| R9 | **多视角/失真文本的价值观风险** | 贬损/偏见/虚假信息类文本在游戏内被误读为现实主张 | 文本限定在虚构世界；词表审校；可关；不生成现实群体/人物指涉；公开部署遵循 24 §7 内容治理 | 公开部署/发行审核 |
| R10 | **联机不一致** | 各端故事流不同、或 Director 状态被误同步/写入锁步 | 只读派生、各端同账本重算；不解锁新网络消息；主机广播 `NarrativeRecord` 既有约定；联机验收只断言 `world_hash` 一致 | 联机测试（P2） |
| R11 | **与 I-06/回放职责重叠** | 回放剪辑清单与时间机器功能边界不清 | 明确接口：I-06 提供 tick 跳转/重放；I-05 只给 `HighlightReel` 清单（无视频、无渲染） | I-06 立项时对齐 |
| R12 | **内容本地化/无障碍** | 中文模板/童谣/视角变体在其它 locale 缺失或质量差 | key+args 模板与 locale 分离；缺 locale 回退 zh-CN 并在 UI 标注；文本可朗读/可复制 | 多语言支持立项时 |

### 5.2 开放问题（待辩论/待裁决）

1. **Director 是否必须可复现？**（推荐：是。虽是视图，但回放/截图测试/联机/Mod 都需要确定性顺序。）
2. **Director 默认开还是默认关？**（推荐：模拟无关、默认开“轻量档”；LLM 说书人默认关；两者分开。）
3. **“神话记错”的失真由模板还是 LLM 产生？**（推荐：首版 100% 模板 + 数据化规则；LLM 仅可选润色。）
4. **纪念日是否应影响 `favor`/市场/心情？**（推荐：首版仅展示 + 既有 `Thought` 轻微效果，不改市场/库存；权威版单独立项。）
5. **预言是否允许影响 AI 决策？**（推荐：禁止；只做事后匹配。否则等于隐式导演。）
6. **`StoryPattern` 的目标数量？**（推荐：热路径 ≤30 条启用、总表 30–50 条；多出者离线/按需。）
7. **是否需要共享“年度高光/年鉴”作为跨文化统一输出？**（推荐：是，但它是展示汇总，不是事实。）
8. **新、旧 `tone` 模板是否要进入 `ContentDiagnostic` 级别？**（推荐：是，未知 tone/缺占位符启动即报错。）

---

## 6. 辩论题清单（≥8 题，供 `debate.md` 使用）

> 每题给：题目 / 正方主张 / 反方主张 / 裁决需要的关键证据或原型。

1. **D-1：Director 应作为只读视图派生，还是正式 `SystemId`（0x0095 `DIRECTOR`）并进阶段表？**
   - 正：正式系统号便于统一调度/存档/测试/Mod；可挂 400 tick 与 `BUD-VIEW`。
   - 反：只读派生无需系统号；`0x0095` 属保留区，走 R0 变更有成本；视图线程/ SIFT 后置即可；少一个契约面。
   - 需证：原型一证明“纯函数 + 视图线程”能满足 5,000 卡性能与回放；R0 是否认为“仅视图类无需号”。

2. **D-2：Director（或任何叙事层）能否影响事件生成的概率/节奏（B-full）？**
   - 正：L4D/RimWorld 的 Director/Storyteller 都调强度与事件；纯只读可能“有故事但不好看”。
   - 反：会让呈现层反向写模拟，破坏 D-02 确定性、`world_hash`、联机锁步、公平与涌现；且需新增系统/预算/内容；22/21 已把“谁来产生事件”归 owner 章。
   - 需证：任何“调概率”提案必须给出确定性实现（只用派生种子）、不破坏 `world_hash` 等价、性能预算与回放测试；否则驳回。

3. **D-3：预言（Prophecy）是否允许被 AI/文明读取并促使其自我实现？**
   - 正：真实历史里预言会驱动人行动，戏剧性更强（“他们因为相信而去做”）。
   - 反：等于隐式导演/宿命论；需要让决策层读 `EventLog` 以外的数据，违反“决策只读 `Belief`”；可能被玩家/内容利用制造必成事件。
   - 需证：若做，必须作为 06 的 `Belief` 新类型 + 显式规则 + 可关闭；且只能经 06/21 既有通道，不影响确定性。

4. **D-4：神话“记错”应是纯派生展示，还是写入权威（如 `Faith.tenets`/圣典表）并影响规则？**
   - 正：只有影响规则，传说才“有后果”；圣典/教义能驱动战争、改信、朝圣。
   - 反：新增权威状态 = 新字段/入档/哈希/迁移/平衡/测试；易与事实混淆；展示层已能提供大部分乐趣。
   - 需证：原型二展示派生版玩家价值；若权威版，需 R0 变更 + 存档体积/迁移测试 + 经济/信仰平衡评审。

5. **D-5：`StoryPattern` 从 12 扩到 50 条值不值？还是 20 条 + 组合式模板更划算？**
   - 正：更多模式=更多可识别叙事；内容即产品。
   - 反：每条要夹具/验证/调参；热路径预算紧；同质化的“换皮模式”边际收益低。
   - 需证：原型一按 salience/人工 rubric 比较 12 vs 30 vs 50 的“每年可读故事数”和成本；接受边际递减拐点。

6. **D-6：LLM 说书人（C-08）应新增独立任务，还是扩展现有 `StoryExtend` 的 `tone` 参数？**
   - 正（独立任务）：风格/长度/输入不同，便于单独预算、录制、回放与测试。
   - 反（扩展）：少一个任务少一份维护与 schema；`StoryExtend` 已有 `cited_fact_ids` 约束与录制。
   - 需证：24 章任务注册表的维护成本评估；`test_mode`/`template_fallback` 覆盖；录制键是否需新增字段。

7. **D-7：纪念日（C-06）首版应只是“日历展示”，还是立刻参与 `favor`/心情/市场？**
   - 正（参与）：纪念日不参与经济/信仰就只是文本；`festivals.ron` 已有先例。
   - 反（仅展示）：任何数值影响都需权威存储（16D）+ 读档/哈希 + 平衡；固定 16 节日已够。
   - 需证：原型二测“纪念日 favor/Thought 增量”是否导致 `favor` 漂移/失衡；存档体积影响。

8. **D-8：多视角叙事重写（C-07）是否必须 LLM 才能有质量，模板能否达到可接受？**
   - 正（LLM）：不同文化的口吻/立场需要自然语言生成。
   - 反（模板）：24 章默认关闭；模板可组合 tone（中性/歌颂/贬损/虔敬/哀悼）+ 关键 args 足够；LLM 只做增益。
   - 需证：用同一事件生成 6 种模板文本做 2 人盲评（可读性/区分度 ≥7/10 才接受纯模板）。

9. **D-9：回放剪辑（C-09）是否属于本作范围？与 I-06 时间机器如何分工？**
   - 正：高光回放是传播与回顾的杀手锏；清单式实现成本可控。
   - 反：依赖回放浏览体验、焦点实体死亡/迁移、跨版本不可用；可能是“锦上添花”而非核心。
   - 需证：I-06 的能力边界；原型做 1 张卡的 3 段清单 + headless 校验；评估与“时间机器”的 UI 复用率。

10. **D-10：联机下 Director 输出是各端确定性派生，还是主机广播？**
    - 正（各端派生）：零新网络消息；同账本同结果；自然。
    - 反（主机广播）：可处理 Mod/内容差异；各端可见集不同时更一致。
    - 需证：锁步下 `EventLog`/`StoryCard` 是否各端逐字节一致（应有）；若一致则各端派生更简单；测试 `net_two_instance_equal` 扩展。

11. **D-11：“玩家神力行为被解读为神迹”（C-10）是否应反向修改 `Favor` 之外的规则（如稳定度/合法性）？**
    - 正：神力应该像“天意”，影响王权合法性（08 稳定度/忠诚）。
    - 反：21 已有 `Favor`→自动奇迹/天谴→`Modifier`/灾害；再加一链会影响平衡与预算；08 稳定度公式 owner=08。
    - 需证：若做，仅通过 21/08 既有 `Fact` 与 `Modifier`，给出数值表与平衡测试；否则只做模板展示。

12. **D-12：叙事扭曲/多版本是否应默认开启，还是作为“高叙事模式”开关？**
    - 正（默认开）：活世界的核心特色，默认关等于没人看到。
    - 反（开关）：失真文本可能误导/困惑新玩家；与“史实可查”承诺有张力。
    - 需证：新手 5 分钟测试中理解度；UI 水印/对照是否足够；若困惑率高则默认关但推荐开启。

13. **D-13：贵族/英雄“称号”是由 06 `NameRecord.titles` 扩展，还是 22 故事卡临时显示？**
    - 正（06 权威）：称号应进入 `NameRecord`、`world_hash` 与命名显示。
    - 反（22 派生）：避免改 06/哈希；故事卡显示“故事中的称呼”即可。
    - 需证：06 是否接受新 `Title` 枚举/动态称号；存档/命名显示回归；若只需展示则派生。

14. **D-14：是否应把“故事知晓度”纳入 `salience` 的正式公式？**
    - 正：传播广的故事更值得看，符合 salience“波及人数”已有项。
    - 反：22 §5.3 公式已冻结（1434/819/614/410/410/410）；改公式影响回归与既有夹具；可由 Director 加权而不改公式。
    - 需证：原型一对比“改公式 vs Director 加权”的排序差异；若前者无显著收益则维持公式不变。

---

## 附录 A 外部案例与理论锚点（摘要）

> 证据等级：以下均为百科级二手来源（`[网页摘要 2026-12-17]`，详见 `web_refs/idea-05/SOURCES.md`），仅用于说明机制存在与术语，不用于性能数字或实现细节；项目内锚点以蓝图/R0 为准。

1. **Left 4 Dead（AI Director）**：动态处境→敌人/物品投放→“constant tension and new experience each playthrough”；通过 VFX、动态音乐、角色交流调气氛；另有并行的 music director 按体验混音；Valve 称 “procedural narrative”（Wikipedia `Left_4_Dead`；Booth AIIDE 2009 PDF 未取得原文，`[待验证]`）。
2. **RimWorld（AI Storyteller）**：故事生成器定位；自动分析玩家当前处境后选择“最有叙事价值”的事件；Cassandra（张弛）/Phoebe（更多 downtime）/Randy（随机刺激）三种节奏（Wikipedia `RimWorld`）→ 支撑我们的“节奏档参数化、Director 可配置”。
3. **Dwarf Fortress**：世界生成→程序化历史→Legends 模式（人物/遗址/地区/文明可查，可导出 XML）→ 玩家社区自发生成故事（Boatmurdered）；“Losing is Fun!”；Wikipedia 未单列 myths（`[网页摘要 2026-12-17]`）；内部 `ext-research-worldsim-projects.md:209-232` 补充“生成→校验→拒绝重试”。
4. **Wildermyth**：手工+程序混合；“角色在战斗中因个性/关系生成漫画分镜”；角色衰老/特质/友谊敌对（Wikipedia `Wildermyth`）→ 支撑“角色级长期弧线靠事件记录+筛选，而不是脚本”。
5. **Crusader Kings III**：Event Packs（Friends and Foes 100+ 事件）、特质/压力、王朝与 Renown、后续加 “legends” 建王朝合法性；GameSpot 评 “procedural narratives” 但“故事引擎不转时行动僵硬”（Wikipedia `Crusader_Kings_III`）→ 支撑“制度/事件池+合法性叙事”，也警示“模板同质化”。
6. **Façade**：drama manager + A Behaviour Language + believable agents；管理器安排故事事件并引导到张力与结局；三种结局；Mateas & Stern 2000–2005（Wikipedia `Façade_(video_game)`）→ 支撑“导演选择 story beats、维系张力”的理论来源（但 Façade 是强编排，我们只做弱排序/只读，避免破坏涌现）。
7. **Interactive storytelling 学术总览**：drama manager 是三大架构组件之一（user model、agent model、drama manager）；职责=选择/排序 story beats、跟踪故事世界变量、修补矛盾；系统列表（Oz、IDA、U-DIRECTOR、MADE、ASD、PAST…）；文献（Mateas & Stern 2003；Arinbjarnar et al. 2009 等）（Wikipedia `Interactive_storytelling`）。
8. **Emergent narrative**：英文维基重定向到 Nonlinear gameplay，无独立定义（Wikipedia `Emergent_narrative`）→ 说明“涌现叙事”更像行业/学术实践词；本项目的可执行定义应沿用 `synthesis/themes/16-social-simulation-narrative.md`：**涌现叙事 = 事件史 + 事后筛选（模式 DSL + salience） + 模板/LLM 只读扩写**。
9. **Bad North**：Wikipedia 无 emergent narrative 描述（`[网页摘要 2026-12-17]`）；本报告不引用为证据。
10. **未取证**：James Ryan（Story Sifting 学术）站点 TLS 失败；Versu 无维基条目；arXiv API 无输出 → 均标 `[待验证]`，不写成已有证据。

## 附录 B 证据锚点索引（文件:行号）

| 主题 | 锚点 |
|---|---|
| IDEAS LAB 规则 | `synthesis/ideas/README.md:1-22`；`synthesis/ideas/IDEAS_REGISTRY.md:5-9` |
| I-01 格式/风格 | `synthesis/ideas/I-01-scriptable-creature-api/exploration.md:1-20`（标题块/证据口径/A-D 路线/术语） |
| I-03 裁决（数据 DSL/内容加载） | `synthesis/ideas/I-03-content-api-system/verdict.md:9-23` |
| SHARED_CONTEXT 裁决 | `SHARED_CONTEXT.md:46-145`（§5–§14）；M-08-2/4/5 `:102-105`；M-09 `:110-145` |
| R0 关键行 | `CONTRACTS-R0.md:15`（口径速查）、`:236`（FAITH 0x006E）、`:249-251`（CHRONICLE/NAMING/NARRATIVE）、`:256`（STORY_SIFT）、`:262`（RUMOR）、`:264`（DOOM）、`:270`（保留区 0x0095–0x009F）、`:304-305`（阶段 7/8 列表）、`:412-425`（FreqSpec 草案）、`:594-621`（存档段 0–22）、`:610/612/617/618`（段 14/16/21/22）、`:621`（表约束）、`:750`（GATE-06）、`:759`（GATE-15）、`:820-834`（变更流程） |
| R0 预算/门禁 | `CONTRACTS-R0.md` C-04 表行（`〔R0:C-04/BUD-EVT〕`、`STG-SUM`、`TIER-02`、`GATE-09/11/15`） |
| 22 章 | `22-…md:7`（一句话结论）、`:38-52`（三层模型）、`:59-98`（HistoryEvent）、`:161-188`（入账门槛）、`:232-246`（Fact/Narrative 分离）、`:270-298`（因果链）、`:361-497`（编年史）、`:498-584`（ObserverView）、`:586-651`（importance/salience）、`:655-885`（Story Sifting）、`:824-841`（12 模式）、`:867-885`（准入/LLM 边界）、`:936-991`（命名/历法/时代）、`:983-1048`（时代/末日/接口）、`:1052-1119`（性能/确定性）、`:1125-1161`（存档/哈希）、`:1249`（S0–S4 回归） |
| 24 章 | `24-…md:7-13`（结论/三层）、`:20-48`（不变量 INV-24-*）、`:52-63`（合法/禁止岗位）、`:80-118`（数据流）、`:541-557`（Adjudicator）、`:572-578`（候选 ≤20）、`:580-598`（双 System/外交）、`:609-646`（录制/回放）、`:675-747`（阀门/预算/年估算）、`:753-774`（配置项）、`:776-779`（预算边界）、`:805-820`（接口）、`:900-910`（不做什么） |
| 21 章 | `21-…md:113-132`（边界表）、`:794-799`（Faith/神话边界）、`:803-846`（RON 样例/validate）、`:877-904`（Favor/自动奇迹/传播）、`:906-927`（神话生物/遗迹/传播）、`:929-944`（末日/FSM） |
| 06 章 | `06-…md:850-875`（Event/EventKind）、`:876-899`（Fact/Belief/1 跳）、`:901-943`（LifeEvent 引擎）、`:944-973`（24 个 LifeEvent）、`:979-991`（NameRecord/称谓）、`:1009-1026`（BeliefStore 有界/投影） |
| 08 章 | `08-…md:464-527`（Culture/传播）、`:529-553`（Faith/FaithState/信仰结算 owner=21）、`:1019-1045`（编年史 §9.3） |
| 内容世界观 | `CONTENT_WORLD_LORE.md:665-707`（历法/16 节日）、`:709-771`（27 编年史模板）、`:773-803`（12 条故事模式）、`:807-840`（命名） |
| 证据台账/预算 | `evidence-ledger.md:407`（EV-P01 CA 1.79 ms）、`:421`（EV-P15 分频调度 0.103 ms/100 万）、`:456-459`（EV-P29–P32 内容/规则匹配 7.30 µs/44.6 µs）、`evidence-ledger.md:459`（1000/20000 规则匹配漏斗）；`PERF_BUDGET.md:225-248`（档位/预算口径）；`ext-research-llm-narrative-local.md:259-296`（价格/年成本） |
| 外部来源 | `web_refs/idea-05/SOURCES.md` §1–§12 |

## 附录 C 局限声明

1. 本报告**未运行任何原型**；§3 的所有耗时/成本均为 `[推算]`/`[估算]`/`[设计初值]`，必须由 §4 原型与 `wb_headless bench` 实测，不得把本报告数字当验收阈值。
2. 外部案例仅取得百科级二手摘要（WebFetch 2026-12-17）；L4D AI Director 一手 PDF、James Ryan 的 Story Sifting 论文、Versu 条目均未取得原文，标 `[待验证]`；不依据它们做实现细节断言。
3. 本报告不修改任何蓝图正文与 R0 契约；§2.5 所列“改动点”均为对 22/24/21/06/08/11/16/26 章 owner 的**提案**，需各章 R2 采纳并经主进程裁决；涉及新字段/新系统号/新段子块的，一律走 `CONTRACTS-R0.md:820-834` 的 `[CONTRACT-CHANGE]`。
4. 本报告未展开“多语言本地化”“Mod 内容分发/版权”“公开部署审核”等细节；这些属 23/24 章与发行阶段事项。
5. 所有“推荐/驳回/延后”仅为本探索子进程的建议，最终由主进程裁决与 `debate.md` 辩论结果为准。


