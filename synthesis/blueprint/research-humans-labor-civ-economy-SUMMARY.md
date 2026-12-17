# 人类个体、劳动建造物流与文明经济政权——融合设计研究（SUMMARY）

> 对应主稿：`synthesis/blueprint/research-humans-labor-civ-economy.md`（约 19,200 中文字）。供 R1 逐章融合快速导航；不改蓝图正文。

## 一句话结论

06/07 骨架正确、缺"厚度"（社会深层、Job/Task 两级、批量匹配、旗路网、预算）；08 需大改（补市场/价格/财政、文化/宗教/语言/命名、王朝/附庸、编年史、宏观 LOD）；三章必须先统一"整数 Q12 尺度、类型登记、分频与预算注册表、每格字段预算"四件横向约定。

## 各章要点

**06 个体模型**
- 需求 0–100 f32 → Q12 `u16`，查表、整数裁决；Roster 增 `mood`，稀疏扩展组件 `Persona/SkillSet/RelGraph/MoodState/MemorySlots`。
- 新增"人生事件引擎"：`LifeEventDef`（RON）+ Neighborly 带否决算术平均 `p=(base+Σ正项)/(1+#正项)`（0 否决、<0 不适用）+ 冷却/互斥 + 每角色每季 ≤1 + 候选索引 + `execute→record→notify` + 失败留痕；`Event` 增 `parent_event_id/importance/tags`。
- 生命周期补：婚配池索引/联姻、孕期、成长阶段与学徒、继承法五选一与遗产守恒、链式迁移/难民；统一 `DeathCause` 与 `kill` 唯一入口；家系/宗族。
- 情绪/记忆：rim-rs 想法分组均值×堆叠幂 + seek + 阈值/MTB；Veloren Report/Sentiment；短期/长期记忆槽。
- 决策：硬抢占 → 效用 Top-K → Job 状态机 → 可解释四元组（附 ThinkTree/效用/Task-Act/事件/HTN 对照）；LOD 四档 L0–L3（只看模拟状态，不看镜头）；给出阶段—周期—预算表与耦合接口表。

**07 劳动建造物流**
- 修正"八段"与 11 态枚举矛盾；`Job` 增 `JobStep/pre_reqs/parent/attempts`（Job/Task 两级、链式任务、级联失败）。
- 统一 `Reservation`（Item/Cell/Slot/Tool/Pile + Destination + 超时回收）。
- 分配扩八因子（+tool/role）、候选桶 + Top-K + 每 tick 每 (priority,kind) ≤20×20 匈牙利（GoblinCamp，贪心回退，可替换 Matcher）；抢占冷却 40 tick。
- 建造蓝图 `BlueprintDef`（多格/朝向/依赖/升级/维修/残料）；仓储 `Stockpile/AcceptFilter/earmarked`；运输两档（任务式默认 / Widelands 旗路网：合并即时、分裂延迟 200 ms、Request/Supply/Transfer、优先级公式、18 s 黑名单）。
- `RecipeDef`（Mindustry Consume 两级效率、副产物、腐败）；`ops` 窗口化入档；守恒增 `spoiled/wear`；调度预算与降级顺序。

**08 文明经济政权**
- 经济分层 T0 库存补货（保留）→ T1 市场与价格（Alice 供需反馈 + EMA + 置信度）→ T2 贸易路线与货币（TradeRoute、Coin、关税、工资）→ T3 财政（税种、国库、预算、稳定度：目标+惯性 0.8/0.2+软饱和）。
- 文化 `Culture` 向量 + 双缓冲 + `dt/(dt+C)`；宗教 `Faith`（Folk/Organized/Cult/Heresy，FMG 流程）；语言（Worlds 轻量音节/词素）+ 命名（FMG Meaning×NameBase 两步法、独立随机流、权威名+铭牌）。
- 政权增 `Dynasty/RealmRank/Government/Stability/继承法/摄政/继承危机`；外交扩 `TreatyKind`（附庸/朝贡/联姻/NAP/贸易/联盟）+ `CasusBelli` 证据；战争增 `WarGoal/WarScore/围城/赔款/厌战`（逐鹿证据）。
- 聚落选址扩张 `colony_score`（两段式：声索→真实迁居建镇）；疆域保留硬归属 Dijkstra + 稀疏 `ProminenceCell`（仅多政体/边疆格，成对 delta，≥500‰ 改写 owner）；`Demography` 与五类迁徙；编年史 `ChronicleEntry` 分层/十年裁剪/因果链/Story Sifting 预留；宏观 LOD M0–M3（M1 年错相、M2 Worlds 自适应跨度、时间片预算、开局预演）。

## 验证与预算

- 新增 H-01…H-39 逻辑用例（正/反/边界），与草案 T/L 并存；故事回归"火种→村落→国家"S0–S4（0→40000 tick，逐阶段必须事件 + 不变量断言 + 指标 JSON）。
- 性能沿用 13 §1.3：1024²/2000 具名 P95 ≤4 ms，06/07/08 初分 0.55/0.45/0.40 ms；新增 `bench_life_event_10k`、`bench_match_20x20`、`bench_price_200x8`、`bench_chronicle_compact`、`bench_lod_roundtrip`。

## 修改建议与开放问题

- 共 52 条 `HC-01…HC-52`（05 社会 6 条、06 17 条、07 13 条、08 15 条、横向 1 条），带位置/依据/优先级；P0 先做：HC-07/08/09/10/15/18、HC-24/25/26/27/32/35、HC-37/39/40/41/45/48/52。
- 14 个开放问题 Q-HC-01…14：货币是否进主线（倾向粮本位起步）、旗路网阈值、稀疏 prominence、L3 抽象乡民与铁律 2 例外表述、语言演化、人格情绪深度、价格定点类型、LLM 编年史、40 tick 价格稳定、远区跨度提示、动物死亡档案、05/06 关系表共享等（建议主进程写入 INBOX 裁决）。
- 证据口径：62 条锚点转引自 18 个项目的 SUMMARY/ESSENCE/REPORT（FMG/Worlds/Alice/Widelands/GoblinCamp/KeeperRL/DwarfCorp/Citybound 的深挖落在 ESSENCE/REPORT 专节，非独立 DEEP_DIVE 文件）；推断处已标 `[推断]/[建议]`，R1 入正文前建议按符号名复核行号。
