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

## 分歧、冲突与裁决建议

> 逐条回应 `CONFLICT_PRESCAN.md` 中与本专题相关或联动的议题：**G02**（宏观推进方式，联动 T08）、**G10**（宏观抽象粒度，联动 T08）、**G17**（经济模型，联动 T08）、**G19**（社会/历史叙事，联动 T08）、**Q01**（03-worlds 1000 年/秒未实测）、**Q03**（alice 宿敌条件）、**Q05**（gaia `civ.rs` 缺陷）、**Q22**（zhulu 快照 23 vs 25）；另列 5 组新冲突。每组给出正/反方最强论据、适用边界与裁决。

### 冲突 1（G10）：文明层抽象粒度——格级聚合 vs 具名个体 vs 混合 LOD

- **正方（格级聚合，以速度换叙事）**：`03-worlds` 每格一个 `CellGroup`（实际有人的格数 ≈ 数千到数万），人口为 `float` 闭式增长、更新间隔自适应到 5 年～约 16 万年，作者目标是 1000 年/秒（`03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2393-2476`、`reports/03-worlds/REPORT.md:159-178`）；`02-gaia-maker` 用 128×64 网格上的 `Tile.structure` 定居点槽位 + 6×6 能源矩阵 + Logistic 人口拿到“文明兴衰”的 80% 叙事密度（`reports/02-gaia-maker/REPORT.md:427-440`）；`04-songs-of-foss` 用省份承载量 + 月度弛豫；`17-project-alice` 用 POP 汇总数组（`17-project-alice:src/gamestate/dcon_generated.txt:6207-6290`）。论据本质：格级/省籍聚合让“世界史尺度”的成本与格数线性，而不是与人数线性。
- **反方（具名个体/小规模高保真）**：`01-ashfolk` 把 10 个以内部落的每个成员做成普通对象，世仇、袭击、分家、戴孝全部落到 `Person` 与 `RelationBook`，可点开查人（`01-ashfolk:src/simulation/society/rivalry/relations.ts:20-45`）；`27-neighborly` 用“人生事件”把行为、角色绑定与人类可读单句合一（`27-neighborly:src/neighborly/life_event.py:288-318`）；`36-df-structures` 虽有宏观代理，却始终保留 `historical_figure` 与 `unit` 的详细档案（`36-df-structures:df.region.xml:449-466`）。论据本质：《新世界盒》的产品承诺是“每个生物/人都有自己的理由，可点开查一生”，纯聚合会直接违背卖点。
- **中间派（混合 LOD）**：`16-veloren` 的 `Actor.mode::{Simulated, Loaded}` 与 `ActorId` 跨模式保身份（`reports/16-veloren/SUMMARY.md:12`）；`18-cataclysm-dda` 离屏 `horde_entity` 进入现实气泡才物化（`18-cataclysm-dda:src/horde_entity.h:18-45`）；`06-rim-rs` 视野内 1–5 tick、视野外 15 tick 的更新率差（`reports/06-rim-rs/SUMMARY.md:12`）。
- **适用边界**：格级聚合只适合“玩家无法点击的千年尺度过场”；具名个体只适合“玩家能点开/在场/有档案的人”；混合 LOD 的关键是稳定 ID 与双向提升/降级协议，否则会出现 `16-veloren` 那样“读档版本不符清空全部 NPC”的代价（`reports/16-veloren/SUMMARY.md:28`）。
- **裁决**：采纳 08 章既定方向——**所有居民都是具名名册条目（默认 2000 具名 + 2 万抽象乡民，均为有 ID 的 SoA 条目），政权/军队/议案/继承只引用 `PersonId`；不建立 `03-worlds` 式每格 `CellGroup` 对象，也不建立 `16-veloren` 式独立“离屏表”**（因为《新世界盒》没有区块卸载，玩家可随时缩放到任意格）。若将来要离线“快进 500 年”做世界生成/剧本，另写只读摘要模拟器（可借鉴 `03` 的闭式人口与 `02` 的能源矩阵），产物以派生方式灌回名册与回溯事件（C13/S7）。

### 冲突 2（G02）：宏观政治推进——固定 tick 全量 vs 事件驱动/月年步进/回溯生成

- **正方（固定 tick）**：`01-ashfolk` 固定 0.1 s tick，内部分频；`13-widelands` 以时间轮命令队列为唯一推进器（`13-widelands:src/commands/cmd_queue.h:28-46`）；确定性回放/联机要求统一时钟。
- **反方（事件驱动/步进/回溯）**：`03-worlds` 只存 `CurrentDate`，所有未来工作排入 `BinaryTree<long, WorldEvent>`，无事件就跳日期（`03-worlds:Assets/Scripts/WorldEngine/World.cs:1347-1496`）；`27-neighborly` 月度步进、无坐标无日程；`25-fantasy-map-generator` 46 步一次性生成 + 回溯历史；`33-zhulu-rebuild` 年度事件 + O(1) 入队分帧；`04-songs-of-foss` 月结按经度摊到 tick 槽（`04-songs-of-foss:sote/game/entities/world.lua:137-148`）。
- **适用边界**：在场个体、战斗、火/水、需要回放/联机的部分必须固定 tick；玩家不可见的国家/文化/历史/经济结算用“年度/周期 + 排程 + 回溯”。
- **裁决**：**双轨但共用一个时钟**——微观 10 tick/s 固定步；宏观挂 40 tick（经济/补给/文化）、120 tick（议案复核节流）、400 tick（年度：税收、继承、天命/合法性、编年史摘要、年度 AI 施政）；延迟事件用 `ScheduledEvent{tick, kind, payload}`（对应草案的 `Fact`/`event` 体系或 `TimeWheel`），到期时重算条件（C10）；**不采用“无事件跳日期”作为运行时主循环**（因为 1024² 下玩家可见的生态/个体必须连续推进），但允许年度系统在一帧内批量处理并用分帧预算摊平（C11）。
- **回应 Q01**：`03-worlds` 的“1000 年/秒”**未实测**（`reports/03-worlds/SUMMARY.md:44` 明列未运行）；按《新世界盒》400 tick/年、10 tick/s/倍速，1× 为 0.025 年/秒，100× 理论 2.5 年/秒，1000 年/秒需要 40,000× 倍速或事件跳跃，**不能作为预算依据**。本专题所有性能建议以 1024²、2000 具名 + 2 万抽象乡民、P95 4 ms 为基线（`13-性能工程与基准.md:14-35`）。

### 冲突 3（新）：疆域表示——格级 prominence 向量 vs 预算成本 Dijkstra 单归属 vs 整数距离桶场 vs 军事影响场

- **正方（prominence 向量，最富表达力）**：`03-worlds` 每格每政体 `Value∈[0,1]`、Σ≤1、余量属于未组织人群，能表达多政体并存、边疆、人口份额，语言随最高 prominence 整格替换，领土由最高 prominence 的最近派系派生（`03-worlds:Assets/Scripts/WorldEngine/Polities/PolityProminence.cs:12-31`、`reports/03-worlds/REPORT.md:412-435`）；代价是每格一个字典 + 统一偏移归一化（作者自认“not a proper solution”，`reports/03-worlds/SUMMARY.md:25`）、`RunCensus` 行政成本写成赋值覆盖（已核验，`03-worlds:Assets/Scripts/WorldEngine/Polities/PolityProminenceCluster.cs:73-88`）。
- **正方（预算成本 Dijkstra，最易扩展与生成）**：`25-fantasy-map-generator` 用同一 FlatQueue Dijkstra + 预算 + 每格成本（文化同 −9/异 +100、人口/群系/高度/河流/类型）把文化/国家/省/宗教/市场长成四套互相错位的边界，天然形成“帝国横跨三种文化、国境宗教与邻国相连”的层次（`25-fantasy-map-generator:src/model/political/states-generator.ts:495-505`、`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names.md:246-259`）。
- **正方（整数距离桶 + 双归属，最便宜且可局部重算）**：草案 08 章 §10 的 181 桶 Dijkstra、`MAX_DIST=180`、`Chunk.owner`（实际控制）与 `Field.settlement_owner`（行政边界）分离，9 B/格、局部重算并记 `TerritoryStats`（`草案:08-文明经济与政权.md:483-523`）。
- **正方（军事影响场）**：`13-widelands` 让“首个士兵进驻即加影响、最后离开即减、按影响值重算节点归属”，把军事/物流与边界自然耦合（`13-widelands:src/logic/player.h:222-238`，`w04-widelands-site:web_refs/w04-widelands-site/page-24.txt:239,283-292` 的“驻军 ≥1 才占地”）。
- **适用边界**：prominence 适合“多方声索/部落边疆/没有清晰国界”的早期世界；单归属成本场适合“已建国、边界清晰”的中后期；影响场适合“即时战斗推进”的局部；距离桶适合“大格数 + 频繁局部变更 + 预算死线”。
- **裁决**：**首版保留草案的整数距离桶场**（实际控制 + 行政边界），因为它满足 16 B/格预算、整数确定性、局部重算；**用 `25` 的预算 Dijkstra 作为“派生层生成器”**（省份 / 文化覆盖 / 宗教覆盖 / 聚落选址阻力），每层可 `u8/u16` id 数组按需分配，且不与 `owner` 抢语义；**不引入全量 prominence 向量**，但为争议边疆保留 N3 的“稀疏 prominence map”（仅对 `border_len` 热点格，如 `HashMap<Cell, SmallVec<(RealmId,u8)>>`，上限 4 项）。`13-widelands` 的影响场思想在《新世界盒》里已由“军队占领聚落→改写 `civil`”覆盖，不再另建节点影响。

### 冲突 4（新）：稳定度/合法性模型——静态线性评估 vs 惯性滑动+连续管道 vs 随机危机

- **正方（静态线性）**：`25-fantasy-map-generator` 的 `stability.ts` 9 项加权（BASE 0.5、PROSPERITY 0.5、COURT 0.25、ARMY 0.15、REMOTENESS 0.15、DIVERSITY 0.2、CORRUPTION 0.2、BURDEN 0.15），实现简单、可即时重算（`25-fantasy-map-generator:src/model/political/stability.ts:23-34`）。
- **正方（惯性 + 连续管道 + 档位）**：`33-zhulu-rebuild` 稳定度 `old*0.80+target*0.20`、天命 `old*0.90+target*0.10`、六档文案、税收/忠诚连续通道（`33-zhulu-rebuild:Scripts/Domain/StabilityManager.cs:163-172`、`reports/33-zhulu-rebuild/REPORT.md:300-301,324`）；并配“档位升降 10 年确认 + 60% 降级缓冲”防振荡（`reports/33-zhulu-rebuild/REPORT.md:291`）。
- **正方（随机危机）**：`29-phos` 稳定度 <10 时 60% 追加 -10 事件、无政变（`reports/29-phos/REPORT.md:154`）；实现最省，但玩家无法预测。
- **裁决**：**采用惯性滑动 + 连续管道 + 档位标签**；目标值项取《新世界盒》已有的“粮食/住房/财政/战争/文化差异/距离/领袖支持”；**叛乱不靠随机开关，而走草案 `Plot`（有证据的长期不满、七项条件逐条记录）**；`33` 的“10 年确认/60% 缓冲”用于防止档位在阈值抖动；`NoHeirResolver` 的三结局（篡位/崩解/旁观）作为 S4 的“继承危机”扩展，但权重与触发条件须重写为通用项（不照抄“礼治/天命”）。
- **回应 Q03**：`17-project-alice` 的 AI 宿敌选择条件已回读核验：`min_str = 0.0f`，条件 `min_str > self_str` 几乎恒假（`17-project-alice:src/ai/ai_campaign.cpp:83-104`），即 AI 很可能永远选不出新宿敌；若借鉴其“宿敌→科研偏向/结盟/宣战权重”链，必须修正为“找 weakest acceptable rival”（如 `other_str < min_str` 且初始化 `min_str = self_str*1.5`），并补单测。
- **回应 Q05**：`02-gaia-maker` 的 `civ.rs:170-200` 已回读：同一个 `CHANGE_WEIGHT: OnceLock` 被 `get_or_init` 调两次（第二张“下降权重表”不会生效），且三元式 `if biomass_decrease { change_weight } else { change_weight_decrease }` 与命名相反（`02-gaia-maker:src/planet/civ.rs:176-200`）；结论：不照抄其“权重表选状态”的实现，只可借“状态机 + 阈值 + 表驱动”的思想，且必须写单测验证权重表确实被消费。

### 冲突 5（新）：历史生成与保存——回溯账本 vs append-only 事实流/观察者 vs 压缩编年史 vs 事件集合 vs 无历史

- **正方（回溯账本）**：`25-fantasy-map-generator` 开局回溯 750 年战争/附庸/联盟并写 `pack.events`，支持 `remapStates/repair`（`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:153-189`）。
- **正方（append-only + 观察者）**：`27-neighborly` 历史优先（先写个人史/全局史再执行，`27-neighborly:src/neighborly/life_event.py:320-331`）；`28-cultivation-world-sim` SQLite 四表 + 1 跳观察者投影 + 读取时按视角重写（`reports/28-cultivation-world-sim/SUMMARY.md:13`）；草案 `Fact`/`LifeArchive`。
- **正方（压缩编年史）**：`33-zhulu-rebuild` 16 类事件、25 年桶抽样、软上限 600、亡国归档保留（`33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:176-214`）。
- **正方（事件集合/平行索引）**：`36-df-structures` `world_history` 的 `events/events_death/hf_*` 索引向量 + `history_event_collection`（战争/战斗/演出，攻守双方平行向量）（`36-df-structures:df.history_event.xml:153-292`、`36-df-structures:df.history_collection.xml:28-40`、`reports/36-df-structures/REPORT.md:273-275`）。
- **反方（无持久历史）**：`03-worlds` 只发 10 秒 toast，读档只保留消息 ID 集合（`03-worlds:Assets/Scripts/WorldEngine/World.cs:2272-2285`）；`30-worldbox-llm` 刷新即回初始态（`reports/30-worldbox-llm/SUMMARY.md:24`）。
- **裁决**：**三层历史**——① `Fact` 流（append-only、`EventId`、`tick`、角色/聚落/政权绑定、`cause`、`parent_event`），运行期实时写入；② 派生编年史（按国/按人/按地点三视图，永久/重要/琐事三级，25 年桶压缩、软上限 600，亡国归档）；③ 开局回溯只用“生成期临时事件生成器”，产出同一 `Fact` 结构并标 `source=Genesis`。战争/战役/演出另建 `EventCollection`（DF 式），供 22 章 Story Sifting 做集合级查询。**`Story Sifting` 在 42 份材料中仍为零实现**（`reports/27-neighborly/SUMMARY.md:13`、`reports/37-procgen-links/SUMMARY.md:37`），22 章必须自建：事件模式（角色约束/时间窗/序列/因果）+ 重要性评分（稀有度/中心度/后果/波及数）+ 模板/LLM 叙事（保留 `event_id`）。

### 冲突 6（新）：外交关系表示——9 态离散 vs 连续值+日志 vs LLM 裁定 vs 个体情绪

- **正方（9 态离散）**：`25-fantasy-map-generator` 的 9 态关系 + 逆关系 + “关系态→关税/参战”表极简且表现力足够（`25-fantasy-map-generator:src/data/diplomacy.ts:13-70`，附庸条件“有邻接、P(0.8)、幅员比 >2”见 `states-generator.ts:733-736`）；`16-veloren` 的 `Sentiment` 用 i8 八档阈值（`ALLY=0.3, FRIEND=0.6, POSITIVE=0.1, RIVAL=-0.3, ENEMY=-0.6`）也证明阈值档位足够驱动行为（`reports/16-veloren/DEEP_DIVE_rtsim_worldsim_economy_SUMMARY.md:244-248`）。
- **正方（连续值 + 日志）**：草案 08 章 §6 的 `i16` + `OpinionDelta` 日志使每个态度变化可解释、可回滚、可测试（`opinion_is_explainable`）；`01-ashfolk` 的 `standing(-100..100)` + 滞回 + 指数回归 + `grievance/weariness` 让它能承载“袭击后结仇、岁月淡忘、停战”的连续过程（`01-ashfolk:src/simulation/society/rivalry/relations.ts:59-73,105-116`）；`33-zhulu-rebuild` 的条约（停战/互不侵犯 5 年、朝贡、附庸）对象化（`reports/33-zhulu-rebuild/REPORT.md:337-338`）。
- **正方（LLM 裁定）**：`29-phos` 的“表演/裁判双调用”可产出 `relation_delta[-10,20]`、`economy_delta[-0.02,0.03]` 与条约（`reports/29-phos/SUMMARY.md:13`），但相同材料证明若没有确定性写入入口，外交只是聊天。
- **裁决**：**连续 `i16` + `OpinionDelta` 日志 + `Treaty` 对象为主（草案）**；显示层由数值+条约映射到 9 档文案（例如 ≥60 盟友、≥30 友好、≤−50 敌对、≤−80 交恶；含附庸/宗主单独由条约判定）；关税表可沿用 FMG 的 0/0.05/0.2/0.3/禁运；个体 `Sentiment` 仅作为 06/16 章个体情绪，不参与国与国 opinion；LLM 只能生成 `OpinionDelta` 提议且必须经 clamp 与 `Treaty` 校验。

### 冲突 7（新）：文化与宗教传播——逐格连续场 vs 独立 Dijkstra 扩张 vs 个体归属+通道传播 vs 生成期固化

- **正方（逐格连续场）**：`03-worlds` 的 `CellCulture` 四类属性（偏好/活动/技能/知识）双缓冲 + `timeEffect=dt/(dt+C)`（C=10,000～40,000 年）+ 三级聚合 `CellCulture→FactionCulture→PolityCulture`（`reports/03-worlds/REPORT.md:377-410`），能表达渐变的“文化圈”；但 1024² 上每格都要存多属性字典，且知识/发现不守恒。
- **正方（独立 Dijkstra 扩张）**：`25-fantasy-map-generator` 的文化/宗教/国家三套独立 Dijkstra 用成本差（同文化 −9/异 +100、宗教 `cultureCost 10/stateCost 10/passageCost`）制造有机错位；异端在母教边界格生成、`expansion` 三值（global/state/culture）（`25-fantasy-map-generator:src/model/society/religions-generator.ts:1071-1080`，`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names.md:322-413`）。
- **正方（个体归属+通道传播）**：草案 08 章 §4：文化/信仰是人的属性，聚落文化=成员众数，传播只经迁居/共同活动/贸易回执/传授（`草案:08-文明经济与政权.md:168-198`），与“每个人可追溯”一致且零格成本。
- **正方（生成期固化）**：`16-veloren` 的 48 文明/站点/阵营在 worldgen 一次生成（`16-veloren:world/src/civ/mod.rs:34-42`），运行期不做文化传播；`04-songs-of-foss` 的初始文化/宗教在生成期播撒。
- **裁决**：**个体层为唯一事实（草案）**；聚落→格的文化/信仰“覆盖率”仅作只读覆盖层派生（按聚落成员众数着色、边界按泰森/Voronoi 或 08 章距离场分组），**不入模拟**。若 M12+ 要做“宗教机构/异端/圣战”，再引入 `Religion{type, expansion, center, parent, doctrine}` 对象，用 FMG 式预算扩张只在“聚落图/站点图”上跑（节点=聚落，边=路线/邻接，成本=道路 1/群系/海上 50–500），并把结果“翻译”为聚落信仰多数与传教士事件，而不是逐格扩散；异端在“两个信仰聚落相邻”的边界聚落生成。语言只作 `NameBase` 音系配置与“文化语言池”，不模拟音变（03 的语言“只生成一次”证明音变系统投入产出低）。

### 冲突 8（新）：命名系统——语义两步法 vs 程序化音系语言 vs 中文接管 vs 不建系统

- **正方（语义两步）**：`25-fantasy-map-generator` 的 `Meaning`（pattern+tokens+salt+gloss）→ `NameBase` 渲染、严格度阶梯、盐值重抽、编号兜底、`CAPITAL_ROOT .2`、邻国借词 40%（`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:7-137`），兼顾可解释、可级联、可本地化。
- **正方（程序化语言）**：`03-worlds` 的 `Language` 从音系音节集、冠词、名词/动词示性、形容词音节集生成整套语言，并把区域要素（stone/tree/wood）× 属性（grassland/forest/sea）翻译成地名/人名（`reports/03-worlds/SUMMARY.md:30`、`REPORT.md:373,409-410`），最有“异世界感”，但代价高、没有演化、只在政体首次生成时触发。
- **正方（中文接管）**：`33-zhulu-rebuild` 用姓氏索引桶 + 独立随机源全局接管姓名，不污染模拟随机（`reports/33-zhulu-rebuild/SUMMARY.md:229`），对东亚题材最自然。
- **裁决**：做**可插拔 `NameBase`**：`Meaning` 是跨语言公共层，`NameBase` 至少有“音节词库型”（借 25 的最小 lexicon，先 english/chinese 两类）与“模板型”（中文姓+名/年号/国号）；程序化音系只保留“每文化一份音系音节表 + 连写规则 + 3–5 个词缀”，不实现完整语法；**禁止消耗全局 PRNG**：统一用 `stream(seed, NAMING, object_kind, object_id, salt)`；中文名库/朝代字池用 FNV 稳定映射（参考 zhulu `OneState` 名字映射 `DeterministicRandom.Roll01Text`，`33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-40`）。

### 预扫描议题回应汇总（供主进程回填 `CONFLICT_ADJUDICATION.md`）

| 编号 | 议题 | 本专题核验/裁决 | 状态 |
|---|---|---|---|
| G02 | 固定 tick vs 事件驱动/月步进/跳日期 | 微观固定 10 tick/s；宏观 40/120/400 tick 周期 + `ScheduledEvent` 排程 + 到期复验；不把“无事件跳日期”作为运行时主循环；1000 年/秒不可作预算依据 | 已核验（03/16/33/04 锚点） |
| G10 | 个体代理 vs 格级聚合 vs 混合 LOD | 具名名册（2000 具名 + 2 万抽象乡民）+ 派生聚合；不建每格 `CellGroup`；不建独立离屏表；离线快进另写只读摘要器 | 已核验（草案/16/18/36/03） |
| G17 | 动态市场 vs 冻结价 vs 库存驱动（联动） | 文明层采纳 08 章“库存驱动 + 40 tick 周期 + 补货/在途/救济”；贸易若需耦合外交，用“关系态→关税/禁运”（FMG 0/0.05/0.2/0.3）轻量挂接，不在首版做动态价格 | 部分裁决（经济主判在 T09） |
| G19 | 关系图/事件史/Story Sifting（联动） | 采纳 append-only `Fact` 流 + 证据链 + 分层编年史 + 观察者投影；Story Sifting 无现成实现，22 章自建 | 已核验（27/28/33/36/25） |
| Q01 | 03-worlds “1000 年/秒”是否实测 | 未实测（SUMMARY 局限明列）；不可作性能依据 | 已核验 |
| Q03 | 17-alice `ai_campaign.cpp:91` 宿敌条件是否恒假 | **是**：`min_str=0.0f`，`min_str > self_str` 几乎恒假（回读 `src/ai/ai_campaign.cpp:83-104`） | 已核验（源码） |
| Q05 | 02-gaia `civ.rs:176-197` 两次 `get_or_init`/反向选表 | **是**：`CHANGE_WEIGHT` 被 `get_or_init` 两次，下降表失效，`if biomass_decrease` 选的是上升表（回读 `src/planet/civ.rs:170-200`） | 已核验（源码） |
| Q22 | 33-zhulu 快照注册 25 vs 自检期望 23 | **不一致确认**：`ZhuluCompatibilityReport.cs:38-46` 读 `ZhuluSaveSchema.RegisteredCount` 并判 `n != 23` 报错；注册调用统计与 SUMMARY 口径不一致，实际注册数需运行验证 | 已核验（源码可见自检逻辑；实际数未运行） |

<!-- PART3 -->

