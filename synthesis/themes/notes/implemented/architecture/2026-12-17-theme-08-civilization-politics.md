# Agent Note: 专题 08 推荐技术路线：具名名册 + 整数距离场疆域 + 周期结算 + 可解释历史账本

Status: implemented

## Problem

《新世界盒》已锁定 1024² 瓦片（1 格 = 4 m）、10 tick/s、400 tick/年、单步 P95 4 ms、≤16 B/格与单线程确定性内核，产品承诺是“每个生物/人都有自己的理由，可点开查一生”（`00-总纲要.md`、`02-技术栈与架构.md`、`13-性能工程与基准.md`）。蓝图 08 章已给出文明/政权骨架（具名名册、40 tick 经济周期、成立六条件、忠诚/密谋/继承、外交意见日志、议案迟滞、战争轮次、末城归档、181 桶整数距离场疆域），但仍缺三类证据：① 43 份项目调研中，文明层该选“具名个体 / 格级聚合 / 混合 LOD”哪种抽象（`CONFLICT_PRESCAN.md` G10）；② 宏观应固定 tick 还是事件驱动/月年步进/回溯生成（G02）；③ 文化/宗教、省份/附庸、王朝/继承法、命名、编年史与 Story Sifting 在多项目里各有哪些可复用机制、哪些是空壳或缺陷。本专题必须在“可追溯叙事”与“1024²/2000 具名个体 + 2 万抽象乡民”的预算之间选定路线，并回应 Q01/Q03/Q05/Q22 的源码核验。

## Decision

**以 08 章既定设计为首选路线并补齐缺口：事实层用「具名名册 + 派生聚合」；疆域用「多源整数距离桶 Dijkstra 场 + 双归属数组」；推进用「微观 10 tick/s 固定步 + 宏观 40/120/400 tick 周期 + ScheduledEvent 排程到期复验」；外交用「i16 意见 + OpinionDelta 日志 + Treaty 对象」；历史用「append-only Fact 流 + 证据链 + 分层编年史 + 观察者投影」；命名用「Meaning → NameBase 两步法 + 盐值重抽」；LLM 只做低置信叙事外挂。** 关键机制与锚点：

1. **具名名册 + 派生聚合**：所有居民（默认 2000 具名 + 2 万有 ID 的 SoA 抽象乡民）都是名册条目；`Settlement.derived.members: BTreeSet<PersonId>`、`population == members.len()`，面板只读 `panel()`（`草案:08-文明经济与政权.md:23-50`）。政权、军队、议案、继承、编年史只引用 `PersonId/RealmId/SettlementId` 等稳定 ID。参考 `16-veloren` 的 `ActorId` 跨 `Simulated/Loaded` 保身份（`reports/16-veloren/SUMMARY.md:12`）、`36-df-structures` 的 `entity_population` 人口直方图与 `army_nemesisst` 轻量军队成员（`36-df-structures:df.region.xml:449-466`、`36-df-structures:df.army.xml:30-40`）、`18-cataclysm-dda` 的离屏 `horde_entity`（`18-cataclysm-dda:src/horde_entity.h:18-45`），以及 `03-worlds` “每格 `CellGroup` 无个体”的反例（`reports/03-worlds/REPORT.md:295`）。
2. **疆域**：沿用草案 §10：`MAX_DIST=180`、起始 `180-10×radius`、普通步 10–19、斜步 `14×orth/10`、181 个整数桶、同距小 `SettlementId` 优先；`Chunk.owner: RealmId` 存实际控制、`Field.settlement_owner: SettlementId` 存行政边界，局部重算并写 `TerritoryStats`（`草案:08-文明经济与政权.md:483-523`）。省份/文化/宗教/聚落选址阻力如需生成，用 `25-fantasy-map-generator` 的“预算 + 每格成本/扩张性” FlatQueue Dijkstra 作为派生层（同文化 −9 / 异文化 +100、`total=p+10+cellCost/expansionism`，`25-fantasy-map-generator:src/model/political/states-generator.ts:495-505`、`src/model/society/religions-generator.ts:1071-1080,1215-1222`）。不引入全量 prominence 向量（`03-worlds:Assets/Scripts/WorldEngine/Polities/PolityProminence.cs:12-31` 仅作 N3 边疆稀疏参考）。
3. **周期与排程**：40 tick（经济/补给/文化传播/外交衰减/议案复核）、120 tick（议案新建节流）、400 tick（税收/继承/合法性/年度 AI 施政/编年史摘要）；年度任务按 `RealmId` O(1) 入队、每帧预算 + 国数上限（借 `33-zhulu-rebuild` 的 4 ms/8 国双停止，`reports/33-zhulu-rebuild/REPORT.md:141-155`）；传播/扩张类重负载按 `(seed+tick)%N` 或经度槽错峰（`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-120`、`04-songs-of-foss:sote/game/entities/world.lua:137-148`）。不把 `03-worlds` 的“无事件跳日期”作为运行时主循环（其“1000 年/秒”未实测，Q01）。
4. **国家生命周期闭环**：成立六条件（交流、共同工程、余粮 3 周期、支持者 ≥12、治理能力、抽签 1/4，且存在 ≥400 tick）、忠诚 i16、`Plot` 密谋七项条件、继承排序 `(是否亲属 desc, 支持数 desc, PersonId asc)`、末城/无嗣归档、四种 `SurvivorFate`、四类事实分开记（`草案:08-文明经济与政权.md:200-276,357-481`）；无嗣三结局与改朝清理清单参考 `33-zhulu-rebuild:Scripts/Domain/NoHeirResolver.cs:61-75`、`Scripts/Domain/DynastyObserver.cs:90-104`；附庸防链式与随宗主参战参考 `33-zhulu-rebuild:Scripts/Domain/VassalManager.cs:34-55,131-149`。
5. **稳定度/合法性**：惯性滑动 + 连续管道 + 档位标签（`33-zhulu-rebuild:Scripts/Domain/StabilityManager.cs:163-172`：`0.80/0.20`、税收 `1+(val-50)*0.004`、忠诚 `(val-50)*0.4`；天命式 `0.90/0.10`，`Scripts/Domain/OrthodoxMandateManager.cs:330-335`），不采用 `25-fantasy-map-generator:src/model/political/stability.ts:23-34` 的静态线性评估或 `29-phos` 的随机稳定危机。
6. **外交**：`opinions: BTreeMap<(min,max), i16>` + 每次变动写 `OpinionDelta{tick,cause,amount}` + `Treaty{Alliance,War,Peace,Truce,Annexation}` + `opinion_is_explainable` 断言（`草案:08-文明经济与政权.md:278-291`）；9 态关系与关税表（0/0.05/0.2/0.3/禁运）只作显示与轻量耦合（`25-fantasy-map-generator:src/data/diplomacy.ts:13-70`、`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names.md:163-183`）；连续滞回与衰减可借 `01-ashfolk:src/simulation/society/rivalry/relations.ts:59-73,105-116`。
7. **战争**：动员取 60%、至少 3 人且全为 `PersonId`；补给从首都粮仓真实扣；接触战每轮每方 ≤2 人、伤害 15–30、死亡只走唯一 `kill`（`草案:08-文明经济与政权.md:357-443`）；战争分数/白和/求和意愿/赔款分期借 `33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11-71`。
8. **历史**：`Fact` 流 append-only + `EventId` + `cause/parent_event` + 角色/聚落/政权绑定；先写历史再执行（`27-neighborly:src/neighborly/life_event.py:320-331`）；编年史按永久/重要/琐事分级、25 年桶压缩、软上限 600、亡国归档（`33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:9-31,176-214`）；观察者 1 跳投影与读取时重写（`reports/28-cultivation-world-sim/SUMMARY.md:13`）；事件集合/战役平行向量供 22 章（`36-df-structures:df.history_collection.xml:28-40`）；Story Sifting 在 42 份材料中零实现，22 章自建（`reports/27-neighborly/SUMMARY.md:13`、`reports/37-procgen-links/SUMMARY.md:37`）。`03-worlds` 的“只有 10 秒 toast”是反例（`03-worlds:Assets/Scripts/WorldEngine/World.cs:2272-2285`）。
9. **命名**：`Meaning{pattern,tokens,salt,gloss}` 可序列化，`NameBase`（lexicon + join/sound rules）可插拔；严格度阶梯 + 盐值 0/1/2 重抽 + `TRIES 12/48` + `NUMBERED .12`（`25-fantasy-map-generator:src/model/society/names/meanings.ts:163-196`、`src/model/society/names/toponyms-generator.ts:717-725`）；随机一律 `stream(seed, NAMING, kind, id, salt)`，不消耗全局 PRNG（反例：`25` 仍残留环境随机调用，`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:115`）。
10. **数据驱动决策/事件 DSL**：条件/权重/效果外置；事件按状态变化挂钩排程、到期二次校验，不每 tick 轮询（`03-worlds:Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecision.cs:191-294`、`reports/03-worlds/REPORT.md:363-368`；`07-keeperrl:village_behaviour.cpp:243-256`）。
11. **LLM 边界**：只读事实，做提案/叙事；双层 clamp + 候选集 + 落档与本地模板兜底（`reports/28-cultivation-world-sim/SUMMARY.md:10`、`reports/29-phos/SUMMARY.md:11-13`、`reports/33-zhulu-rebuild/SUMMARY.md:227`）；不照抄 `30-worldbox-llm` 直接写状态（`reports/30-worldbox-llm/SUMMARY.md:24-25`）。

**适用边界**：适用于 512²–2048²、具名个体 500–20,000、要求确定性/存档/Mod 的单机与“单权威主机”多人；不适用于“纯离线世界史快进/世纪级干跑”（应另写只读摘要模拟器，可借 `03-worlds` 闭式人口与 `02-gaia-maker` 定居点槽位/能源矩阵），也不适用于“百万级无个体文明群”的压力测试档。宗教机构、省份、王朝/继承法、附庸/朝贡为 M12+ 可选扩展（本专题 S1–S4），默认不启用；`Story Sifting` 与 LLM 史官属 22 章。

**已核验的预扫描疑点**：Q03 成立——`17-project-alice:src/ai/ai_campaign.cpp:83-104` 中 `min_str=0.0f`、`min_str > self_str` 几乎恒假；Q05 成立——`02-gaia-maker:src/planet/civ.rs:170-200` 同一 `OnceLock` 两次 `get_or_init` 且 `if biomass_decrease` 选表反转；Q22 不一致——`33-zhulu-rebuild:Scripts/Core/ZhuluCompatibilityReport.cs:38-46` 期望 `RegisteredCount == 23`，实际注册数需运行确认；Q01 未实测，不用于预算。

## Alternatives considered

**备选 1：格级聚合代理为文明层主体（`03-worlds` `CellGroup` + `02-gaia-maker` 定居点槽位 + `17-project-alice` POP 汇总数组）。**
最强论据：成本与格数/人口无关而与“有人的格”线性，能在数万格上跑“千年史”；`03-worlds` 用 `ExactPopulation` 闭式增长 + 5 年～约 16 万年自适应跨度（`03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265-2476`）取得极高时间跨度，`02-gaia-maker` 用 128×64 网格 + 6×6 能源矩阵 + Logistic 人口即可产生文明兴衰（`reports/02-gaia-maker/REPORT.md:427-440`），`17-project-alice` 用 POP 汇总数组做选举/叛乱/影响力（`17-project-alice:src/gamestate/dcon_generated.txt:6207-6290`）。否定理由：① 与本作“可点开查一生”的产品承诺直接冲突——格级聚合没有个体，政权/军队/继承都必须另行虚构；② `03-worlds` 的内存与容器已被作者自评“偏大”（`reports/03-worlds/REPORT.md:533`），且有 prominence 归一化“not a proper solution”、`RunCensus` 行政成本赋值覆盖（`03-worlds:Assets/Scripts/WorldEngine/Polities/PolityProminenceCluster.cs:73-88`）、文化 `Merge/Unmerge` 不守恒等实锤缺陷；③ 1024² 下“每格一个对象/字典”不可接受。故只保留其闭式人口与自适应跨度作为“离线摘要模拟器”的内部算法，不作为运行时文明层。

**备选 2：独立离屏表 + Loaded/Simulated 双模式（`16-veloren` rtsim + `18-cataclysm-dda` horde proxy + `36-df-structures` unit_chunk）。**
最强论据：离屏层不是 ECS，可独立持久化、`DenseSlotMap` 稀疏访问、按 `(seed+tick)%10` 错峰 + 累计 dt 并行（`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-120`、`reports/16-veloren/DEEP_DIVE_rtsim_worldsim_economy_SUMMARY.md:3-7`），在“全图数万 NPC、玩家只在一小块”的 RPG 里被证明可行；`18` 的 `horde_entity` 与 `36` 的 `entity_population`/`army_nemesisst` 证明“宏观代理 ↔ 微观实体”能保身份并省内存（`18-cataclysm-dda:src/horde_entity.h:18-45`、`36-df-structures:df.region.xml:449-466`、`df.army.xml:30-40`）。否定理由：① Veloren 的离屏表以“区块卸载 + 玩家只在局部”为前提；《新世界盒》是上帝视角，玩家可在 1024² 任意缩放，没有稳定的“加载/卸载”边界；② `16-veloren` 的 rtsim 存档版本不符即清空全部 NPC/关系（`reports/16-veloren/SUMMARY.md:28`）、rtsim 随机每轮重新播种不可复现（`reports/16-veloren/DEEP_DIVE_rtsim_worldsim_economy_SUMMARY.md:568`），与本作存档迁移/确定性要求相反；③ 两套数据模型（表 + 名册）会引入同步与身份对账成本，而本作 2 万名册条目用 SoA 已可承载（`13-性能工程与基准.md:39,413`）。故不采用独立离屏表；只在 2048² 压力档保留 N5 的“关注区/非关注区”降级。

**备选 3：逐格 prominence 向量 + 独立多套 Dijkstra 边界（`03-worlds` + `25-fantasy-map-generator`）。**
最强论据：表达力最强——`03-worlds` 的 `PolityProminence.Value∈[0,1]`（Σ≤1、余量为未组织人群）能表达多政体并存、边疆、人口份额、语言随最高 prominence 替换（`03-worlds:Assets/Scripts/WorldEngine/Polities/PolityProminence.cs:12-31`、`reports/03-worlds/REPORT.md:412-435`）；`25-fantasy-map-generator` 的文化/国家/宗教三套独立预算 Dijkstra 用成本差（同文化 −9 / 异文化 +100、`passageCost`）生成“帝国横跨三种文化、国境宗教与邻国相连”的有机错位（`25-fantasy-map-generator:src/model/political/states-generator.ts:495-505`、`src/model/society/religions-generator.ts:1215-1222`、`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names.md:246-259,397-413`）。否定理由：① 每格保留 prominence 字典的存储与归一化成本高（`03` 自认统一偏移法不是正解，`reports/03-worlds/SUMMARY.md:25`），会挤占 16 B/格预算；② 本作事实在个体（文化/信仰是人的属性），逐格文化场与“名册为唯一事实”冲突且 `03` 的知识/发现不可撤销；③ FMG 的边界是“生成期一次性、无反馈”，而本作需要运行期随战争/迁徙/传教改变。故只采纳 FMG 的“预算扩张内核”作为派生层生成器（省/文化覆盖/宗教在聚落图上的传播），prominence 仅作为边疆稀疏 N3。

**备选 4：回溯生成式文明 + 零运行时模拟（`25-fantasy-map-generator` 46 步管线 + 回溯 750 年事件；`26-worldengine` 离线管线）。**
最强论据：一次生成即得到“有地形、文化、宗教、国家、城市、经济、历史的完整世界”，确定性最高、运行期成本为零，且事件账本与实时系统同构（`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_part2.md:153-189`、`reports/25-fantasy-map-generator/SUMMARY.md:32`）；对“世界地图工具/桌面跑团”是正确选择，也是开局“世界已有千年史”的最便宜手段。否定理由：① 本作是上帝模拟而非地图生成器，玩家要改变历史（迁都、改宗、分家、叛乱），运行时必须能追加/改写；② 回溯事件因果弱、需 `auto` 标记与 `remapStates/repair` 维护（FMG 自己在生成后仍要 `zones` 与 `events` 两套模型，`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names.md:240-244`）；③ 纯生成式没有忠诚/议案/补给/占领等状态。故只把回溯作为 S7 的“开局预填”与 22 章的历史种子，不作为运行时主体。

## Consequences

**收益**
- 与 08 章既定骨架、06/07 章名册与账本、12/02 章确定性存档完全对齐：所有文明事实都能落到稳定 ID 与 `Fact` 事件，`survivor`/`citizen`/`owner`/`opinion_log` 可断言、可回放、可迁移。
- 预算可控：疆域 9 B/格（1024²≈9.4 MiB）、国/省/宗教/条约/议案为数百对象、编年史约 2 MiB、命名库 <100 KiB；年度/周期系统按国入队分帧，避免“每 tick 全图扫描”。
- 叙事与规则分层：`Fact` 流 + 编年史 + 观察者投影让 22 章 Story Sifting 与 LLM 史官有稳定输入；LLM 不可用时模板仍可讲述“某国某年某战”。
- 扩展路径清晰：省份（S1）、宗教（S2）、附庸（S3）、王朝/继承法（S4）、合法性模板（S5）、战争分数（S6）都是“在 08 章对象图中加对象/条约/事件”，不需要换数据模型。
- 事实/日志/条约/重映射的纪律使“删并国家、改朝换代、读旧档推进”等高频 bug 面变成可测试契约（`opinion_is_explainable`、`succession_is_stable`、`realm_falls_once`、`army_members_are_real`、`territory_stats_are_recorded`）。

**代价与已知上限**
- 具名名册比格级聚合贵：默认档 2000 具名 + 2 万抽象乡民下，`wb_headless bench --persons 2000` 必须实测；若年度结算或文化传播超出 0.5 ms/tick 均摊，需进一步抽稀或降级（如抽象乡民不参与文化传播）。
- 草案“每周期每对一次”的文化传播存在 O(k²) 风险，必须按同住房/同工单/同设施小组或抽样；否则 500 人聚落会拖垮 40 tick 周期。
- 话虽如此，首版**没有**逐格文化/宗教场、没有多政体并存边疆、没有全国性“合法性”通用模型（只有稳定度与可选天命模板）；文化/宗教版图只做只读覆盖层，可能出现“覆盖层与覆盖层边界不重合”的观感（这是有意的：国家/文化/宗教边界本应错位，但需要 UI 解释）。
- 省份/宗教/王朝/附庸为 M12+ 扩展，且宗教设计（S2）大部分为 **[综合推断]**，唯一系统实现是 `25-fantasy-map-generator` 的生成期模型（`religions-generator.ts:1071-1125`），无运行期验证；Story Sifting 为全项目群空白，22 章需自建并承担试错成本。
- 战争接触战是 6 行抽象公式（每轮每方 ≤2 人、15–30 伤害），无地形/阵型/兵种差异；若要“看头”需 15 章另行接管或另立战斗层，且必须继续只经 `kill` 入口。
- 回溯历史（S7）因果弱；观察者投影若做 2 跳以上会迅速膨胀查询成本，先做 1 跳 + 重要事件全局可见。

**触发重访的信号**
- `wb_headless bench` 显示 1024² 默认档下 40 tick 周期或年度结算导致 P95 > 4 ms，或年度队列 > 8 帧才清空 → 收紧文化传播抽样、把年度任务进一步分片，或把非关注区降级为摘要（N5）；若 `persons=20000` 压力档内存 > 512 MiB，优先把 `LifeArchive` 冷数据移出热区并压缩。
- 玩家反馈“国家/文化/宗教边界太重合、没有层次感” → 启用 S1/S2 与 FMG 的独立成本表（同文化 −9/异 +100、passageCost），把覆盖层从“按 `settlement_owner` 分组”升级为“聚落图上的独立扩张层”。
- 剧本/Mod 需要“多政体并存、边疆人口份额、未组织人群” → 启用 N3 稀疏 prominence；若稀疏热点仍爆炸（>5% 格），再评估是否退回“整格小 `u8` 份额向量”（u8×4=4 B/格）。
- 大量“无嗣/改朝后旧机构残留/天命不清”类 bug → 把 S4/S5 的改朝清理清单固化为 `on_leader_change` 不变量测试，并检查是否漏了 `ScheduledEvent`/`Plot`/`Treaty` 的归属迁移。
- 出现“历史查询慢/事件表膨胀 > 20 万条” → 把琐事压缩桶从 5/20 年改为 10/40 年，或把 `Fact` 按 10 年分段归档；若玩家需要“细粒度个人史”，只为 `IsDetailed`（官员/领袖/英雄）保留完整条目（参考 `reports/33-zhulu-rebuild/REPORT.md:349`）。
- 若未来做“离线快进 500 年生成世界史”或 2048²/20k 具名档 → 启动备选 1 的只读摘要模拟器（闭式人口 + 定居点槽位 + 能源/粮食矩阵），产物以 `source=Genesis` 的 `Fact` 与派生摘要灌回名册；不得让摘要器直接改写运行态 ID。
- 若接入 LLM 叙事后出现“评语/断代史读档翻变”或世界锁阻塞 → 复核 C14：LLM IO 期间不持锁、结果与摘要必须进快照、保留本地模板兜底、401/403 熔断不重试（参考 `reports/33-zhulu-rebuild/SUMMARY.md:227`）。
