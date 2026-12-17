# 专题 08：文明、国家、政治、文化与宗教演进

> 专题定位：为《新世界盒》既定的 08 章《文明经济与政权》与待新增的 22 章《宏观历史与涌现叙事》做跨项目证据汇总、冲突裁决与实现级补充——聚落/城市建立与扩张、疆域/边界/省份、国家崛起衰落/继承/分裂、文化/宗教/语言分裂与传播、外交/战争/联盟/附庸/和约、领袖/王朝/继承法、稳定度/合法性/叛乱、历史记录/编年史/传说、语义命名，以及宏观抽象粒度、更新频率与数据驱动决策 DSL。 | 核心相关项目：03-worlds、25-fantasy-map-generator、17-project-alice、33-zhulu-rebuild、32-worldbox-mcp、01-ashfolk、16-veloren、13-widelands、27-neighborly、07-keeperrl、w03-keeperrl-wiki、02-gaia-maker、04-songs-of-foss、29-phos、36-df-structures、12-mindustry、28-cultivation-world-sim、09-goblin-camp、34-worldbox-multiplayer、w06-modloader-wiki、w01-gleba-itch、w04-widelands-site | 置信度：高（通读 43 份 `SUMMARY.md`，回查 24 份 `REPORT.md` 片段与 6 份 `DEEP_DIVE_*`，在 `repos/` 回读核验 41 条源码锚点；`32-worldbox-mcp`/`34-worldbox-multiplayer` 对 WorldBox 内部的描述为第三方反编译观测，属中置信）

## 一句话结论

文明层用「具名名册+整数距离场疆域+40/400 刻周期+可解释事件账本」：沿用 08 章骨架，按需补宗教、省份/附庸、王朝与编年史；不做逐格 prominence，LLM 只做叙事。

## 执行摘要（≤600 字）

43 份材料显示文明层骨架一致：① 抽象以「具名个体名册 + 派生聚合」为主流（草案 08 章、`16-veloren`、`18-cataclysm-dda`、`36-df-structures`），`03-worlds` 格级聚合可换速度但无个体；② 疆域几乎都是「多源最小代价场 + 归属数组」（`25-fantasy-map-generator`、`03-worlds`、`13-widelands`）；③ 国家生命周期是成立→忠诚/密谋→继承→归档闭环（`33-zhulu-rebuild` 最完整）；④ 外交倾向可解释连续值+日志+条约，离散标签只作显示；⑤ 历史须 append-only 且有证据链，`03-worlds` 只有瞬态 toast 是反例。最大分歧：抽象粒度（G10）、宏观推进方式（G02）、疆域表示；另有历史生成（回溯 vs 实时）与稳定度（静态 vs 惯性+连续管道）两组新冲突。裁决：以 08 章为基线（具名名册、181 桶整数距离场、40/400 刻周期、可解释关系日志、议案迟滞与宽限、末城归档），用 FMG 预算扩张补省份与文化宗教传播，用 zhulu 惯性+管道与编年史压缩补合法性/史册，用 FMG 语义两步法补命名；LLM 仅作叙事外挂。首要行动：补政权闭环六测试、编年史事实流、命名最小壳、年度结算分帧，并实测 1024²/2000 具名档。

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
- **与专题 16 的分工**：专题 16《社会关系、涌现叙事与 Story Sifting》负责 `RelEdge`、考虑式 `LifeEvent`、观察者投影与 Sifting 模式 DSL；本专题负责文明层对象（Realm/Settlement/OpinionDelta/Treaty/War/Province/Religion/Dynasty/NameBase）并**与专题 16 共用同一份 `EventRecord/ChronicleEntry` 契约与 `Fact` 流**，不另建第二套事件表（专题 16 的裁决同为“只追加事件账本 + 分层编年史 + 自建 Sifting”，见 `synthesis/themes/16-social-simulation-narrative.md`）。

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

## 算法与数据结构速查

> 所有公式写清单位、范围与数值稳定性注意点。标注“草案”的为 08 章已锁定设计，本专题只做复述/补注；标注“建议”的为新增到 08/22 章的增量设计；其余为项目来源。

### P1 疆域：多源整数距离桶 Dijkstra（草案 08 章 §10 + 来源对照）

```text
// 来源：草案 08 章 §10（MAX_DIST=180, 181 桶）；对照 03-worlds Territory、FMG expandStates、Widelands MilitaryInfluence
const MAX_DIST: u16 = 180;
struct Field { dist: Vec<u8>, settlement_owner: Vec<u32>, stats: TerritoryStats }

fn dijkstra(seeds: &[(SettlementId, Cell, u16)], w, h) -> Field {
    let mut buckets: Vec<Vec<Cell>> = vec![Vec::new(); MAX_DIST+1];
    for (sid, c, r0) in seeds {                       // r0 = 180 - 10*radius，钳 >=0
        buckets[r0].push(c);
        owner[c] = sid; dist[c] = r0 as u8;
    }
    for d in 0..=MAX_DIST {
        for c in &buckets[d] {
            if (dist[c] as usize) < d { continue }     // 已被更近种子占住（同距时小 sid 先入队 = 胜出）
            for (nx, ny, orth_cost) in neighbors4_or8(c, world) {   // 普通步 10..19；斜步 14*orth/10
                let nd = d + cost(c, (nx,ny));         // 整数，无浮点
                if nd > MAX_DIST { continue; }
                if nd < dist[(nx,ny)] as usize {       // 严格小于：同距保留先到者（sid 小）
                    dist[(nx,ny)] = nd as u8;
                    owner[(nx,ny)] = owner[c];         // 归属随距离场一起扩散，无需二次遍历
                    buckets[nd].push((nx,ny));
                }
            }
        }
    }
    Field { dist, settlement_owner: owner, stats }
}
```

- **复杂度**：`O(∑ 访问格 × 邻接数)`，最坏 `O(V·8)`，桶数组大小 `MAX_DIST+1=181`；每次重算只对“新建/消亡/改归属/半径变化/地形代价变化”的聚落及其邻接影响范围做局部重算，写 `Fact::TerritoryRecompute` 记 `{recompute_count, visited_cells, border_len, affected}`；测试断言 `重算聚落数 ≤ 直接受影响聚落数 × 常数`（草案 §10）。
- **数值稳定性**：全整数、无 `f32` 优先队列；`dist` 用 `u8` 上限 180 安全；同距 tie-break 必须用 `SettlementId` 升序而非容器遍历顺序；`owner` 与 `settlement_owner` 分开存，禁止在多处各写一份。
- **增量成本**：新层每格 `dist 1B + settlement_owner 4B`，加已有 `Chunk.owner 4B` 共 9 B/格；1024²≈9.4 MiB、2048²≈37.7 MiB（与 16 B/格预算共用，需在架构笔记登记）。
- **可选成本表**（若未来把地形/道路/河流差异纳入距离）：保留整数桶，把每步成本从 10–19 改为查 `terrain_cost[tile_kind]`（10–40）并令 `MAX_DIST` 相应放大；不要改用浮点堆。

### P2 通用预算扩张内核（FMG `grow` 简化；用于省份/文化/宗教/聚落选址阻力）

```text
// 来源：25-fantasy-map-generator states-generator.ts:456-522 / cultures-generator.ts:1870-1947
//       religions-generator.ts:1077-1125 / provinces-generator.ts:92-370（归纳为统一伪代码）
def grow(seeds, budget, cost_of, expansionism, min_priority=0):
    heap = FlatQueue()                 # 二叉最小堆（数组实现，无对象分配）
    best = {}                          # cell -> 累计代价
    for s in seeds:
        heap.push(s, 0); best[s] = 0
    while heap:
        c, p = heap.pop()
        if p > best.get(c, INF): continue          # stale entry
        for n in neighbors(c):                     # 8 邻接（或六边形 6 邻接）
            if not suitable(n): continue           # 如 h < 20 的格不纳入国家
            cell_cost = cost_of(c, n)              # 见下方成本项
            total = p + 10 + cell_cost / expansionism
            if total <= budget and total < best.get(n, INF):
                best[n] = total; owner[n] = seed_owner_of(c); heap.push(n, total)
    return owner, best
```

| 领域 | 预算公式（来源） | 关键成本项 | 备注 |
|---|---|---|---|
| 文化（FMG） | `cells.length * 0.6 * growthRate`（`cultures-generator.ts:1877`） | biome 原生 10 / Hunting ×5 / Nomadic 森林额外 +10 / 一般 ×2；height；biomeChange 20 | 只赋 `pop>0` 的格 |
| 国家（FMG） | `(cells.length/2) * density * states.growthRate`，`density=sqrt(10000/points)`（`states-generator.ts:465-466`） | 同文化 −9 / 异文化 +100；人口成本：海拔<20 为 0，有人口 `max(20-s,0)`，无人 5000；biome/height/river/type | `totalCost = p + 10 + cellCost/expansionism`；仅 `h>=20` 入领土 |
| 省份（FMG） | `gauss(20,5,5,100)*sqrt(ratio)*density`（`provinces-generator.ts:120-121`），省数 `ceil(stateBurgs*ratio/100)` | 高程 100/30/10/100；形状合理性 | 省形态权重自增强 +10（`:159-160`） |
| 宗教（FMG） | `cells.length/20 * density * cultures.growthRate`（`religions-generator.ts:1071-1074`） | `cultureCost 10 + stateCost 10 + passageCost`（道路 1、群系/3、水路 50、无海路 500） | `expansion ∈ {global,state,culture}` 限定可走格 |
| 异端（FMG） | 同宗教 | 母教格 0，否则 2000；边界格生成 | 仅 `expansionism ≥ 3` 的 Organized |
| 聚落选址（建议用于《新世界盒》） | 由 08 章“拓荒/迁居”预算决定 | 地形/水源/群系/距已有聚落距离/与母聚落道路连通性 | 只产候选，不直接落 `Settlement`；落点仍走“家族领粮出发”状态机（06 章迁居） |

**注意**：`expansionism` 在 FMG 中国家（`rn(random*sizeVariety+1,1)`）与宗教（`gauss(5,3,0.1,10,1)`）同名不同量纲，仅形式上都是 `cellCost/expansionism`；移植时分别命名 `state_expansionism` / `religion_expansionism`。`growthRate` 在 FMG 宗教里借用了 `cultures.growthRate`（`religions-generator.ts:1071-1074`），这是耦合味道，建议独立配置。

### P3 忠诚/合法性：惯性滑动 + 连续管道（zhulu 模式 + 草案通用化）

```text
// 来源：33-zhulu-rebuild StabilityManager.cs:163-172；OrthodoxMandateManager.cs:330-335；草案 08 §5 忠诚
// 建议：通用“稳定度”由 08 章已有项组成，每年或每 40 tick 复核一次
fn stability_tick(old: i16, realm) -> i16 {
    // 所有项为整数或定点（×100 存 i32），避免浮点累计误差
    let mut target = 50;
    target += happy_settlement_ratio_x100(realm) * 20 / 100;     // 0..+20
    target += if treasury.balance >= 0 { 5 } else { -10 };
    target += if vacant_offices == 0 { 5 } else { -3 * vacant_offices };
    target += war_penalty(realm);                                  // 有战事约 -8
    target += -faction_strife_x100(realm) * 10 / 100;
    target += -corruption_x100(realm) * 15 / 100;                  // 上限 -15
    target += leader_trait_bonus(realm);                           // -10..+10
    target += if settlement_count <= 2 { 5 } else { 0 };
    target += std::mem::take(&mut realm.external_one_shot_bonus);  // 一次性，用后清零
    // 软饱和：偏离 50 超过 50 的部分减半（±50 外贡献减半，防极端项爆表）
    target = 50 + soft_half(target - 50);
    // 惯性：zhulu 稳定 0.80/0.20；天命 0.90/0.10
    let val = (old * 80 + target * 20) / 100;                      // 定点；若用 f32 则 0.80/0.20
    val.clamp(0, 100)
}
// 连续管道（替代阈值阶梯）：
//   税收乘数 = 1 + (val - 50) * 0.004   // val=0 → -20%; val=100 → +20%
//   忠诚加算 = (val - 50) * 0.4         // ±20
//   征召/稳定加成 = 档位映射（文案用，不参与分支）
```

- **参数表（建议值，来自 zhulu，已去题材化）**：惯性 `0.80/0.20`；税收斜率 `0.004/点`；忠诚斜率 `0.4/点`；档位阈值 `≥80 安定 / ≥60 平稳 / ≥40 暗流 / ≥20 风雨 / 否则 危急`；档位确认期 `10 年`（升）、降级缓冲 `60% × 阈值`（可选）；天命式模板：`target=40+min(20,城数*2)`，国祚分段（<30 年 +0.2/年…>320 年停止）、稳定 >70 +10 / <30 −10、权力 >70 +3 / <30 −3、交战 −5、连亏 ≥3 年 −5、人口年增长 ≥2% +2 / 负 −2；固有惯性 `0.90/0.10`；保护期下限 50；失命 50 年 <6 城；受命门槛 国力≥40、国祚≥15、净礼治≥8（`reports/33-zhulu-rebuild/REPORT.md:299-301`）。
- **数值稳定性**：所有加减项有钳位与软饱和；`external_one_shot_bonus` 用后清零防重复累加；避免“每帧算子项”，只在周期点重算；`target` 不能用到旧的缓存结果（zhulu 曾有“读更早年份档后 `year - lastYear` 恒负导致永不结算”的事故，`reports/33-zhulu-rebuild/REPORT.md:304`）。

### P4 外交意见日志与条约（草案 08 章 §6 + FMG 关税映射）

```text
// 来源：草案 08 章 §6；25-fantasy-map-generator defineTariffs；33-zhulu-rebuild VassalManager
struct OpinionDelta { tick: Tick, cause: Cause, amount: i16 }
enum Cause { BorderFriction{cells: u32}, TradeRoute{route: RouteId}, TradeBroken{route: RouteId, reason: u8},
             Treaty{kind: TreatyKind, treaty: TreatyId}, Event{event: EventId}, War{war: WarId} }

fn add_opinion(a: RealmId, b: RealmId, cause: Cause, amount: i16) {
    let key = (min(a,b), max(a,b));                       // 恒为有序键
    let cur = opinions.entry(key).or_insert(0);
    *cur = (*cur + amount).clamp(-100, 100);
    opinion_log.push(OpinionDelta{ tick: world.tick, cause, amount });
}
// 每 40 tick（经济周期）：
//  接边每对邻邦一次 −10；活跃贸易每条路线一次 +5；都城同文化每对一次 +10；
//  断贸 −15；宣战 −50；同盟 +30；停战 +10；吞并 −100；周期末向 0 衰减 1
// 断言：opinions[key] == 初值 + Σ(opinion_log[key].amount)  → opinion_is_explainable
```

| 显示档（建议映射） | 条件（opinion + 条约） | 关税（FMG 表） | 行为含义 |
|---|---|---|---|
| 盟友 Ally | has Treaty(Alliance) 且 opinion ≥ 30 | 0 | 一方被攻击另一方自动参战 |
| 友好 Friendly | opinion ≥ 30，无同盟 | 0 | 不主动宣战；可谈同盟 |
| 中立 Neutral | −20 < opinion < 30 | 0.05 | 默认 |
| 猜疑 Suspicion | −50 < opinion ≤ −20 | 0.2 | 更易被宣战；贸易收益降低 |
| 敌对 Rival | −80 < opinion ≤ −50 | 0.3 | 可宣战（需满足硬过滤） |
| 交恶 Enemy | opinion ≤ −80 | embargo（禁运） | 已决裂；不因“宣战条件起点”再触发 |
| 附庸/宗主（独立于数值） | `Treaty(Vassalage)` 有向 | 0 | 附庸不能主动宣战（独立战除外），随宗主参战；**禁止链式附庸**（`33-zhulu-rebuild:Scripts/Domain/VassalManager.cs:34-55`） |

**宣战硬过滤（草案 §6）**：好感 `<0`、2400 tick 内未交战、对方有都城、我方战士 ≥ 对方且都城陆路可达；四条全部满足才允许，并各写一条 `WarProof`。附庸判定可参考 FMG：邻接 + P(0.8) + 幅员比 > 2，但它只是“生成期采样”；运行期建议用“战败附庸/朝贡条约/自愿附庸议案”三入口（`25-fantasy-map-generator:src/model/political/states-generator.ts:733-736`、`reports/33-zhulu-rebuild/REPORT.md:337`）。

### P5 战争轮次、补给与和约（草案 §8 + zhulu 战争分数/白和）

```text
// 来源：草案 08 章 §8 resolve_round；33-zhulu-rebuild WarScoreRules.cs:11-71；ZhuluWarService（REPORT）
fn resolve_round(bid: BattleId) {
    let round = battles[bid].round;
    let mut rng = stream(seed, BATTLE, bid, tick, round);
    for side in [Attacker, Defender] {
        let foes = alive(other(side));
        if foes.is_empty() { continue }
        for _ in 0..foes.len().min(2) {              // 每轮每方至多抽 2 人
            let victim = foes[rng.below(foes.len())];
            let dmg = 15 + rng.below(16);            // 15..30 整数
            health[victim] = health[victim].saturating_sub(dmg);
            if health[victim] == 0 { kill(victim, DeathCause::Battle(bid)); }  // 唯一 kill 入口
            else { facts.push(Fact::Wound{who: victim, battle: bid}); }
        }
    }
    battles[bid].round += 1;
}
```

**和约/战争分数（zhulu 纯函数，适合“城数型”国家）**：
- `score = CitiesGained*15 + CitiesLost*(-15) + CapitalComponent(±20) + KillComponent((deadDefenders - deadAttackers)/2) + AnnualTimePenalty(-1)*elapsedYears`；`SCORE_ANNEX=75 / SCORE_WIN=50 / SCORE_MINOR=30`，守方大胜 ≤−75 同样结算（修复“攻方被反推 5 城永不结束”，`reports/33-zhulu-rebuild/REPORT.md:331`）。
- 白和概率 `p = 0`（<5 年）；否则 `p = min(0.20, max(0, years-10)*0.01)`；僵持（兵力比 0.8–1.25）+0.10；和平倾向 `+(1-axis)*0.25`；主战轴 ≥0.7 −0.10；钳 `[0,0.45]`；由 `DeterministicRandom.Roll01(warId, year, "whitepeace")` 判定（`33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:58-67`）。
- 求和意愿阈值：攻方 ≥70、守方 ≥60；硬上限 15 年；厌战每年 +3、亏空 ≥1 年再 +2、和平 −3、稳定 >70 再 −2；上限 100、≥50 禁止主动宣战、≥30 需正当理由。
- 赔款：败方国库 ×(重级 0.5 / 否则 0.3) × 国力因子（≥2:1.5, ≥1:1.0, ≥0.5:0.8, 否则 0.6）× 战损因子（1+战损比×0.6）× 兵力因子（≥3:1.25, ≤1:0.85, 败方无兵:1.15）× 类型系数（宣称 0.85/全面 1.15/问罪 1.10/平叛 0.5）；上限 `treasury*0.7 + income*4`；分期 ≤10 年，每年 ≤ 岁入一半（`reports/33-zhulu-rebuild/REPORT.md:334`）。

### P6 继承排序与无嗣危机（草案 §5 + zhulu `NoHeirResolver`）

```text
// 来源：草案 08 章 §5 heir()；33-zhulu-rebuild NoHeirResolver.cs:61-75（权重）
fn heir(realm) -> Option<PersonId> {
    let mut c: Vec<PersonId> = settlements_of(realm)
        .flat_map(|s| members(s)).filter(|p| alive(p) && age(p) >= 16).collect();
    c.sort_by_key(|p| (Reverse(is_kin(*p, leader(realm)) as u8),
                       Reverse(support_count(*p, realm)), *p));  // 稳定 tie-break
    c.first().copied()
}
```

- 无嗣三结局（zhulu 权重，可去题材化为“寡头夺权 / 国家崩解 / 虚悬旁观”）：篡位分 `0.40×官员权势 + 0.20×腐败 + 0.25×中央弱势 + 0.15×低稳定`；崩解分 `0.30×中央弱势 + 0.25×低稳定 + 0.20×合法性缺口 + 0.25×城市分散`；天命/合法性持有国对篡位有抑制系数 `0.35`（`33-zhulu-rebuild:Scripts/Domain/NoHeirResolver.cs:61-75`）。确定性骰：`DeterministicRandom.Roll01(realmId, year, "noheir")`（`33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-40`）。
- 继承法扩展（S4）：`Primogeniture`（长子→次子）、`Seniority`（兄终弟及）、`Elective`（支持数降序）、`Designation`（领袖指定 + 支持数确认）；所有继承法都最终落到稳定排序键，测试 `succession_is_stable` 正序/倒序同结果。

### P7 文化/信仰传播（草案 §4 `trade_diffusion` 补注）

```text
// 来源：草案 08 章 §4；25-fantasy-map-generator religions getPassageCost
fn trade_diffusion(route: RouteId, at: SettlementId) {
    let a = present_members(route.from, at, 2);   // PersonId 升序取前 2
    let b = present_members(route.to,   at, 2);
    for x in &a { for y in &b {
        for (skill, lv) in skills(*x) {
            if lv >= skills(*y, skill) + 2 {
                let mut rng = stream(seed, CULTURE, min(x,y).0 as u64, tick, skill as u64);
                if rng.below(1000) < diffusion_permille {
                    raise_skill(*y, skill, 1);
                    facts.push(Fact::SkillLearned{who: *y, from: *x, skill});
                }
            }
        }
        // 信仰：仅在“交付回执落地”时判定，阈值可由 route.kind 与 faith 差异决定
        // if faith(*x) != faith(*y) && rng.below(1000) < faith_diffusion_permille { convert(*y, faith(*x)) }
    }}
}
```

- 关键：随机键用 `min(x,y)`，`a→b` 与 `b→a` 同一次接触只耗一个数；`ancestor_event_id` 写入 Fact 以便追溯“跟谁学的”。
- **性能警告**：草案“每周期每对一次”在“同工单/同住房/同设施”小组内可行，但若对 `members` 全量两两配对会 O(n²)（一个 500 人聚落每 40 tick 12.5 万对）。建议按“同住房（户数 ≤8 人）/同工单（工单人数 ≤16）/同设施”取小组，或每周期只抽 `min(64, n)` 对；并在 `wb_headless bench --persons 2000` 中量测。

### P8 语义命名：两步法 + 盐值重抽（FMG 壳）

```text
// 来源：25-fantasy-map-generator meanings.ts:163-196、toponyms-generator.ts:717-725、name-patterns.ts:15-58
def compose(meaning, base) -> String:
    rng = seededRandom(f"{base.id}|{meaning.pattern}|{meaning.tokens}|{meaning.salt or 0}")
    strictness = STRICT                                   # STRICT → LOOSE → ANY
    fitting = fitting_at(base, meaning.pattern, strictness)
    while not fitting and strictness > ANY: strictness -= 1; fitting = fitting_at(...)
    if not fitting: return fallback(meaning)               # 词形降级：derived → coined → 截断到 MIN_NAME=3
    layout = weighted_pick(fitting, rng)
    return render(layout, meaning.tokens, base.rules, rng) # 连写规则 + 音变（只应用被选中的规则）

def name_object(kind, id, base) -> (String, Meaning):
    for salt in [0, 1, 2]:                                # 换盐重抽
        m = Meaning(pattern=pick_pattern(base, stream(seed,NAMING,kind,id,0+salt)),
                    tokens=pick_concepts(kind, base, stream(seed,NAMING,kind,id,100+salt)),
                    salt=salt, gloss=...)
        s = compose(m, base)
        if len(s) >= base.length_min and not taken(s): return s, m
    # 再失败：换义重抽（TRIES=12 / LAND_TRIES=48）→ 最后 NUMBERED（约 12% 概率允许“新镇 II”）
```

- 参数表（FMG 默认，建议只取前 5 项起步）：pattern 权重 `modifier-generic 40 / owner-generic 35 / generic-of 10 / compound 8 / feature 3 / relative 5 / proper 0`；`CAPITAL_ROOT 0.2`（国名 20% 取首都词根）；`OWN_PEOPLE 0.1`；`NEIGHBOR_SHARE 40`（40% 借用邻国/邻文化词根制造边界感）；`MIN_NAME 3`；`TRIES 12`、`LAND_TRIES 48`；`NUMBERED 0.12`；`UNSAID 16`。
- **确定性**：`seededRandom` 为 FNV-1a + mulberry32（`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:109-115`）；在《新世界盒》统一改为 `stream(seed, SystemId::NAMING, kind_id*2^20 + object_id, salt)`，**不消耗全局 PRNG**。

### P9 编年史条目、分级与压缩（草案 Fact + zhulu 压缩 + DF 集合）

```text
// 来源：33-zhulu-rebuild ChronicleManager.cs:9-31,176-214；36-df-structures history_event/collection；28 observer
struct ChronicleEntry {
    id: EventId,            // 单调、不复用；所有 Fact 的 parent_event 指向它
    tick: u64,              // 400 tick = 1 年；UI 显示年/季
    kind: FactKind,         // 开国/换君/政策/战争/和约/天命崩绝/改朝/灭亡/家族/科举…（16 类起步）
    realm: Option<RealmId>, settlement: Option<SettlementId>, persons: SmallVec<PersonId,4>,
    place: Option<Cell>, amount: i32, evidence: SmallVec<EventId,2>, cause: Cause,
    importance: u8,         // 0 琐事 / 1 重要 / 2 永久
    text_key: u16,          // 模板键，渲染文本按观察者/语言生成，不存入（或只存占位）
}

fn compact(realm, raw: Vec<ChronicleEntry>, now_year) -> Vec<ChronicleEntry> {
    // 1) 永久/重要全保留；2) 琐事按年龄分桶抽样：
    //    age<=100 全保留；100<age<=250 每 5 年桶留最晚一条；age>250 每 20 年桶留最晚一条
    // 3) 超过软上限 600 时从最旧琐事删
}
// 观察者投影：读取时按 (person, event) 查观察表；无观察记录则不可见（或仅见“传闻”版模板）
```

| 参数 | 建议值 | 来源/说明 |
|---|---|---|
| 国家史册软上限 | 600 条 | zhulu `ChronicleManager` |
| 小事件抽样年龄 | >100 年按 5 年桶；>250 年按 20 年桶 | zhulu（原实现 >100 年 5 年桶、更老 20 年桶） |
| 个人史上限 | 50 条/人；单条 ≤80 字 | zhulu `PersonHistoryManager` |
| 观察者传播 | 仅 1 跳亲密（父母/子女/道侣 90；义兄弟/师徒 70） | `28-cultivation-world-sim`；可设 2 跳衰减 |
| Story Sifting | 自建：模式 DSL + 重要性评分（稀有度/中心度/后果/波及） | 42 份材料零实现；22 章必做 |

### P10 《新世界盒》增量数据模型（建议追加到 08 章 §14 / 22 章）

```rust
// 仅列 08 章尚未覆盖或建议补强的结构；与草案既有 Realm/Settlement/Person 按 PersonId/RealmId 关联
struct Religion {
    id: FaithId, name: String, kind: FaithKind,        // Folk/Organized/Cult/Heresy
    parent: Option<FaithId>, origin: Option<SettlementId>, center: Option<Cell>,
    expansion: FaithExpansion,                         // Global/State/Culture（决定传播范围）
    doctrine_tags: BTreeSet<TagId>,                    // 好战/禁欲/排外/传教…供议案与外交读取
    members: SlotMap<PersonId>,                        // 派生或增量维护；聚落多数由此算出
    founded: Tick, locked: bool,
}
enum FaithExpansion { Global, State, Culture }         // 借鉴 FMG 三值；语义在聚落图上实现

struct Province { id: ProvinceId, realm: RealmId, name: String, form: ProvinceFormId,
                  settlements: BTreeSet<SettlementId>, cells: BTreeSet<Cell>,  // 仅边界/省会引用
                  capital: SettlementId, since: Tick }
// 省形态自增强：Realm 记录 last_form_weight: Vec<(ProvinceFormId, u16)>，同国下次权重 +10

struct Treaty { id: TreatyId, a: RealmId, b: RealmId, kind: TreatyKind,
                since: Tick, until: Option<Tick>, terms: TreatyTerms }
enum TreatyKind { Alliance, War, Peace, Truce, NonAggression, Vassalage, Tribute }

struct Dynasty { id: DynastyId, name: String, realm: RealmId, founder: PersonId,
                 founded: Tick, ended: Option<Tick>, rulers: Vec<(PersonId, Tick, Tick)> }

struct NameBase { id: NameBaseId, extends: Option<NameBaseId>, length: [u8;2],
                  lexicon: BTreeMap<ConceptId, Vec<(String,u16)>>, patterns: Vec<(PatternId,u16)>,
                  join_rules: Vec<JoinRule>, sound_rules: Vec<SoundRule> }
struct Meaning { pattern: PatternId, tokens: [ConceptId;2], salt: u8, gloss: String, owner: Option<PersonId> }
```

- **省份**：`Province` 只持有引用集合，不复制格数据；省界由 `settlement_owner` + `Province.settlements` 派生；新省由“议案”或“任命总督”触发，用 P2 的预算 Dijkstra 以省为单位在聚落图（sparse）上做划分。
- **宗教**：`members` 与 `Person.faith` 只能有一个写入口；聚落信仰多数 = 众数（并列取 `FaithId` 最小）；`Religion` 的扩张只在“聚落图/路线图”上跑（节点=聚落，边=道路/邻接，海路成本 50–500），结果是“哪些聚落可产生传教议案/改宗”，不写格。
- **附庸**：`Treaty(Vassalage)` 有向（`a` 为宗主、`b` 为附庸）；附庸不能主动宣战（独立战/叛乱豁免）；禁止链式附庸（`33-zhulu-rebuild:Scripts/Domain/VassalManager.cs:34-55`）；宗主战争自动拉附庸参战（`:131-149`）；朝贡按 `max(1, min(pop/2, 附庸岁入×25%))` 并有宗主等级倍率（`reports/33-zhulu-rebuild/REPORT.md:338`）。
- **王朝**：`Dynasty` 只做编年与继承资格；改朝清理清单照 `DynastyObserver`：清空中央官席/政策主持、权力重置 60、旧王族归前朝望族、旧朝史册归档（`reports/33-zhulu-rebuild/REPORT.md:343`）。
- **命名**：`NameBase` 与 `Meaning` 可序列化；`Meaning` 随对象存，改名只换渲染不改语义；`NameBase` 继承链在加载期展平并校验 `id` 存在，防止旧档 `culture.nameBase` 失配。

### P11 性能与预算（1024² 默认档：2000 具名 + 2 万抽象乡民，P95 4 ms，`13-性能工程与基准.md:14-35`）

| 系统 | 触发频率 | 每 tick 平均预算（建议） | 触发方式 | 参考与风险 |
|---|---|---|---|---|
| 经济周期（补货/在途/库存/工资） | 40 tick（10 次/秒/1× → 0.25 次/秒） | 0.20 ms | `tick % 40 == 0`，按 `SettlementId` 升序 | 草案 §2；前作 20 万乡民 4 B/人教训（`13:413`） |
| 文化/技艺传播（共同活动/传授） | 40 tick | 0.10 ms | 只在“同住房/同工单/同设施”小组内；抽对上限 | P7 警告；避免 O(k²) |
| 外交关系衰减/接边/贸易 | 40 tick | 0.05 ms | 只在 `opinion_log` 有增量的对 + 邻接对 | 邻接对数量 = 国界长度 / 格宽，通常 O(国数) |
| 议案复核/生成 | 40 tick（新建节流 120 tick） | 0.10 ms | 最多 6 个活跃议案；候选 ≤4 入池/周期 | 草案 §7 `spawn_motions` |
| 军队补给/断粮/撤退判定 | 40 tick | 0.05 ms | 联军数 ≤ 数十 | 草案 §8 |
| 战报/接触战轮次 | 20 tick（每轮 2 s） | 0.15 ms | 只在 `Battle` 活跃格，独立随机流 | P5；每轮每方 ≤2 人 |
| 年度：税收/继承/合法性/天命（可选）/年度 AI 施政 | 400 tick（1 年） | 0.30 ms × 摊帧 | `Kingdom` 级 O(1) 入队，每帧 4 ms 预算/8 国双停止（借 zhulu） | `reports/33-zhulu-rebuild/REPORT.md:141-155`；20 国约 3 帧完成 |
| 疆域重算 | 事件驱动（聚落变化/地形改动） | ≤0.5 ms/次，局部 | 受影响聚落组 + 一格接边 | 草案 §10；密集城市群整组重算 |
| 编年史写入 | 事件发生时（稀疏） | <0.02 ms/条 | append-only + 索引增量 | 软上限 600/国；避免每次查询全表扫 |
| 命名 | 建城/建国/改名时 | <0.5 ms/个 | 局部 PRNG；TRIES 上限 12/48 | 25 的重抽上限；不要吃全局 PRNG |
| 覆盖层派生（文化/宗教/忠诚/战争/贸易/科技/饥荒） | 16–40 tick 或按需 | 只读聚合，不参与模拟 | 视口/整层刷新分离 | `03-worlds` 的“叠加层可观察位过滤”可借鉴 |

**内存估算**：`Field` 9 B/格 ≈ 9.4 MiB（1024²）；国/省/宗教/条约/王朝/议案均为 O(数十～数百) 对象，可忽略；编年史按 50 国 × 600 条 × 约 64 B ≈ 2 MiB；命名库（2 个 NameBase）< 100 KiB；每条 `Fact` 约 48–80 B，2000 具名 × 每人 50 条 ≈ 5–8 MiB（建议冷数据存 `LifeArchive` 压缩）。全部在 512 MiB 稳态预算内（`13-性能工程与基准.md:34-35`）。

**数值稳定性**：稳定度/合法性/关系用定点（i16/i32）并在写入时 clamp；人口/库存可 `f32` 但显示与断言用整数（草案 I1/I2）；概率用整数 `below(n)`；时间统一 `tick: u64`，派生 `年 = tick/400`；禁止把 `f32` 累计到阈值判定（参考 `25-fantasy-map-generator` 稳定度全浮点但仅评估，不累计）。

## 选型决策树 / 决策矩阵

### 决策树（按《新世界盒》阶段）

```text
Q1 是否需要“玩家点开任意个体看到其一生与归属”？
├─ 是（本作默认） → 具名名册为事实 + 派生聚合（草案 08 章，冲突 1 裁决）
│    ├─ 需要多政体并存/边疆份额？ → 否：整数距离桶场（P1）
│    │                              是：距离桶 + 边疆稀疏 prominence map（N3）
│    └─ 需要“各省/文化/宗教版图”？ → 仅做聚落→格只读覆盖层；省/宗教机构在聚落图上用预算 Dijkstra（P2、S2）
└─ 否（纯世界史快进/离线剧本/超大规模 2048² 压力档）
     → 只读摘要模拟器：格级聚合（03-worlds 闭式人口 + 02 能源矩阵思路）+ 回溯事件（C13/S7），产物灌回名册
```

### 决策矩阵（✓ 首选 / ⚠️ 可选或有限 / ✗ 不推荐）

| 技术 | 512² 原型 | 1024² 默认 | 2048² 压力 | 权威主机多人 | 说明 |
|---|---|---|---|---|---|
| 具名名册 + 派生聚合（草案） | ✓ | ✓ | ✓（上限 20k 具名） | ✓ | 唯一与“可点开查一生”一致的路线 |
| 每格 `CellGroup` 聚合代理（03-worlds） | ⚠️ 仅离线快进 | ✗ | ✗ | ✗ | 内存/容器成本高，无个体 |
| 离屏表 + Loaded/Simulated（16-veloren） | ✗ | ✗ | ⚠️ 仅无玩家近场 | ✗ | 本作无区块卸载，玩家可缩放任意处 |
| 整数距离桶场（草案 P1） | ✓ | ✓ | ✓ | ✓ | 9 B/格；局部重算；整数确定 |
| 预算 Dijkstra 单归属（FMG P2） | ⚠️ 覆盖层 | ✓（省/文化/宗教层） | ✓（按需） | ✓ | 全图重算贵，适合生成期/低频 |
| prominence 向量（03-worlds） | ⚠️ 稀疏 | ⚠️ 仅边疆稀疏 | ✗ 全量 | ⚠️ | 全量每格字典不可取 |
| 军事节点影响场（13-widelands） | ✗ | ✗ | ✗ | ✗ | 已被“占聚落改 civil”覆盖 |
| 静态线性稳定度（FMG） | ⚠️ 只读 UI | ✗ | ✗ | ✗ | 无反馈，无叛乱 |
| 惯性 + 连续管道（33-zhulu） | ✓ | ✓ | ✓ | ✓ | 定点 + 周期复核 |
| 9 态离散关系（FMG） | ⚠️ 仅显示 | ✗ | ✗ | ⚠️ | 用连续 i16 + 日志替代，9 态作标签 |
| append-only Fact + 分层编年史 | ✓ | ✓ | ✓ | ✓ | 需重要度与压缩 |
| 回溯历史（FMG） | ✓ 可选 | ✓ 开局 | ⚠️ 控量 | ✓ 生成期 | 与运行期同一 `Event` 结构 |
| 语义两步命名（FMG 壳） | ✓ | ✓ | ✓ | ✓ | 先 2 个 NameBase；不耗全局 PRNG |
| 程序化音系语言（03-worlds） | ⚠️ | ⚠️ 仅音系表 | ✗ | ⚠️ | 无音变/借词，投入产出低 |
| LLM 叙事/史官（28/29/33） | ⚠️ 离线 | ⚠️ 可选外挂 | ✗ 默认关 | ⚠️ | 只读事实、提案+模板兜底 |

## 避坑清单

1. **每格建聚合对象 / 每格字典**：`03-worlds` 80,000 个 `TerrainCell` + 数万 `CellGroup` 已让容器与内存“偏大但桌面可承受”（`reports/03-worlds/REPORT.md:533`）；搬到 1024²/2048² 就是灾难。规避：具名名册 + 派生聚合（C1）；距离场用扁平数组（P1）。
2. **议案例会不在到期时重算支持者/条件**：前作 479/480/720 实验证明“当步治好了病，720 步仍独立”（`草案:08-文明经济与政权.md:355`）；`27-neighborly` 的离婚概率 `(0.5+(1-romance))/2` 恒 ≥0.5 且无冷却互斥（`reports/27-neighborly/SUMMARY.md:29`）。规避：`review` 每 40 tick 剔除死亡/迁出/改籍支持者，重算条件，迟滞 45/25 + 宽限 3；事件到期二次校验（C10）。
3. **稳定度/合法性纯静态或纯随机**：FMG 稳定度无反馈、叛乱靠独立采样；`29-phos` 稳定危机 60% 概率 + 无政变。规避：惯性 + 连续管道 + 有证据的 `Plot`（C4、P3）。
4. **规则写了但没有写入入口 / 死配置**：`29-phos` 的 `at_war_with` 无写入入口（`reports/29-phos/REPORT.md:155`）；`33-zhulu-rebuild` 的 `Offices.json/UiLayout.json/Traits.json` 零引用（`reports/33-zhulu-rebuild/SUMMARY.md:241`）；`27-neighborly` `requirements=[]`（`reports/27-neighborly/SUMMARY.md:27`）；`02-gaia-maker` 自动瘟疫空函数（`reports/02-gaia-maker/SUMMARY.md:53`）。规避：每个字段有唯一写入口 + 端到端测试 + 加载期“未读字段/零引用”报告（C10）。
5. **条件写反/恒假/双 `get_or_init`**：`17-project-alice` `ai_campaign.cpp:91` 的 `min_str > self_str`（Q03 已核验）；`02-gaia-maker` `civ.rs:176-200` 的 `CHANGE_WEIGHT` 双重 `get_or_init` 与反向选表（Q05 已核验）；`27-neighborly` `remove_social_rule` 误调 `add_rule`、`delete_entity` 条件恒假（`reports/27-neighborly/SUMMARY.md:28`）。规避：每个条件分支有正/反/边界三用例（照 zhulu `Tests/` 与草案测试表）。
6. **随机源混入核心**：`07-keeperrl` 全局 `RandomGen` 以 `time(nullptr)` 播种且不入档（`reports/07-keeperrl/SUMMARY.md:25`）；`16-veloren` rtsim `NpcAi` 每轮 `ChaChaRng::from_seed(rand::rng().random())` 非确定（`reports/16-veloren/DEEP_DIVE_rtsim_worldsim_economy_SUMMARY.md:568`）；`02-gaia-maker` `Sim.rng` 不存档（`reports/02-gaia-maker/SUMMARY.md:32`）；`25-fantasy-map-generator` 全局 `Math.random = Alea(seed)`（`reports/25-fantasy-map-generator/SUMMARY.md:88`）。规避：只用 `stream(seed, SystemId, key, tick, salt)` 或入档 PRNG；写测试“同 seed 两次生成同名同事件序列”。
7. **继承/排序依赖遍历顺序**：草案 `succession` 用 `(支持数 desc, 人口 desc, SettlementId asc)` 且正/反序各跑（`草案:08-文明经济与政权.md:443`）；前作“迁都取列表首个同国城镇”选错城（`:276`）；`03-worlds` 的 prominence 并列受字典顺序影响（`reports/03-worlds/SUMMARY.md:46`）。规避：所有排序键以稳定 ID 收尾；禁止依赖哈希表/字典遍历序。
8. **改朝/换君不清理旧状态**：zhulu 注释记录“曾把‘被废’写给新君”“点进存档现任变第一任”“读更早年份后 `year-lastYear` 恒负导致天命永不结算”（`reports/33-zhulu-rebuild/REPORT.md:303-304,343`）。规避：`on_leader_change`/`on_dynasty_change` 建立清理清单（官席、政策主持、临时加成、史册 active 标记、计时年份），并为“读旧档后推进”写测试。
9. **历史/引用无重映射**：FMG 专门写 `remapStates/repair/relocateBattles/closeOngoing/validate`（`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:146-149`）；否则删并国家后出现“指向不存在国家的战争”。规避：C6 的四张重映射表（state/burg/culture/religion）+ `auto` 标记保护手写记录。
10. **战争/和约只有开始没有结束**：`29-phos` 战争永不启动；zhulu 修复“守方大胜 ≤−75 也结算”“白和硬上限 15 年”“赔款分期上限”（`reports/33-zhulu-rebuild/REPORT.md:331-334`）。规避：`War`/`Truce` 对象必有 `until` 或“到期强制结算”事件；给“攻方被反推”“双方无兵”“僵持”写边界测试。
11. **附庸链 / 宗主自身是附庸**：`33-zhulu-rebuild` `MakeVassal` 明确拒绝“宗主是附庸”或“附庸已有附庸”（`33-zhulu-rebuild:Scripts/Domain/VassalManager.cs:34-55`）；否则出现无限递归参战与朝贡。规避：附庸关系是 `Treaty(Vassalage)` 有向边，入边与出边互斥。
12. **文化传播 O(k²) / 每对无上限**：草案“每周期每对一次”若对全聚落成员做两两配对会爆炸。规避：按“同住房/同工单/同设施”小组或每周期抽 ≤64 对；`wb_headless bench --persons 2000` 断言年度/周期预算（P7、P11）。
13. **命名消耗全局 PRNG / 冲突处理不当**：FMG 自认仍有“文化/州生成吃环境 PRNG”残留（`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:115`）；`33-zhulu-rebuild` 用 FNV 稳定映射避开 Unity 全局随机（`reports/33-zhulu-rebuild/SUMMARY.md:229`）。规避：所有命名用独立 `NAMING` 流；`accept` 盐值重抽 0/1/2 后换义重抽，最后编号；`MIN_NAME` 与连写规则防怪词。
14. **靠地名/姓名字符串做核心引用**：`34-worldbox-multiplayer` 指出 `string.GetHashCode()` 不能当稳定指纹（`reports/34-worldbox-multiplayer/SUMMARY.md:26`）；`33-zhulu` 曾因名字匹配补丁潜伏一年（`SUMMARY.md:222`）。规避：对象引用一律 `PersonId/RealmId/SettlementId/FactId`；名字只是显示与渲染。
15. **不变量靠 UI/文档约定而非机器守卫**：草案 I1–I10 全部配 `#[test]`；`33-zhulu` 的 `ModifierPipelineEquivalenceTests`/`SchemaV5Tests`/`PatchRegistryTests`（`SUMMARY.md:218`）；反例：`07-keeperrl` `check_serial.sh` 只比字段名集合（`reports/07-keeperrl/SUMMARY.md:26`）。规避：每个不变量一个测试；快照分区数与期望值一致（zhulu 23 vs 25 的告警，`33-zhulu-rebuild:Scripts/Core/ZhuluCompatibilityReport.cs:38-46`）。
16. **“双份实现/双份配置”漂移**：`30-worldbox-llm` 双端 sanitizer 漂移（`reports/30-worldbox-llm/SUMMARY.md:26`）；`29-phos` 前后端关系阈值各一套（`reports/29-phos/SUMMARY.md:28`）；FMG 文档税率/宗教/发展度与代码漂移（`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_SUMMARY.md:10`）。规避：单一常量源 + 代码生成到 prompt/UI；文档以代码为准并标版本。

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

> 与 08 章草案的“实施顺序 1–12 步、第 6 步前不写政权、第 10 步前不写战争”保持兼容。下表只写本专题新增或需补强的动作；“工作量”以 1 名熟悉 Rust 的开发者估算，含测试不含调参。

### Must（不做就会在“可追溯/可维护/可回归”上翻车）

| # | 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|---|
| M1 | 政权闭环六测试先行 | 在 `wb_sim/tests/realm.rs` 先落 6 个测试（三国十聚落、末城失守、继承稳定、停战、议案撤销、幸存者去向），再写实现 | `草案:08-文明经济与政权.md:539-546`；`33-zhulu-rebuild` 纯函数 + `Tests/TestRunner.cs` 风格（`reports/33-zhulu-rebuild/SUMMARY.md:230`） | 0.5–1 人周；风险：测试 fixture 构造复杂 → 先做 `wb_headless` 场景脚本 |
| M2 | `chronicle` 事实流 + `EventId` + 索引 | `FactKind` 枚举（16 类起步）、append-only `Vec<Fact>`、按 realm/person/settlement 的倒排索引、`parent_event/cause`、自愈 `repair()`；写档分区 | `27-neighborly:src/neighborly/life_event.py:320-331`；`33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:9-31`；`36-df-structures:df.history_event.xml:153-292`；`36-df-structures:df.history_collection.xml:28-40` | 1–2 人周；风险：事实爆炸 → 重要度分级 + 软上限 600 + 压缩（P9） |
| M3 | `naming` 最小语义命名器 | `Meaning` + `NameBase`（lexicon + join_rules）+ 严格度阶梯 + 盐值重抽 + 编号兜底；2 个 NameBase（音节型/中文模板型）；独立 `NAMING` 流 | `25-fantasy-map-generator:src/model/society/names/meanings.ts:163-196`、`toponyms-generator.ts:717-725`；`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:7-137` | 1 人周；风险：内容量 → 先 15–25 概念、每文化 100 词 |
| M4 | 年度/周期结算分帧与错峰 | 40/120/400 tick 调度表；`RealmId` 级年度任务入队、每帧预算 + 国数上限（借 zhulu 4 ms/8 国）；幂等/同 key 合并；`ScheduledEvent` 到期复验 | `reports/33-zhulu-rebuild/REPORT.md:141-155`；`04-songs-of-foss:sote/game/entities/world.lua:137-148`；`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-120` | 0.5 人周；风险：漏结算/重复结算 → 入队合并测试 + 年历回放测试 |
| M5 | 确定性排序与稳定 ID 规则 | 所有 `sort_by_key` 以稳定 ID 收尾；禁止字典遍历序进入决策；对外关系键 `(min,max)`；`stream()` 键统一 `(seed, SystemId, key, tick, salt)` | `草案:08-文明经济与政权.md:263-276,423-443`；`03-worlds` 局部哈希 RNG（`reports/03-worlds/REPORT.md:515-529`）；`33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-40` | 0.5 人周；风险：重构时改随机键导致历史漂移 → 黄金回放测试锁定 |

### Should（显著提升文明层“可信感与密度”）

| # | 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|---|
| S1 | 省份层（Realm→Province→Settlement） | `Province` 只存引用集合；省界由 `settlement_owner` + `Province.settlements` 派生；在“聚落图”上用预算 Dijkstra 划分；省形态自增强 +10；省名走命名器 | `25-fantasy-map-generator` 省生成与自增强（`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names.md:185-218`）；`w01-gleba-itch` 河流/流域作 region（`reports/w01-gleba-itch/SUMMARY.md:14`） | 1–2 人周；风险：省界与 `settlement_owner` 不一致 → 以聚落归属为唯一事实，省只做分组 |
| S2 | 宗教机构化（可选模块） | `Religion{kind, parent, expansion, doctrine_tags}`；聚落信仰众数；传教/改宗只由议案/使节/交付回执触发；异端在“信仰边界聚落”生成；扩张在聚落图/路线图上计算 | `25-fantasy-map-generator:src/model/society/religions-generator.ts:1071-1080,1215-1222`；`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names.md:358-413` | 2 人周；风险：教派分裂爆发式增长 → 每国宗教上限 + 异端概率 + 冷却 |
| S3 | 附庸/朝贡/停战/NAP 条约扩展 | `Treaty{kind, until, terms}`；附庸有向边、防链式、随宗主参战；朝贡 `max(1,min(pop/2, 岁入×25%))`；停战/NAP 5 年；宣战前检查条约 | `33-zhulu-rebuild:Scripts/Domain/VassalManager.cs:34-55,131-149`；`reports/33-zhulu-rebuild/REPORT.md:337-338`；`25-fantasy-map-generator:src/model/political/states-generator.ts:733-736` | 1 人周；风险：条约到期/宗主灭亡/附庸独立的事件链漏项 → 状态机 + 到期 `ScheduledEvent` |
| S4 | 王朝与继承法、无嗣危机 | `Dynasty{founder, rulers, ended}`；改朝清理清单；继承法四选一；无嗣三结局（寡头/崩解/虚悬）与确定性骰；旧王族归档 | `reports/33-zhulu-rebuild/REPORT.md:340-344`；`33-zhulu-rebuild:Scripts/Domain/NoHeirResolver.cs:61-75`；`33-zhulu-rebuild:Scripts/Domain/DynastyObserver.cs:90-104` | 1–2 人周；风险：改朝清理不全会遗留旧政策/旧官席 → 写“改朝后不变量”测试 |
| S5 | 合法性/“天命式”可选模板 | 独立模块 `legitimacy.rs`，目标值项、惯性 `0.90/0.10`、六档、稳定加成、失命条件、受命门槛；默认关闭，作为剧本/Mod 开关 | `33-zhulu-rebuild:Scripts/Domain/OrthodoxMandateManager.cs:226-346,330-335`；`reports/33-zhulu-rebuild/REPORT.md:294-308` | 1.5 人周；风险：与通用稳定度功能重叠 → 只做“加成/事件/档位”，不重复做源项 |
| S6 | 战争分数与和约规则 | 纯函数 `war_score`、`white_peace_prob`、求和意愿 70/60、硬上限 15 年、赔款分期；`War.Truce` 到期与强制结算 | `33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11-71`；`reports/33-zhulu-rebuild/REPORT.md:331-334` | 0.5–1 人周；风险：与 08 章 §8 的撤离/占领/停战条件重复 → 统一以 `WarScore` 为唯一求和入口 |
| S7 | 开局回溯历史（可选） | 生成期回溯 200–500 年的战争/同盟/附庸/领袖更替/灾荒，写 `Fact{source=Genesis}`，与运行期同一结构；按 `seed:history:salt` 独立随机流 | `reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:153-189`；`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names.md:167` | 1–2 人周；风险：回溯事件与当前国界/继承不一致 → 以最终国界/领袖反向采样并校验引用 |
| S8 | 格级覆盖层派生 | 由聚落成员众数派生文化/信仰/科技覆盖层；只在 `Overlay` 刷新（16–40 tick 或按需），不入模拟 | `03-worlds` 脏格 + 可观察位过滤（`reports/03-worlds/SUMMARY.md:22`）；`11-porcupine-fork` 覆盖层节流烘焙（`reports/11-porcupine-fork/SUMMARY.md:25`） | 0.5 人周；风险：覆盖层与聚落归属不一致 → 以 `settlement_owner` 与聚落众数为准，冲突时显示“未组织” |

### Nice（锦上添花/有明确边界）

| # | 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|---|
| N1 | 语义级联改名/归化重拼 | 被征服聚落按征服者 NameBase 重拼（简化 beam 5 候选）；`Meaning.owner/after` 保留原义；历史事件记录旧名 | `reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:91-98,57-72` | 1 人周；风险：改名扰动确定性 → 局部流 + 盐值 |
| N2 | 史官/LLM 叙事外挂 | 异步队列 + 主线程落库 + 401/403 熔断 + 候选集约束 + 本地模板兜底；输出必须带 `event_id`；评语进快照 | `reports/33-zhulu-rebuild/SUMMARY.md:227`；`reports/28-cultivation-world-sim/SUMMARY.md:13`；`reports/29-phos/SUMMARY.md:11-13` | 2 人周；风险：模型漂移/成本 → 网关限流与缓存；参考 C14 |
| N3 | 边疆稀疏 prominence | 只对 `border_len` 热点格存 `SmallVec<(RealmId,u8)>`（≤4 项），表达“声索而非控制”；不参与 Dijkstra 归属 | `03-worlds:Assets/Scripts/WorldEngine/Polities/PolityProminence.cs:12-31`；`reports/03-worlds/REPORT.md:412-435` | 1–2 人周；风险：与 `owner` 语义冲突 → 只读显示/外交摩擦输入 |
| N4 | 事件集合/战役编组（22 章） | `EventCollection`（战争/战役/演出）与攻守双方平行向量；Story Sifting 的事件模式 DSL + 重要性评分 + 模板/LLM 叙事 | `36-df-structures:df.history_collection.xml:28-40`；`reports/36-df-structures/REPORT.md:262-264`；`reports/27-neighborly/SUMMARY.md:13`；`reports/37-procgen-links/SUMMARY.md:37` | 2–4 人周；风险：全空白领域 → 先做 3 个模式（复仇/崛起/背叛）验证 |
| N5 | 大图/远区 LOD 迁移 | 仅当 2048² 压力档：非玩家关注区把名册条目降为 SoA 摘要、事件只留重要级；升级/降级用 `PersonId` 与版本号协议 | `16-veloren` Loaded/Simulated；`18-cataclysm-dda` horde proxy；`36-df-structures` unit_chunk/entity_population | 2–3 人周；风险：降级丢状态 → 先定义“可丢弃字段”白名单 |

### 《新世界盒》文明政治模型推荐摘要（给 08/22 章作者的落地清单）

1. **事实层（唯一写入点）**：`Person`（已有 06 章）、`Settlement`、`Realm`、`Army`、`Battle`、`Motion`、`Plot`、`Treaty`、`War`、`Province`、`Religion`、`Dynasty`、`NameBase/Meaning`、`Fact`。所有派生量只经 `recompute`/`panel` 读取。
2. **空间层**：`Chunk.owner: RealmId`（实际控制）+ `Field.settlement_owner: SettlementId`（行政边界）+ `Field.dist: u8`（P1）；省/文化/宗教只做聚落图/覆盖层，不新增每格全量字段。
3. **时间层**：10 tick/s 固定步；40/120/400 tick 周期；`ScheduledEvent` 到期复验；年度任务按 `RealmId` 入队分帧。
4. **关系层**：`opinions: i16` + `OpinionDelta` 日志 + `Treaty`；显示档由数值+条约映射；个体 `Sentiment` 单独。
5. **意义层**：`Fact` 流 → 编年史（永久/重要/琐事，25 年桶、软上限 600、亡国归档）→ 观察者投影 → 22 章 Story Sifting / 模板 / 可选 LLM。
6. **命名层**：`Meaning` + `NameBase` 可插拔；独立 `NAMING` 流；盐值重抽 + 编号兜底；中文/音节两库先行。
7. **验证层**：不变量 I1–I10 + 6 个政权测试 + `opinion_is_explainable` + `succession_is_stable` + 黄金回放（固定种子 2000/20000 tick 两次同哈希）。

## 证据锚点汇总

> “核验”列：**源码回读** = 已在 `repos/<id>/` 读取对应行；**REPORT/DEEP_DIVE** = 该锚点来自已精读的 `reports/<id>/REPORT.md` 或 `DEEP_DIVE_*.md` 的原文行号，未另行打开源码；**草案** = 直接读取蓝图草案。共 104 条。

| # | 锚点 `project_id:path:line` | 符号/内容 | 核验 |
|---|---|---|---|
| 1 | `03-worlds:Assets/Scripts/WorldEngine/Polities/PolityProminence.cs:12-31` | `PolityProminence.Value/FactionCoreDistance/PolityCoreDistance` | 源码回读 |
| 2 | `03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2393-2476` | `PopulationAfterTime` 闭式增长 | 源码回读（2393 起） |
| 3 | `03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265-2391` | `CalculateNextUpdateDate` 自适应跨度 | 源码回读（2265 起） |
| 4 | `03-worlds:Assets/Scripts/WorldEngine/Polities/Polity.cs:1347-1396` | `GroupUpdateEffects` prominence 目标值公式 | 源码回读（1347 起） |
| 5 | `03-worlds:Assets/Scripts/WorldEngine/Polities/Tribe.cs:83-140` | `FindGroupsToTransfer` BFS | 源码回读（83 起） |
| 6 | `03-worlds:Assets/Scripts/WorldEngine/Cultures/PolityCulture.cs:42-84` | `GenerateNewLanguage` | 源码回读（42 起） |
| 7 | `03-worlds:Assets/Scripts/WorldEngine/Cultures/CellCulture.cs:493-509` | `PostUpdateProminenceCulturalProperties` 语言整格替换 | 源码回读 |
| 8 | `03-worlds:Assets/Scripts/WorldEngine/Cultures/CellCulture.cs:273-316` | `UnmergeCulture` 不可撤销知识/发现 | 源码回读 |
| 9 | `03-worlds:Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecision.cs:191-294` | `AutoEvaluate` 加权随机 | 源码回读（191 起） |
| 10 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:1347-1496` | `EvaluateEventsToHappen` 事件循环 | 源码回读（1347 起） |
| 11 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:2272-2285` | 瞬态 toast、不入档 | REPORT 回读 |
| 12 | `03-worlds:Assets/Scripts/WorldEngine/Territory.cs:166-268` | `SetCellToAdd` 领土增量维护 | 源码回读（166 起） |
| 13 | `03-worlds:Assets/Scripts/WorldEngine/Polities/PolityProminenceCluster.cs:73-88` | `RunCensus` 行政成本赋值覆盖 | 源码回读 |
| 14 | `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-991` | 位置+日期+偏移哈希局部 RNG | REPORT 回读 |
| 15 | `03-worlds:Assets/Scripts/WorldEngine/Polities/Tribe.cs:10-24` | `MinPopulationForTribeCore=500`、`MinSocialOrganizationValue=6` | REPORT 回读 |
| 16 | `25-fantasy-map-generator:src/model/political/states-generator.ts:456-522` | `expandStates` 预算扩张 | 源码回读 |
| 17 | `25-fantasy-map-generator:src/model/political/states-generator.ts:495-505` | `cultureCost/populationCost/cellCost/totalCost` | 源码回读 |
| 18 | `25-fantasy-map-generator:src/model/political/states-generator.ts:733-736` | 附庸判定 | 源码回读 |
| 19 | `25-fantasy-map-generator:src/model/society/cultures-generator.ts:1870-1947` | `expand` 文化预算 | 源码回读（1870 起） |
| 20 | `25-fantasy-map-generator:src/model/society/religions-generator.ts:1071-1125` | 宗教预算与扩张 | 源码回读（1071 起） |
| 21 | `25-fantasy-map-generator:src/model/society/religions-generator.ts:1215-1222` | `getPassageCost` | 源码回读 |
| 22 | `25-fantasy-map-generator:src/model/political/stability.ts:23-34` | 稳定度常量（线性 9 项） | 源码回读 |
| 23 | `25-fantasy-map-generator:src/model/society/names/meanings.ts:163-196` | `Composition.compose` | 源码回读 |
| 24 | `25-fantasy-map-generator:src/model/society/names/toponyms-generator.ts:717-725` | `accept` 盐值重抽 | 源码回读 |
| 25 | `25-fantasy-map-generator:src/model/story/events.ts:248-258` | `Events.add` 单写入 | 源码回读 |
| 26 | `25-fantasy-map-generator:src/data/diplomacy.ts:13-70` | 9 态 `RELATIONS` | 源码回读（13-30） |
| 27 | `25-fantasy-map-generator:src/model/political/states-generator.ts:844-874` | `defineTariffs` 关税表 | DEEP_DIVE |
| 28 | `25-fantasy-map-generator:src/model/political/states-generator.ts:877-1023` | `defineStateForms` 政体权重 | DEEP_DIVE |
| 29 | `25-fantasy-map-generator:src/model/society/religions-generator.ts:952-990` | `generateHeresies` 边界异端 | DEEP_DIVE |
| 30 | `25-fantasy-map-generator:src/model/story/events.ts:292-324,355-385` | `remapStates/repair` | DEEP_DIVE |
| 31 | `25-fantasy-map-generator:src/model/political/provinces-generator.ts:159-160` | 省形态权重自增强 +10 | DEEP_DIVE |
| 32 | `17-project-alice:src/gamestate/dcon_generated.txt:6207-6290` | `pop` 字段（意识/好战/识字量化） | REPORT 回读 |
| 33 | `17-project-alice:src/ai/ai_campaign.cpp:83-104` | `ai_rival` 条件 `min_str > self_str` | 源码回读 |
| 34 | `17-project-alice:src/ai/ai_influence.cpp:9-156` | `update_influence_priorities` | 源码回读（9-30） |
| 35 | `17-project-alice:src/ai/ai_alliances.cpp:56-83` | `form_alliances` | 源码回读（56-75） |
| 36 | `17-project-alice:src/culture/politics.cpp:480-495` | `pop_vote_weight` 投票权重 | 源码回读 |
| 37 | `17-project-alice:src/culture/rebels.cpp:1032-1045` | `rebel_risings_check` | 源码回读 |
| 38 | `17-project-alice:src/nations/nations.cpp:2504-2520` | `update_influence` | 源码回读 |
| 39 | `33-zhulu-rebuild:Scripts/Domain/OrthodoxMandateManager.cs:226-346` | `CalcMandateValue` | 源码回读（226-240） |
| 40 | `33-zhulu-rebuild:Scripts/Domain/OrthodoxMandateManager.cs:330-335` | 天命惯性 0.90/0.10 与保护期下限 | 源码回读 |
| 41 | `33-zhulu-rebuild:Scripts/Domain/StabilityManager.cs:163-172` | 稳定度惯性 + 连续管道 | 源码回读 |
| 42 | `33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11-71` | 战争分数/白和 | 源码回读 |
| 43 | `33-zhulu-rebuild:Scripts/Domain/NoHeirResolver.cs:61-75` | 无嗣三结局权重 | 源码回读 |
| 44 | `33-zhulu-rebuild:Scripts/Domain/KingdomCivilizationService.cs:98-128` | ≥60% 样本迟滞防体制振荡 | 源码回读（98-112） |
| 45 | `33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-40` | FNV-1a 确定性骰 | 源码回读 |
| 46 | `33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:9-31,176-214` | 16 类史册事件 + 分层压缩 | 源码回读 |
| 47 | `33-zhulu-rebuild:Scripts/Domain/VassalManager.cs:34-55,131-149` | 防链式附庸 + 随宗主参战 | 源码回读 |
| 48 | `33-zhulu-rebuild:Scripts/Domain/DynastyObserver.cs:90-104` | 改朝清理入口 | 源码回读 |
| 49 | `33-zhulu-rebuild:Scripts/Core/ZhuluCompatibilityReport.cs:38-46` | 快照注册自检期望 23 | 源码回读 |
| 50 | `33-zhulu-rebuild:Scripts/Domain/PolicyManager.cs:1114-1359` | 国策颁布门槛/放缩/替换 | REPORT 回读 |
| 51 | `33-zhulu-rebuild:Scripts/Domain/ZhuluWarService.cs:958-1129` | 战争结算与赔款分期 | REPORT 回读 |
| 52 | `01-ashfolk:src/simulation/society/work-planner.ts:38` | `WORK_OPTIONS` 权重工作选择 | 源码回读 |
| 53 | `01-ashfolk:src/simulation/society/rivalry/relations.ts:20-45,59-73,105-116` | `Relation`/立场滞回/指数回归 | 源码回读 |
| 54 | `01-ashfolk:src/simulation/society/settlement.ts:179-245` | 分家（40% 成员、携带比例） | REPORT 回读 |
| 55 | `01-ashfolk:src/simulation/society/tribe-life.ts:17-21,67-96` | 知识产出与发现 | REPORT 回读 |
| 56 | `01-ashfolk:src/simulation/society/rivalry/raid-campaigns.ts:273-299` | 袭击紧迫度与概率 | REPORT 回读 |
| 57 | `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-120` | `SIMULATED_TICK_SKIP=10` 错峰 | 源码回读 |
| 58 | `16-veloren:rtsim/src/lib.rs:162-172` | `RtState` 三张表 | 源码回读 |
| 59 | `16-veloren:world/src/civ/mod.rs:34-42` | `initial_civ_count`（默认 48 文明） | 源码回读 |
| 60 | `16-veloren:rtsim/src/data/sentiment.rs:99-201` | `Sentiment` i8 八档阈值/衰减 | DEEP_DIVE |
| 61 | `16-veloren:rtsim/src/rule/report.rs:19-74` | `Report` 半径 32/24 传播 | DEEP_DIVE |
| 62 | `16-veloren:rtsim/src/rule/architect.rs:27-32` | 补员延迟 `MIN_SPAWN_DELAY=86400s` | REPORT 回读 |
| 63 | `13-widelands:src/logic/player.h:222-238` | `MilitaryInfluence` 影响场 | 源码回读 |
| 64 | `13-widelands:src/commands/cmd_queue.h:28-46` | 65536 桶时间轮命令队列 | REPORT/SUMMARY |
| 65 | `27-neighborly:src/neighborly/life_event.py:288-318` | `get_probability` 带否决算术平均 | 源码回读 |
| 66 | `27-neighborly:src/neighborly/systems.py:782-835` | `LifeEventSystem` 阈值 0.5 加权抽签 | 源码回读（782-835） |
| 67 | `27-neighborly:src/neighborly/life_event.py:320-331` | `dispatch` 历史优先 | 源码回读 |
| 68 | `27-neighborly:src/neighborly/plugins/default_events.py:408-417` | 离婚概率恒 ≥0.5（缺冷却） | REPORT 回读 |
| 69 | `02-gaia-maker:src/planet/civ.rs:170-200` | `CHANGE_WEIGHT` 双 `get_or_init` + 反向选表 | 源码回读 |
| 70 | `02-gaia-maker:src/planet/war.rs:8-30` | `cause_war_random` | 源码回读 |
| 71 | `02-gaia-maker:src/planet/war.rs:490-512` | 定居点强度/战斗公式 | REPORT 回读 |
| 72 | `02-gaia-maker:src/planet/civ.rs:205-225` | `spread_settlement` 扩张概率 | 源码回读 |
| 73 | `02-gaia-maker:src/planet/civ_energy.rs:114-303` | `process_settlement_energy` 能源分配 | 源码回读（114 起） |
| 74 | `04-songs-of-foss:sote/game/entities/world.lua:137-148` | 省份月结经度槽 | 源码回读 |
| 75 | `04-songs-of-foss:sote/game/world-gen/spawn-tribes.lua:21-35` | `make_new_realm` 初始王国 | 源码回读 |
| 76 | `12-mindustry:core/src/mindustry/game/Universe.java:151-175` | `runTurn` 星球战役回合 | 源码回读 |
| 77 | `28-cultivation-world-sim:src/classes/event_storage.py:91-150` | SQLite 事件/观察者四表 | REPORT 回读 |
| 78 | `28-cultivation-world-sim:src/classes/event_renderer.py:10-42` | 观察者视角重写 | REPORT 回读 |
| 79 | `29-phos:backend/app/services/game_engine.py:825-1067` | 渐进战争/同盟参战 | 源码回读（825-845） |
| 80 | `29-phos:backend/app/services/game_engine.py:580-639,745-771` | 外交效果/延迟后果 | REPORT 回读 |
| 81 | `07-keeperrl:village_behaviour.cpp:243-256` | `getAttackProbability` 取 max | 源码回读 |
| 82 | `07-keeperrl:game.cpp:901-923` | `considerAllianceAttack` | DEEP_DIVE |
| 83 | `09-goblin-camp:Source/Mechanism/Faction.cpp:203-220` | 阵营 goal 状态机 | 源码回读 |
| 84 | `36-df-structures:df.history_event.xml:153-292` | `history_event` 基类与虚拟方法 | 源码回读 |
| 85 | `36-df-structures:df.history_collection.xml:28-40` | 事件集合（含嵌套 collections） | 源码回读 |
| 86 | `36-df-structures:df.region.xml:449-466` | `entity_population` 四平行向量 | 源码回读 |
| 87 | `36-df-structures:df.army.xml:30-40` | `army_nemesisst` 轻量军队成员 | 源码回读 |
| 88 | `36-df-structures:df.history.xml:233-312` | `world_history` 分类索引 | REPORT 回读 |
| 89 | `32-worldbox-mcp:docs/game-api-notes.md:15-183` | WorldBox `Kingdom/City/MapStats/Config` 对象模型 | 源码回读（119-145）；其余 REPORT/手册 |
| 90 | `32-worldbox-mcp:docs/game-api-notes.md:255-264` | 有效暂停三条件或 | 手册/REPORT |
| 91 | `34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:395-439` | 王国/城市/文化/宗教/家庭/军队管理器钩子 | 手册 |
| 92 | `34-worldbox-multiplayer:docs/ARCHITECTURE.md:23-32` | 权威主机镜像拓扑 | REPORT 回读 |
| 93 | `w06-modloader-wiki:web_refs/w06-modloader-wiki/Mod进阶教程2-监听与处理.md:22-28` | CityCreate/ClanCreate/CultureCreate/KingdomSetup/WarStart/WarEnd 监听 | REPORT 回读 |
| 94 | `w03-keeperrl-wiki:Quick_Start_Walkthrough.md:390-404` | 俘虏—转化—逃逸闭环 | SUMMARY/REPORT |
| 95 | `w03-keeperrl-wiki:Modding/Modding_Old/Modding_Immigration.md:53-120` | 移民多条件加权吸引 | SUMMARY/REPORT |
| 96 | `w01-gleba-itch:web_refs/w01-gleba-itch/page-11.txt:76-78` | 河流/流域独立 region 作省界基础 | SUMMARY |
| 97 | `18-cataclysm-dda:src/horde_entity.h:18-45` | 离屏代理字段 | REPORT/SUMMARY |
| 98 | `w04-widelands-site:web_refs/w04-widelands-site/page-24.txt:239,283-292` | 军事建筑驻军 ≥1 才占地 | SUMMARY/REPORT |
| 99 | `草案:08-文明经济与政权.md:23-50` | `Settlement/derived/panel` 与不变量 I1–I10 | 草案回读 |
| 100 | `草案:08-文明经济与政权.md:168-198` | 文化四路径与 `trade_diffusion` | 草案回读 |
| 101 | `草案:08-文明经济与政权.md:200-291` | 政权成立六条件/忠诚/密谋/继承/外交/条约 | 草案回读 |
| 102 | `草案:08-文明经济与政权.md:292-356` | 议案迟滞与宽限 | 草案回读 |
| 103 | `草案:08-文明经济与政权.md:357-481` | 战争/灭亡归档/幸存者去向 | 草案回读 |
| 104 | `草案:08-文明经济与政权.md:483-523` | 疆域 181 桶 Dijkstra 与四图层 | 草案回读 |

## 覆盖缺口与置信度

**已充分覆盖（源码回读/REPORT 精读）**：`03-worlds`（prominence、人口闭式、文化/语言、决策/事件、领地）、`25-fantasy-map-generator`（预算扩张、政体/外交/稳定度、宗教、命名、事件、省份）、`33-zhulu-rebuild`（天命、稳定度、中央权力、战争分数/和约、继承/无嗣/改朝、编年史、附庸、国策、政治管道）、`17-project-alice`（POP 字段、选举/投票权重、叛乱、影响力、同盟、宿敌缺陷）、`01-ashfolk`（关系书、世仇/袭击、分家、科技/时代、知识）、`16-veloren`（文明/阵营生成、Report/Sentiment、Architect、错峰）、`13-widelands`（军事影响场、时间轮、经济）、`27-neighborly`（人生事件公式、历史优先、关系）、`02-gaia-maker`（定居点、战争、能源、扩张）、`04-songs-of-foss`（省份月结错峰、王国生成）、`29-phos`（战争/外交/延迟后果/稳定危机）、`36-df-structures`（历史事件、集合、人口直方图、军队代理）、`07-keeperrl`/`w03`（村庄触发器、联盟总攻、俘虏闭环、移民）、`12-mindustry`（战役回合）、`28-cultivation-world-sim`（事件/观察者/宗门）。

**仅从 SUMMARY/REPORT 片段引用、未逐行回读源码的锚点**：`03-worlds:TerrainCell.cs:960-991`、`Tribe.cs:10-24`、`25-fantasy-map-generator:states-generator.ts:844-874/877-1023`、`religions-generator.ts:952-990`、`events.ts:292-324/355-385`、`provinces-generator.ts:159-160`、`17-project-alice:dcon_generated.txt:6207-6290`、`33-zhulu-rebuild:PolicyManager.cs:1114-1359`/`ZhuluWarService.cs:958-1129`、`01-ashfolk:settlement.ts:179-245`/`tribe-life.ts:17-21,67-96`/`raid-campaigns.ts:273-299`、`16-veloren:sentiment.rs:99-201`/`report.rs:19-74`/`architect.rs:27-32`、`13-widelands:cmd_queue.h:28-46`、`27-neighborly:default_events.py:408-417`、`02-gaia-maker:war.rs:490-512`、`28:event_storage.py:91-150`/`event_renderer.py:10-42`、`29:game_engine.py:580-639,745-771`、`07:game.cpp:901-923`、`36:df.history.xml:233-312`、`32/34` 对 WorldBox 内部的描述、`w03/w01/w04/w06` 的 wiki 页。这些只作旁证，不作裁决依据；核心机制均有源码回读或草案锚点。

**未充分覆盖/需后续核验**：
- `32-worldbox-mcp` 与 `34-worldbox-multiplayer` 是第三方反射/补丁观测，WorldBox 真实的“文化/宗教/村庄/氏族/外交/战争/经济”规则不可见（`reports/32-worldbox-mcp/SUMMARY.md:49`），本报告只借其“对象面”与“事件面”，**未**声称其规则细节；需要真机/反编译核验。
- `17-project-alice` 的政治/改革/上议院/选举/叛乱只回读了投票权重、选举入口、叛乱检查、影响力与同盟片段，未逐行核验 `politics.cpp:526-700,766-990`、`rebels.cpp` 的组织度/起义/叛离阈值；`ai_campaign.cpp:91` 的运行时后果未实测。
- `33-zhulu-rebuild` 纯静态、未运行；快照注册 23 vs 25 需运行确认；天命/稳定度数值为作者自述与注释，未做平衡验证。
- `25-fantasy-map-generator` 战斗/经济/税率/宗教细节依 DEEP_DIVE 与官方文档，未运行测试；`getDiversity` 默认遍历全格、`gaussian` 参数等为源码/报告结论。
- `16-veloren` 的文明/势力目前“尚无成体系宣战/结盟/领土规则”（`reports/16-veloren/REPORT.md:255`），只可借 LOD/错峰/流言情绪，不可借外交战争。
- `03-worlds` 的“1000 年/秒”、`SaveLoadTest`、内存与帧率均未实测（Q01）；其 `PolityProminenceCluster` 行政成本覆盖、`Merge/Unmerge` 不守恒为静态推断。
- `28-cultivation-world-sim`、`29-phos`、`30-worldbox-llm` 为 LLM 驱动原型，无确定性种子/回放（28）或规则不可达（29）/无持久化（30），只借模式不借实现。
- **覆盖薄弱**：省份/行政区在 43 份材料中只有 FMG 一处系统实现；附庸/朝贡只有 zhulu（WorldBox 原版）与 FMG（生成期采样）；`Story Sifting` 零实现；宗教机构（教会组织、教义、圣战）在可行项目里只有 FMG 的生成期模型与 zhulu 的“礼治/祭祀”近似，本报告的宗教设计（S2）属 **[综合推断/建议]**，须原型验证；`Pure` 的“语义命名 + 中文模板”组合无现成项目。
- **本专题未另行阅读**各项目的 `READING_LOG.md`/`ESSENCE.md`/`APPENDIX.md`（除 SUMMARY 中引用外），所有锚点以 `REPORT.md`/`DEEP_DIVE_*.md`/`SUMMARY.md` 与 `repos/` 回读为准。

**置信度**：整体 **高**（跨项目共识有 ≥3 个独立项目锚点；裁决与 08 章草案锁定约束一致）；宗教/省份/王朝扩展为 **中**（“综合推断 + 单项目证据”）；WorldBox 内部规则为 **中低**（第三方观测）；性能预算数字为 **中**（基于 13 章目标与算术估算，未用 `wb_headless bench` 实测；正式实施前必须实测 M4）。

## 详实附录索引

- **本专题 Agent Note**：[`notes/implemented/architecture/2026-12-17-theme-08-civilization-politics.md`](notes/implemented/architecture/2026-12-17-theme-08-civilization-politics.md)（Status: implemented；Problem / Decision / Alternatives considered（4 组对手）/ Consequences；已通过 `verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts`）。
- **本专题证据锚点与伪代码小节**：`## 证据锚点汇总`（104 条，核验列区分“源码回读/REPORT/DEEP_DIVE/草案”）；`## 算法与数据结构速查`（P1 疆域整数桶 Dijkstra、P2 预算扩张内核、P3 稳定度惯性+管道、P4 外交日志/条约+关税表、P5 战争轮次/和约、P6 继承与无嗣、P7 文化传播、P8 命名两步法、P9 编年史压缩、P10 增量数据模型、P11 性能预算表）。
- **深读材料（已回读片段/全文）**：
  - `reports/03-worlds/REPORT.md`（§4 实体/AI/任务、§5 宏观系统、§6 数据模型、§12 避坑）、`reports/03-worlds/SUMMARY.md`
  - `reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names.md`（§1–§4）、`DEEP_DIVE_politics_culture_names_part2.md`（§5–§9）、`DEEP_DIVE_politics_culture_names_SUMMARY.md`、`reports/25-fantasy-map-generator/SUMMARY.md`
  - `reports/17-project-alice/REPORT.md`（§5.3–5.6、§16.5–16.6）、`DEEP_DIVE_pop_economy_threads_SUMMARY.md`、`reports/17-project-alice/SUMMARY.md`
  - `reports/33-zhulu-rebuild/REPORT.md`（§5 宏观系统）、`reports/33-zhulu-rebuild/SUMMARY.md`
  - `reports/32-worldbox-mcp/SUMMARY.md` 与 `DEEP_DIVE_worldbox_internals_handbook_SUMMARY.md`
  - `reports/16-veloren/REPORT.md`（§5.3）、`DEEP_DIVE_rtsim_worldsim_economy_SUMMARY.md`、`reports/16-veloren/SUMMARY.md`
  - `reports/13-widelands/REPORT.md`（§4.4 军事）、`DEEP_DIVE_economy_lua_network_SUMMARY.md`、`reports/13-widelands/SUMMARY.md`
  - `reports/01-ashfolk/REPORT.md`（§3/§4.5–4.6/§5 宏观）、`reports/01-ashfolk/SUMMARY.md`
  - `reports/27-neighborly/SUMMARY.md`、`reports/07-keeperrl/SUMMARY.md`、`reports/w03-keeperrl-wiki/SUMMARY.md`
  - `reports/02-gaia-maker/SUMMARY.md` 与 `REPORT.md`（§4.3 文明/§5 战争）、`reports/04-songs-of-foss/REPORT.md`（§2/§4）、`reports/29-phos/REPORT.md`、`reports/36-df-structures/REPORT.md`（§4.6 历史/§5 宏观）、`reports/12-mindustry/REPORT.md`（§5.2）、`reports/28-cultivation-world-sim/REPORT.md` 与 `SUMMARY.md`、`reports/09-goblin-camp/REPORT.md`、`reports/34-worldbox-multiplayer/SUMMARY.md`、`w04-widelands-site/REPORT.md`、`w01-gleba-itch/SUMMARY.md`、`w03`/`w06` 的 REPORT/SUMMARY
  - 全部 43 份 `reports/*/SUMMARY.md`（含 `05/06/08/10/11/14/15/18/19/20/21/22/23/24/26/30/31/35/37/w02/w05` 作为边界与对照）
- **源码回读记录（`repos/`）**：`03-worlds`（PolityProminence、CellGroup、Polity、Tribe、PolityCulture、CellCulture、ModDecision、World、Territory、PolityProminenceCluster）、`25-fantasy-map-generator`（states/cultures/religions/stability/meanings/toponyms/events/diplomacy）、`17-project-alice`（ai_campaign/ai_influence/ai_alliances/politics/rebels/nations）、`33-zhulu-rebuild`（OrthodoxMandateManager/StabilityManager/WarScoreRules/NoHeirResolver/KingdomCivilizationService/DeterministicRandom/ChronicleManager/VassalManager/DynastyObserver/ZhuluCompatibilityReport）、`01-ashfolk`（work-planner/relations）、`16-veloren`（rtsim lib/npc_ai/civ）、`27-neighborly`（life_event/systems）、`02-gaia-maker`（civ/war/civ_energy）、`04-songs-of-foss`（world.lua/spawn-tribes）、`13-widelands`（player.h）、`12-mindustry`（Universe.java）、`07-keeperrl`（village_behaviour.cpp）、`09-goblin-camp`（Faction.cpp）、`29-phos`（game_engine.py）、`36-df-structures`（history_event/history_collection/region/army XML）、`32-worldbox-mcp`（docs/game-api-notes.md）。
- **蓝图约束与对接**：`从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md`（10 tick/s、400 tick/年、1024²、M 里程碑）、`02-技术栈与架构.md`（16 B/格、Chunk 32×32、单线程模拟、稳定 ID、`wb_headless bench`）、`08-文明经济与政权.md`（不变量 I1–I10、§1–§14）、`13-性能工程与基准.md`（P95 4 ms、档位表、非活跃块积分、分频表）。
- **术语**：`synthesis/TERMINOLOGY_GLOSSARY.md`（T116 政体/国家/王国、T117 文化/宗教/语言、T118 外交/战争/瘟疫、T119 扩张内核、T102 编年史、T105 关系、T110 人口群、T60 聚合代理、T65 区域/省份、T119 扩张内核、T07 分频更新、T11 定时事件、T13 帧预算）。
- **冲突预扫描**：`synthesis/CONFLICT_PRESCAN.md`（G02、G10、G17、G19；Q01、Q03、Q05、Q22；以及共识 C14/C16/C24/C26、避坑 #2/#5/#14/#22/#26）。
- **跨领域同步**：已向 `synthesis/blueprint/INBOX.md` 追加本专题的 4 条关键发现（见该文件末尾 2026-12-17 条目）。
- **登记**：`synthesis/themes/EXTRA_INDEX.md` 已追加本专题 Agent Note 行。




