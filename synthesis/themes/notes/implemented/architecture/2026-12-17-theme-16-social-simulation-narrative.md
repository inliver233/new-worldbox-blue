# Agent Note: 专题 16 推荐技术路线：有向关系边表 + 考虑式人生事件 + 结构化事件账本 + 分层编年史 + 自建故事筛选

Status: implemented

## Problem

《新世界盒》的卖点是“每个生物/人都有自己的理由，可点开查一生”，需要同时满足三件事：① 个体层能长出关系网（家庭/恋爱/婚姻/背叛/职业/继承）、情绪与记忆；② 世界层能留下可追溯的历史（编年史、个人史、因果链）；③ 从历史中筛出“值得讲的故事”（涌现叙事/Story Sifting）。项目群给出的路线互相冲突：`27-neighborly` 有完整的 LifeEvent 三件套、有向关系与可逆特质，但无冷却/互斥、无存档、无宏观层、无 Story Sifting；`36-df-structures`/`35-dfhack` 有 DF 式多态历史事件 + 分类索引 + 事件集合，但没有可直接抄的运行时代码；`03-worlds`/`30-worldbox-llm` 不保存历史（toast 10 秒淡出 / 刷新归零），与“可追溯一生”直接矛盾；`28-cultivation-world-sim`/`33-zhulu-rebuild` 证明观察者投影、编年史分层与 LLM 史官可行，但前者没有网格/回放，后者寄生在闭源宿主上。并且 42 份材料中 Story Sifting **零实现**（`27` 明确无模式/过滤器/重要性排序；`37` 对 Tarn Adams/Story Sifting 检索 0 命中），必须自建；百万级事件的存储与检索也没有现成样本。需要选定一条同时满足确定性、可存档、可 Mod、4 ms/步预算与可扩展到 20k 具名/百年百万事件的路线。

## Decision

**首选路线：统一事件账本 + 个体层考虑式人生事件 + 宏观层多态历史事件/集合 + 在线分层编年史 + 自建离线/增量 Story Sifting；LLM 只做可选润色且结果必落档。** 具体决策：

1. **关系**：用有向边表 `RelEdge{from,to,rep,romance,compat,rom_compat,interaction,flags,since_tick,last_shock_tick}`，两端独立、可不对称；关系类型用边上 flags/位集（spouse/dating/friend/enemy/boss/employee/coworker/…），不用单一枚举字段；角色侧维护 outgoing/incoming 双索引（或 CSR）。依据：`27-neighborly:src/neighborly/components/relationship.py:20-70`、`helpers/relationship.py:18-97`；`28-cultivation-world-sim:src/classes/relation/relations.py:69-141`；`36-df-structures:df.unit.xml:1571-1620,2725-2740`。只读查询必须返回 Option，禁止 `27` 式“查询即建边”（`helpers/relationship.py:74-97`）。认识上限 + 剪枝（家人/朋友/仇敌/雇主/师徒/同住，≤32/64）。
2. **特质与社会规则**：可逆效果束 + 前置条件，按 `source` 撤销，**查询时评估或脏标记重评**（修 `27` 的 `remove_social_rule` 误调 `add_rule`、`AddSocialRule.apply` 丢 `is_outgoing`、规则只在建边时快照）。依据：`27-neighborly:src/neighborly/effects/effects.py:180-249`、`helpers/relationship.py:206`。
3. **关系演化**：双通道——周期漂移（`rep += compat`、`romance += rom_compat`，概率 0.05–0.10/周期）+ 事件冲击（离婚 −25、分手 −15、解雇 −20/−10）；阈值分级（−60/−25/25/60）+ 10 点迟滞 + 12 周期冷却 + 年度回归 1–2 点。依据：`27-neighborly:src/neighborly/systems.py:621-672`；`28-cultivation-world-sim:static/config.yml:147-175`；`01-ashfolk:src/simulation/society/rivalry/relations.ts:25-75`。
4. **人生事件（个体层）**：`LifeEventDef{id, cadence, roles, base, hard_guards, considerations, effects, text_key, importance, tags, cooldown, mutex}`；`instantiate → get_probability（带否决加权均值）→ P≥0.5 门控 → 加权抽 1 → dispatch(execute→record→notify)`；每角色每季 ≤1，按 `person_id % 4` 错相；候选索引每季刷新（婚配池/空岗池/空房池/收徒池）；`hard_guards` 覆盖年龄/婚姻/亲属/状态/冷却/互斥；`parent_seq` 因果链。依据：`27-neighborly:src/neighborly/life_event.py:288-331`、`systems.py:782-835`、`plugins/default_events.py:400-425,612-630`；`reports/27-neighborly/DEEP_DIVE_transfer_playbook.md:11-18`。
5. **事件账本（唯一事实源）**：只追加 `EventRecord{seq, tick, kind, parent_seq, actors[(role,id)], place, importance, tags, data, text_key, args, flags}`；`seq` 在提交时单调分配（不沿用 `27` 在候选构造时分配 `event_id`）；文本一律 `text_key + args`；失败/被否决写 `LifeEventBlocked`。全量事件分段列式：热段最近 2 年、温段 20 年、冷段按年分块 + zstd；索引 `by_actor`（CSR）、`by_kind` 位图、`by_place`、`parent→children`；事件量估算与容量表见专题正文 P5（100 年约 1,000–1,500 万条，冷段压缩后约 60–120 MB）。依据：`27-neighborly:src/neighborly/life_event.py:333-339,444-473`（反例：无 payload、强引用）；`28-cultivation-world-sim:src/classes/event.py:14-45`；`36-df-structures:df.history.xml:233-252`。
6. **分层编年史**：全量 `events` 表之外另建 `ChronicleEntry{tier: Permanent|Important|Minor, kind, realm, place, settlement, actors, event_seq, parent_id, text_key, args, auto}`；`importance≥40` 进主线、≥70 永久；每 10 年（4000 tick）裁剪：Minor 按 5/20 年桶各留最晚一条，软上限 600/政权、2000 全局，只删最旧 Minor；亡国移入 `RealmArchive`。个人侧 `LifeArchive.milestones`（≤12）、`top_title`、`cause_chain`、`importance`。依据：`33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:75-130`；`synthesis/blueprint/research-humans-labor-civ-economy.md:793-817`。
7. **观察者与记忆**：全局事实与个人所知分离；重大事件只向 1 跳亲密关系（父母/子女/道侣 90、义兄弟/师徒 70）追加 `EventObservation`，读取时 `render_observed_event` 重写为观察者视角；`Belief{kind, confidence, learned_at, source, fact_id, expires}` 带 TTL（谋杀 15 天、普通死亡 5 天、偷窃 1.5 天），决策层只读 belief。依据：`28-cultivation-world-sim:src/classes/close_relation_event_service.py:15-58`、`event_renderer.py:10-42`、`event_storage.py:91-118`；`16-veloren:rtsim/src/data/report.rs:25-63`；草案 `06-人类个体与家庭.md:404-425`。
8. **情绪/记忆/需求**：仅 L0/L1 具名个体；需求 5–8 维（focus/need 风格）、thought 30–50 种带过期/去重、`mood = 50 + ΣThought`、短 8/长 8 记忆槽；L2 抽象层不保留。依据：`36-df-structures:df.personality.xml:1326-1340,1408-1415,1462-1467`；`08-dwarfcorp:DwarfCorp/Components/AI/DwarfThoughts.cs:55-72`。
9. **宏观历史**：多态 `HistoricalEvent`（战争/战役/围城/联盟/附庸/迁徙/灾难/王朝更替/宗教分裂/发现）+ 事件集合 + 纪元，写入同一账本；按 `hf_*` 思路建角色倒排索引，避免全表扫描。依据：`36-df-structures:df.history_event.xml:153-175`、`df.history_collection.xml:28-70`；`25-fantasy-map-generator:src/model/story/events.ts:1-30`。
10. **Story Sifting（自建）**：在线只算 `importance/tags` 并写编年史；`StorySifting` 独立模块按 `cursor_seq` 增量/离线运行：模式 DSL（角色绑定/时间窗/事件序列/因果链 `parent_seq`/聚合 `count>=n`/`distinct`）+ `salience` 评分（事件类型权重、角色中心度、波及人数、稀有度、时间跨度、永久加成）+ 模板/LLM 只读 `event_id/text_key/args`，结果落 `story_threads` 表。首版 5–10 条模式。依据：`reports/27-neighborly/DEEP_DIVE_social_events_story.md:649-701`；`reports/37-procgen-links/external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21`。
11. **命名与文本**：Meaning + NameBase 两步法、局部 PRNG、盐重抽/重名三级、级联改名；中文用姓氏桶 + 独立随机源；文本 `text_key + args`，显示名与内部 ID 分离（修 `27` 的 `(uid)` 污染）。依据：`25-fantasy-map-generator:src/model/society/names/meanings.ts:163-180`；`reports/25-fantasy-map-generator/REPORT.md:297-315`。
12. **确定性与预算**：随机来自 `derive_seed(world_seed, SystemId, entity_id, tick, salt)`；事件顺序按 `seq`；周期任务按稳定 ID 错峰；禁止相机 LOD 影响结果；sifting 每季增量、编年史每 10 年裁剪、索引按需构建，预算 0.2–0.5 ms/次 + 游标续跑。依据：`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-978`、`RngOffsets.cs:1-48`；`06-rim-rs:crates/rimworld_sim/src/hash.rs:8-39`；`14-space-station-14:Content.Server/NPC/HTN/HTNSystem.cs:20-40`。
13. **LLM 定位**：只做可选叙事外挂（评语/章节/摘要/世界观重写），异步队列 + 主线程落库 + 熔断 + 限额 + 模板兜底；结果必进快照；提示词只给事实与候选集；不得写事件账本或世界状态。依据：`33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:70-112`、`LlmCommentStore.cs:25-44`；`28-cultivation-world-sim:src/classes/story_event_service.py:16-62`；`30-worldbox-llm` 反例。

**适用边界**：≤2,000 具名个体用完整关系 + 情绪/记忆 + 季度 LifeEvent；2,000–20,000 用剪枝关系 + 长期记忆 + 季度 LifeEvent；>20,000 只给精英/被选中者具名化，其余聚合人口写 `AggregateEvent`；L0 在场个体日常行为仍用效用 + Job 状态机（专题 06），LifeEvent 只负责长期人生节点。不适用于纯视觉/纯 LLM 世界（无持久历史需求）与逐位复刻闭源宿主（应走 `32`/`34` 反射路线）。

**接口/阶段顺序（每季 100 tick；年 400 tick）**：0 索引刷新 → 1 关系漂移/回归 → 2 人生事件抽签（`id%4` 错相）→ 3 事件提交（execute→record→notify、编年史追加）→ 4 观察者传播/Belief 更新 → 5 sifting 增量；年度 6 编年史年条 → 7 继承/成年/税收 → 8 LOD 重评；十年 9 裁剪/归档/索引压缩。

## Alternatives considered

**备选 1：照搬 `27-neighborly` 的 LifeEvent + 关系实体 + 全局事件史，不补冷却/互斥/索引，不建宏观历史与 Sifting。**
最强论据：这是 42 份材料中唯一端到端可运行的社会模拟样本，代码量小（约 1.4 万行 Python）、机制清晰、事件与关系全部数据驱动，月步进即可产生数代人的事件史，且已有 `to_json()` + Polars/SQL 导出（`27-neighborly:src/neighborly/simulation.py:511-546`、`data_analysis.py:128-150`）。否定理由：① 实锤缺陷直接破坏叙事可信度——`StartDating` 对已婚/已恋只 0.05、`GetMarried` 不查对方婚姻、`DepartDueToUnemployment` 不查失业/年龄、无冷却/互斥（`plugins/default_events.py:400-425,612-630,954-1024`）；② 查询即写入、`remove_social_rule` 误调 `add_rule`、`check_requirements` 恒真、规则只在建边时快照（`helpers/relationship.py:74-97,206`、`components/business.py:308-310`）；③ 无国家/经济/文化/战争层（`REPORT.md:355-357`）；④ 无存档读档、`to_dict` 丢 payload、`GlobalEventHistory` 强引用导致长跑内存涨（`life_event.py:333-339,444-473`）；⑤ 无 Story Sifting。故只借其“事件即行为 + 有向关系 + 可逆特质”三件套并逐项修补。

**备选 2：只做 DF 式全局多态历史事件 + 集合 + 倒排索引，个体层不建关系边表与人生事件（宏观史观）。**
最强论据：DF 的 `history_event` 134 类子类 + `world_history` 的多组 `hf_*` 索引 + `history_event_collection` + `eras` 能承载跨百年的战争、王朝、宗教、艺术与人物史，且“少数历史人物 + 人口直方图 + 军队代理”的 LOD 已在真实游戏中验证（`36-df-structures:df.history_event.xml:153-175`、`df.history.xml:233-252`、`df.history_collection.xml:28-70`、`reports/36-df-structures/REPORT.md:262-264`）。否定理由：① 用户核心卖点是“可点开查一生”——没有关系边、情绪/记忆与个人事件，点开普通人只能看到统计数字；② `36` 不含运行时代码，只有结构证据，全部要重写；③ DF 式巨型多态对象与平行向量下标一致靠约定、遍历贵（`reports/36-df-structures/SUMMARY.md` 避坑；`reports/35-dfhack/REPORT.md:395`），不适合作为自研唯一底座；④ `37` 证明“Tarn Adams 原则”在本项目群没有一手出处（`external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21`）。故 DF 式只用于宏观层，并与个体事件共用一份 `EventRecord`。

**备选 3：不做事件账本，直接用 LLM 叙事层（`28` 式 `StoryEventService` 概率扩写 / `29` 式 `future_events` + 记忆前缀 / `33` 式 LLM 史官 / `30` 式纯 LLM 状态）。**
最强论据：`28` 用 `StoryEventKind` 概率 0.08–1.0 调 `StoryTeller` 扩写故事、`29` 用 `dynamic_brief` 每 3 回合压缩记忆、`33` 的 LLM 史官已有异步队列 + 主线程落库 + 熔断 + 评语进快照的完整工程（`story_event_service.py:16-62`；`reports/29-phos/REPORT.md:358-365`；`LlmEmperorService.cs:70-112`、`LlmCommentStore.cs:25-44`），能低成本获得“好看的故事”。否定理由：① 这些都是**生成**不是**筛选**，42 份材料无任何 Story Sifting 实现；② `30` 纯 LLM 状态无持久化、无历史、刷新归零（`reports/30-worldbox-llm/REPORT.md:381-396`），不可复现、不可回放；③ `29` 无种子/回放、数据质量有 1544 关系 714 不对称（`reports/29-phos/SUMMARY.md`）；④ LLM 成本/幻觉/不确定性必须靠确定性事件账本与模板兜底。故 LLM 只作可选润色，事实与筛选由规则层负责。

**备选 4：在线全量 Story Sifting（每季扫描全部事件）+ 单层全量编年史（不裁剪、不分段）。**
最强论据：实现最简单——一个规则引擎遍历 `events` 表即可，无需分段/索引/游标；`25` 的 `pack.events` 就是单数组二分插入（`events.ts:248-272`），`27` 的 SQL 分析也是全量查询（`data_analysis.py:558-634`）。否定理由：① 事件量按百年 1,000–1,500 万条，每季全量扫描 O(E×规则) 会拖垮 4 ms 预算；② `27` 的 `GlobalEventHistory` 强引用已证明无界增长的内存代价（`life_event.py:444-473`）；③ `33` 的编年史经验表明必须分层 + 时间桶 + 软上限（`ChronicleManager.cs:75-130`）；④ `24` 的时间线降采样说明宏观序列必须压缩（`StatisticsService.cu:122-160`）。故采用分段列式 + 倒排索引 + `cursor_seq` 增量 sifting + 分层编年史；离线全量 sift 只在面板/研究导出时按需执行。

**备选 5：关系图只在网格层用“位置相遇”实时维护，不用离屏关系/常去地点/事件抽签。**
最强论据：`01-ashfolk`/`06-rim-rs`/`08-dwarfcorp` 证明在场个体用位置 + 需求 + Job 状态机能产生细腻行为（`reports/01-ashfolk/SUMMARY.md`、`reports/06-rim-rs/SUMMARY.md`、`reports/08-dwarfcorp/REPORT.md:209-224`）。否定理由：离屏/百年尺度下逐人寻路与日程成本不可控（`27` 文档明确记录“按日程移动拖慢运行故被移除”，深挖 §0-6）；`03`/`02`/`17` 的格级聚合证明宏观必须解析/统计；`16` 的 rtsim 证明离屏具名与在场 ECS 需分离（`rtsim/src/data/actor.rs:35-55`）。故采用 L0 在场位置 + L1 离屏“常去地点/季度索引” + L2 聚合，三者用稳定 ID 连接。

## Consequences

**收益**
- 一次满足“可追溯一生 + 编年史 + 涌现故事”三目标：个体层有 `RelEdge` + 季度 LifeEvent + `LifeArchive.milestones`；世界层有统一 `EventRecord` + 分层 `ChronicleEntry` + 因果链 `parent_seq`；叙事层有独立 `StorySifting` + 模板/LLM 润色。
- 确定性、存档、回放、Mod 对齐：`seq` 单调、随机按 `(seed, SystemId, id, tick, salt)` 派生、事件/编年史/索引分区入档、文本 `text_key+args` 可本地化/可改。
- 规模可控：100 年 1,000–1,500 万事件冷段压缩后约 60–120 MB；热段约 8 MB；查询某人一生 O(k)、按类型+年 O(命中)、十年裁剪 < 2 ms（目标，需实测）；预算 0.2–0.5 ms/次 + 游标分帧。
- 对反例免疫：直接修掉 `27` 的 10 余项实锤缺陷与 `03`/`30` 的“无持久历史”问题，并把 `35` 的轮询差分降级为兜底、把 `33` 的 LLM 评语落档经验固化。

**代价与已知上限**
- 实现面较宽：关系/规则服务、LifeEvent 索引、分段事件账本、索引、编年史裁剪、Sifting DSL、模板/本地化、LLM 外挂共 7 个子模块；首版需 2–3 周核心 + 1–2 周 Should。
- 关系边 O(E) 增长：即使剪枝到 ≤32/64 认识上限，20k 具名 × 32 ≈ 64 万条边；漂移每季 O(E) 需分帧/错相，且边表内存与存档需列式/压缩。
- 事件存储参数（P5 的 32 B/条、6–12 B/条压缩、1,000–1,500 万/百年）为算术推导，未经实测；冷段随机读、压缩块独立解压、跨段因果查询的实现复杂度需原型验证。
- Story Sifting 表达力未验证：首版 5–10 条模式可覆盖主流母题，但“背叛/复仇/世家兴衰”等复杂叙事需要组合规则与 salience 调参；LLM 润色的质量/成本/幻觉仍需熔断与评测。
- 抽象层叙事损失：L2 聚合人口只写统计事件，非精英的普通人一生不可见；若玩家要求“任何人可点开”，需把具名上限与 LOD 阈值调高并承担内存/CPU 成本。
- Tarn Adams 原则只能以“DF 结构证据 + 二手归纳”出现；蓝图若需一手引文，须另行补充外部资料（`37` 无此条目）。

**触发重访的信号**
- `wb_headless bench` 显示 20k 具名 / 百年规模下事件追加或季度 LifeEvent > 0.5 ms/步，或“查某人一生” > 5 ms、“按类型+年” > 20 ms → 启动事件段更粗粒度压缩、关系分片/错相、或把 sifting 移到后台预算线程（只读发布）。
- 编年史 Minor 条目仍导致面板卡顿或存档 > 预算 → 调低软上限（600/2000）或提高 `importance` 阈值/裁剪频率。
- 玩家反馈“故事重复/不精彩”或 Sifting 召回低 → 增加模式与聚合条件、调 salience 权重、引入离线全量 sift + 人工评测。
- 需要“任何角色可点开” → 提高具名上限/降低 L2 抽象比例，或引入按需回溯生成（需重新评估确定性与内存）。
- 需要多跳流言/舆论或宗教/意识形态传播 → 把 Belief 传播从 1 跳扩为带衰减/容量上限的异步队列，并评估对决策的影响。
- 若未来接入 LLM 决策提案（专题 17）→ 只允许在 LifeEvent/宏观事件边界产出受 schema 约束的候选，仍由规则层裁决并落档；不得绕过事件账本。

**验证状态**：主报告 `synthesis/themes/16-social-simulation-narrative.md` 已给出 107 条锚点（其中 ★ 约 60 条为本次直接回读 `repos/` 源码核验）、7 段伪代码/公式、8 组冲突裁决；Agent Note 结构与格式由 `verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts` 校验。
