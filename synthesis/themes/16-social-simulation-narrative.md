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


## 分歧、冲突与裁决建议

### 冲突 1（回应 G19 主冲突）：涌现叙事的数据底座——关系图 + 人生事件 + 事件史 vs DF 式全局历史事件集合 vs 无持久历史

- **正方（`27-neighborly` 式）最强论据**：`LifeEvent` 三件套把“行为 + 角色绑定 + 单句文本”合成一个对象，月度步进即可长出数代人的结构化事件史；有向关系实体 + 可逆特质/社会规则 + SQL 导出（`events/event_roles`）对“可追溯一生”最直接（`27-neighborly:src/neighborly/life_event.py:288-331,351-473`、`data_analysis.py:128-150`）。适合个体层与“关系/家庭/恋爱/婚姻/背叛/职业/继承”母题。
- **反方（`36-df-structures`/`35-dfhack` 式）最强论据**：DF 的宏观历史是 134 类多态 `history_event` + `world_history` 的多组 `hf_*` 倒排索引 + `history_event_collection`（战争/战斗/围城/盗窃/演出）+ `eras`，能承载国家、王朝、战争、宗教、艺术等跨百年尺度（`36-df-structures:df.history_event.xml:153-175`、`df.history.xml:233-252`、`df.history_collection.xml:28-70`）。`27` 明确没有国家/经济/文化/战争层（`27-neighborly:REPORT.md:355-357`）。
- **反方（`03-worlds`/`30-worldbox-llm` 式）**：不保存历史也能跑模拟（`03` 只有 10 秒淡出的 toast，`EventMessagePanelScript.cs:15-35`；`30` 刷新归零）。其唯一论据是“省内存/省工”，但用户卖点“可点开查一生”直接否定它——`03` 自身总结也写“历史事实必须持久化”（`03-worlds:REPORT.md:443-447`）。
- **适用边界**：个体/家庭/职业/情感叙事用 `27` 式；国家/战争/王朝/宗教/纪元用 DF 式事件集合；两者共享同一 `EventRecord` 与 `seq/parent_seq`。
- **裁决建议（已核验）**：**混合式**——统一事件账本（固定字段 + 多态 `kind` + payload）；个体层写 `LifeEvent`（事件即行为），宏观层写 `HistoricalEvent`（多态子类 + 集合/纪元）；不要另建两套存储。`03`/`30` 的“无持久历史”列为反例。

### 冲突 2（回应 G19 子议题 / T103）：Story Sifting 的形态与时机——编年史分层在线 vs 全量事件查询时 sift vs 不做 sifting 只做模板扩写

- **正方 A（在线/分层）**：`33-zhulu-rebuild` 的 `ChronicleManager` 在写入时就分永久/重要/小事件，十年桶裁剪，软上限 600（`ChronicleManager.cs:75-130`）；在线写编年史最省查询，面板直接读。研究稿 §4.8 也选择“在线落 `ChronicleEntry` + 预留 `StoryPattern` 接口”（`research-humans-labor-civ-economy.md:793-817`）。
- **正方 B（离线/查询时）**：`27` 的深挖建议在事后 SQL/Polars 层挂 sifting（`DEEP_DIVE_social_events_story.md:649-701`），规则易迭代、不拖慢模拟；`25` 的 `pack.events` 支持 `byType/byParent/ongoing` 查询（`events.ts:248-427`）。
- **反方（不做 sifting）**：`28` 的 `StoryEventService` 按 `StoryEventKind` 概率 0.08–1.0 调用 `StoryTeller` 扩写（`story_event_service.py:16-62`），`29` 用 `future_events` 延迟后果，`33` 用 LLM 史官写评语——它们都没有“事后在事件史里找模式并排序”的环节；`27` 明确没有（SUMMARY 精华 3）。
- **适用边界**：离线研究/面板浏览 → 查询时 sift；游戏内“头条/传闻/史书章节” → 在线轻量 salience + 分层编年史；LLM 只负责润色，不负责“找故事”。
- **裁决建议（自建，置信度中）**：**两阶段**——在线阶段在事件提交时算 `importance`（0–100）与 `tags`，`importance≥40` 进编年史主线；`StorySifting` 作为独立模块/离线任务，输入事件段 + `cursor_seq`，输出 `(thread_id, event_seqs, salience, rule_id)` 落 `story_threads` 表。首版实现 5–10 条模式（求爱-结婚-生育、学徒-晋升-接班、冲突-敌对-离场、失业-离场、破产-裁员、背叛-复仇、世家兴衰），不追求通用 DSL。

### 冲突 3（回应 G10 联动）：抽象层级——个体关系网/人生事件放在具名个体，还是格级聚合/月步进

- **正方（个体高保真）**：`27` 月步进 + 关系图 + 人生事件可在“数分钟跑数百年”（`27-neighborly:README.md` 自述，转引 `37-procgen-links:external/_extracted/33.md:22`）；`08` 的 Thought/心情、`01` 的部落关系、`06` 的 ThinkTree 都证明个体级能产生好叙事。
- **反方（格级聚合/解析）**：`03-worlds` 的 `CellGroup` 每格人口群 + `PopulationAfterTime` 闭式公式 + 5 年–16 万年自适应更新（`CellGroup.cs:2265-2300,2393-2412`），`02-gaia-maker` 每格动物存量 + 6 时代，`17-project-alice` POP 量化字段——百万级个体不可行（`03-worlds:DEEP_DIVE_macro_civ_events.md:444-597`、`reports/17-project-alice/REPORT.md:399-406`）。
- **适用边界**：玩家可见/被选中/有名有姓的个体 → 个体层；其余人口 → 聚合层；`36` 用 `entity_population`（种族→数量直方图）+ `army_nemesisst`（军队轻量成员）+ `historical_figure`（少数具名）证明 DF 也是“宏观代理 ↔ 微观实体”LOD（`reports/36-df-structures/REPORT.md:262-264`；`18-cataclysm-dda:src/horde_entity.h:15-50` 的离屏代理同理）。
- **裁决建议（已核验）**：**双层 LOD + 突出个体提升**。L0 在场具名（每 tick/2 tick 需求与关系、LifeEvent 季度）；L1 离屏具名（保留身份/关系剪枝/长期记忆/季度 LifeEvent，参考 `16-veloren:rtsim/src/data/actor.rs:35-55` 的 Simulated 模式）；L2 抽象人口（只有统计与聚合事件：出生/死亡/迁徙/战乱，写 `AggregateEvent`）。当抽象事件涉及“被选中的人/继承人/领袖/英雄”时，从聚合层抽一个具名个体实例化并补写 `LifeArchive`（继承/迁居/任官）。禁止把未加载 NPC 常驻为完整对象（`16` 被否方案，转引 `reports/16-veloren/SUMMARY.md`）。

### 冲突 4：事件记录时机与因果——先记录后执行（`27`）vs 执行后记录（迁移手册）vs 轮询差分推导（`35`）vs finalize 入库（`28`）

- **正方 A（先记录）**：`27` 的 `dispatch` 先写 `PersonalEventHistory/GlobalEventHistory` 再 `execute`，保证“事件不丢”，父子事件自然按执行序排列（`life_event.py:320-331`）。代价：监听器与导出看到副作用前状态；`execute` 抛异常会留下“有事件无结果”的半状态。
- **正方 B（执行后记录）**：迁移手册建议 `execute → record → notify`（`DEEP_DIVE_transfer_playbook.md:17`）；`28` 在 `finalize_step` 统一去重/补观察者/入库（`REPORT.md:250-256`）。代价：`execute` 内子事件需先缓冲；失败要回滚或记录 `Blocked`。
- **反方（轮询差分）**：`35` 的 `EventManager` 用高水位 ID + 快照差分推导 15 类事件，工作完成同时看 `completion_timer` 与动作计时器（`EventManager.cpp:427-440,550-575`），但 `reportStr.find("severed part")` 未与 `npos` 比较导致条件大概率恒真（`EventManager.cpp:1300-1312`）。适合闭源/无回调宿主，不适合自研。
- **裁决建议（已核验）**：**事务化执行后记录**——事件在 `execute` 中只改内存状态并缓冲子事件；成功则写 `EventRecord`（带 `parent_seq`、`cause_ids`）并派发 `post` 通知；失败/被否决写 `LifeEventBlocked`。事件 `seq` 在提交时分配（不学 `27` 在构造候选时分配 `event_id`，避免稀疏与顺序污染）。轮询差分只作为外部工具/兼容层兜底，不得作为核心事件源。

### 冲突 5（回应 G07/G19 联动）：关系演化——纯概率阈值抽签（`27`）vs 事件驱动 + 阈值/迟滞/冷却/回归（`28`/`01`）

- **正方（`27` 式概率阈值）**：公式简单、可解释、外部可追加考虑项（`life_event.py:288-318`）；17 个事件足以长出恋爱-结婚-生子-丧偶-再婚、就业-晋升-创业-破产等链（深挖 §1.7）。
- **反方（`28`/`01` 式受控演化）**：`28` 用阈值分级 + 10 点迟滞 + 12 个月冷却 + 年度回归，关系变化不会月月翻烧饼（`relation/relations.py:109-141`、`config.yml:147-175`）；`01` 的部落立场用滞回区间（进入敌对 ≤−50，退出需回到 −35）与 `grievance/weariness` 日衰减（`relations.ts:25-75`、`raid-campaigns.ts:273-300`）。
- **纠正（已核验）**：专题 06 曾写 `GetDivorced/BreakUp` 的 `(0.5 + (1−romance))/2` 恒 ≥0.5“已婚者每月必被抽”，**算术有误**：该式 = `0.75 − 0.5r`，范围 [0.25, 0.75]，仅 `r ≤ 0.5`（romance ≤ 0）时过线（`27-neighborly:plugins/default_events.py:612-630`、`DEEP_DIVE_social_events_story.md:150-151`）。真正的高频问题来自 `StartDating.partner_already_dating` 对已婚/已恋只给 0.05（仍入分母，`plugins/default_events.py:400-425`）、`GetMarried.instantiate` 不检查对方婚姻、`DepartDueToUnemployment` 不检查 `Unemployed/life_stage`、无冷却/互斥（深挖 §1.7 #3/#4/#9）。
- **裁决建议**：保留考虑式公式作为“资格 + 倾向”，但在事件定义层强制 `hard guards`（年龄/婚姻/亲属/冷却/互斥/每角色每季 1 件），关系数值采用“漂移 + 冲击 + 迟滞 + 回归”；对“已婚/已恋”设硬否决或独立高风险事件（出轨/背叛）而不是 0.05。

### 冲突 6：叙事文本——硬编码 `__str__`（`27`）vs 语义模板 `text_key+args`（`28`/`33`/`25`）vs LLM 扩写/史官（`28`/`29`/`33`）vs 纯 LLM 状态（`30`）

- **正方（硬编码模板）**：零依赖、确定性、可单测；`27` 约 30 个 `__str__` 模板即可产出可读单句（`DEEP_DIVE_social_events_story.md:804-836`）。代价：本地化/改写要改代码，且 `GameObject.name` 带 `(uid)` 污染文本。
- **正方（语义模板）**：`28` 的 `render_key/render_params` + 观察者重写（`event.py:14-45`、`event_renderer.py:10-42`）；`33` 的编年史 `year|type|kingdom|person|text|isMajor` 与 `MainReason/DetailedFormula`；`25` 的 `Meaning` 可序列化、可级联改名。
- **反方（LLM 扩写/史官）**：`28` 的 `StoryEventService` 按概率扩写但不进长期记忆（`story_event_service.py:16-62`）；`29` 的 `dynamic_brief` 每 3 回合摘要；`33` 的 LLM 史官后台队列 + 主线程落库 + 401/403 熔断 + 评语必进快照（`LlmEmperorService.cs:70-112`、`LlmCommentStore.cs:25-44`）。
- **反方（纯 LLM 状态）**：`30` 把 LLM 当世界转移函数，无持久化无历史（`reports/30-worldbox-llm/REPORT.md:381-396`），不能做“可追溯一生”。
- **裁决建议**：**模板是权威事实文本，LLM 是可选润色外挂**。事件记录永远存 `text_key + args + event_id`；面板/史书默认模板渲染；LLM 输出只作为“评语/章节”存独立字段并落档（读档不重算），超时/失败/熔断回退模板。LLM 不得直接写事件账本，只能从候选事件/角色/选项里选并产出受 schema 约束的文本。

### 冲突 7：Tarn Adams 原则（Metadata-driven RAWs、抽象层级、故事筛选）能否作为一手依据写进蓝图

- **正方**：`36`/`35` 对 DF 结构的逆向证据与 `37` 的外部资料卡都显示 DF 确实有“数据驱动 + 多层级代理 + 历史事件集合”的工程形态（`36-df-structures:df.history.xml:233-252`、`df.history_collection.xml:28-70`）。
- **反方**：`37` 对仓库 README、308 条 resources.json、全部抓取正文检索 `tarn/sifting/metadata` 均 0 命中（`external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21`）；“Tarn Adams 原则”是转述，不能当引文。
- **裁决建议（已核验）**：蓝图可写“**DF 结构证据 + 二手归纳**”，不得写“Tarn Adams 在 X 处说”。可引用的三条：① 历史人物/人口直方图/军队代理的 LOD（`36-df-structures:df.region.xml:449-466`、`df.army.xml:30-52`，经 `reports/36-df-structures/REPORT.md:262-264`）；② Metadata-driven RAWs/单一 XML 定义源（`36-df-structures:SYNTAX.rst:16-53`，转引）；③ 历史事件集合 + 事后筛选的 legends 语义（`df.history_collection.xml:28-70`）。

### 冲突 8：离屏具名个体是否保留情绪/记忆/完整关系

- **正方**：`36` 的 `historical_figure` 保留 personality/relationships/knowledge 等 profile（`df.historical_figure.xml:797-811`，转引）；`16` 的 rtsim 具名 NPC 保留关系/情绪/流言（`rtsim/src/data/actor.rs:35-55`、`report.rs:25-63`）；`08` 的 Thought 让“欠薪→罢工→离职”可解释。
- **反方**：`27`/`03` 证明“事件概率 + 关系数值”即可产生数代叙事，情绪/需求是额外成本；完整 DF 模型对象巨大。
- **裁决建议**：L1 保留“长期记忆槽（8 条）+ 精简情绪（valence 标量 + 3–5 个活跃 thought）+ 剪枝后的关系（仅家人/朋友/仇敌/雇主/师徒，≤32 条）”；L2 不保留。情绪/记忆只影响 LifeEvent 考虑项与少量行为，不进每 tick 循环。

## 算法与数据结构速查

### P1 人生事件：资格、考虑项、加权抽签与预算（`27` 式 + 修补）

```text
# 数据（每条 LifeEventDef）
LifeEventDef { id, cadence: Season|Year, roles:[(name, selector)], base, hard_guards, considerations:[(fn, weight)],
               effects:[...], text_key, importance, tags, cooldown, mutex, max_per_actor_per_cadence=1 }

# 每季/每年，对每个具名角色（按 person_id % 4 错相到季内 4 个月）
def run_life_events(actor):
    if actor.cooldown_until > now: return
    candidates = []
    for def in event_index.for_actor(actor):          # 按需组件/标签/阶段预筛，禁止全量枚举
        if not def.hard_guards.pass(actor): continue  # 年龄/婚姻/亲属/状态/冷却/互斥
        inst = def.instantiate(actor)                  # 选角：从季度刷新的索引（可婚配池/空岗池/可收徒池）
        if inst is None: continue
        p = inst.get_probability()                     # 见下
        if p >= 0.5: candidates.append((inst, p))
    if not candidates: return                          # 无事发生（可选 idle/观察事件）
    chosen = weighted_choice(candidates, weights=[p ** GAMMA])   # GAMMA≈1.5 放大高概率者
    chosen.dispatch()                                  # execute → record(seq,parent_seq) → notify

# 带否决的加权平均（修补 27 的均值稀释与无权重；也可保留原式做兼容）
def get_probability(inst):
    total = base * W_BASE; wsum = W_BASE
    for fn, w in inst.considerations:
        s = fn(inst)
        if s == 0.0: return 0.0       # 硬否决
        if s < 0.0: continue          # 不适用
        total += w * s; wsum += w
    return total / wsum               # 或 sigmoid(b + Σ w_i s_i)

# 事件索引（每季刷新）：marriage_pool(settlement, sex, age_band, status)、vacant_jobs、vacant_homes、
#                       apprentice_pool、enemy_of(actor)、kin_set(actor) 等；候选构造只做 O(1) 取索引
```

- **来源**：`27-neighborly:src/neighborly/life_event.py:288-318`、`systems.py:782-835`、`plugins/default_events.py:400-425,612-630`；深挖 `DEEP_DIVE_social_events_story.md:67-91`；研究稿 `research-humans-labor-civ-economy.md:170-211`。
- **参数**：`base=0.5`（默认）、阈值 0.5、每角色每季 ≤1、冷却按事件（婚配 12 季、继承 0、晋升 2 季等）、`GAMMA=1.5`（可调）。**注意**：分母含 base；考虑项返回值需 clamp 到 [0,1]（`27` 未 clamp）；否决必须是精确 0（`27` 用 0.05 表示“弱惩罚”不是否决）。

### P2 关系边表与演化（结构 + 漂移/冲击/迟滞/回归）

```rust
pub struct RelEdge { pub from: EntityId, pub to: EntityId,
    pub rep: i16, pub romance: i16,            // [-100,100]
    pub compat: i16, pub rom_compat: i16,      // 漂移速率（可负）
    pub interaction: u8,                       // [0,10] 最近互动分（可选）
    pub flags: u32,                            // 关系特质位集：spouse/dating/friend/enemy/boss/...
    pub since_tick: u32, pub last_shock_tick: u32 }
// 邻接：outgoing: Map<EntityId, EdgeIdx>；incoming: Map<EntityId, EdgeIdx>（或 CSR 分段）

# 每季/每月对 active 边（仅具名，E ≤ N × K，K=认识上限，如 32/64）
drift(e):
    if rng_derive(seed, REL_DRIFT, e.from, e.to, tick) < DRIFT_CHANCE:   # 如 0.10
        e.rep = clamp(e.rep + e.compat, -100, 100)
        e.romance = clamp(e.romance + e.rom_compat, -100, 100)

# 事件冲击（由 EventRecord 的 effects 触发）
shock(e, d_rep, d_romance):
    e.rep = clamp(e.rep + d_rep, -100, 100); e.romance = clamp(e.romance + d_romance, -100, 100)
    e.last_shock_tick = tick

# 立场/档位（28 式）：阈值 [-60,-25,25,60]；进入需越过阈值，退出需回到阈值 ∓ 迟滞(10)；档位切换后冷却 12 季
# 年度回归：friendliness += sign(0 - friendliness) * (2 if 无身份关系 else 1)
# 安全规则：friendliness 由 friendliness_norm = (rep+100)/200 或独立字段维护；禁止对无界 stat 取 normalized（27 会 raise）
```

- **来源**：`27-neighborly:src/neighborly/components/relationship.py:20-70`、`systems.py:621-672`；`28-cultivation-world-sim:src/classes/relation/relations.py:69-141`、`static/config.yml:147-175`；`01-ashfolk:src/simulation/society/rivalry/relations.ts:25-75`。
- **复杂度**：漂移 O(E) 每季；冲击 O(1) 每事件；索引 O(1) 取边、O(度数) 遍历。E 上限由“认识上限 + 剪枝”控制（仅保留家人/朋友/仇敌/雇主/师徒/同住；其余降为弱关系计数）。

### P3 事件账本 + 分层编年史 + 十年裁剪

```rust
pub struct EventRecord {
    pub seq: u32,              // 单调执行序（提交时分配）
    pub tick: u32, pub kind: EventKindId, pub parent_seq: Option<u32>,
    pub actors: SmallVec<(EntityId, RoleId), 4>,   // 角色绑定（主体/对象/见证/死者）
    pub place: Option<CellId>, pub importance: u8,  // 0..100
    pub tags: u32,             // 位集：family/work/romance/violence/politics/disaster...
    pub data_off: u32, pub data_len: u16,          // payload 池偏移（reason/is_owner/amounts…）
    pub text_key: StrId, pub args: SmallVec<u32, 4>,
    pub flags: u8,             // visibility: fact|rumor; major/minor; auto/user
}

pub struct ChronicleEntry { pub id: ChronicleId, pub tick: u32, pub year: i32,
    pub kind: ChronKind, pub tier: Tier /* Permanent|Important|Minor */,
    pub realm: Option<RealmId>, pub place: Option<CellId>, pub settlement: Option<SettlementId>,
    pub actors: SmallVec<(PersonId, RoleId), 4>, pub event_seq: u32,
    pub parent_id: Option<ChronicleId>, pub text_key: StrId, pub args: SmallVec<u32, 4>, pub auto: bool }

# 事件提交（阶段 events，预算内）
on_event_commit(ev):
    rec = ledger.append(ev)                  # 热段追加
    if ev.importance >= 40 or ev.kind in PERMANENT_KINDS:
        chronicle.append(ChronicleEntry::from(rec, tier = tier_of(ev)))
    if ev.kind == DEATH: life_archive.finalize(ev); milestones.push(...)

# 每 10 年（4000 tick，低峰/分帧）裁剪
compact_chronicle(realm):
    keep = [e for e in c if e.tier != Minor]
    minors = [e for e in c if e.tier == Minor]
    if age(minors) > 100y: bucket = 5y if age <= 250y else 20y
        keep one latest Minor per (bucket, kind)
    keep = keep + sampled; if len(keep) > SOFT_CAP (600 per realm / 2000 global): drop oldest Minor
    if realm dead: move to RealmArchive.chronicle; never drop Permanent
# 复杂度：O(C) 每 10 年（C≤软上限），Permanent/Important 不删；全量 events 仍在 ledger，不参与裁剪
```

- **来源**：`33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:75-130`；研究稿 `research-humans-labor-civ-economy.md:793-817`；`36-df-structures:df.history_collection.xml:28-70`；`27-neighborly:src/neighborly/life_event.py:444-473`（反例：无裁剪强引用）。
- **参数**：`importance` 阈值 40；`SOFT_CAP=600/政权、2000 全局`；裁剪周期 4000 tick；桶 5/20 年；`LifeArchive.milestones` ≤12 条。

### P4 Story Sifting：模式匹配 + 重要性评分 + 线程落库

```yaml
# 规则示例（自研 DSL；对应 27 深挖 §5.4 的 rise_from_nothing 变体）
id: rise_from_nothing
window_ticks: 48000            # 120 年（400 tick/年）
match:
  - event: StartJob           bind: {subject: A, workplace: F}
  - event: JobPromotion       where: subject == A and workplace == F   repeat: ">=1"
  - event: Retire             where: subject == A
  - event: PromotedToOwner    where: subject == A and workplace == F
salience: {base: 0.7, type_bonus: 0.2, rarity: 0.1}
```

```text
# 增量匹配：每个规则维护 (actor -> 部分匹配状态)；每季/每年对 seq > cursor 的新事件推进
# 先按 type 位集预筛（O(新事件数)），再做角色绑定与时间窗检查
# 输出：thread = (rule_id, subject, events[], start_seq, end_seq)
# 重要性：
salience(thread) = w1 * mean(type_weight(e)) + w2 * centrality(subject)      # 度/页面排名归一化
                 + w3 * (波及人数 / max_1) + w4 * rarity(rule)               # 1 / (1 + 历史命中次数)
                 + w5 * (time_span_years / 100) + w6 * permanent_bonus
# 阈值 top-k：salience >= 0.6 或进入 top 20/年；同一角色同规则 5 年内去重
# 叙事：模板(text_key+args, event_ids) 或 LLM(只读 thread + 事件 id，输出落 story_threads.text，永不回写事件)
```

- **来源**：`reports/27-neighborly/DEEP_DIVE_social_events_story.md:649-701`；`25-fantasy-map-generator:src/model/story/events.ts:248-427`；`33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:25-44`。
- **复杂度**：增量 sift O(新事件 × 规则数 × 索引命中)；离线全量按 actor 分组后 O(E log E)。**注意**：`27` 的 `event_id` 稀疏且非执行序，sift 必须用 `seq`；`parent_seq` 用于因果链；`event_roles` 需索引 `(actor, seq)`。

### P5 百万级事件存储与检索（容量推导 + 分段列式 + 索引）

**事件量估算**（按草案 1 年=400 tick、季=100 tick）：20,000 具名个体 × 1.5 事件/季 × 4 季/年 = 120,000 事件/年；100 年 = **1,200 万**；加上宏观/聚合事件与劳动归并前的原始事件，原始量可达 2,000–3,000 万/百年。若只保留具名 + 季度 cadence，**100 年约 1,000–1,500 万条**；一年约 12 万条。单条热记录按列式约 28–36 B：`seq u32 + tick u32 + kind u16 + actor u32 + target u32 + parent u32 + flags u8 + text_key u16 + args/data u64 ≈ 32 B`。

| 层级 | 内容 | 规模（100 年） | 未压缩 | 压缩/落盘 |
|---|---|---:|---:|---:|
| 热段（最近 2 年，内存） | 列式 SoA + 字典编码 | ~24 万条 | ~7.7 MB | — |
| 温段（最近 20 年，内存/压缩） | 列式 + delta/varint | ~240 万条 | ~77 MB | ~25–40 MB |
| 冷段（>20 年，磁盘/分年文件） | 按年 + 按 kind 分块 + zstd | ~1,000 万条 | ~320 MB | ~60–120 MB（6–12 B/条） |
| 索引 | actor→seq 倒排（CSR，4B/角色出现）；kind 位图；place→seq；parent→children | ~2–3 角色/事件 | ~120 MB 未压缩 | 压缩后 ~30 MB |
| 编年史 | 600/政权 + 2000 全局 | ≤数万条 | < 2 MB | — |
| 个人史里程碑 | 20k × ≤12 | 24 万条 | ~4 MB | — |

- **复杂度**：追加 O(1) 均摊；按 actor 查一生事件 O(k)（CSR 定位 + 段内随机读）；按类型/时间范围 O(命中)；因果树 O(分支数)；sifting 增量 O(新事件)。**注意**：`event_id` 必须全局唯一且可定位段（`seg_id = seq >> 20` 或分段表）；删除只做逻辑删除/归档；压缩块要能独立解压以支持随机读；存档只存热段 + 温段或“冷段文件名 + 校验和”。
- **来源**：`24-alien:source/Engine/Impl/StatisticsService.cu:122-160`（降采样）；`36-df-structures:df.history.xml:233-252`（倒排索引向量）；`14-space-station-14:Content.Server/NPC/HTN/HTNSystem.cs:20-40`（预算）；`33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:75-130`（裁剪）。

### P6 观察者传播与 Belief 投影

```text
# 事件提交后，按亲密关系权重选观察者（仅 1 跳；权重 90/70）
on_major_event(ev):
    for (other, rel) in close_relations(ev.subject):        # 父母/子女/道侣 90；义兄弟/师徒 70
        if rng < propagate_prob(weight):                     # 或确定性：全部
            observations.append(EventObservation(ev.seq, observer=other, subject=ev.subject,
                                                  kind=rel, propagation_kind=...))
            if ev.kind == KILLED: other.friendliness[ev.killer] -= 70/90
# 读取：get_events_for(observer) = own events ∪ observations
#       render_observed_event(ev, obs) 按 propagation_kind 改写文本（"你得知 X 被 Y 所杀"）
# Belief（草案 06）：{subject, kind: Known|Rumor|Seen|Trust|Fear, confidence 0..100, learned_at,
#                     source: Seen|Heard|Told|Inferred, fact_id: Option<seq>, expires: Option<tick>}
# 约束：决策层只读 belief；belief 超出 16 条按 confidence 淘汰；rumor 到期删除；多跳传播按衰减队列异步
```

- **来源**：`28-cultivation-world-sim:src/classes/close_relation_event_service.py:15-58`、`event_renderer.py:10-42`、`event_storage.py:91-118`；`16-veloren:rtsim/src/data/report.rs:25-63`、`sentiment.rs:109-150`；草案 `06-人类个体与家庭.md:404-425`。

### P7 命名两步法与重名处理

```text
name(place, culture):
    base = name_base_of(culture)                       # 词库 + 音变规则
    meaning = pick_meaning(place, base)                # 10 种模式 × 概念词项；按 sites.read(place) 的 tag 权重
    for salt in 0..12:                                 # 盐值重抽
        name = compose(meaning, base, salt)            # seededRandom(base|pattern|tokens|salt) 纯函数
        if !collision(name) and acceptable(name): return (name, meaning)
    return fallback_with_number(name, 12%)             # 上限 12/48 次后编号
# 改名/级联：meaning 独立于 name 保存；文化变更/以某人命名时只重渲染，不扰动其他随机流
```

- **来源**：`25-fantasy-map-generator:src/model/society/names/meanings.ts:163-180`；`reports/25-fantasy-map-generator/REPORT.md:297-315`；`03-worlds` 语言/命名（`reports/03-worlds/REPORT.md:439`）。

### 参数表

| 参数 | 建议值 | 依据/锚点 |
|---|---|---|
| 事件阈值 | `P ≥ 0.5` | `27-neighborly:systems.py:795` |
| 默认 `base_probability` | 0.5（继承/升迁 0.4、退休 0.4、失业离村 0.3、解雇 0.1） | `plugins/default_events.py`（深挖 §1.7 表） |
| 每角色事件预算 | ≤1/季（L1）；≤1/年（L2 具名） | 研究稿 §2.3 |
| 关系漂移概率 | 0.10/月（`27` 实测）或 0.05–0.10/季 | `systems.py:621-672` |
| 关系阈值/迟滞/冷却/回归 | −60/−25/25/60；迟滞 10；冷却 12 月；回归 1–2/年 | `28-cultivation-world-sim:static/config.yml:147-175` |
| 亲密传播权重 | 父母/子女/道侣 90；义兄弟/师徒 70；1 跳 | `close_relation_event_service.py:15-21` |
| 记忆槽 | 短 8 + 长 8 + 核心记忆向量 | `36-df-structures:df.personality.xml:1462-1467` |
| 需求数/情绪数/思想数 | 30 / 170 / 282（可裁剪到 8/40/60） | `36-df-structures:df.personality.xml:119,1374-1406`、`df.d_basics.xml:685-729` |
| 年度日程桶 | 336 槽（`world_yearly_schedulest`） | `36-df-structures:df.world.xml:455-476` |
| 编年史软上限 | 600/政权、2000 全局；裁剪周期 10 年；桶 5/20 年 | `33-zhulu-rebuild:ChronicleManager.cs:75-130` |
| 事件记录热段 | 最近 2 年；温段 20 年；冷段按年 | 本文推导（P5） |
| 重要度阈值 | ≥40 进编年史主线；≥70 永久 | 研究稿 §2.3/§4.8 |
| LLM 关系增量 | clamp [−6, 6] | `28-cultivation-world-sim:static/config.yml:163-171` |
| 错峰周期 | 60/150/200/250/600 tick 或 `id % N` | `06-rim-rs:crates/rimworld_sim/src/sim.rs:1356-1380` |
| 命名重名 | 盐重抽 ≤12/48 次 → 编号 12% | `25-fantasy-map-generator:REPORT.md:297-315` |

## 选型决策树 / 决策矩阵

**决策树**：
1. 目标是“个体可追溯一生”还是“只有宏观编年史”？→ 只有宏观：DF 式多态事件 + 集合 + 纪元（`36`），不建关系边表。
2. 具名个体规模 ≤2,000（L0）→ 完整关系边表 + 需求/情绪 + 季度 LifeEvent + 事件账本；2,000–20,000（L1）→ 剪枝关系 + 长期记忆 + 季度 LifeEvent + 事件账本；>20,000 → 聚合人口 + 具名精英（DF 式 `historical_figure`），LifeEvent 只给精英/被选中者。
3. 需要“故事”吗？→ 需要：自建 Sifting（模式 DSL + salience + 模板/LLM）；不需要：只做编年史时间线。
4. 需要 LLM 吗？→ 可选：仅润色/评语/摘要，落档 + 熔断 + 模板兜底；禁止 LLM 写事件与状态。
5. 平台是 Web/GPU 吗？→ 事件账本冷段放 IndexedDB/对象存储，热段列式；GPU 不参与叙事。

| 方案 | 小原型（≤1k 人/10 年） | 中等单机（2–20k 人/百年） | 大规模/多人（>20k/单权威） | Web/GPU | 确定性/回放 | 实现成本 |
|---|---|---|---|---|---|---|
| `27` 式 LifeEvent 抽签（修补后） | ✓ 首选 | ✓ 个体层 | ⚠️ 仅精英/具名 | ✓ | ✓（需索引与固定顺序） | 中 |
| DF 式多态历史事件 + 集合 + 索引 | ⚠️ 过重 | ✓ 宏观层 | ✓ 首选 | ✓（冷段） | ✓ | 高 |
| `25` 式静态回溯事件账本 | ✓（开局历史） | ✓（开局/预演） | ✓（预演 500 年） | ✓ | ✓ | 低 |
| 纯 LLM 状态/叙事（`30`） | ✗（无历史/不可复现） | ✗ | ✗ | ✗ | ✗ | 低 |
| LLM 叙事外挂（`33`/`28`） | ⚠️ 可选 | ✓ 可选 | ✓ 可选（熔断/限额） | ✓ | ✓（结果落档） | 中 |
| 自建 Story Sifting（DSL + salience） | ✓ 5–10 条模式 | ✓ 首选 | ✓ 增量 + 离线 | ✓（离线/面板） | ✓（纯函数） | 中 |
| 观察者投影/Belief（`28`/`16`） | ⚠️ 可后置 | ✓ 首选 | ✓ | ✓ | ✓ | 中 |

## 避坑清单

1. **查询即写入**：`27` 的 `get_relationship(owner,target)` 不存在就自动 `add_relationship`，只读判断也会建边、套规则、分配 uid（`27-neighborly:src/neighborly/helpers/relationship.py:74-97`）。→ 提供 `try_get_relationship` 返回 None 与显式 `get_or_create`；只读路径不建边。
2. **可逆规则实际不可逆**：`remove_social_rule` 第一行误调 `add_rule`，规则移除不收敛；`AddSocialRule.apply` 丢 `is_outgoing`（`helpers/relationship.py:206`、`effects/effects.py:216-222`）。→ 按 `source` 撤销 + 单测“加→移除→新建关系无残留”。
3. **规则只在建边时快照**：目标后来获得特质不重评；`betraying`/`family` 孤儿特质永假（深挖 §3.1；`traits.json`）。→ 查询时评估或脏标记重评；清理孤儿；加载期校验引用。
4. **事件 `event_id` 稀疏且非执行序**：候选构造即分配 ID，被丢弃候选占号（`life_event.py`/`ecs.py:170-172`，深挖 §1.6）。→ `seq` 提交时单调分配；`event_id` 只作外部引用或删掉。
5. **先记录后执行 + 无因果**：监听器/导出看到副作用前状态；子事件无 `parent_seq`，只能靠相邻猜（`life_event.py:320-331`）。→ `execute → record → notify` + dispatch 栈 + `parent_seq/cause_ids`。
6. **导出丢 payload/文本**：`LifeEvent.to_dict` 不输出 `_data` 与 `__str__`，`_tabulate_event_data` 只取 type/id/timestamp/roles（`life_event.py:333-339`、`data_analysis.py:128-150`）。→ `EventRecord` 强制 `data + text_key/args`；导出回归测试。
7. **个人史缺关键事件**：`EventRole.log_event` 默认 False，搬家/离村/失业离村/怀孕伴侣/暗恋对象不进个人史（深挖 §1.6）。→ 结构事件默认 `log_event=True` 或单独 `milestones`；`LifeArchive` 固定字段。
8. **纯概率阈值缺冷却/互斥**：`StartDating` 对已婚/已恋只 0.05、`GetMarried` 不查对方婚姻、`DepartDueToUnemployment` 不查失业/年龄、无冷却导致高频离婚/多角/儿童离村（`plugins/default_events.py:400-425,612-630,954-1024`）。→ `hard_guards` + 冷却/互斥/每周期预算；婚配 12 季冷却；`GetMarried` 检查双方。
9. **无界 stat 取 normalized 会抛**：`compatibility/romantic_compatibility` 无界，`Stat.normalized` 对无界 raise（深挖 §1.7 提示）。→ 只对有界 stat 归一化；关系数值统一 clamp；事件定义加载期校验。
10. **`interaction_boost` 恒 1**：`max(1.0, interaction_score/10)` 而 `interaction_score` 被 clamp 到 [0,10]（`systems.py:633-639`）→ `interaction_score` 对漂移零影响。→ 用 `min(1.0, ...)` 或直接权重；删除死字段。
11. **常去地点只增不减/双向索引不互逆**：`UpdateFrequentedLocationSystem` 直接 `add_location` 不写 `FrequentedBy`，满 4 个后永不更新；`MeetNewPeopleSystem` 只扫 `FrequentedBy`（深挖 §2.4）。→ 所有增删走双向 helper；每月重评替换；上限 + 冷却。
12. **`FrequentedBy` 只含雇员/店主**：普通居民按偏好选的地点对地点侧不可见（深挖 §2.4）。→ 修 helper；用网格位置/地点事件统一“同处”。
13. **死亡/离村级联漏 dispatch 或漏关店**：`Death` 里 `DepartSettlement(...)` 未 `.dispatch()`；店主死亡走 `LeaveJob` 不关店形成僵尸企业；`PromotedToBusinessOwner` 的 boss/employee 方向反了（深挖 §1.8、§8 #6/#16/#17）。→ 单一领域服务 `JobService.employ/fire/promote/close`、`RelationService.set_trait`；lint“构造未派发”。
14. **`GlobalEventHistory` 持有强引用**：存全部 `LifeEvent`（含 `_data` 与角色引用），长跑内存涨（`life_event.py:444-473`）。→ 只存轻量 `EventRecord`；历史分段/冷存。
15. **名字带 `(uid)` 污染文本**：`GameObject.name` setter 强加 `(uid)`，事件文本/关系名都带（深挖 §0-3）。→ 显示名与内部键分离；模板用 `full_name`。
16. **无持久历史/刷新归零**：`03-worlds` 事件消息 10 秒淡出且不入档（`EventMessagePanelScript.cs:15-35`、`World.cs:2272-2286`）；`30-worldbox-llm` 刷新回 `INITIAL_STATE`。→ 事件必须落档；toast 只是视图。
17. **关系不对称被“修复”成对称**：`29-phos` 实测 1544 条关系 714 不对称、38 悬空（`reports/29-phos/SUMMARY.md`）。→ 有向是特性；构建期 lint 只对“双向类型”（spouse/friend/enemy）检查对称。
18. **LLM 评语/叙事不落档会读档翻变**：`33` 注释明确“模型输出非确定性，读档重算会得到不同评语”（`LlmCommentStore.cs:25-44`）。→ 结果必进快照；失败/熔断回退模板；异步队列 + 主线程写库（`LlmEmperorService.cs:70-112`）。
19. **轮询差分当事件源**：`35` 的 `EventManager` 靠高水位 + 快照差分，`reportStr.find("severed part")` 未比 `npos`（`EventManager.cpp:1300-1312`）。→ 核心事件显式派发；轮询仅兜底。
20. **旁路数据无版本**：`35` 的 `dfhack-*.dat` 无 schema 版本（`Persistence.cpp:190-212`）。→ 所有持久化数据带版本 + 迁移。
21. **`check_requirements` 恒真**：`all([req(gameobject)] for req in ...)` 把 bool 包成非空列表（`components/business.py:308-310`），叠加 `requirements=[]` 硬编码，岗位门槛全失效。→ 正确写法 + 加载期校验 + 端到端测试。
22. **Tarn Adams 一手出处缺失**：`37` 检索 0 命中（`external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21`）。→ 蓝图写“DF 结构证据/二手归纳”，不伪造引文。
23. **DF 平行向量/假 compound 不可盲抄**：`36` 多处 “not a compound/not actually a union” 与平行向量下标一致靠约定（`reports/36-df-structures/SUMMARY.md` 避坑）。→ 自研用显式结构体/SoA + schema 校验。
24. **`03` 语言整格替换无演化**：语言只生成一次、最高 prominence 整格替换，无分裂/音变（`reports/03-worlds/SUMMARY.md` 避坑）。→ 若要做语言演化，用 `25` 的 Meaning/NameBase + 音变规则，而非整格覆盖。
25. **`27` 无存档读档**：`to_json` 单向、无版本（`simulation.py:516-546`）。→ 事件账本/关系/编年史/索引全部进存档分区 + 版本迁移。

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

### Must（P0，地基，建议 2–3 周）

- **M1 定义四个核心结构并冻结**：`RelEdge`（有向边 + flags + 数值）、`EventRecord`（seq/tick/kind/actors/place/parent_seq/importance/tags/data/text_key/args）、`ChronicleEntry`（tier/parent_id/text_key/args）、`LifeArchive`（milestones/top_title/cause_chain/importance）。参考：`27-neighborly:components/relationship.py:20-70`、`life_event.py:333-339`；`33-zhulu-rebuild:ChronicleManager.cs:75-130`；草案 06 §7。风险：字段过宽导致内存涨——用 `SmallVec`、u16/u32、字符串表。
- **M2 LifeEvent 内核（修补版）**：`instantiate → get_probability（加权均值/否决）→ 阈值门控 → 加权抽 1 → dispatch(execute→record→notify)`；强制 `hard_guards`（年龄/婚姻/亲属/状态/冷却/互斥）、每角色每季 ≤1、事件索引（婚配池/空岗池/空房池/收徒池每季刷新）、`parent_seq`。参考：`27-neighborly:life_event.py:288-331`、`systems.py:782-835`、`DEEP_DIVE_transfer_playbook.md:17`。风险：索引失效导致“该发生的不发生”——每季做不变量巡检。
- **M3 关系与规则服务**：`RelationService`（add/try_get/get_or_create/set_trait/remove_trait/shock/drift）、`SocialRule` 查询时评估（或脏标记重评）、按 `source` 撤销、有向不对称；关系类型用 flags/位集；认识上限与剪枝。参考：`27-neighborly:helpers/relationship.py:18-97`、`effects/effects.py:180-249`；`28-cultivation-world-sim:relation/relations.py:69-141`。
- **M4 事件账本与索引**：append-only 分段列式（热 2 年/温 20 年/冷按年），`by_actor` CSR、`by_kind` 位图、`by_place`、`parent→children`；`seq` 单调；存档分区 + 版本迁移 + 内容指纹；sifting 游标。参考：`27-neighborly:data_analysis.py:128-150`、`33-zhulu-rebuild:ChronicleManager.cs:75-130`；P5 容量表。
- **M5 编年史与个人史**：`Chronicle` 三级 + 10 年裁剪 + 软上限 + 亡国归档；`LifeArchive.milestones`（出生/成婚/首子/拜师/立业/迁居/任官/建国/战死）；文本 `text_key+args`；面板“人物页（个人史 + 里程碑）”“编年史时间线（按年/政权/类型）”。参考：`33-zhulu-rebuild:ChronicleManager.cs:75-130`；研究稿 §4.8。
- **M6 确定性**：随机来自 `derive_seed(world_seed, SystemId, entity_id, tick, salt)`（或 `hash(seed, key)`）；事件顺序按 `seq`；关系漂移按实体 ID 排序；所有周期任务按稳定 ID 错峰；禁止 `rand()`/`thread_rng`/相机 LOD 影响结果。参考：`03-worlds:TerrainCell.cs:960-978`、`RngOffsets.cs:1-48`；`06-rim-rs:hash.rs:8-39`。
- **M7 测试**：黄金用例——100 年小样本（固定种子）事件序列可复现；不变量巡检（关系双向索引、人口=住户、岗位名额、编年史引用、`seq` 单调、`parent_seq` 存在）；sifting 5 条模式命中；存读档后 400 tick 状态哈希一致。

### Should（P1，1–2 周）

- **S1 情绪/记忆/需求精简层**：需求 5–8 维（饥饿/休息/社交/成就/安全…）、thought 30–50 种（带过期/去重/来源）、`mood = 50 + ΣThought`、短 8/长 8 记忆槽；只对 L0/L1。参考：`36-df-structures:df.personality.xml:1326-1467`；`08-dwarfcorp:DwarfThoughts.cs:55-72`。
- **S2 观察者传播与 Belief**：1 跳亲密传播（90/70）、读取时重写文本、`Belief` 带 TTL/置信度/来源；决策只读 belief。参考：`28-cultivation-world-sim:close_relation_event_service.py:15-58`、`event_renderer.py:10-42`；`16-veloren:report.rs:25-63`。
- **S3 Story Sifting MVP**：5–10 条模式（求爱-结婚-生育、学徒-晋升-接班、冲突-敌对-离场、失业-离场、破产-裁员、背叛-复仇、世家兴衰）；`salience` 评分；输出 `story_threads`；面板“值得一看的故事”。参考：P4；`27-neighborly:DEEP_DIVE_social_events_story.md:649-701`。
- **S4 命名与传说**：Meaning + NameBase 两步法、局部 PRNG、重名三级、级联改名；中文姓氏桶；模板化传说（开国/英雄/灾难）。参考：`25-fantasy-map-generator:meanings.ts:163-180`、`REPORT.md:297-315`；`33-zhulu-rebuild` 中文命名。
- **S5 宏观历史事件**：多态 `HistoricalEvent`（战争/战役/围城/联盟/附庸/迁徙/灾难/王朝更替/宗教分裂/发现）+ 事件集合 + 纪元；写入同一账本；编年史永久条目。参考：`36-df-structures:df.history_event.xml:153-175`、`df.history_collection.xml:28-70`；`25-fantasy-map-generator:events.ts:1-30`。
- **S6 性能预算与分帧**：sifting 每季增量（游标）、编年史每 10 年裁剪、索引按需构建、预算 `0.2–0.5 ms/次` + 游标续跑；`wb_headless bench` 测 1M/10M 事件查询与裁剪。参考：`14-space-station-14:HTNSystem.cs:20-40`；`24-alien:StatisticsService.cu:122-160`。

### Nice（P2）

- **N1 LLM 叙事外挂**：异步队列 + 主线程落库 + 熔断 + 限额 + 模板兜底；评语/章节/摘要进快照；提示词只给事件 ID + text_key + args + 候选集。参考：`33-zhulu-rebuild:LlmEmperorService.cs:70-112`、`LlmCommentStore.cs:25-44`；`28-cultivation-world-sim:story_event_service.py:16-62`。
- **N2 多跳流言/舆论**：Belief 传播队列（带衰减/容量上限）、聚落公告板、政权“官方叙事”。参考：`16-veloren:report.rs:25-63`、`sentiment.rs:109-150`。
- **N3 家谱/王朝树/关系图可视化**：基于 `parent_seq` 与关系边表；可展开因果树（研究稿 §4.8 面板）。
- **N4 研究导出**：Parquet/SQLite/JSONL 导出（`27` 的 `create_sql_db` 思路，`data_analysis.py:558-634`）；批量种子实验。
- **N5 Sifting 规则库与评测**：人工抽检 + 事件覆盖率 + 重复故事率；对照 `27` 的“无 sifting 仅 SQL 查询”。

### 《新世界盒》社会叙事子系统 MVP 设计（可直接落代码）

```rust
// crates: wb_sim::social（关系/规则）、wb_sim::history（事件账本/编年史/个人史）、wb_sim::narrative（sifting/模板）
pub struct SocialState {
    pub edges: Vec<RelEdge>,                       // 稳定 EdgeIdx；按 (from,to) 哈希索引
    pub out_index: HashMap<EntityId, SmallVec<EdgeIdx, 8>>,
    pub in_index:  HashMap<EntityId, SmallVec<EdgeIdx, 8>>,
    pub rules: Vec<SocialRule>,                    // source + preconditions + effects
}
pub struct HistoryState {
    pub hot: EventSegment,                         // 最近 2 年列式
    pub warm: Vec<CompressedSegment>,              // 20 年
    pub cold: Vec<SegmentMeta>,                    // 按年文件
    pub by_actor: ActorIndex,                      // CSR: actor -> seqs
    pub by_kind: KindBitsets, pub by_place: PlaceIndex, pub children: HashMap<u32, SmallVec<u32, 2>>,
    pub chronicle: Vec<ChronicleEntry>, pub archives: HashMap<PersonId, LifeArchive>,
    pub sift_cursor: u32,
}
// 每季阶段顺序（季 = 100 tick；年 = 400 tick）：
// 0 索引刷新（婚配池/空岗/空房/收徒） → 1 关系漂移/回归 → 2 人生事件抽签（按 id%4 错相）
// → 3 事件提交（execute→record→notify、编年史追加） → 4 观察者传播/Belief 更新 → 5 sifting 增量
// 年度：6 编年史年条 → 7 继承/成年/税收 → 8 LOD 重评；十年：9 裁剪/归档/索引压缩
```

**验收**：100 年（40,000 tick）固定种子两次运行事件哈希一致；任意角色点开可查 `milestones`、父母/伴侣/子女、关系边、参与事件时间线；编年史可展开因果链；sifting 至少 5 条模式命中且给出事件 ID；1,000 万事件下“查某人一生” < 5 ms、“按类型+年” < 20 ms、“十年裁剪” < 2 ms（目标，需 `wb_headless bench` 校准）。

## 证据锚点汇总

> 格式 `project_id:path:line` + 符号/要点。标 ★ 为本次直接回读 `repos/<id>/` 源码核验；其余为 REPORT/SUMMARY/DEEP_DIVE 已核对锚点。

**27-neighborly（关系/人生事件/事件史）**
1. ★ `27-neighborly:src/neighborly/life_event.py:288-318` — `LifeEvent.get_probability`（带否决算术平均）
2. ★ `27-neighborly:src/neighborly/life_event.py:320-331` — `LifeEvent.dispatch`（监听器→历史→execute）
3. ★ `27-neighborly:src/neighborly/life_event.py:333-339` — `to_dict` 丢 `_data`/文本
4. ★ `27-neighborly:src/neighborly/life_event.py:440-475` — `GlobalEventHistory`
5. ★ `27-neighborly:src/neighborly/systems.py:795-835` — `LifeEventSystem.on_update`（阈值 0.5/加权抽 1）
6. ★ `27-neighborly:src/neighborly/components/relationship.py:20-70` — `Relationship/Relationships`
7. ★ `27-neighborly:src/neighborly/helpers/relationship.py:18-97` — `add_relationship`/`get_relationship` 自动建边
8. ★ `27-neighborly:src/neighborly/helpers/relationship.py:200-215` — `remove_social_rule` 误调 `add_rule`
9. ★ `27-neighborly:src/neighborly/effects/effects.py:180-249` — `AddSocialRule`
10. ★ `27-neighborly:src/neighborly/components/traits.py:87-110` — `Trait.apply/remove`
11. ★ `27-neighborly:src/neighborly/components/business.py:305-312` — `check_requirements` 恒真
12. ★ `27-neighborly:src/neighborly/plugins/default_events.py:400-425` — `StartDating.partner_already_dating` 0.05
13. ★ `27-neighborly:src/neighborly/plugins/default_events.py:612-630` — `GetDivorced.romance_to_spouse`
14. ★ `27-neighborly:src/neighborly/plugins/default_events.py:1900-1919` — 17 个事件注册
15. ★ `27-neighborly:src/neighborly/data_analysis.py:128-150` — `_tabulate_event_data`
16. ★ `27-neighborly:src/neighborly/simulation.py:511-548` — `step`/`to_json`
17. ★ `27-neighborly:src/neighborly/datetime.py:16-60` — `SimDate` 月粒度
18. ★ `27-neighborly:src/neighborly/plugins/data/traits.json:1-45` — `drinks_too_much/gullible`
19. `27-neighborly:DEEP_DIVE_social_events_story.md:67-91` — 概率公式与数学性质
20. `27-neighborly:DEEP_DIVE_social_events_story.md:649-701` — Sifting 三层架构与 salience
21. `27-neighborly:DEEP_DIVE_transfer_playbook.md:11-18,65-74` — 阶段 0 `execute→record→notify`、阶段 6 Sifting
22. `27-neighborly:REPORT.md:347-357` — 关系网络/恋爱婚姻/背叛现状
23. `27-neighborly:REPORT.md:449-457` — 事件与历史数据模型

**03-worlds（事件驱动/历史反例/局部 RNG）**
24. ★ `03-worlds:Assets/Scripts/WorldEngine/World.cs:1347-1362` — `EvaluateEventsToHappen`
25. ★ `03-worlds:Assets/Scripts/WorldEngine/World.cs:2272-2286` — `AddEventMessage`
26. ★ `03-worlds:Assets/Scripts/2D/EventMessagePanelScript.cs:15-35` — toast 10 秒淡出
27. ★ `03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265-2300` — `CalculateNextUpdateDate`
28. ★ `03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2393-2412` — `PopulationAfterTime`
29. ★ `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-978` — `GetLocalRandomInt`
30. ★ `03-worlds:Assets/Scripts/WorldEngine/RngOffsets.cs:1-48` — `RngOffsets`
31. `03-worlds:REPORT.md:443-447` — “只有瞬时通知，没有持久编年史”
32. `03-worlds:REPORT.md:363-368` — `ModDecision.AutoEvaluate` 加权决策
33. `03-worlds:DEEP_DIVE_macro_civ_events.md:444-597` — 人口闭式/自适应周期/迁徙
34. `03-worlds:REPORT.md:439` — 区域命名/语言（RegionInfo.Name）

**36-df-structures / 35-dfhack（宏观历史/需求情绪记忆/代理）**
35. ★ `36-df-structures:df.history_event.xml:153-175` — `history_event` 基类
36. ★ `36-df-structures:df.history.xml:233-252` — `world_history`
37. ★ `36-df-structures:df.history_collection.xml:28-70` — `history_event_collection`
38. ★ `36-df-structures:df.personality.xml:1326-1340` — `personality_moodst`
39. ★ `36-df-structures:df.personality.xml:1408-1415` — `personality_needst`
40. ★ `36-df-structures:df.personality.xml:1462-1467` — `personality_memory_handlerst`
41. ★ `36-df-structures:df.world.xml:455-476` — `world_yearly_schedulest[336]`
42. ★ `36-df-structures:df.unit.xml:1571-1620` — `unit_relationship_type`
43. ★ `36-df-structures:df.unit.xml:2725-2740` — `relationship_ids[9]`
44. `36-df-structures:REPORT.md:236-284` — unit/历史/关系/人口代理
45. `36-df-structures:DEEP_DIVE_df_object_model_handbook_SUMMARY.md:10-21` — 10 条核心发现
46. ★ `35-dfhack:library/modules/EventManager.cpp:427-440` — `manageEvents`
47. ★ `35-dfhack:library/modules/EventManager.cpp:550-575` — 工作完成启发式
48. ★ `35-dfhack:library/modules/EventManager.cpp:1300-1312` — `severed part` 未比 `npos`
49. ★ `35-dfhack:plugins/timestream.cpp:103-118` — `TICK_TRIGGERS`
50. ★ `35-dfhack:library/modules/Persistence.cpp:190-212` — 旁路存档路径
51. `35-dfhack:REPORT.md:384-409` — world_history/EventManager

**25-fantasy-map-generator / 37-procgen-links（命名/事件账本/资料缺口）**
52. ★ `25-fantasy-map-generator:src/model/story/events.ts:1-30` — `EVENT_TYPES`
53. ★ `25-fantasy-map-generator:src/model/story/events.ts:248-272` — `add/update/remove`
54. ★ `25-fantasy-map-generator:src/model/society/names/meanings.ts:163-180` — `seededRandom` compose
55. ★ `25-fantasy-map-generator:src/model/political/states-generator.ts:456-470` — `expandStates` 预算
56. ★ `25-fantasy-map-generator:src/model/political/battle/battle-scale.ts:1-10` — 8 秒/回合
57. `25-fantasy-map-generator:REPORT.md:291-315` — 历史事件/命名系统
58. `25-fantasy-map-generator:DEEP_DIVE_politics_culture_names_SUMMARY.md:5-18` — 10 条核心发现
59. `37-procgen-links:external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21` — Tarn/Sifting 0 命中
60. `37-procgen-links:external/_extracted/34.md:1-20` — Village 受 DF 历史生成启发
61. `37-procgen-links:REPORT.md:152-175` — 宏观系统资料与缺口

**28 / 33 / 29 / 30（观察者/关系双轨/编年史/LLM）**
62. ★ `28-cultivation-world-sim:src/classes/event_storage.py:91-118` — SQLite 四表
63. ★ `28-cultivation-world-sim:src/classes/close_relation_event_service.py:15-58` — 亲密权重 90/70
64. ★ `28-cultivation-world-sim:src/classes/event_renderer.py:10-42` — `render_observed_event`
65. ★ `28-cultivation-world-sim:src/classes/event.py:14-45` — `Event` dataclass
66. ★ `28-cultivation-world-sim:src/classes/relation/relations.py:69-141` — 阈值/迟滞/冷却
67. ★ `28-cultivation-world-sim:static/config.yml:147-175` — 关系配置
68. ★ `28-cultivation-world-sim:src/classes/story_event_service.py:16-62` — `StoryEventKind`
69. `28-cultivation-world-sim:REPORT.md:250-268` — 记忆/关系双轨
70. ★ `33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:75-130` — `AddEntry`/裁剪/归档
71. ★ `33-zhulu-rebuild:Scripts/Domain/NoHeirResolver.cs:61-92` — 继承/篡位权重与门槛
72. ★ `33-zhulu-rebuild:Scripts/Domain/FactionPoliticsManager.cs:131-143` — `ShouldTriggerCoup`
73. ★ `33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:25-44` — LLM 评语落快照
74. ★ `33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:70-112` — 异步队列/主线程写库
75. `33-zhulu-rebuild:REPORT.md:241-282` — 无嗣继承/官僚/事件
76. `29-phos:REPORT.md:358-365` — 记忆切片/多后端
77. `30-worldbox-llm:REPORT.md:381-396` — 30/28/29 谱系对照

**08 / 01 / 16 / 18 / 19 / 17 / 09 / 14 / 13 / 24（情绪/部落/流言/代理）**
78. ★ `08-dwarfcorp:DwarfCorp/Components/AI/DwarfThoughts.cs:55-72` — `Happiness = 50 + ΣThought`
79. ★ `08-dwarfcorp:DwarfCorp/Components/AI/DwarfAI.cs:605-625` — 欠薪 Thought
80. ★ `01-ashfolk:src/simulation/society/rivalry/relations.ts:25-75` — Relation 与立场滞回
81. ★ `01-ashfolk:src/simulation/society/rivalry/raid-campaigns.ts:273-300` — 袭击紧迫度
82. `01-ashfolk:REPORT.md:304-311` — 出生/信仰/迁徙/分家/世仇
83. ★ `16-veloren:rtsim/src/data/actor.rs:35-55` — `SimulationMode`
84. ★ `16-veloren:rtsim/src/lib.rs:155-215` — `RtState` 规则注册
85. ★ `16-veloren:server/src/rtsim/tick.rs:645-675` — NPC 提升
86. ★ `16-veloren:rtsim/src/data/report.rs:25-63` — `Report` TTL
87. ★ `16-veloren:rtsim/src/data/sentiment.rs:109-150` — `Sentiment` 阈值/衰减
88. ★ `18-cataclysm-dda:src/horde_entity.h:15-50` — `horde_entity` 代理
89. ★ `19-citybound:cb_simulation/src/economy/households/mod.rs:50-70` — `graveness`
90. ★ `17-project-alice:src/gamestate/modifiers.hpp:41-72` — 修正袋 X-Macro
91. ★ `17-project-alice:src/ai/ai_campaign.cpp:85-100` — 宿敌条件疑似恒假
92. ★ `09-goblin-camp:Source/Entity/NPC.cpp:268-300` — `HandleThirst` 生成 internal Job
93. ★ `09-goblin-camp:Source/Mechanism/Faction.cpp:203-232` — 阵营 goals
94. ★ `14-space-station-14:Content.Server/NPC/HTN/HTNSystem.cs:20-40` — HTN 4ms 队列
95. ★ `13-widelands:src/economy/request.cc:282-302` — `Request::get_priority`
96. ★ `24-alien:source/Engine/Impl/StatisticsService.cu:122-160` — 时间线降采样
97. ★ `32-worldbox-mcp:docs/game-api-notes.md:15-60` — World 单例/AssetManager
98. ★ `32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Read/QueryActorsCommand.cs:144-175` — 线性扫描
99. `32-worldbox-mcp:REPORT.md:291-325` — Actor/宏观/WorldBox 骨架
100. `07-keeperrl:village_behaviour.cpp:73-110` — 触发器函数
101. `06-rim-rs:crates/rimworld_sim/src/think.rs:222-252` — `think` 求值
102. `06-rim-rs:crates/rimworld_sim/src/sim.rs:1356-1380` — `interval_part`
103. `06-rim-rs:crates/rimworld_sim/src/hash.rs:8-39` — `hash_offset`
104. `w03-keeperrl-wiki:Gameplay/Immigration_Requirements.md:9-23`（转引 REPORT:95）— 移民 14 项条件
105. `synthesis/blueprint/research-humans-labor-civ-economy.md:157-211,246-252,793-817` — LifeEvent/LifeArchive/Chronicle/StoryPattern 预留
106. `从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:383-458` — Event/Belief/LifeArchive 分页预算
107. `从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:18` — 1×=10 tick/s；`06-人类个体与家庭.md:146,429` — 1 年=400 tick、季=100 tick

## 覆盖缺口与置信度

- **已覆盖**：`27-neighborly`（LifeEvent/关系/规则/事件史/导出/深挖两篇）、`03-worlds`（事件驱动/历史缺失/局部 RNG/人口）、`36-df-structures`（历史/需求/情绪/记忆/关系/日程/代理）、`35-dfhack`（world_history/轮询事件/旁路存档）、`25-fantasy-map-generator`（事件/命名/扩张）、`37-procgen-links`（缺口核查）、`28`（观察者/关系双轨）、`33`（编年史/继承/LLM 史官）、`08`（Thought/心情）、`01`（部落关系/分家/袭击）、`16`（rtsim/Report/Sentiment）、`18`（代理）、`19`（家庭需求）、`17`（POP/修正袋）、`09`（需求/阵营）、`14`（HTN 预算）、`13`（请求优先级）、`24`（时间线降采样）、`32`（WorldBox 对象骨架）、`06`/`07`/`w03`（AI/触发器）。
- **仅从 SUMMARY/REPORT 片段引用、未逐行回读源码**：`36` 的 `entity_population`/`army_nemesisst` 具体字段（经 `REPORT.md:262-264` 与 SUMMARY）；`25` 的 `toponyms-generator.ts:289-362` 与 `events.ts:292-427`（经 REPORT 精读）；`27` 的 `interaction_boost`/`FrequentedBy` 缺陷（经 DEEP_DIVE，未逐行重读）；`w03` 页面（Wiki 非源码）；`23`/`02`/`04`/`10`/`11` 仅旁证。
- **Story Sifting 为空白**：42 份材料零实现（`27` 明确无；`37` 检索 0）；本文 P4/P5 与 Sifting MVP 属**自研设计**（置信度中），需原型验证匹配表达力与性能。
- **Tarn Adams 一手资料缺失**：`37` 仅有二手提及（neighborly/Village README）；DF 原则只能引 `36`/`35` 结构证据，不能引“Tarn 原话”。
- **未验证/需实测**：① 1,000 万事件在 1024²/20k 具名规模下的热段内存、冷段压缩率、查询延迟（P5 为算术推导，需 `wb_headless bench`）；② 观察者多跳传播的成本与“角色所知”一致性；③ Sifting DSL 对“背叛/复仇/世家兴衰”等复杂母题的召回率；④ 关系剪枝上限（32/64）对叙事丰富度的影响；⑤ `27` 缺陷（`remove_social_rule`、儿童离村、重婚、僵尸企业）为静态阅读结论，未运行复现；⑥ `33` 编年史软上限/桶参数在其真实对局中的效果为作者自述。
- **置信度**：高（关系/人生事件/事件史/命名/编年史有 2 个以上项目源码级锚点与直接回读）；中（Story Sifting、百万事件存储参数、Tarn 原则转述）。

## 详实附录索引

- 本专题 Agent Note：[`notes/implemented/architecture/2026-12-17-theme-16-social-simulation-narrative.md`](notes/implemented/architecture/2026-12-17-theme-16-social-simulation-narrative.md)（Status: implemented；首选路线、备选对手、后果与重访信号）。
- 证据深读（均已回读片段并引用）：
  - `reports/27-neighborly/DEEP_DIVE_social_events_story.md`（§0 结论速览、§1 LifeEvent 机制、§1.7 17 事件公式表、§2 角色状态、§3 社会规则/地点、§4 定义、§5 Story Sifting 评估与三层架构、§6 字段表、§7 可迁移设计、§8 避坑 40 条、§9 未验证项）
  - `reports/27-neighborly/DEEP_DIVE_transfer_playbook.md`（§2 阶段 0–6、§3 接口契约、§4 验收清单）
  - `reports/27-neighborly/REPORT.md`（§4.2 概率事件系统、§5.3 关系网络、§6.5 事件与历史、§8 性能）、`APPENDIX.md`、`ESSENCE.md`、`READING_LOG.md`、`notes/`（5 篇）
  - `reports/03-worlds/DEEP_DIVE_macro_civ_events.md`（§1 事件驱动、§2 PolityProminence、§3 解析人口/自适应周期/迁徙）、`REPORT.md`（§4.5 决策/事件 AI、§5.5 历史记录）、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`
  - `reports/36-df-structures/DEEP_DIVE_df_object_model_handbook.md` 与 `_SUMMARY.md`、`REPORT.md`（§4.2 单位、§5 宏观系统）、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`
  - `reports/35-dfhack/REPORT.md`（§5.2 world_history、§5.3 耦合）、`APPENDIX.md`、`ESSENCE.md`、`READING_LOG.md`
  - `reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names.md`、`_part2.md`、`_SUMMARY.md`、`REPORT.md`（§5.8 历史事件、§5.9 命名系统）、`APPENDIX.md`、`ESSENCE.md`、`READING_LOG.md`
  - `reports/37-procgen-links/external/27-dwarf-fortress-tarn-adams-in-repo.md`、`external/_extracted/34.md`、`REPORT.md`（§5 宏观系统）、`APPENDIX.md`、`READING_LOG.md`
  - `reports/28-cultivation-world-sim/REPORT.md`（§4.4 记忆、§4.6 关系、§5.1 宗门）、`DEEP_DIVE_llm_worldsim_patterns.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`
  - `reports/33-zhulu-rebuild/REPORT.md`（§4.3 无嗣继承、§4.4 官僚/事件、§5 天命/党争）、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`
  - `reports/08-dwarfcorp/REPORT.md`（§4.2 需求/心情）、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`
  - `reports/01-ashfolk/REPORT.md`（§4.6 人口/迁徙/分家/信仰/世仇）、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`
  - `reports/16-veloren/REPORT.md`（§5.2 站点经济、§5.3 文明政治）、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`
  - `reports/29-phos/REPORT.md`（§4.6 记忆）、`reports/30-worldbox-llm/REPORT.md`（§16 谱系对照）、`reports/18-cataclysm-dda/REPORT.md`（§4.2–4.6）、`reports/19-citybound/REPORT.md`（§4.2）、`reports/17-project-alice/REPORT.md`（§16.2）、`reports/07-keeperrl/REPORT.md`（§4.3–4.4）、`reports/06-rim-rs/REPORT.md`（§4.2）、`reports/14-space-station-14/REPORT.md`（§8 M1–M3）、`reports/09-goblin-camp/REPORT.md`（§5.2–5.3）、`reports/13-widelands/REPORT.md`（§6）、`reports/24-alien/REPORT.md`（§4.6、§5.1）
- 蓝图约束与研究稿：`synthesis/blueprint/research-humans-labor-civ-economy.md`（§2.3 LifeEvent/LifeArchive、§2.5 情绪记忆、§4.8 编年史、§4.9 宏观 LOD）；`从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md`（§7 个人史、§7.2 Fact/Belief、§7.3 季归并、§7.6 分页预算）、`/13-性能工程与基准.md`（1×=10 tick/s、年=400 tick）、`/12-确定性存档与重放.md`（LifeArchive 缺失不补传记）。
- 术语：`synthesis/TERMINOLOGY_GLOSSARY.md`（T101 人生事件、T102 事件史/编年史、T103 故事筛选、T104 涌现叙事、T105 关系、T106 社会规则、T134 观察者传播、T95 心情、T96 特质、T94 需求、T100 思考频率、T59 LOD、T60 聚合代理、T61 离屏模拟、T25/T26 原型/继承、T44 随机流、T43 种子、T36 确定性）。
