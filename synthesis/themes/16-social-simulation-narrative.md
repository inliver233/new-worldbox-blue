# 专题 16：社会关系、涌现叙事与 Story Sifting

> 专题定位：把“每个生物/人都有自己的理由，可点开查一生”落到数据与算法——有向关系网、考虑式人生事件、结构化事件账本、分层编年史、自建故事筛选，以及百万级事件的存储与检索 | 核心相关项目：27-neighborly、03-worlds、36-df-structures、35-dfhack、37-procgen-links、25-fantasy-map-generator、33-zhulu-rebuild、32-worldbox-mcp、w03-keeperrl-wiki、07-keeperrl、06-rim-rs、28-cultivation-world-sim、29-phos、30-worldbox-llm、08-dwarfcorp、18-cataclysm-dda、01-ashfolk、16-veloren、19-citybound | 置信度：高（关系/人生事件/事件史/命名有源码级锚点）；Story Sifting 为全项目群零实现的自建设计，置信度中

## 一句话结论

《新世界盒》的社会叙事底座应为：**有向关系边表 + 可逆特质/社会规则 + 考虑式人生事件（补冷却/互斥/索引/因果）+ 只追加结构化事件账本（seq/parent/roles/payload）+ 分层编年史 + 自建故事筛选**；LLM 只做叙事润色且结果必落档。

## 执行摘要（≤600 字）

43 份材料里，社会叙事可分成四层证据：① **关系与规则**：`27-neighborly` 给出了唯一完整可抄的“有向关系边 + 可逆特质效果束 + 数据化社会规则”样本（`relationship.py:20-328`、`traits.py:87-107`、`effects.py:27-249`），但存在“查询即写入”“规则只在建边时快照”“撤销 bug”等实锤缺陷；`28-cultivation-world-sim` 的关系双轨（数值 + 身份，阈值/迟滞/冷却/年度回归）与 `01-ashfolk` 的部落立场滞回是最稳的数值范式。② **人生事件**：`27` 的 `LifeEvent` 三件套 + “带否决算术平均 + ≥0.5 阈值门控 + 加权抽 1”是宏观/离屏角色的默认范式（`life_event.py:288-318`、`systems.py:782-835`），但必须补冷却/互斥/候选索引/`parent_seq`/每周期预算，否则会出现每月必离婚、儿童离村、重婚等反例。③ **事件史与编年史**：`36-df-structures` 的“多态历史事件 134 类 + 分类索引向量 + 事件集合 + 纪元”与 `33-zhulu-rebuild` 的分层裁剪编年史（永久/重要/小事件 + 时间桶 + 软上限）是正例；`03-worlds` 只有 10 秒淡出的瞬态通知、`30-worldbox-llm` 刷新即归零，是明确反例。④ **Story Sifting**：42 份材料**零实现**（`27` 明确无模式/过滤器/重要性排序；`37` 对 Tarn Adams/Story Sifting 检索 0 命中），必须自建：模式 DSL（角色约束/时间窗/序列/因果链/聚合）+ 重要性评分 + 模板/LLM 只读事件 ID。

**最大分歧**：G19——关系图 + 人生事件 + 事件史（`27`）vs DF 式全局历史事件集合 vs 无持久历史（`03`/`30`）；以及 Story Sifting 放在在线（随模拟）还是离线（查询时）。**裁决**：个体层用 `27` 式人生事件，宏观层借 DF 式多态事件 + 集合，统一写入一份只追加事件账本；编年史在线分层落盘，sifting 在线只做轻量 salience 标注、重规则离线/按需查询；LLM 只润色、落档、熔断。**对自研首要行动**：先把 `RelEdge`、`EventRecord`、`ChronicleEntry`、`LifeArchive.milestones` 四个结构定稿，再谈界面与 LLM。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 27-neighborly | LifeEvent 三件套、带否决均值、加权抽签、事件史、有向关系、可逆特质、社会规则、常去地点、SQL 导出 | 强（源码精读 + 2 篇深挖） | `27-neighborly:src/neighborly/life_event.py:288-318`；`systems.py:782-835`；`components/relationship.py:20-70`；`helpers/relationship.py:18-97,206`；`effects/effects.py:180-249`；`data_analysis.py:128-150` | 唯一完整的“月步社会事件抽签器”；无坐标无日程无冷却无 Sifting；多个可逆性与接线缺陷 |
| 03-worlds | 事件驱动跳日期、WorldEvent 排程、局部确定性 RNG、格级人口群、Mod 表达式决策、瞬态 toast | 强（源码 + 深挖） | `03-worlds:Assets/Scripts/WorldEngine/World.cs:1347-1362,2272-2286`；`2D/EventMessagePanelScript.cs:15-35`；`Groups/CellGroup.cs:2265-2300,2393-2412`；`Terrain/TerrainCell.cs:960-978`；`RngOffsets.cs:1-48` | 历史只有 10 秒 toast、不入档；事件排程与局部哈希 RNG 可抄；“历史必须持久化”的反面教材 |
| 36-df-structures | 134 类 history_event、world_history + hf_* 索引、history_event_collection、era、unit 关系/需求/情绪/记忆、年度日程桶、entity_population | 强（129 XML + 手册） | `36-df-structures:df.history_event.xml:153-175`；`df.history.xml:233-252`；`df.history_collection.xml:28-70`；`df.personality.xml:1326-1340,1408-1415,1462-1467`；`df.unit.xml:1571-1620,2725-2740`；`df.world.xml:455-476` | 社会叙事数据模型的“天花板”参照：多态事件 + 集合 + 倒排索引 + 分层记忆/需求/情绪 |
| 35-dfhack | world_history 剖析、EventManager 轮询差分、timestream 取模表、Persistence 旁路存档 | 强 | `35-dfhack:library/modules/EventManager.cpp:427-440,550-575,1300-1312`；`plugins/timestream.cpp:103-118`；`library/modules/Persistence.cpp:190-212` | 无回调时用轮询差分推导事件会误报；旁路存档无版本；取模表是错峰调度的一手线索 |
| 37-procgen-links | 42 条链接索引、Tarn Adams/Story Sifting 缺口核查、Village/neighborly 二手线索 | 中（资料清单） | `37-procgen-links:external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21`；`external/_extracted/34.md:1-20`；`README.md:33` | 清单不含 Tarn Adams 一手资料；DF 原则只能二手反推；Village 明言受 DF 历史生成启发 |
| 25-fantasy-map-generator | `pack.events` 五类事件二分插入、remap/repair、语义两步命名、重名三级、确定性战斗 6 tick 一回合 | 强 | `25-fantasy-map-generator:src/model/story/events.ts:1-30,248-272`；`src/model/society/names/meanings.ts:163-180`；`src/model/political/states-generator.ts:456-470`；`src/model/political/battle/battle-scale.ts:1-10` | 回溯式事件账本 + 语义命名 + 局部 PRNG 是生成期/开局历史的最佳范式 |
| 33-zhulu-rebuild | ChronicleManager 分层裁剪、无嗣继承纯函数、党争政变条件、LLM 史官异步队列、评语落快照 | 中强（源码注释丰富） | `33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:75-130`；`Scripts/Domain/NoHeirResolver.cs:61-92`；`Scripts/Domain/FactionPoliticsManager.cs:131-143`；`Scripts/Interop/LlmCommentStore.cs:25-44`；`Scripts/Interop/LlmEmperorService.cs:70-112` | 编年史分层 + 时间桶 + 软上限 + 亡国归档；LLM 评语必落快照；“非确定 LLM 纳入确定存档” |
| 32-worldbox-mcp | WorldBox 对象模型反编译笔记、Actor/Kingdom/City、query_actors 线性扫描、MapStats 终身计数 | 中（第三方反射） | `32-worldbox-mcp:docs/game-api-notes.md:15-60`；`mod/src/WorldBoxBridge/Commands/Read/QueryActorsCommand.cs:144-175` | WorldBox 只有“骨架”关系；无二级索引；alive 与 lifetime 双计数值得抄 |
| w03-keeperrl-wiki | 移民多条件加权、Luxury 双用途、部落触发条件表、Effect 链 | 中 | `w03-keeperrl-wiki:Gameplay/Immigration_Requirements.md:9-23`（转引）；`Modding/ModTutorialChapter3.html:448-500`（转引） | 社会流动与 AI 可用“条件表 × 概率”而非行为树 |
| 07-keeperrl | 效用行为栈、TaskMap 惰性任务池、村庄触发器概率上界取 max、决斗/赎金/伏击 | 中强 | `07-keeperrl:village_behaviour.cpp:73-110`；`reports/07-keeperrl/REPORT.md:200-224` | 冲突/外交可用“触发器概率表 + 组队任务”；叙事母题（决斗、赎金）可由数据驱动 |
| 06-rim-rs | ThinkTree、WorkGiver、预留、哈希错峰、心情/想法 | 中强 | `06-rim-rs:crates/rimworld_sim/src/think.rs:222-252`；`sim.rs:1356-1380`；`hash.rs:8-39` | 事件/思考按稳定 ID 错峰；心情来自可累加 Thought |
| 28-cultivation-world-sim | SQLite 事件/观察者四表、1 跳亲密传播、视角重写、关系双轨（迟滞/冷却/回归）、事实/小故事分离 | 强 | `28-cultivation-world-sim:src/classes/event_storage.py:91-118`；`close_relation_event_service.py:15-58`；`event_renderer.py:10-42`；`event.py:14-45`；`relation/relations.py:69-141`；`static/config.yml:147-175`；`story_event_service.py:16-62` | 观察者传播与“角色所知”投影的最佳工程样本；LLM 关系增量钳制 [-6,6] |
| 29-phos | 延迟后果队列、nation_brief/dynamic_brief 记忆前缀、外交表演/裁判、数据质量（714/1544 不对称关系） | 中 | `reports/29-phos/REPORT.md:358-365`；`reports/29-phos/SUMMARY.md` | 记忆前缀与延迟后果可抄；关系必须不对称且做构建期 lint |
| 30-worldbox-llm | 纯 LLM 状态转移、双 System 隔离、三级降级、无持久化/无历史 | 弱（反面教材） | `reports/30-worldbox-llm/REPORT.md:381-396`；`server.js:333-344` | 无历史/无因果/无版本 = 不能做“可追溯一生” |
| 08-dwarfcorp | Happiness=50+ΣThought、Thought 过期/去重/来源、欠薪与朋友死亡→罢工离职 | 强 | `08-dwarfcorp:DwarfCorp/Components/AI/DwarfThoughts.cs:55-72`；`DwarfAI.cs:605-625`；`reports/08-dwarfcorp/REPORT.md:209-214` | 可解释心情链的最小实现；“想法”是叙事原子 |
| 18-cataclysm-dda | 离屏 horde_entity 代理、多态长动作、活动系统、行为树 + oracle | 中 | `18-cataclysm-dda:src/horde_entity.h:15-50`；`reports/18-cataclysm-dda/REPORT.md:176-199` | 宏观代理与“长动作”生命周期可借鉴；离屏不保留完整对象 |
| 01-ashfolk | 部落 Relation 双向状态、立场滞回、世仇/停战/使节、袭击紧迫度、分家带 originId、编年史 stories | 中 | `01-ashfolk:src/simulation/society/rivalry/relations.ts:25-75`；`raid-campaigns.ts:273-300`；`reports/01-ashfolk/REPORT.md:304-311` | 群体级关系的滞回与回归公式；亲缘用 originId 判定；编年史由关系事件触发 |
| 16-veloren | rtsim 离屏表、Report TTL、Sentiment 阈值/衰减/容量上限、ActorId 跨模式 | 中 | `16-veloren:rtsim/src/data/actor.rs:35-55`；`rtsim/src/lib.rs:155-215`；`server/src/rtsim/tick.rs:645-675`；`rtsim/src/data/report.rs:25-63`；`rtsim/src/data/sentiment.rs:109-150` | 流言/情绪带 TTL 与容量上限；离屏 NPC 具名保留长期状态 |
| 19-citybound | Household 通用代理、graveness=-amount×importance、top5 缺口、市场撮合 | 中 | `19-citybound:cb_simulation/src/economy/households/mod.rs:50-70`；`reports/19-citybound/REPORT.md:226-242` | 家庭级需求→决策的最小可解释链；无全局工作队列 |
| 17-project-alice | POP 量化字段、修正袋 X-Macro、市场/价格、无头回归 | 中 | `17-project-alice:src/gamestate/modifiers.hpp:41-72`；`reports/17-project-alice/REPORT.md:399-406` | 宏观人口与修正元数据表；不适合个体叙事 |
| 09-goblin-camp | 需求自动生成 internal 作业、Faction goals、饥饿打断/同类相食 | 中 | `09-goblin-camp:Source/Entity/NPC.cpp:268-300`；`Source/Mechanism/Faction.cpp:203-232` | 需求可驱动行为；阵营目标是数据化列表 |
| 14-space-station-14 | HTN 异步规划器 4ms 队列/128 NPC、时间片预算、定向事件 | 中 | `14-space-station-14:Content.Server/NPC/HTN/HTNSystem.cs:20-40`；`reports/14-space-station-14/REPORT.md:560-573` | 仅少量关键个体上 HTN；重系统用预算 + 游标 |
| 13-widelands | 请求优先级公式、时间轮命令队列、确定性同步 | 中 | `13-widelands:src/economy/request.cc:282-302`；`reports/13-widelands/REPORT.md:290-307` | 社会/经济请求的优先级可数据化；延迟工作入时间轮 |
| 24-alien | 统计时间线自适应降采样到 ≤1000 点、谱系 ID | 弱 | `24-alien:source/Engine/Impl/StatisticsService.cu:122-160` | 宏观时间线可降采样存储；谱系是统计单位 |
| 04-songs-of-foss | 月度决策链、事件/延迟队列、编年史式月结 | 弱 | `reports/04-songs-of-foss/REPORT.md:560-572` | 显式月度流水线 + 数据化决策条目 |
| 23-thrive | 生态位/谱系/世界历史原型 | 弱 | `reports/23-thrive/SUMMARY.md` | 宏观历史在 23 中为原型，无叙事层 |
| 02-gaia-maker | 格级文明 6 时代、事件叙事、统计环形采样 101 条 | 弱 | `reports/02-gaia-maker/SUMMARY.md` | 行星尺度只做统计与文本事件，无个体关系 |
| 10/11-porcupine | NeedState 死分支、ScheduledEvent 可序列化、存档缺陷 | 弱（反例） | `reports/11-porcupine-fork/SUMMARY.md`；`reports/10-project-porcupine/SUMMARY.md` | “声明了需求但不接线”的典型反例 |

## 共识与最佳实践

### C16-01 关系是有向边、两端独立；用边表而非“每人一个好感标量”

- **机制/做法**：每条有向关系 `owner → target` 是一条独立记录，两端各自持有 `reputation/romance/compatibility/romantic_compatibility/interaction_score` 与边上的特质/规则；角色侧用 `outgoing/incoming` 双索引保证 O(1) 取边与 O(度数) 遍历。`27-neighborly` 把边做成独立 GameObject（`components/relationship.py:20-70`、`helpers/relationship.py:18-71`）；`28-cultivation-world-sim` 用 `RelationState` 把数值 `friendliness` 与身份关系集合分离（`relation/relations.py:69-141`）；`36-df-structures` 用 `relationship_ids[9]` 与 `unit_relationship_type` 把关系类型做成枚举索引（`df.unit.xml:1571-1620,2725-2740`）。
- **代表项目与锚点**：`27-neighborly:src/neighborly/components/relationship.py:20-70`；`28-cultivation-world-sim:src/classes/relation/relations.py:69-141`；`36-df-structures:df.unit.xml:1571-1620`。
- **为什么**：A 对 B 的好感与 B 对 A 可以完全不同（`29-phos` 实测 1544 条关系里 714 条不对称，说明对称化是数据质量事故）；边上可挂多种并存关系（同事 + 亲属 + 仇敌）。
- **代价**：边数 O(交互对数) 增长；`27` 每边一个对象、永不销毁，长跑内存与关系图线性膨胀（`27-neighborly:REPORT.md:459-464`）。
- **适用条件**：具名个体（L0/L1）；抽象人口层只保留统计（见 C16-04 与冲突 3）。

### C16-02 关系类型用边上的可组合特质/标签；数值分“情感基线 + 漂移速率”，冲击与漂移双通道

- **机制/做法**：`spouse/dating/friend/enemy/boss/employee/coworker/...` 是边上的 trait（可同时存在、可移除），不是单一枚举字段（`27-neighborly:plugins/data/traits.json:1-45`、`components/relationship.py:20-328`）。数值演化有两条通道：① 周期性小步漂移：每月以固定概率把 `reputation += compatibility`、`romance += romantic_compatibility`（`27-neighborly:systems.py:621-672`，深挖指出 `interaction_boost` 恒 1，漂移概率实际恒 0.10）；② 事件冲击：离婚扣对方 romance −25、分手 −15、解雇扣声望/浪漫（`27-neighborly:plugins/default_events.py:607-743`）。`28` 增加阈值分级（−60/−25/25/60）、10 点迟滞、12 个月冷却、年度向 0 回归 1–2 点（`28-cultivation-world-sim:static/config.yml:147-175`、`relation/relations.py:109-141`）；`01-ashfolk` 的部落立场带滞回（进入敌对 ≤−50、退出需回到 −35；`relations.ts:25-75`）。
- **代表项目与锚点**：`27-neighborly:src/neighborly/components/relationship.py:20-328`；`28-cultivation-world-sim:static/config.yml:147-175`；`01-ashfolk:src/simulation/society/rivalry/relations.ts:25-75`。
- **为什么**：可解释（每条边能看到“为什么变成敌人”）；漂移负责长期趋势、冲击负责剧情节点；迟滞/冷却防止阈值附近抖动与每月必变。
- **代价**：漂移每周期遍历所有 active 边，O(E) 成本；需限制“认识”人数（同聚落/同职业/家族/同地点）并按 LOD 懒建详细边。
- **适用条件**：有稳定 ID 的具名个体/家族/聚落/政权；抽象层不用。

### C16-03 特质与社会规则 = 可逆效果束 + 前置条件；按 `source` 撤销，查询时评估

- **机制/做法**：`Trait` 持 `effects: list[Effect]`，`apply/remove` 遍历效果；`StatBuff` 用带 `source` 的 modifier 并在移除时按来源精确撤销；`AddSocialRule` 把 `SocialRule(preconditions, effects, is_outgoing, source)` 挂到角色/关系（`27-neighborly:components/traits.py:87-110`、`effects/effects.py:180-249`）。`traits.json` 用 `AddSocialRule + Precondition` 表达“轻信”“性取向吸引”“亲属禁忌”（`27-neighborly:plugins/data/traits.json`）。`36-df-structures` 的 `personality.traits/preferences/ethics/values` 与 `17-project-alice` 的修正袋 X-Macro 是同一思想的更大规模实现（`36-df-structures:df.personality.xml:1487-1526`；`17-project-alice:src/gamestate/modifiers.hpp:41-72`）。
- **代表项目与锚点**：`27-neighborly:src/neighborly/effects/effects.py:180-249`；`27-neighborly:src/neighborly/helpers/relationship.py:206`（反例）；`17-project-alice:src/gamestate/modifiers.hpp:41-72`。
- **为什么**：新增文化/种族/装备/状态只写数据；撤销可回滚；规则可解释为“若满足前置条件则施加效果”。
- **代价/已知坑**：`27` 的 `remove_social_rule` 第一行误调 `add_rule` 导致规则移除不收敛（`helpers/relationship.py:206`）；`AddSocialRule.apply` 丢弃 `is_outgoing`；规则只在建边时快照，目标后来获得特质不会重评（深挖 §3.1）。
- **适用条件**：所有具名实体；必须改为“查询时评估或脏标记重评”，并对 `remove→新建关系` 写回归测试。

### C16-04 人生事件 = 资格构造 + 考虑项打分 + 执行 + 文本模板；带否决均值 + 阈值门控 + 加权抽 1；必须补冷却/互斥/索引/预算

- **机制/做法**：`LifeEvent` 子类实现 `instantiate(subject)`（硬资格 + 选角）、`@event_consideration`（返回 float：>0 加分、0 硬否决、<0 不适用）、`execute()`（改世界）与 `__str__()`（单句文本）；`LifeEventSystem` 每月对每个 `(Character, Active)` 遍历已注册事件类型，`P = (base + Σ正项)/(1 + #正项)`，`P ≥ 0.5` 入候选，再按 `P` 加权抽 1 个派发（`27-neighborly:src/neighborly/life_event.py:288-318`、`systems.py:782-835`；17 个事件注册见 `plugins/default_events.py:1900-1919`）。`03-worlds` 用 JSON 表达式 + 加权随机做宏观决策（`reports/03-worlds/REPORT.md:363-368`）；`01-ashfolk` 用权重表 + 可序列化 Job 状态机（`reports/01-ashfolk/SUMMARY.md` 精华 4）。
- **代表项目与锚点**：`27-neighborly:src/neighborly/life_event.py:288-318`；`27-neighborly:src/neighborly/systems.py:795-835`；`27-neighborly:src/neighborly/plugins/default_events.py:1900-1919`；`reports/27-neighborly/DEEP_DIVE_social_events_story.md:67-91`。
- **为什么**：把“可行性 + 选角 + 倾向 + 状态变更 + 文本”收拢在一个对象里，新增行为只加类/数据，系统数量恒定；阈值是门控（过线后必有一事发生），概率只决定“多个候选中谁被抽中”；每个考虑项可单独解释。
- **代价**：均值会被弱项稀释、无 clamp、无权重；全量枚举事件 + 全表扫描是热点（`27` 的 `StartANewJob` 每次扫全部企业）；纯阈值缺冷却/互斥导致 `GetDivorced/BreakUp` 在 romance 偏低时月月入池、`StartDating` 对已有伴侣只给 0.05 惩罚而允许三角/重婚（`plugins/default_events.py:400-425`）。
- **适用条件**：L1 离屏具名个体按季度/年度 cadence；L0 在场个体用它做“长期人生节点”（婚配、拜师、升迁、继承），日常行为仍用效用 + Job 状态机（专题 06 裁决）。

### C16-05 执行顺序与因果：`execute → record → notify`；`parent_seq` 因果链；事件 ID 与执行序分离

- **机制/做法**：`27` 的 `dispatch()` 是“监听器 → 写个人史/全局史 → `execute()`”（`life_event.py:320-331`），监听器看到的是副作用前状态，子事件靠相邻+角色重叠猜父子（深挖 §1.6）；迁移手册明确建议改为 `execute → record → notify`（`reports/27-neighborly/DEEP_DIVE_transfer_playbook.md:17`）。`28` 的 `Event` 带 `related_avatars/related_sects/is_major/is_story/event_type/render_key/render_params/subject_snapshots`，在 `finalize_step` 统一去重、补观察者、入库（`event.py:14-45`、`REPORT.md:250-256`）。`36-df-structures` 的 `history_event` 带 `year/seconds/id/flags`，子类 134 种，基类提供 `getRelatedHistfigIDs/getSentence/getImportance` 等统一查询（`df.history_event.xml:153-292`）。
- **代表项目与锚点**：`27-neighborly:src/neighborly/life_event.py:320-339`；`28-cultivation-world-sim:src/classes/event.py:14-45`；`36-df-structures:df.history_event.xml:153-175`。
- **为什么**：记录必须反映执行后的真实状态（否则“事件说结婚了但状态没变”）；`parent_seq` 让“为什么”可追溯（死亡 ← 饥荒 ← 歉收）；执行序 `seq` 单调，不受候选构造消耗 ID 的污染（`27` 的 `event_id` 在构造候选时就分配，被丢弃的候选也占号，深挖 §0-7）。
- **代价**：执行后再记录需要事务化/失败回滚；`execute` 内派发子事件需维护 dispatch 栈；`27` 的 `GlobalEventHistory` 持有全部事件强引用（`life_event.py:444-473`），长跑内存泄漏。
- **适用条件**：所有事件写入；失败/被否决也要留 `LifeEventBlocked{event, reason}`（研究稿 §2.3 建议）。

### C16-06 只追加结构化事件账本：固定字段 + payload 字典 + 文本模板 key/args

- **机制/做法**：每条事件写成 `EventRecord{seq, tick, kind, actors[(role, id)], place, parent_seq, importance, tags, data, text_key, args, visibility}`；`data` 存 `reason/is_owner/amounts` 等可变载荷；文本用 `text_key + args` 渲染，便于本地化/LLM/改写（`33-zhulu-rebuild` 的编年史用 `year|type|kingdom|person|text|isMajor` 行，`ChronicleManager.cs:75-130`；`28` 用 `render_key/render_params`，`event.py:14-45`；`25` 的 `pack.events` 五类事件，`events.ts:1-30`）。`27` 的导出 `events/event_roles` 只有 `event_type/event_id/timestamp` 与 `(event_id, role, gameobject)`，丢了 `_data` 与文本（`data_analysis.py:128-150`、`life_event.py:333-339`），是反面教材。
- **代表项目与锚点**：`27-neighborly:src/neighborly/data_analysis.py:128-150`；`28-cultivation-world-sim:src/classes/event.py:14-45`；`33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:75-130`；`25-fantasy-map-generator:src/model/story/events.ts:1-30`。
- **为什么**：结构化 + payload 才能做筛选、统计、因果树、回放；纯字符串事件只能给人读。
- **代价**：字段要版本化（schemaVersion + 迁移）；文本模板需要本地化与安全（不拼可执行内容）。
- **适用条件**：全部事件；高频率劳动事件按季归并（草案 06 §7.3）。

### C16-07 两层历史：全量 EventLog + 分层编年史；个人史只留里程碑与因果链

- **机制/做法**：全量 `events` 表按事件类型保留（可淘汰/归并）；面向阅读的 `chronicle` 只存“值得读”的条目，分 `Permanent / Important / Minor` 三级。`33-zhulu-rebuild` 的做法：永久类型（开国/换君/改朝/受命/天命崩绝/王国覆灭/世界级）与重要类型（宣战/和约/附庸/政策/爵位）全留，小事件（任官/朝议）按年龄分桶抽样（>100 年：≤250 年用 5 年桶、更老用 20 年桶，各留最晚一条），软上限 600，亡国保留最后史册（`ChronicleManager.cs:75-130`；研究稿 §4.8）。个人侧：`LifeArchive` 扩 `milestones: SmallVec<(tick, kind, importance, event_id), 12>`、`top_title`、`cause_chain`、`importance`（研究稿 §2.3，`research-humans-labor-civ-economy.md:197-209`）；`27` 的 `PersonalEventHistory` 只记 `log_event=True` 角色，搬家/离村/怀孕伴侣等关键节点常不在个人史（深挖 §1.6）。
- **代表项目与锚点**：`33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:75-130`；`27-neighborly:src/neighborly/life_event.py:351-386,444-473`；`synthesis/blueprint/research-humans-labor-civ-economy.md:793-817`。
- **为什么**：全量事件是无界增长；编年史是给玩家/史官的有限视图；个人史只留里程碑才能“点开查一生”又不爆内存。
- **代价**：裁剪会丢信息（所以 `events` 全量仍在，裁剪只删可重建的 minor 摘要）；亡国/人物删除前要归档。
- **适用条件**：单机与单权威多人；Web/大世界可把 `events` 冷段放 IndexedDB/磁盘。

### C16-08 观察者投影与 Belief：世界事实与个人所知分离，读取时按观察者重写

- **机制/做法**：`28` 的 SQLite 四表 `events / event_avatars / event_sects / event_observations`，重大事件只向 1 跳亲密关系（父母/子女/道侣 90，义兄弟/师徒 70）追加观察；读取时 `render_observed_event` 把内容改写成“你得知 X 被 Y 所杀”（`event_storage.py:91-118`、`close_relation_event_service.py:15-58`、`event_renderer.py:10-42`）。`16-veloren` 的 `Report` 带 TTL（谋杀 15 天、普通死亡 5 天、偷窃 1.5 天），`Sentiment` 带阈值（ALLY 0.3、FRIEND 0.6、ENEMY −0.6）与容量上限（NPC 128/阵营 1024，超限保留绝对值最大者，转引研究稿 §2.5；源码 `report.rs:25-63`、`sentiment.rs:109-150`）。草案 06 已定“决策层只读 `belief`，禁止读 `history.events`”，`Belief{kind, confidence, learned_at, source, fact_id, expires}`。
- **代表项目与锚点**：`28-cultivation-world-sim:src/classes/close_relation_event_service.py:15-58`；`28-cultivation-world-sim:src/classes/event_renderer.py:10-42`；`16-veloren:rtsim/src/data/report.rs:25-63`；`从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:404-425`。
- **为什么**：NPC 记忆应是“角色所知”而非上帝全知；避免给每个实体复制一份记忆数组（投影比双写便宜）；流言会过期，导致“扑空”叙事。
- **代价**：读取路径要 join observations；1 跳传播限制信息扩散，需多跳时按传播衰减做异步队列。
- **适用条件**：具名个体与聚落；抽象层只保留统计。

### C16-09 情绪/记忆/需求分层：慢变量需求 + 快变量想法/情绪 + 有界记忆环

- **机制/做法**：`36-df-structures`：需求 `personality_needst{id, focus_level(满足时到 400), need_level(低于 0 后下降速度)}`，情绪 `personality_moodst{emotion_type 170 项, strength, relative_strength, thought(282 种), subthought, severity, next_overcome_timer}`，记忆 = 短 8 + 长 8 + 核心记忆向量（`df.personality.xml:1326-1340,1408-1415,1462-1467`）。`08-dwarfcorp`：`Happiness = 50 + Σ Thought.HappinessModifier`，Thought 带描述、过期、去重，来源如“刚睡过 +5”“欠薪 −25×天数”“朋友死了 −25”（`DwarfThoughts.cs:55-72`、`DwarfAI.cs:605-625`）。`06-rim-rs` 用 `total_mood_offset` + 即时值 + 阈值崩溃（转引研究稿 §2.5）。
- **代表项目与锚点**：`36-df-structures:df.personality.xml:1326-1340,1408-1415,1462-1467`；`08-dwarfcorp:DwarfCorp/Components/AI/DwarfThoughts.cs:55-72`；`08-dwarfcorp:DwarfCorp/Components/AI/DwarfAI.cs:605-625`。
- **为什么**：可解释（点开一个人能看到哪条想法在扣心情）；需求慢变量驱动目标，想法/情绪快变量驱动短期行为；有界记忆环保证内存有界。
- **代价**：`27` 与 `03` 根本没有情绪/需求（只靠事件概率），叙事粒度较粗；完整 DF 模型成本高，应裁剪为 5–8 维需求 + 30–50 种 thought + 8/8 记忆槽。
- **适用条件**：L0/L1 具名个体；L2 抽象层无。

### C16-10 日程与周期：年度日程桶 + 按稳定 ID 错峰，不做全量逐时日程

- **机制/做法**：`36` 用 `world_yearly_schedulest[336]` 预排 nemesis 的死亡/怀孕/出生/成年/两次婚姻槽（`df.world.xml:455-476`）；`06-rim-rs` 用 `hash_offset(id_number)` 把 60/150/200/250/600 tick 周期任务摊到不同刻（`sim.rs:1356-1380`、`hash.rs:8-39`）；`03-worlds` 用 `CalculateNextUpdateDate` 把组更新跨度自适应到 5 年–16 万年（`CellGroup.cs:2265-2300`）；`27` 明确删掉日程/网格，改用“常去地点集合 + 偏好评分”（`REPORT.md:347-357`、深挖 §2.4）。`14-space-station-14` 的 HTN 以 4ms 队列/128 NPC 配额异步规划（`HTNSystem.cs:20-40`）。
- **代表项目与锚点**：`36-df-structures:df.world.xml:455-476`；`06-rim-rs:crates/rimworld_sim/src/sim.rs:1356-1380`；`03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265-2300`；`27-neighborly:src/neighborly/systems.py:483-569`。
- **为什么**：错峰避免同刻尖峰；日程桶把 O(人×时) 降为 O(人)；宏观自适应跨度让 1000 年/秒成为可能。
- **代价**：错峰必须配累计 dt 或离散概率（`16` 的 `discrete_chance`，研究稿 §4.9）；相机 LOD 不得改变结果（专题 06 INBOX 提醒）。
- **适用条件**：全部具名个体；月度/季度 cadence 与季节 100 tick 对齐（草案 06 §7.3）。

### C16-11 命名与传说：语义两步法 + 局部 PRNG + 盐重抽/重名三级 + 级联改名

- **机制/做法**：`25` 先生成 `Meaning{pattern, tokens, origin}`（“这个名字说什么”），再由文化的 `NameBase`（约 78 个真实语言词库 + 音变规则）渲染成 `name`（“用自己的语言说出来”）；`Meanings.Composition.compose` 用 `seededRandom(base|pattern|tokens|salt)` 纯函数，冲突时递增 salt 重掷；重名三级：盐值重抽 → 上限 12/48 次 → 编号 12%（`meanings.ts:163-180`；`reports/25-fantasy-map-generator/REPORT.md:297-315`）。`03-worlds` 有程序化语言（音系音节集 + 语法位标志）与区域约束→短语模板→翻译的人名/地名（`reports/03-worlds/SUMMARY.md` 独特亮点）；`33-zhulu-rebuild` 中文命名全局接管且独立随机源不污染模拟（`reports/33-zhulu-rebuild/SUMMARY.md`）。`27` 用 tracery 词表 + `GameObject.name` 强带 `(uid)`，是反面（文本污染）。
- **代表项目与锚点**：`25-fantasy-map-generator:src/model/society/names/meanings.ts:163-180`；`reports/25-fantasy-map-generator/REPORT.md:297-315`；`27-neighborly:src/neighborly/ecs.py:297-300`（转引）。
- **为什么**：名字可解释、可级联改名（“以某人命名的城”随人名变化）；独立随机流保证改名不扰动其他系统。
- **代价**：词库与音变规则需要数据维护；中文需要单独词库/姓氏桶（33 的做法）。
- **适用条件**：世界生成与运行期命名；传说文本用 `text_key + args` 而非硬编码。

### C16-12 宏观历史对象流：多态事件 + 分类索引向量 + 事件集合 + 纪元

- **机制/做法**：`36` 的 `world_history` 持有 `events`、`events_death`、`relationship_events`、`figures`、`event_collections.all + other[18]`、`eras`，以及 `hf_*` 角色索引向量（`hf_plotters/hf_civ_actors/hf_teachers/hf_artists/...`），避免扫描全部 `figures`；`history_event_collection` 把战争/战斗/决斗/围城/绑架/盗窃/劫掠/旅程/仪式/演出聚合成更高层叙事单元（`df.history.xml:233-252`、`df.history_collection.xml:28-70`；`reports/35-dfhack/REPORT.md:384-409`）。`25` 的 `pack.events` 用 `parent` 指向所属战争，支持 `byType/byState/byParent/ongoing` 查询（`events.ts:1-30,248-272`）。`01-ashfolk` 的 `stories.ts` 由停战/立场变更写编年史（`REPORT.md:304-311`）。
- **代表项目与锚点**：`36-df-structures:df.history.xml:233-252`；`36-df-structures:df.history_collection.xml:28-70`；`25-fantasy-map-generator:src/model/story/events.ts:1-30`。
- **为什么**：历史不是“年度结算表”，而是事件对象流 + 索引 + 按需聚合的集合；按角色/类型倒排索引把“谁参与了哪些事件”从 O(全部事件) 降到 O(度数)。
- **代价**：对象数量大、遍历贵（`35` 的 `EventManager` 会整体扫 `figures`，`REPORT.md:395`）；平行向量下标一致性靠约定。
- **适用条件**：宏观层（国家/战争/王朝/宗教）；个体层用 EventRecord。

### C16-13 Story Sifting 必须自建：模式 DSL + 重要性评分 + 模板/LLM 只读事件 ID

- **机制/做法**：42 份材料零实现（`27` 无 Sifter/Story/Thread/Salience/Pattern；`37` 对 `sifting` 检索 0）。可迁移的原料：`27` 的 `GlobalEventHistory`（执行序）+ `event_roles` + `str(event)` 模板；`28` 的观察者投影；`25` 的 `byParent` 因果查询；`33` 的编年史 `MainReason/DetailedFormula` 可解释 UI 与 LLM 史官（异步/熔断/落档）。推荐三层：① 模式 DSL（角色绑定、时间窗、事件序列、因果链 `parent_seq`、聚合 `count>=n`/`distinct`）；② 重要性评分 `salience = Σ w_type·type_weight + α·角色中心度 + β·波及人数 + γ·稀有度 + δ·时间跨度`；③ 模板/LLM 润色只读 `event_id + text_key + args`，结果落档（研究稿 §4.8 的 `StoryPattern::matches` 预留；`27-neighborly:DEEP_DIVE_social_events_story.md:649-701`）。
- **代表项目与锚点**：`reports/27-neighborly/DEEP_DIVE_social_events_story.md:649-701`；`reports/37-procgen-links/external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21`；`synthesis/blueprint/research-humans-labor-civ-economy.md:793-817`。
- **为什么**：涌现叙事 = 事件史 + 事后筛选；`27` 只有事件史，`28` 的 `StoryEventService` 是概率触发扩写（不是 sifting），`29` 的 `future_events` 是延迟后果。
- **代价**：规则需要调参与测试；在线全量 sift 会拖慢模拟，应增量/离线；LLM 成本与幻觉需熔断与模板兜底。
- **适用条件**：所有规模；小原型先做 5–10 条模式 + 模板，单机/多人加增量与面板。

### C16-14 内容与规则数据驱动（Metadata-driven RAWs）；Tarn Adams 原则是二手归纳，不可伪造一手出处

- **机制/做法**：`27` 的 `ContentDefinition{definition_id, extends, variants, is_template, tags}` + Pydantic 校验 + 定义编译器 + 标签选择（`defs/definition_compiler.py:26-118`）；`03` 的 JSON 表达式决策/事件；`07` 的文本 DSL `Def…End/inherit/append/KeyVerifier` + 80+ Effect 组合子；`36` 的 XML 结构 IDL 单一定义源生成布局/反射/查找。所谓“Tarn Adams 原则”在本项目群中**没有一手材料**：`37` 对仓库与 308 条 resources.json 检索 `tarn/sifting/metadata` 均 0 命中，仅 neighborly/Village README 二手提及受 DF 启发（`external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21`、`external/_extracted/34.md:1-20`）。可落地的三条可验证原则来自 `36`/`35` 的 DF 结构：**抽象层级**（历史人物/人口直方图/军队代理 vs 活体 unit）、**数据驱动**（RAWs/XML 描述内容与结构）、**故事从历史事件集合中事后筛选**（`history_event_collection` + `legends` 语义）。
- **代表项目与锚点**：`27-neighborly:src/neighborly/defs/definition_compiler.py:26-118`；`37-procgen-links:external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21`；`36-df-structures:df.history_collection.xml:28-70`。
- **为什么**：内容增长靠数据；结构变更靠单一源与 CI；历史生成与叙事分离。
- **代价**：继承合并浅合并、缺引用校验、`extra="ignore"` 静默丢字段是 `27`/`02` 的坑。
- **适用条件**：内容与事件定义；蓝图引用时标注“二手归纳/来自 36 的结构证据”。

### C16-15 规模：事件分段列式存储 + 字典/增量压缩 + 多级索引 + 预算/分帧

- **机制/做法**：`24` 的统计时间线按 `MaxSamples` 自适应降采样到 ≤1000 点（`StatisticsService.cu:122-160`）；`36` 用平行向量/定长堆控制内存；`14`/`33` 用预算 + 游标分帧（`HTNSystem.cs:20-40`、`ChronicleManager.cs:75-130` 的 25 年维护桶）；`06` 用稳定 ID 哈希错峰（`sim.rs:1356-1380`）。百万事件应：热段（最近 1–5 年）内存列式；温段按年压缩；冷段按年/事件类型分文件 + 每文件索引；按 actor/type/place/parent 建倒排/位图；sifting 维护 `cursor_seq` 只处理新增段（方案见 §算法 P5）。
- **代表项目与锚点**：`24-alien:source/Engine/Impl/StatisticsService.cu:122-160`；`33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:75-130`；`14-space-station-14:Content.Server/NPC/HTN/HTNSystem.cs:20-40`。
- **为什么**：事件增长是 O(人×时间)；不压缩/不索引会导致存档与查询线性恶化；分段使裁剪、归档、回放与按需加载都简单。
- **代价**：列式/压缩增加读写路径复杂度；跨段因果查询需二级索引；需为 `event_id → segment` 建定位表。
- **适用条件**：中等单机（>50 万事件）起；小原型可直接 Vec + 内存索引。

