# 专题 08：文明、国家、政治、文化与宗教演进

> 专题定位：为《新世界盒》既定的 08 章《文明经济与政权》与待新增的 22 章《宏观历史与涌现叙事》做跨项目证据汇总、冲突裁决与实现级补充——聚落/城市建立与扩张、疆域/边界/省份、国家崛起衰落/继承/分裂、文化/宗教/语言分裂与传播、外交/战争/联盟/附庸/和约、领袖/王朝/继承法、稳定度/合法性/叛乱、历史记录/编年史/传说、语义命名，以及宏观抽象粒度、更新频率与数据驱动决策 DSL。 | 核心相关项目：03-worlds、25-fantasy-map-generator、17-project-alice、33-zhulu-rebuild、32-worldbox-mcp、01-ashfolk、16-veloren、13-widelands、27-neighborly、07-keeperrl、w03-keeperrl-wiki、02-gaia-maker、04-songs-of-foss、29-phos、36-df-structures、12-mindustry、28-cultivation-world-sim、09-goblin-camp、34-worldbox-multiplayer、w06-modloader-wiki、w01-gleba-itch、w04-widelands-site | 置信度：高（通读 43 份 `SUMMARY.md`，回查 24 份 `REPORT.md` 片段与 6 份 `DEEP_DIVE_*`，在 `repos/` 回读核验 41 条源码锚点；`32-worldbox-mcp`/`34-worldbox-multiplayer` 对 WorldBox 内部的描述为第三方反编译观测，属中置信）

## 一句话结论

文明层采用「具名个体名册 + 格级整数距离场疆域 + 40/400 tick 周期结算 + 可解释事件记录」：确认 08 章既定骨架，按需补宗教、省份/附庸、王朝与编年史；不引入逐格 prominence 向量，不做每刻全图扫描，不把 LLM 放进规则层。

## 执行摘要（≤600 字）

项目群在“文明/政治”上给出的可复用骨架高度一致：① **抽象粒度**以“具名个体/名册 + 派生聚合”为主流——`03-worlds` 用格级 `CellGroup` 换取速度但明确没有个体，`16-veloren`/`18-cataclysm-dda`/`36-df-structures` 用“离屏代理/人口直方图/轻量军队成员”在宏观与微观间切换，`01-ashfolk`/`27-neighborly` 则把宏观量全部落到具体人与事件；② **疆域**几乎都由“多源最小代价场 + 归属数组”派生（`25-fantasy-map-generator` 的预算 Dijkstra、`03-worlds` 的 prominence→Territory、`13-widelands` 的 `MilitaryInfluence`）；③ **国家生命周期**是“成立条件→忠诚/密谋→继承→灭亡归档与幸存者去向”的闭环（`33-zhulu-rebuild` 的天命/继承/改朝/战争结算最完整）；④ **外交**倾向“连续可解释关系值 + 变动日志 + 条约对象”，9 态离散标签只作显示层；⑤ **历史**必须 append-only 且有证据链（`27`/`28`/`33`/`36`），`03-worlds` 只有瞬态 toast 是反例。

最大分歧三组：抽象粒度（G10）、宏观推进方式（G02）、疆域表示（格级 prominence vs 单归属成本场 vs 影响场）；另有历史生成方式（回溯 vs 实时）与稳定度模型（静态线性 vs 惯性滑动+连续管道）两组新冲突。裁决：**以 08 章既定设计为基线**（具名名册、181 桶整数距离场、40/400 tick 周期、可解释关系日志、议案迟滞与宽限、末城归档），用 `25-fantasy-map-generator` 的“预算扩张内核”补聚落选址/省份/文化宗教传播，用 `33-zhulu-rebuild` 的“惯性滑动 + 连续管道 + 编年史分层压缩”补合法性/史册，用其 `Meaning→NameBase` 两步法补命名；LLM 仅作低置信叙事外挂。首要行动：在写政权代码前补齐“政权闭环六测试 + 编年史事实流 + 命名最小壳 + 年度结算分帧”，并在 1024²/2000 具名个体档做一次年度结算实测。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 03-worlds | 格级聚合人口、prominence 向量、四层文化、程序化语言、表达式决策/事件引擎 | 强 | `03-worlds:Assets/Scripts/WorldEngine/Polities/PolityProminence.cs:12-31` | 每格每政体一个 `Value∈[0,1]`、Σ≤1，余量为未组织人群；领土/语言由最高 prominence 派生 |
| 03-worlds | 解析式人口 + 自适应更新跨度 | 强 | `03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2393-2476` | `ExactPopulation` 闭式几何增长/指数衰减，更新间隔 5 年～约 16 万年 |
| 03-worlds | 决策/事件 DSL | 强 | `03-worlds:Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecision.cs:191-294` | JSON 条件+权重+效果编译成表达式树；AI 加权随机，玩家做同引擎对话框 |
| 03-worlds | 历史记录 | 强（反例） | `03-worlds:Assets/Scripts/WorldEngine/World.cs:2272-2285` | 事件只有 10 秒 toast、不入档，无持久编年史 |
| 25-fantasy-map-generator | 预算 Dijkstra 扩张（文化/国家/省/宗教） | 强 | `25-fantasy-map-generator:src/model/political/states-generator.ts:456-522` | 统一 FlatQueue Dijkstra + 预算 + `p+10+cellCost/expansionism` |
| 25-fantasy-map-generator | 政体/外交/附庸/稳定度 | 强 | `25-fantasy-map-generator:src/model/political/states-generator.ts:733-736` | 9 态关系 + 逆关系表；附庸按人口比 >2 且 P(0.8)；稳定度 9 项线性加权 |
| 25-fantasy-map-generator | 宗教三值扩张与异端 | 强 | `25-fantasy-map-generator:src/model/society/religions-generator.ts:1071-1080` | `global/state/culture` 三值；异端生于母教边界格；传播走道路/地形成本 |
| 25-fantasy-map-generator | 语义两步命名 | 强 | `25-fantasy-map-generator:src/model/society/names/meanings.ts:163-196` | `Meaning(pattern+tokens+salt)` 经 `NameBase` 纯函数渲染；盐值重抽去重 |
| 25-fantasy-map-generator | 回溯事件账本 | 强 | `25-fantasy-map-generator:src/model/story/events.ts:248-258` | 单写入 `add`、按 `start` 二分插入、`remapStates/repair` 自愈、保护用户手写事件 |
| 17-project-alice | POP 量化字段 + 交错月更 + 政治/选举/叛乱/AI 联盟 | 强 | `17-project-alice:src/gamestate/dcon_generated.txt:6207-6290` | 每国/省/州挂人口群（POP）汇总数组；意识/好战/识字量化为 u16；月更按日号交错 |
| 17-project-alice | 大国影响力/同盟/宿敌 | 中强（含缺陷） | `17-project-alice:src/ai/ai_influence.cpp:9-156` | 影响力按商品缺口×文化×地理打分；`ai_campaign.cpp:91` 宿敌条件几乎恒假（已核验） |
| 33-zhulu-rebuild | 天命/天眷、爵位、稳定度、中央权力 | 强 | `33-zhulu-rebuild:Scripts/Domain/OrthodoxMandateManager.cs:226-346` | `target=40+min(20,城数*2)` + 国祚/稳定/战争/礼治修正，惯性 0.90/0.10，六档 |
| 33-zhulu-rebuild | 稳定度惯性 + 连续管道 | 强 | `33-zhulu-rebuild:Scripts/Domain/StabilityManager.cs:163-172` | `0.80/0.20` 惯性；税收 `1+(val-50)*0.004`、忠诚 `(val-50)*0.4`；±50 外贡献减半 |
| 33-zhulu-rebuild | 战争分数/白和/和约 | 强 | `33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11-71` | 城 15/首都 20/年 -1；白和概率分段；求和意愿 70/60；15 年硬上限 |
| 33-zhulu-rebuild | 继承/无嗣/改朝/编年史 | 强 | `33-zhulu-rebuild:Scripts/Domain/NoHeirResolver.cs:61-75` | 无嗣三结局权重；改朝清理清单；16 类史册事件 + 25 年桶压缩、软上限 600 |
| 32-worldbox-mcp | WorldBox 内部对象模型 | 中（第三方反射） | `32-worldbox-mcp:docs/game-api-notes.md:15-183` | 世界有 `kingdoms/cities/wars/alliances/plots/religions/cultures/languages/clans/families/armies` 等活体管理器；无独立逻辑 tick |
| 01-ashfolk | 部落、科技时代、世仇/袭击/停战、分家 | 强 | `01-ashfolk:src/simulation/society/rivalry/relations.ts:20-45` | 关系 `standing(-100..100)` + 立场滞回 + grievance/weariness 指数衰减；分家带走 35% 食物 |
| 16-veloren | 文明/阵营/流言/情绪/离屏补员 | 强 | `16-veloren:world/src/civ/mod.rs:34-42` | 生成 48 文明、16 阵营；`Report` 半径 32/24 传播；`Sentiment` i8 八档；无战争/领土规则 |
| 13-widelands | 军事影响场领土 + 确定性时间轮 | 强 | `13-widelands:src/logic/player.h:222-238` | 首个士兵进驻加影响值、最后离开减；节点归属按影响值与规则重算；影响不入档、读档重算 |
| 27-neighborly | 概率考虑式人生事件、关系图、历史优先 | 强 | `27-neighborly:src/neighborly/life_event.py:288-318` | “带否决算术平均”打分 + 0.5 阈值 + 加权抽签；事件先写个人史/全局史再执行 |
| 07-keeperrl | 村庄触发器生态、联盟总攻、移民吸引 | 中 | `07-keeperrl:village_behaviour.cpp:243-256` | 13 种 `AttackTrigger` 概率上界取 max；无中央导演；关系静态、无领土概念 |
| w03-keeperrl-wiki | 俘虏—转化—逃逸、加权移民、对齐阵营 | 中 | `w03-keeperrl-wiki:Quick_Start_Walkthrough.md:390-404` | 以“中间态”（俘虏/赎金/朝贡）替代纯灭国；移民 14 项条件加权 |
| 02-gaia-maker | 格级定居点、能源矩阵、战争/瘟疫/颓废/出埃及 | 中强 | `02-gaia-maker:src/planet/war.rs:8-30` | 每格至多一个定居点槽位；文明 8/7/5 分频；`civ.rs:176-197` 权重表缺陷已核验 |
| 04-songs-of-foss | 省份—王国—角色月度模拟、经度错峰槽 | 中强 | `04-songs-of-foss:sote/game/entities/world.lua:137-148` | 省份月结按经度摊到 86,400 个 tick 槽；王国更新只在首都省执行 |
| 29-phos | LLM 提案 + 规则钳制、渐进战争、条约、地区状态 | 中强（未接线） | `29-phos:backend/app/services/game_engine.py:825-1067` | 战争逐月损耗/占领/同盟参战公式完整，但无 `at_war_with` 写入入口等于没做 |
| 36-df-structures | 多态历史事件 134 类、事件集合、人口直方图、轻量军队成员 | 强 | `36-df-structures:df.history_event.xml:153-292` | `world_history` 以分类索引向量加速检索；`entity_population` 四平行向量；`army_nemesisst` 是宏观代理 |
| 12-mindustry | 星球战役宏观回合 | 中 | `12-mindustry:core/src/mindustry/game/Universe.java:151-175` | 每 2 分钟 `runTurn` 结算扇区产出/进出口/入侵骰；扇区独立存档；无文化宗教 |
| 28-cultivation-world-sim | 宗门、事件 SQLite 四表、观察者传播、事实/故事双层 | 中强 | `28-cultivation-world-sim:src/classes/event_storage.py:91-150` | 事件表 + 角色绑定 + 观察表；重大事件仅 1 跳亲密传播；读取时按观察者重写 |
| 09-goblin-camp | 阵营目标机、小队轮转订单 | 中 | `09-goblin-camp:Source/Mechanism/Faction.cpp:203-220` | 阵营用 `goals+goalSpecifiers+activeTime` 数据化驱动拆家/杀敌/撤退；无外交 |
| 34-worldbox-multiplayer | WorldBox 活体管理器与事件钩子面 | 中（第三方） | `34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:395-439` | 王国/城市/文化/宗教/家庭/军队均被钩子覆盖，证明 WorldBox 的文明对象面 |
| w06-modloader-wiki | 事件枢纽内置监听 | 中 | `w06-modloader-wiki:web_refs/w06-modloader-wiki/Mod进阶教程2-监听与处理.md:22-28` | 官方事件面：CityCreate、ClanCreate、CultureCreate、KingdomSetup、WarStart、WarEnd 等 7 组 |
| w01-gleba-itch | 河流独立 region、可能论落点 | 弱（闭源） | `w01-gleba-itch:web_refs/w01-gleba-itch/page-11.txt:76-78` | 把河流/流域设成一级 region，作为法理省份与国界权重来源 |
| 23-thrive | 文明阶段原型 | 弱 | `23-thrive:SUMMARY.md:1-20` | 宏观/文明阶段为 `DummyWorldSimulation` 原型，只能借“纯模拟 ECS + 表现投影”架构教训 |
| 18-cataclysm-dda | 离屏尸潮代理 | 中（旁证） | `18-cataclysm-dda:src/horde_entity.h:18-45` | 宏观代理只留目的地/追踪强度/速度/类型，进入现实气泡才物化 |
| 26-worldengine / 05 / 20 / 21 / 22 | 无文明层 | 弱（反例边界） | `26-worldengine:SUMMARY.md:1-12` | 离线生成/物理项目不含文明、外交、历史，提醒“文明层必须自建，不能等引擎送” |

## 共识与最佳实践

> 每条按“结论 — 机制/做法 — 代表项目与锚点 — 为什么 — 代价 — 适用条件”写全。编号 C1–C14 供蓝图与分册引用。

**C1（具名名册 + 派生聚合，不做逐格人口群对象）** 结论：文明层的事实主体是“有稳定 ID 的具名个体/家庭”与“有稳定 ID 的聚落/政权”；人口、劳动力、库存、文化多数等全部是派生视图，禁止另存一份可与名册漂移的缓存。
- 机制：08 章草案规定 `Settlement.derived.members: BTreeSet<PersonId>`、`population == members.len()`，面板只读 `panel()`（`草案:08-文明经济与政权.md:23-50`）。`16-veloren` 把离屏实体留在 `rtsim` 表中、区块加载时提升为 ECS 实体并用 `ActorId` 保身份（`16-veloren:rtsim/src/lib.rs:162-172`）；`36-df-structures` 的 `entity_population` 用 `(race→count)` 平行向量折叠居民、只有少数个体实例化为 `unit`/`historical_figure`（`36-df-structures:df.region.xml:449-466`）；`18-cataclysm-dda` 的 `horde_entity` 是同一思想的离屏代理（`18-cataclysm-dda:src/horde_entity.h:18-45`）。反向对照：`03-worlds` 的 `CellGroup` 每格一个文明代理对象，人口是 `float` 连续量，作者自己注释“没有个体人口”（`reports/03-worlds/REPORT.md:295`）。
- 为什么：玩家承诺是“每个生物/人都有自己的理由，可点开查一生”，所以政权、军队、议案、继承都必须指向真实 `PersonId`；而 1024² 下若每格一个 `CellGroup` 级对象，8 万～100 万对象的容器与遍历成本不可接受，且人口不能落到具体人，叙事会空心化。
- 代价：具名名册的存储与更新成本高于格级聚合（`13-性能工程与基准.md:69` 明言前作 20 万抽象乡民只是“模拟步耗时下限参照”）；所有派生量需要 `recompute` 守卫测试（草案 I1/I2/I9）。
- 适用条件：默认 512²–2048²、具名个体 500–20,000 的《新世界盒》档位；若做“世纪尺度全图干跑”的离线历史生成器，可临时使用纯摘要层（见 C13 与 S7）。

**C2（疆域 = 多源最小代价场 + 双归属数组）** 结论：实际控制用“整数距离桶 Dijkstra 场 + `Chunk.owner: RealmId`”，行政边界用 `Field.settlement_owner: SettlementId`；两者分离，同距按较小 ID 决胜，局部重算并记录 `TerritoryStats`。
- 机制：草案 08 章 §10 固定 `MAX_DIST=180`、起始距离 `180-10×radius`、普通步 10–19、斜步 `14×orth/10`、181 个整数距离桶、同距小 `SettlementId` 优先；`owner` 由距离场聚合，`Field.settlement_owner` 是行政边界粒度，二者可短暂不一致（`草案:08-文明经济与政权.md:483-523`）。同构证据：`03-worlds` 用 `PolityProminence.Value` 派生 `Territory`，按“先删后加再更新”三遍维护边界（`03-worlds:Assets/Scripts/WorldEngine/Territory.cs:166-268`）；`25-fantasy-map-generator` 用预算 Dijkstra 把“首府→格”扩张成国家，同文化 −9、异文化 +100（`25-fantasy-map-generator:src/model/political/states-generator.ts:495-505`）；`13-widelands` 用 `MilitaryInfluence` 做“驻军进入即加影响、离开即减、按影响值重算归属”（`13-widelands:src/logic/player.h:222-238`）。
- 为什么：多源 Dijkstra 天然连通、可局部重算、整数桶免浮点堆；归属与距离共用一次扩散，无需二次遍历；把“行政边界”和“实际控制”分开，才能在占领未消化、附庸、无主地之间正确显示四个图层（草案 §10 图层表）。
- 代价：每格新增 `dist 1B + settlement_owner 4B`，加上已有 `owner 4B` 共 9 B/格（1024² 约 9 MiB），占用 16 B/格预算的一半以上；密集城市群可能整组重算，需 `TerritoryStats` 监控（草案 §10 末段）。
- 适用条件：单归属、以聚落为单位的“实际控制”层必用；当需要多政体并存/边疆人口份额/文化宗教叠加时，另加稀疏层（见 P2、S1、N3），不要把 prominence 向量直接塞进每格全量数组。

**C3（国家生命周期闭环：成立六条件 → 忠诚/密谋 → 继承 → 归档与幸存者）** 结论：政权只有两条终止路径（无地 / 无继承人且无领袖），归档必须一次且把幸存者逐人写成 `SurvivorFate`；四类事实（政权终止/聚落废弃/居民死亡/家系断代）分开记。
- 机制：草案 08 章 §5 给出成立六条件（交流、共同工程、余粮 3 周期、支持者 ≥12、治理能力、抽签 1/4，且存在 ≥400 tick）、忠诚 i16、密谋 `Plot{conditions, evidence}` 满 60 宣战、继承排序键 `(是否亲属 desc, 支持数 desc, PersonId asc)`（`草案:08-文明经济与政权.md:200-276`）；§8–§9 给出末城失守、迁都、分裂（镇数 ≥6 且两座非首都忠诚 <20）、四种 `SurvivorFate` 与 `RealmArchive` 字段（`:357-481`）。外部证据：`03-worlds` 用“人口≥500 + `can_form_tribe` + 社会知识≥6”触发部落形成、`Faction.Split` 生成氏族、`Tribe.Split` 用 BFS 转移连通组（`03-worlds:Assets/Scripts/WorldEngine/Polities/Tribe.cs:83-140`）；`33-zhulu-rebuild` 的无嗣继承 `NoHeirResolver`、改朝 `DynastyObserver.ProcessDynastyChange` 清理中央官席并把中央权力重置为 60、旧王族归前朝望族（`33-zhulu-rebuild:Scripts/Domain/NoHeirResolver.cs:61-75`、`33-zhulu-rebuild:Scripts/Domain/DynastyObserver.cs:90-104`）；`25-fantasy-map-generator` 的 `found/remove/merge/demoteToProvince` 与 `logAnnexation` 事件（`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names.md:263-276`）。
- 为什么：玩家最容易发现“旗子没了但人还在”“末城永远差一口气”“改朝后旧官还在”这类逻辑矛盾；闭环 + 唯一写入点 + 测试断言能把它们变成可回归的契约。
- 代价：`Plot` 需要“七项条件逐条记录、法则关闭冻结而非删除”；`SurvivorFate` 增加读档与 UI 面；每来一个机制都要在归档表里加一行。
- 适用条件：M12 政权层；若只做“野蛮人/王国/帝国”三档简化，可先省 `Plot` 与分裂，但 `should_archive` 与四类事实不能省。

**C4（稳定度/合法性 = 惯性滑动 + 连续管道 + 档位标签）** 结论：稳定度是一个“目标值由若干可解释项相加、再以惯性系数滑动、再连续映射到税收/忠诚/征召”的动态量，不是一次性静态打分，也不是纯随机危机。
- 机制：`33-zhulu-rebuild` 的 `StabilityManager`：`target=50 + 开心城市比×20 + 财政(>=0:+5/否则-10) + 官席(无缺+5/每缺-3) + 天命加成 + 战争-8 - 党争×10 - 腐败项 + 君主特质 + 小国+5 + 外部一次性加成`；±50 外贡献减半；惯性 `val=old*0.80+target*0.20`；税收乘算 `1+(val-50)*0.004`、忠诚加算 `(val-50)*0.4`（`33-zhulu-rebuild:Scripts/Domain/StabilityManager.cs:163-172`，REPORT 给出完整 target 式）。同项目的天命值 `val=old*0.90+target*0.10`，六档（≥90 隆盛 … <10 欲坠）映射稳定加成 +15/+10/+5/-5/-10/-20（`reports/33-zhulu-rebuild/REPORT.md:300-301`）。反例：`25-fantasy-map-generator` 的 `stability.ts` 是 9 项线性加权 + clamp，无反馈回路、无叛乱发生，叛乱来自 `zones.addRebels` 的独立采样（`25-fantasy-map-generator:src/model/political/stability.ts:23-34`）；`29-phos` 稳定度危机在 `<10` 时 60% 概率追加 -10 事件且无政变逻辑（`reports/29-phos/REPORT.md:154`）。
- 为什么：惯性让政策/战争的效果分多年体现、便于玩家理解；连续管道消灭“70/30/15”阶梯断层；档位只用于文案与 UI，不参与模拟分支（zhulu 注释明确“替代旧阶梯”）。
- 代价：参数多、需要调参；惯性系数过大会导致“改了政策十年没反应”，过小则抖动。
- 适用条件：通用《新世界盒》可把“天命/礼治/官席”换成“余粮/战争/饥荒/支持者/贸易”等通用项，默认每 40 tick（经济周期）或每 400 tick（年）更新一次；天命式六档作为可选剧本模板（S5）。

**C5（外交 = 可解释连续值 + 变动日志 + 条约对象 + 显示档映射）** 结论：国与国关系存 `i16`，每一次变动必须同时写入 `OpinionDelta{tick, cause, amount}`；面板逐条列出原因；离散的“盟友/友好/中立/猜疑/敌对/附庸/宗主”只是由数值与条约派生的显示标签。
- 机制：草案 08 章 §6 给出 `opinions: BTreeMap<(RealmId,RealmId), i16>`（键恒为 `(min,max)`）、`opinion_is_explainable` 断言（关系值 = 初值 + 日志代数和）、事件表（接边 −10、活跃贸易 +5、同文化都城 +10、断贸 −15、宣战 −50、同盟 +30、停战 +10、吞并 −100、每周期向 0 衰减 1）与 `Treaty{kind ∈ Alliance|War|Peace|Truce|Annexation}`（`草案:08-文明经济与政权.md:278-291`）。同构证据：`01-ashfolk` 的 `Relation{standing(-100..100), stance, isKin, envoyId, truceUntilDay, lastGrudge}` 用滞回阈值（≤−50 敌对 / ≤−15 警惕 / ≥30 友好，回退到 −35/−8/22 才离开）与指数回归（亲属 25、陌生人 −5、停战 20），`grievance/weariness` 分别以 `exp(-0.12d)`、`exp(-0.06d)` 衰减（`01-ashfolk:src/simulation/society/rivalry/relations.ts:20-45,59-73,105-116`）；`25-fantasy-map-generator` 用 9 态 `Ally/Friendly/Neutral/Suspicion/Enemy/Unknown/Rival/Vassal/Suzerain` + `getInverseRelation` 与“关系态→关税”表（`25-fantasy-map-generator:src/data/diplomacy.ts:13-70`，`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names.md:163-183`）；`33-zhulu-rebuild` 用 `truce_until_<id>`、`nap_until_<id>` 的 5 年停战/互不侵犯与附庸 `suzerain/vassal_since/vassals`（`33-zhulu-rebuild:Scripts/Domain/VassalManager.cs:34-55,131-149`）。
- 为什么：连续值能自然表达“从猜疑到敌对”的渐变与滞回；日志让每个态度变化可追问“因为哪条贸易线断了”；条约对象让战争/同盟/附庸/吞并成为可序列化、可到期、可引用的实体。
- 代价：日志会增长，需要按周期/按国压缩或只留重大 delta；`OpinionDelta` 必须是唯一写入口，漏一条就破坏 `opinion_is_explainable`。
- 适用条件：单机与权威主机模式都适用；若只做“9 态”简化，也建议保留 `cause` 字段，否则 UI 无法解释（WorldBox 的 `KingdomOpinion.total` 只有总数、无来源，见 `32-worldbox-mcp:docs/game-api-notes.md:326`）。

**C6（公开任意关系的变更都走“唯一写入口 + 事件引用重映射”）** 结论：政权合并/删除/降省、省份易主、文化/宗教改名之后，历史事件与档案里对旧 ID 的引用必须被重映射或显式作废；用户/玩家手写的记录不可被重生成覆盖。
- 机制：`25-fantasy-map-generator` 的 `Events.add/update/remove` 单写入 + `insert` 按 `start` 二分 + `remapStates`、`repair`、`relocateBattles`、`closeOngoing`、`auto` 标记与 `holdsUserWork` 保护用户事件（`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:143-189`）；`33-zhulu-rebuild` 用 `world_id` 双写宿主 `MapStats.custom_data` 防串档、快照 v5 分区（`reports/33-zhulu-rebuild/REPORT.md:206`）；`34-worldbox-multiplayer` 用 `Epoch` 丢弃过期消息（`reports/34-worldbox-multiplayer/SUMMARY.md:18`）。反例：`03-worlds` 无任何历史引用，改朝/并国后消息正文不存；`32-worldbox-mcp` 观测到 WorldBox 的 `BaseSystemData.id` 是属性、`MapStats.id_<type>` 是字符串键（`reports/32-worldbox-mcp/DEEP_DIVE_worldbox_internals_handbook_SUMMARY.md:10-12`），外部系统若不维护重映射就会悬空。
- 为什么：只要允许“玩家/AI 删并国家”，历史文本、条约、军队、议案就会指向不存在的实体；修复函数比“事务”便宜且能自愈存档。
- 代价：每次状态变更都要在“重映射表”登记；旧档迁移需逐版本写 `remap*` 函数。
- 适用条件：有编辑/神力的上帝模拟必用；纯离线生成器（FMG）可用“重生成 + 保留锁定”。

**C7（文化/宗教/技艺沿“通道 + 交付回执”传播，不逐格自动扩散）** 结论：事实存在个体（culture/faith/skills），聚落文化取成员众数；传播只发生在真实通道上：迁居、婚配、共同活动、贸易交付回执、师徒传授、使节；随机流按“双方较小 ID + tick + 盐”派生，保证 `a→b` 与 `b→a` 只消耗一次随机。
- 机制：草案 08 章 §4 四条路径（随成员/共同活动/贸易/传授）与 `trade_diffusion` 伪代码（`草案:08-文明经济与政权.md:168-198`）；`25-fantasy-map-generator` 的宗教传播成本 `getPassageCost`（水路 50、有海路 500、道路 1、无路群系成本、有非道路路线为 `biomeCost/3`）说明“路线 → 宗教传播”耦合是可计算的确定性成本（`25-fantasy-map-generator:src/model/society/religions-generator.ts:1215-1222`）；`03-worlds` 的迁徙把文化/prominence 一并搬运，但语言只在政体首次生成时整格替换（`03-worlds:Assets/Scripts/WorldEngine/Cultures/CellCulture.cs:493-509` 与 `reports/03-worlds/REPORT.md:410`），其文化与知识“Merge 直接改 `_newValue`、Unmerge 不能撤销知识/发现”是实锤不守恒（`reports/03-worlds/SUMMARY.md:26`）。
- 为什么：贸易路线同时是技术、信仰、疫病的通道（草案引前作三条证据）；把传播挂在“交付回执”而非“路线存在”，才能避免“路画出来就自动传教”的廉价扩散；个体层传播与“可点开查一生”一致。
- 代价：同聚落“每周期每对一次”的活动判定在人多时会退化为 O(k²)，必须限制参与集（同工单/同住房小组）或做抽样与预算（见 P10 与避坑 12）；传播慢，需要 UI 提示“为何多年没变”。
- 适用条件：具名个体层必用；若要做“覆盖层”上的文化/信仰版图，用聚落多数聚合到格只读派生（S8），不要另立逐格文化模拟。

**C8（战争：动员落到真实 PersonId、补给从仓库真实扣、战损逐人入账）** 结论：动员从各聚落按 `(16..=50)岁 且 health>50` 抽 60%、至少 3 人；补给每周期从首都粮仓扣，断粮降战力/撤退/饿死人走唯一 `kill` 入口；接触战用抽象轮次但只对真实成员抽人扣血。
- 机制：草案 08 章 §8 `mobilize`/`resolve_round`/`on_city_fallen`（`草案:08-文明经济与政权.md:357-443`）；`33-zhulu-rebuild` 的战争分数（`CityWeight=15`、`CapitalSwing=20`、`AnnualTimePenalty=-1`、`KillComponent=(deadDefenders-deadAttackers)/2`、白和概率 `min(0.20,(years-10)*0.01)+0.10(僵持)+(1-axis)*0.25-0.10(axis≥0.7)` 钳 0–0.45）、求和意愿 70/60、15 年硬上限、赔款分期最多 10 年（`33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11-71`、`reports/33-zhulu-rebuild/REPORT.md:331-334`）；`02-gaia-maker` 的简化战争机（每 3 周期以 `str=pop×energy_eff×0.01` 补兵、平方差决胜、核战争概率按时代）可作为“无个体档”的替代（`02-gaia-maker:src/planet/war.rs:8-30`、`reports/02-gaia-maker/REPORT.md:435-437`）；`29-phos` 的渐进战争公式（成功率 `min(0.40,0.12+0.10·ratio)·0.9^(months//6)`、败者稳定 −15）可作 nudum 参考，但要注意其 `at_war_with` 无写入入口导致整段规则不可达（`reports/29-phos/REPORT.md:155-156`）。
- 为什么：战争是最容易产生“凭空刷兵/异地后勤/保底一人”笑话的系统；落到真实人、真实粮、真实死亡入口，才能兑现“可追溯”且与 06/07 章账本一致。
- 代价：战争操作成本高、需要 UI 与补给 UI；抽象轮次只有 6 行公式，平衡需大量测试；无地形/阵型，战术深度有限（可留给 15 章战斗细化）。
- 适用条件：M12 的“政权战争”默认；若要做“千军万马”的视觉规模，用“抽象军团 + 个体抽样”的混合（参考 `36-df-structures:df.army.xml:30-40` 的 `army_nemesisst` 与 `16-veloren` 的 `Architect` 配额补员，`reports/16-veloren/DEEP_DIVE_rtsim_worldsim_economy_SUMMARY.md:6`）。

**C9（历史记录 = append-only 事实流 + 证据链 + 分层编年史 + 观察者投影）** 结论：任何“值得被记住”的事先写 `Fact/ChronicleEntry` 再执行效果，条目带稳定 `EventId`、`tick`、角色绑定、地点与原因 `cause/parent_event`；编年史只由事实派生，按“永久 / 重要 / 琐事”分级压缩；剧情文本读取时再按观察者投影重写。
- 机制：`27-neighborly` 的 `LifeEvent.dispatch` 先写 `PersonalEventHistory` 与 `GlobalEventHistory` 再 `execute()`（`27-neighborly:src/neighborly/life_event.py:320-331`）；`33-zhulu-rebuild` 的 `ChronicleManager` 16 类事件、竖线串存 `chronicle`、25 年维护桶只抽样 `OfficeAppointed/CourtDebate`、软上限 600、亡国归档保留最后版本（`33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:9-31,176-214`），`PersonHistoryManager` 每人最多 50 条、单条截断 80 字、只为官员/皇帝/城主记详细条目（`reports/33-zhulu-rebuild/REPORT.md:349`）；`36-df-structures` 的 `history_event` 134 类子事件、`world_history.events/events_death/hf_*` 分类索引、`history_event_collection`（战争/战斗/演出）与 `hec_battle` 的攻守平行向量（`36-df-structures:df.history_event.xml:153-292`、`36-df-structures:df.history_collection.xml:28-40`、`reports/36-df-structures/REPORT.md:273-275`）；`28-cultivation-world-sim` 的 SQLite 四表 + 观察者 1 跳传播 + `event_renderer` 按观察者重写（`reports/28-cultivation-world-sim/SUMMARY.md:13`）；`25-fantasy-map-generator` 的 `Events` 按 `start` 排序 + `repair` 自愈（`25-fantasy-map-generator:src/model/story/events.ts:248-258`）。反例：`03-worlds` 只有 10 秒 toast 且不入档（`03-worlds:Assets/Scripts/WorldEngine/World.cs:2272-2285`）；`27-neighborly` 全仓无 Story Sifting（`reports/27-neighborly/SUMMARY.md:13`）。
- 为什么：上帝模拟的卖点是“可点开查一生”与“编年史”；事实与叙事分离才能保证 LLM/模板叙述不篡改历史；分层压缩把“百年史册”控制在可读、可存档体积内；观察者投影让同一事件在不同亲友眼里有不同措辞。
- 代价：每加一个玩法都要加 `Fact` 变体与投影规则；`EventId` 必须单调且不可复用；观察者投影需要索引（按角色/聚落/事件），否则查询慢。
- 适用条件：M12 起必须（先只做 `Fact` 流 + 内置事件类型），22 章做 Story Sifting 与叙事模板；LLM 只读事实、产出文本，写回需带 `event_id` 引用。

**C10（数据驱动决策/事件 DSL：条件 + 权重 + 效果；事件按状态变化挂钩，排程后到期二次校验）** 结论：历史规则（氏族分裂、迁徙、部落形成、发现、宣战、政策）写成数据表的“属性表达式 / 条件 / 权重 / 效果”；事件不每 tick 轮询，而是由状态变化挂钩触发排程，到期时重算条件再执行。
- 机制：`03-worlds` 的 `ModDecision.AutoEvaluate`（选项 `AllowedGuide != Player`、`CanShow()`、权重累加后按 `randValue = RNG*totalWeight` 线性选，再依次 `Apply`）与 `EventGenerator` 的 13 类 `assignOn` 钩子、`CalculateEventTriggerDate`、`CanTriggerEvent` 二次校验（`03-worlds:Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecision.cs:191-294`、`reports/03-worlds/REPORT.md:363-368`）；`07-keeperrl` 的 13 种 `AttackTrigger` 概率上界取 max（`07-keeperrl:village_behaviour.cpp:243-256`）；`09-goblin-camp` 的阵营目标机（`09-goblin-camp:Source/Mechanism/Faction.cpp:203-220`）；`25-fantasy-map-generator` 的 9 态关系采样表与“关系态→行为”表（`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names.md:163-183`）。反例：`28-cultivation-world-sim` `RelationResolver` 零调用但测试仍 mock、`config.yml` 仍配档位（`reports/28-cultivation-world-sim/SUMMARY.md:24`）；`29-phos` 战争规则完整但无写入入口（`reports/29-phos/REPORT.md:155`）；`27-neighborly` `DefaultJobRoleDef.requirements=[]` 硬编码致技能门槛失效（`reports/27-neighborly/SUMMARY.md:27`）。
- 为什么：把“何时发生/多大概率/什么效果”从 C#/Rust 硬编码搬到数据，Mod 与调参不必改主循环；事件挂状态变化可避免 8 万格×每 tick 的条件轮询；“到期二次校验”可防止条件已消失的事件仍然触发（前作 479/480/720 教训）。
- 代价：字符串表达式无编译期检查，必须加载期校验 + 未读字段报告 + 失败可观测；表达式 DSL 调试成本高；事件排程表需序列化与重映射。
- 适用条件：首版可用强类型 `enum DecisionKind + match` 起步（草案风格），等需要 Mod 再把“权重/门槛”外置为 RON；无论哪种，`EventGenerator` 式挂钩注册表与“到期复验”必须从第一天有。

**C11（周期与预算：40 tick 经济周期、400 tick 年度、按 ID/地理错峰、年度入队分帧）** 结论：慢系统只挂在固定周期（经济 40 tick、年度 400 tick、议案 120 tick、战役/补给 40 tick）或“到点排程事件”；重负载按国家/聚落/经度错峰并设帧预算；没有“每 tick 全图遍历所有国家/格”的系统。
- 机制：草案 08 章经济周期 40 tick、面板派生、测试 `[#[test] fn ...]`（`草案:08-文明经济与政权.md:52-55,539-546`）；`33-zhulu-rebuild` 的年度驱动：`Kingdom.updateAge` Postfix 只做 O(1) 入队，`Main.Update` 每帧 4 ms + 8 国双停止，同 key 合并防跨年重复结算（`reports/33-zhulu-rebuild/REPORT.md:132-155`、`SUMMARY.md:208`）；`04-songs-of-foss` 把已定居省份按月登记到与经度对应的 86,400 个 tick 槽，每 tick 只结算当前槽（`04-songs-of-foss:sote/game/entities/world.lua:137-148`）；`16-veloren` 离屏 NPC 按 `(seed+tick)%10` 错峰、`SIMULATED_TICK_SKIP=10`、累计 10 tick 的 dt（`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-120`）；`03-worlds` 用 `CalculateNextUpdateDate` 把更新跨度在 5 年～约 16 万年之间自适应（`reports/03-worlds/REPORT.md:159-178`）；`12-mindustry` 星球战役 2 分钟/回合 `runTurn`（`12-mindustry:core/src/mindustry/game/Universe.java:151-175`）。
- 为什么：10 tick/s、单步 P95 4 ms、100× 只能靠活跃块（`13-性能工程与基准.md:24-28`）；文明系统本身不贵，贵在“每 tick 全量扫描 × 容器分配 × 反射”。
- 代价：周期越长，反馈越慢；年度系统需要明确“年内顺序”（税收→建设→战争→继承→史册）与幂等；错峰调度表要进存档。
- 适用条件：所有档位；若地图缩小到 512² 或人口 <500，可把部分周期缩短但保持结构不变。

**C12（命名：语义两步法 + 盐值重抽 + 编号兜底；与随机流隔离）** 结论：名字 = `Meaning{pattern, tokens, salt, gloss}`（可序列化、可解释、可级联改名）经 `NameBase`（lexicon + 连写/音变规则）渲染；冲突时先换盐重抽（0/1/2），再试上限（12/48），最后加编号（约 12% 兜底）并保留“重名不崩”。
- 机制：`25-fantasy-map-generator` 的 `Composition.compose`（`seededRandom(base.id|pattern|tokens|salt)`、严格度阶梯 `STRICT→LOOSE→ANY` + effort）与 `accept`（salt 0/1/2 重抽）（`25-fantasy-map-generator:src/model/society/names/meanings.ts:163-196`、`25-fantasy-map-generator:src/model/society/names/toponyms-generator.ts:717-725`）；常量：`SETTLED .85`、`TRIES 12`、`LAND_TRIES 48`、`NUMBERED .12`、`MIN_NAME 3`、`CAPITAL_ROOT .2`、`NEIGHBOR_SHARE 40`（`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:61-72,81-106`）。对照：`03-worlds` 的程序化语言（音系音节集 + 语法位标志 + 词素/翻译，`Language.cs:265-340`）更重且“只生成一次整格传播”，没有音变/借词/方言分裂（`reports/03-worlds/REPORT.md:410`）；`33-zhulu-rebuild` 的中文命名全局接管用 FNV 稳定映射而非消耗 Unity 全局随机（`reports/33-zhulu-rebuild/SUMMARY.md:229`）；`25` 自身仍存在“文化/州生成阶段直接吃环境 PRNG”的残留（`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:115`）。
- 为什么：命名是玩家感知“世界有历史”的最廉价入口；“含义”可显示“此地意为‘老渡口’”，改名/归化时保留词义；换盐重抽比追加数字自然；名字不消耗全局 PRNG 才不会因改名扰动地形/文化等后续随机。
- 代价：80 个名字库 + 426 概念是内容成本而非技术成本；`Meaning` 需要序列化与存档迁移；`NameBase` 继承链 id 变化会导致旧档 `culture.nameBase` 失配。
- 适用条件：M12 做“最小语义壳”（3–6 种 pattern、15–25 概念、每文化 100 词 lexicon、连写规则）；Markov/借词 beam search 列入 S/N。

**C13（“回溯历史”只用于开局；运行期实时事件共用同一数据结构）** 结论：开局用一次开销可控的回溯采样，为每个国家补上 100–500 年的战争/联盟/附庸/灾难史；不要把“回溯生成”当成运行时主循环，也不要像 `03-worlds` 那样做了模拟却不留历史。
- 机制：`25-fantasy-map-generator` 在生成末尾 `rollWars`（每州权重表 `{War:6, Conflict:2, Campaign:4, Invasion:2, Rebellion:2, Conquest:2, Intervention:1, Expedition:1, Crusade:1}`、`WARS_PER_STATE=0.6`、`MAX_WARS=20`、`year-gauss(100,150,750,6)`）写 `pack.events`，且 `roll` 用 `Alea(seed:history:salt)` 并在 `finally` 恢复 `Math.random`（`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:153-159`、`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names.md:167`）；`16-veloren` 在 worldgen 期用 2000 步×3 月=500 年的离线经济历史（`reports/16-veloren/DEEP_DIVE_rtsim_worldsim_economy_SUMMARY.md:7`）；`33-zhulu-rebuild` 的朝代史/皇帝记录/断代史是运行期逐朝累积（`reports/33-zhulu-rebuild/REPORT.md:302`）。
- 为什么：回溯采样一次只需几百次事件，却能让“开局即千年史”；与运行期共用 `Event` 结构后，未来实时追加、查询、remap 都是同一套代码（FMG 的设计正是如此）。
- 代价：回溯事件之间的因果较弱（“为有过去而过去”），需要 `auto` 标记与用户手写保护；回溯的日期以文本/整数年存，需统一 `tick → 年`（《新世界盒》400 tick = 1 年）。
- 适用条件：想要“开局有历史感”的剧本；如果首版聚焦“从零开始演化”，可延后到 S7。

**C14（LLM 不进规则层；只做提案与叙事，且必须落档、可解释、有本地模板兜底）** 结论：LLM 只输出结构化增量/候选动作/评语文本；数值、合法性与胜负由确定性代码裁决；LLM IO 期间不持世界锁；结果与摘要进快照，读档不重算。
- 机制：`28-cultivation-world-sim` 的“动作白名单 + 参数候选 ≤20 + `commit_next_plan` 再校验”（`reports/28-cultivation-world-sim/SUMMARY.md:10`）；`29-phos` 的“解析层 + 引擎层双层 clamp + `future_events` 延迟队列”（`reports/29-phos/SUMMARY.md:11-12`）；`33-zhulu-rebuild` 的 AI 史官：后台队列、主线程落库、401/403 熔断不重试、候选集约束、评语/断代史必进快照（`reports/33-zhulu-rebuild/SUMMARY.md:227`）；`30-worldbox-llm` 反例：LLM 直接写全量状态、无持久化、无超时（`reports/30-worldbox-llm/SUMMARY.md:24-25`）。`29-phos` 的 `at_war_with` 无写入入口与 `30` 的“双份 sanitizer 漂移”提醒：没有确定性写入入口时，LLM 的“外交/战争表演”只能停留在文本（`reports/29-phos/REPORT.md:155-156`、`reports/30-worldbox-llm/SUMMARY.md:26`）。
- 为什么：LLM 的输出不可复现、会超时、会越界；世界史的权威源必须是事实流，否则回放、联机、平衡研究全部失效。
- 代价：需要 LLM 网关（信号量/重试/超时/fallback）与模板兜底；叙事质量受提示词与模型限制。
- 适用条件：仅作为 22 章的“叙事外挂”可选模块；单机离线默认关闭或使用本地模板。

<!-- PART2 -->
