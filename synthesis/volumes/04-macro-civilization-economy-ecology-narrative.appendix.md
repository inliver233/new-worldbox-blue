# 第 04 册附录：宏观模拟数据表样例、验收矩阵、开放冲突明细与锚点全表

> 本附录为 `synthesis/volumes/04-macro-civilization-economy-ecology-narrative.md`（第 04 册）的施工附件：可直接作为数据文件/测试夹具/性能基准的起点。所有随机、周期、预算与裁决口径以主册 §1 与 `synthesis/blueprint/CONTRACTS-R0.md` **v0.3.1（唯一权威）** 为准，行内引用写 `〔R0:…〕`；本附录不引入新裁决。状态戳：样例 schema 为 `[设计]`；参数带来源锚点；未实测数字标 `[待验证]`/`[推断]`。

## A. 数据表 schema 样例（RON 为主格式，JSON 为导出/LLM 契约）

### A.1 经济：`assets/data/econ/stock_policy.ron` 与 `recipe.ron`（T0）

```ron
// 经济周期固定 40 tick = 1 账期月（〔R0:C-02/SYS-0068 `ECONOMY`〕；floor 只约束“新开工”；reserved 不计 free（草案 08 §2）
StockPolicy(
  id: "default_village",
  entries: [
    StockPolicyEntry(kind: Grain,  floor: 40,  target: 120, ceiling: 240),
    StockPolicyEntry(kind: Water,  floor: 20,  target: 60,  ceiling: 120),
    StockPolicyEntry(kind: Wood,   floor: 24,  target: 80,  ceiling: 160),
    StockPolicyEntry(kind: Tool,   floor: 4,   target: 12,  ceiling: 24),
  ],
)

Recipe(
  id: "bake_bread",
  inputs:  [(Good::Flour, 2), (Good::Wood, 1)],
  outputs: [(Good::Bread, 4)],
  byproducts: [],                      // 例：[(Good::Bran, 1, 5000)] // prob_bp / 10000
  facility: Some(BuildId::Bakery),
  work_ticks: 80,                     // 40 tick 周期下=2 个周期，进度 0..65536
  requires_tool: Some(Good::Tool),
  requires_tech: Some(TechId::Oven),
  eff_rule: AllMin,
  // 加载期校验：inputs/outputs 非空；设施/物品/科技存在；byproducts 概率和 ≤ 10000；work_ticks > 0
)
```

### A.2 经济：`market.ron` 与 `goods.ron`（T1/T2）

```ron
GoodsConfig(
  count: 16,                           // GoodMap 定长；上限 24；枚举顺序即存档顺序，不得重排
  speed_q16: 1311,                     // 0.02 * 65536
  smooth_q16: 491,                     // 0.0075 * 65536（整数实现按 256 尺度缩放，见主册 §3.3）
  delay_q16: 6554,                     // 0.1 * 65536（期望购买概率平滑）
  conf_gain_q12: 410,                  // R0-DEC-05：+410 Q12/经济周期（40 tick/周期，10 周期/年回满 4096；等价原 +1/365 日）
  price_min_q12: 1, price_max_q12: 16_777_216,   // 2^24
  conf_min_q12: 1, conf_max_q12: 4096,
)

TradeConfig(
  max_caravans_per_route_per_cycle: 1,
  volume_step_q16: 655,                // 0.01
  volume_decay_q16: 62259,             // 0.95
  min_trade_expansion_q16: 9830,       // 0.15
  spread_base_bp: 400, spread_distant_bp: 200,   // 瘟疫经回执 0.04 / 邻接 0.08（21 章）
  tariff_table: { Ally: 0, Friendly: 0, Neutral: 500, Suspicion: 2000, Rival: 3000, Enemy: 10000 }, // bp；10000=禁运
)
```

### A.3 生态：`species.ron`（节选）与 `eco_events.ron`

```ron
Species(
  id: "deer", archetype: Herbivore, diet: [Plant(Grass), Plant(Shrub)],
  habitat: [Grassland, Meadow, TemperateForest, BorealForest],
  temp_range: (-15, 32), body: BodyParams(mass_g: 60000, speed_q8: 120, vision_cells: 12),
  behavior: BehaviorParams(herd_min: 4, alarm_radius: 10, flee_ms: 1200, repro_threshold_q16: 36000),
  evolve_from: [(SpeciesId("musk_deer"), 80), (SpeciesId("mountain_goat"), 20)],
  variant_bands: VariantBands(speed: (100, 140), body: (0.8, 1.2), temp_tol: (-3, +3), diet_width: (0, 2), /* …8–12 项 */),
  capacity: (per_cell_q10: 6, global_cap: 4000), min_viable_pop: 5, extinct_threshold_q16: 2621, // 0.04
)

EcoEventRule(
  id: "locust_outbreak",
  channel: Grassland | Savanna | Meadow,
  trigger: EveryTicks(400) & HasDrought & VegAtLeast(120),
  chance_bp: 20,                        // 0.002 × drought_intensity
  effect: SpawnHazard(Locust { radius: (12, 40), drift_cells_per_4ticks: 1, bite_veg: 40, grazed_add: 96, ttl: (600, 1200) }),
  on_end: Fact(EcoEvent { kind: LocustEnded }),
)
```

### A.4 社会叙事：`life_events.ron`（节选）与 `story_patterns.ron`

```ron
LifeEvent(
  id: "start_dating",
  cadence: Season,                       // 100 tick；按 person_id % 4 错相到季内 4 相位
  roles: [(subject, Actor), (target, SinglePool(marriage_pool))],
  base_q16: 32768,                       // 0.5
  hard_guards: [
    AgeRange(16, 60), HasNoPartner, NotKinDepth(3), Cooldown(0), Mutex("romance_committed"),
    PerActorMaxPerCadence(1), StatusTags(Exclude([Dead, Sick, Imprisoned])),
  ],
  considerations: [
    (fn_id: "mutual_attraction", weight_q16: 6554),       // 0.0=硬否决；>0 加分；<0 忽略
    (fn_id: "both_available",    weight_q16: 65536),
    (fn_id: "same_settlement",   weight_q16: 16384),
  ],
  effects: [AddRelationTrait(target, Dating)],
  cooldown_ticks: 1200,                  // 12 季；修 27 的“每月必入池”
  text_key: "life.start_dating",
  importance: 35, tags: [Romance], scenario: Some("courtship_v1"),
)
```

`story_patterns.ron` 的三条完整样例见主册 §6.2；加载期校验：所有 `Event(kind)` 已注册；`bind` 变量在 `where` 中类型一致；`window_ticks > 0`；`repeat` 语法为 `>=n`/`==n`；`aggregate` 字段非法即拒绝加载。

### A.5 LLM：`narrative_tasks.ron` 与任务 JSON 契约（示例）

```ron
TaskSpec(
  name: "story.extend.v1", mode: Fast, template: "story_extend", schema: "story_extend_v1",
  parser: Json5, max_retries: 2, timeout_ms: 20000, max_tokens: 400, concurrency: 1,
  frequency: OnFact(kinds: [Death, Battle, Marriage, RealmFounded, CityFallen, NewSpecies, Disaster]),
  test_fallback: Some("test_story_extend"),
)
```

```json
// 期望输出（✅ 合法示例；❌ 会被 Adjudicator 拒绝：cited_fact_ids 含输入外 ID）
{
  "text": "那年旱后第三秋，老渡口的第一船麦子换回了铁犁。",
  "cited_fact_ids": [1207, 1211, 1218]
}
```

**LLM 录制 JSONL 行（ExternalInput 段 22 的来源）**：

```json
{"key":"blake3:9f2c…","schema_version":1,"task":"story.extend.v1","world_id":"w_135","tick":3600,
 "model":"…","params":{"temperature":0.7,"max_tokens":400,"seed":null},
 "prompt_hash":"blake3:…","raw":"{…}","parsed":{"text":"…","cited_fact_ids":[1207,1211,1218]},
 "provider":"openai-compatible","latency_ms":812,"created_at":"2026-12-17T10:00:00Z"}
```

### A.6 存档分区（与 R0 v0.3.1 `C-03/SAVE-00…22` 对齐；段 0–22 唯一权威）

> 依据：`〔R0:C-03/SAVE-00…22、SAVE-FOOTER、R0-DEC-08〕`（`CONFLICT_ADJUDICATION §F/F-07`）；旧 `BL-C-26` 的段 23–28 与 `BL-C-23` 段 26 `ops_receipts` 作废。本表只列与本册相关的段/子区，不替代 R0 表；编号与内容一律回引 R0 行号。

| 段（R0 编号） | 名称 | 本册相关内容 | 入 `world_hash` | 入 `file_hash` | 说明 |
|---:|---|---|---|---|---|
| 1 | `header_toc` | `format_major/minor`、TOC、`generator_fp` | 否 | 是 | `C-03/SAVE-01` |
| 3 / 4 | `rule_hash` / `data_hash` | 规则/内容哈希（含 `freq.ron`、`weights.ron`、`gen_version` 参数） | 否 | 是 | `SAVE-03/04`；D10 不一致拒载 |
| 5 | `clock_rng_root` | `tick, epoch, seq, world_seed`（无 salt 计数器） | 否（`tick` 入 `StateHash` 头） | 是 | `SAVE-05`；`C-02/HASH-01` |
| 6 | `id_highwater` | 13 域 `u64` 高水位 | 否 | 是 | `SAVE-06`、`C-03/ID-02` |
| 7 | `roster` | 名册热列 SoA（2,000 具名；统计群体按单位计数，不建个体行） | 是 | 是 | `SAVE-07` |
| 8 | `kin_edges` | 亲属/关系边表（`RelEdge`） | 是 | 是 | `SAVE-08`；`RELATION` 0x0092 |
| 9 / 11 | `custody_reservations` / `jobs_ops` | 库存/容器/预留；`Job`/`JobStep`＋`ops` 窗口（W=4096、硬顶 65536） | 是 | 是 | `SAVE-09/11` |
| 10 | `chunks_state` | 每块 LOD 模式、`last_tick`、`revision`、暖层分配位图、`elem_active/backlog` | 是（影响积分结果） | 是 | `SAVE-10` |
| 12 / 13 | `beliefs` / `outbox` | `BeliefStore` 分页；待送消息 | 是 | 是 | `SAVE-12/13` |
| 14 | `facts` | `Fact`/事件账本（`EventRecord` 事实流）、编年史索引（`Narrative` 文本不在此） | 是（事实） | 是 | `SAVE-14`；`EVENT`/`FACT_ARCHIVE`/`CHRONICLE` 0x0080–0082 |
| 15 | `transport` | 路线、船只、在途 `Transfer`、商队（`TradeRoute`/`TradeCaravan`） | 是 | 是 | `SAVE-15`；`TRADE` 0x0067 |
| 16 | `world_state` | **16A** 政权（`Realm/Treaty/Motion/Army/Battle/归档`）；**16B** 聚落与经济（`Settlement/Market/GoodMap/库存/TaxLedger`）；**16C** 天气与灾害（`WeatherState/Hazards/ScheduledOp`）；**16D** 信仰与神话（`FaithState/DoomRun`）；**16E** 可选世界规则 | 是 | 是 | `SAVE-16`；`FAITH` 结算 owner＝21 章（`R0-DEC-06`） |
| 17 / 19 / 20 | `mods` / `patches` / `mod_data` | Mod pin、补丁来源、Mod 数据（未知保留） | 注册槽/最终 content 决定 | 是 | `SAVE-17/19/20` |
| 18 | `terrain` | **18A** 热层 `ChunkHot` 16 KiB/块（12 字段，`C-01/H-01…H-12`）；**18B** 暖层 `EcoDynamic`/`TerritoryChunk`（仅 `settlement_owner`；`dist` 不存，`C-01/W-01/03`）；**18C** 元素层 `ElemChunk` 4 B/格持久＋瞬态 `moved`（`C-01/W-02`）；**18D** `gen_version`/`edit_log`/`warm_alloc` | 18A/18B/18C 已分配部分＋`edit_log` 事实 | 是 | `SAVE-18`；`C-01/INV-06/07` |
| **21** | `narrative_log` | `Vec<NarrativeRecord{id, task, tick, locale, text, cited_fact_ids, prompt_hash, model, source}>` | **否** | 是（防读档翻变） | `SAVE-21`；O-04-03 已关闭 |
| **22** | `external_inputs` | `{seq, tick, kind: Llm/Manual/Patch, prompt_hash, body}`；大体积可外置、段内留 key 索引与路径校验 | **否** | 是 | `SAVE-22`；回放等式（D11，`C-04/GATE-15`） |
| footer | `file_hash` | `blake3` 覆盖段 0–22 与文件长度 | 否 | 自身 | `SAVE-FOOTER` |

> 生态变体表/区域存量/`ExternalEffect` 队列/`ScheduledOp` 随段 16（16C/16E）或 18B 现有子区保存，不新增段号；具体子区以 12 章迁移器为准。旧档无 20–22 视为空并记 `Assumption::MissingField`；旧草案 12 编号必须经迁移器重编号（`R0-OPEN-06`）。

## B. 参数总表（本册全部默认值一站汇总）

| 类别 | 参数 | 默认/建议 | 来源 |
|---|---|---:|---|
| 时间 | tick 率 / 年 / 季 / 月 / 日 / 十年 | 10 tick/s；400 / 100 / **40（账期月=经济周期）** / 240（仅相位）/ 4000（十年计数） | DR-05；〔R0:C-02/§2.1、SYS-0074/0075〕；120、4000 非 `FreqSpec` 周期 |
| 疆域 | `MAX_DIST` / 起始距 / 普通步 / 斜步 / 桶数 | 180 / `180−10×radius` / 10–19 / `14×orth/10` / 181 | 草案 08 §10 |
| 疆域 | 暖层领土 | 5 B/格（仅占用块）；仅 `settlement_owner` 入档/入哈希，`dist` 派生不落盘 | 〔R0:C-01/W-03、D-06〕；O-04-01 已关闭 |
| 政权 | 成立：支持者 / 余粮周期 / 抽签 | ≥12 / 3 / 1/4 概率；存在 ≥400 tick | 草案 08 §5 |
| 政权 | 稳定度惯性 / 税收斜率 / 忠诚斜率 | 0.80/0.20；0.004/点；0.4/点 | `StabilityManager.cs:163-172` |
| 政权 | 合法性命中模板 | 0.90/0.10；六档 ±15/10/5；默认关 | `OrthodoxMandateManager.cs:330-335` |
| 外交 | opinion 范围 / 显示档阈值 / 关税 | −100..100；−80/−50/−20/30；0/0/5%/20%/30%/禁运 | 草案 §6；FMG `diplomacy.ts` |
| 外交 | 宣战过滤 / 再战冷却 | 5 条（含 CasusBelli）；2400 tick | 草案 §6 + 研究稿建议 |
| 战争 | 动员比 / 每轮每方 / 伤害 / 轮间隔 | 60%（≥3 人）；≤2 人；15–30；20 tick | 草案 §8 |
| 战争 | 分数阈值 / 白和 / 求和意愿 / 硬上限 | 75/50/30；≤0.45；攻 70 守 60；15 年 | `WarScoreRules.cs:11-71` |
| 继承 | 排序键 / 无嗣骰 | `(kin desc, support desc, PersonId asc)`；`Roll01(realmId, year, "noheir")` | 草案 §5；`NoHeirResolver.cs:61-75` |
| 命名 | pattern 权重 / `CAPITAL_ROOT` / `NEIGHBOR_SHARE` / `MIN_NAME` / `TRIES`/`LAND_TRIES` / `NUMBERED` | 40/35/10/8/3/5/0；0.2；40；3；12/48；0.12 | FMG `meanings.ts`、`toponyms-generator.ts` |
| 经济 | 周期 / `GOOD_COUNT` / 价格 speed·smooth / `DELAY` / 置信度 | 40 tick（=1 账期月）；16（≤24）；0.02·0.0075；0.1；**`+410 Q12/周期`（`R0-DEC-05`，10 周期/年回满 4096）** | 草案 §2；〔R0:C-02/SYS-0068〕；`price.hpp:59-88`；`economy.cpp:4338-4367,5776-5787` |
| 经济 | 价格范围 Q12 / 劳动平滑 / 预模拟 | `[1, 2^24]`；1.0；200–800 步（配置、非构建宏） | `price.hpp:59-88`；`economy.cpp:1051-1070` |
| 经济 | 工坊排队 / 匹配截断 / 预留 TTL | 10/工坊；行×列 ≤20–32；60–120 s | `StockManager.cpp:130-260`；`Inventory.cs:23` |
| 经济 | 粮仓例 / 消费层级 / 税率 | Grain 40/120/240；生存→发展 2 层；0–30% | 草案 §2；专题 09 P10 |
| 经济 | 贸易发车 / 调量 / 衰减 | ≤1 车/路线/周期；0.01×(0.1+0.001·vol)；×0.95 | `economy_trade_routes.cpp:165-312` |
| 生态 | PFT / 月度弛豫（参考） / `veg` 再生 | 4 类派生；0.005/月；10 tick 增量（活跃块） | `plant-simulation.lua:38-60`；第 02 册 |
| 生态 | `recover` 初值 / 补种 / 迟滞 | `years_to_mature×4`（≤20 季）；10%/季；连续 2 季 | 第 02 册 §6；`succession.ts:72,185-193` |
| 生态 | NPP / 承载量 | 每季 100 tick；Q10 0..1024 查表；缓存失效按 `env_version` | `diet-breadth-model.lua:79-113`；R-WG §3.7 |
| 生态 | 物种容量（M-01/M-04） | 档位容量 C0=40/C1=150/C2=300+；里程碑 40→120→300–500；全局上限 512 种 / 2,048 变体 `[推断]`；`evolve_from` 权威 `assets/species/_lineage.ron` | M-01/M-04；〔R0:C-04/TIER-01…03〕；草案 04 §9；专题 02 R10 |
| 生态 | Auto-Evo 突变 / 递归 / 候选 / 存活阈值 | 100 点；≤3；20；`min_viable=5`；谱系阈值 0.25 | `Constants.cs:1331,1576,1661`；`ModifyExistingSpecies.cs:30`；`SimulationParameters.h:133` |
| 生态 | 存量层 | 每 50 tick；`extinct_threshold=0.04`；`growth_speed=0.01`；再引入 1%/年 | `planet.params.ron:200-217`；草案 04 §8.2 |
| 社会 | LifeEvent 阈值 / 冷却 / 每角色 | 0.5；婚配 12 季/晋升 2 季/继承 0；≤1/季 | `systems.py:782-835`；专题 16 参数表 |
| 社会 | 关系漂移 / 阈值·迟滞·冷却·回归 | 0.10/季；`[−60,−25,25,60]`；迟滞 10；12 季；1–2/年 | `systems.py:621-672`；`28:config.yml:147-175` |
| 社会 | 观察者传播 / `Belief` 容量 | 1 跳；90/70；每实体 ≤16 条 | `close_relation_event_service.py:15-58`；草案 06 §7.2 |
| 记事 | 编年史软上限 / 裁剪 / 桶 / 里程碑 | 600/政权、2000 全局；4000 tick；5/20 年；≤12 条 | `ChronicleManager.cs:176-214`；专题 16 P3 |
| 记事 | 事件热/温/冷 / `importance` / 个人史 | 2 年/20 年/按年；≥40 进编年史；≤50 条/人、≤80 字 | 专题 16 P5；`reports/33-zhulu-rebuild/REPORT.md:349` |
| 记事 | Sifting 阈值 / top-k / 去重 | salience ≥0.6 或 top 20/年；同角色同规则 5 年 | 专题 16 P4 |
| LLM | 信号量 / 每日预算 / 重试 / 超时 | 4（1–16）；400 calls / 300k tokens；≤2；20 s | 专题 17 参数表 |
| LLM | 故事触发概率（起点） | 战斗 0.4、关系 0.6、社交 0.08、福运 0.50、聚会 1.0 | `28:config.yml:105-122` |
| LLM | 外交裁判范围 | `relation_delta[−10,20]`；`economy_delta[−0.02,0.03]`；`domestic_events ≤1` | `29:ai_service.py:847-921` |
| 预算 | 1024² 默认档 / 阶段 7 `Cycle` / 各子项 | 单步 P95 ≤4.00 ms（常规 2.32 / 峰值 4.00）；`Phase::Cycle` 常规 0.20 / 峰值 0.30 ms（`BUD-CYC`）；子分配见主册 §1.6 `[推断]`；旧 0.40 ms 已 deprecated | 〔R0:C-04/STG-SUM、STG-7、BUD-CYC〕；`PERF_BUDGET.md` v1.1 |

## C. 验收/测试矩阵（跨子系统；编号与主册 §2.10/§3.9/§4.9/§5.7/§6.5/§7.9 对应）

| 优先级 | 编号 | 层 | 用例要点 | 类型 |
|---|---|---|---|---|
| P0 | CIV-01 | 文明 | 政权闭环六测试（三国十聚落/末城/继承/停战/议案撤销/幸存者） | 逻辑/回归 |
| P0 | CIV-02 | 文明 | 成立六条件 + 抽签；缺一不成立 | 逻辑 |
| P0 | CIV-03 | 文明 | `opinion_is_explainable`（含日志压缩后） | 不变量 |
| P0 | CIV-04 | 文明 | `succession_is_stable` 正/反序同结果 | 不变量 |
| P0 | CIV-05 | 文明 | 疆域局部重算界、同距 tie-break、双归属语义、`TerritoryStats` | 逻辑/性能 |
| P0 | CIV-06 | 文明 | 稳定度惯性、一次性加成清零、档位不参与分支 | 逻辑 |
| P0 | CIV-07 | 文明 | 附庸防链、条约到期、`Tribute` 守恒 | 逻辑 |
| P0 | CIV-08 | 文明 | 战争真实人/唯一 `kill`/断粮/守方大胜结算/白和边界 | 逻辑 |
| P1 | CIV-09 | 文明 | 改朝清理；读旧档再推进时间单调 | 回归 |
| P1 | CIV-10 | 文明 | 命名确定、盐重抽、级联改名不扰动他流 | 逻辑/确定性 |
| P1 | CIV-11 | 文明 | 文化/技艺传播双向只掷一次；小组抽样 | 确定性/性能 |
| P1 | CIV-12 | 文明 | 删并/易主/改名后引用重映射无悬空；`auto=false` 受保护 | 回归 |
| P0 | ECO-01 | 生态 | 群系**后者覆盖**（`priority` 升序、兜底置首、后匹配覆盖前者）、`priority` 唯一、覆盖率/遮蔽报告（M-02） | 加载期/逻辑 |
| P0 | ECO-02 | 生态 | 演替留种/补种/迟滞/再着火 | 逻辑 |
| P0 | ECO-03 | 生态 | NPP/承载量 Q10 金值、缓存失效 | 确定性 |
| P1 | ECO-04 | 生态 | 存量能量守恒、灭绝阈值、再引入 | 不变量 |
| P0 | ECO-05 | 生态 | Auto-Evo 100 代金值；1 vs 8 线程；关闭时零副作用 | 确定性 |
| P1 | ECO-06 | 生态 | 物种上限、墓碑归档、跨档才新建 `SpeciesId` | 逻辑 |
| P1 | ECO-07 | 生态 | 变异带边界、代价项、UI 差异一致 | 逻辑 |
| P1 | ECO-08 | 生态 | `ExternalEffect` 入档/合并/表现重建/玩家保护 | 回归 |
| P0 | ECO-09 | 生态 | 干旱→`short`→`Famine`→救济退出；瘟疫目标人口/免疫；蝗灾触发 | 端到端 |
| P1 | ECO-10 | 生态 | 无每格 ECS/全局随机/无种子路径/重复库存 | 静态扫描 |
| P0 | ECO-11 | 经济 | 保管/市场/在途守恒；`TaxLedger` 对账 | 不变量 |
| P0 | ECO-12 | 经济 | 补货四过滤 + 40 tick 截止点 | 逻辑 |
| P0 | ECO-13 | 经济 | 价格金值/方向/置信度先 ratio 后写；`exp_pb` 平滑 | 确定性 |
| P0 | ECO-14 | 经济 | 配方缺料/输出满/概率和/加载校验 | 逻辑/加载期 |
| P1 | ECO-15 | 经济 | 贸易价差/回执传播/单路线单发车/禁运 | 端到端 |
| P1 | ECO-16 | 经济 | 税收—稳定度曲线、债务、税基流失 | 逻辑 |
| P0 | NAR-01 | 社会 | LifeEvent 加权否决概率、阈值、加权抽 1、冷却/互斥/索引/每季 ≤1 | 逻辑/确定性 |
| P0 | NAR-02 | 社会 | `execute→record→notify`；失败写 `LifeEventBlocked`；`seq` 提交分配 | 逻辑 |
| P0 | NAR-03 | 社会 | 关系有向不对称、漂移/冲击/迟滞/回归、规则可逆 | 不变量 |
| P0 | NAR-04 | 社会 | 编年史三级/裁剪软上限/亡国归档/个人里程碑 | 逻辑/性能 |
| P1 | NAR-05 | 社会 | 观察者 1 跳传播、读取重写、`Belief` 容量、决策只读 belief | 逻辑 |
| P0 | NAR-06 | 社会 | 100 年（40,000 tick）固定种子事件哈希一致；存读档后 400 tick 哈希一致 | 确定性/回归 |
| P0 | NAR-07 | 社会 | Sifting（`STORY_SIFT` 0x0089，阶段 8，事件驱动/400，只读）≥5 条模式命中；`cited_fact_ids ⊆ thread.events`；5 年去重；加载校验 | 功能 |
| P0 | NAR-08 | 社会 | 1,000 万事件（压力档；默认档约 120–300 万）查询 <5 ms/“某人一生”、<20 ms/“类型+年”（目标） | 性能 |
| P0 | LLM-01 | LLM | 默认关闭零请求、零段 21/22、`world_hash` 不变 | 回归 |
| P0 | LLM-02 | LLM | `test_mode` 失败封闭、零网络 | 单测 |
| P0 | LLM-03 | LLM | 录制回放 Strict 一致（D11、`C-04/GATE-15`；段 21/22）；miss 策略；Template 降级 | 确定性 |
| P0 | LLM-04 | LLM | 种子化触发一致；回放不重掷 | 确定性 |
| P0 | LLM-05 | LLM | 候选 ⊆、双层 clamp、`last_rejected` 回灌 | 逻辑 |
| P0 | LLM-06 | LLM | `cited_fact_ids` 校验、输入外专名 warning/拒绝 | 逻辑 |
| P0 | LLM-07 | LLM | 预算/熔断/只写一次 `Fact::LlmBudgetExhausted` | 逻辑 |
| P1 | LLM-08 | LLM | 401/403 立即熔断；429/5xx 退避；超时中止；解析重试 | 故障注入 |
| P1 | LLM-09 | LLM | 提示注入不改变 schema；内容/格式隔离 | 安全 |
| P1 | LLM-10 | LLM | 读档不翻变（`NarrativeLog` 逐字节） | 回归 |
| P1 | LLM-11 | LLM | warnings 与 raw↔sanitized 差分一致；审计字段齐全 | 逻辑 |
| P1 | LLM-12 | LLM | prompt 枚举/范围与引擎常量逐字段一致 | 契约 |

## D. 基准与命令清单（建议写入 13/14 章与 CI）

| 命令 | 规模/参数 | 目标 | 抽样方式 | 状态 |
|---|---|---|---|---|
| `wb_headless bench-price --markets 200 --goods 16 --cycles 1000` | 200×16×40 tick | <0.08 ms/周期 | 中位数+p95 | `[待验证]` |
| `wb_headless bench-restock --settlements 200 --policies 4` | 200 聚落 | <0.08 ms/40 tick | 同上 | `[待验证]` |
| `wb_headless bench-life-events --named 2000 --abstract 20000 --years 100` | 2,000 具名 | <0.3 ms/tick 摊薄 | 同上 | `[待验证]` |
| `wb_headless bench-chronicle --events 100000 --compact` | 10 万条 | 裁剪 <2 ms/十年 | 同上 | `[待验证]` |
| `wb_headless bench-sift --events 1000000 --patterns 10` | 100 万事件、10 规则 | 增量并入阶段 8 `BUD-EVT`（0.10/0.15 ms）内 ≤0.05 ms 摊薄；离线重算 <500 ms | 中位数+p95 | `[待验证]` |
| `wb_headless bench-auto-evo --regions 256 --species 64 --gens 100 --threads 1,8` | 256 区×64 种×100 代 | 确定一致；单步 5–20 ms；每代 ≤2 s/区 | 同种子比对 | `[待验证]` |
| `wb_headless sim --seed 135 --size 1024 --years 100 --months 12 --dump events.jsonl,chronicle.txt,markets.csv` | 1024²、100 年、默认档 | 金值哈希、无 OOM/无 panic；事件量：默认档 ≈120 万具名事件（2,000 具名×1.5/季×4×100）＋聚落级统计群体事件；压力档（20,000 具名）1,000–1,500 万 | 3 次 | `[待验证]` |
| `wb_headless sim --seed 135 --llm-replay strict` | 有录制时 | D11（外部输入回放）/`GATE-15`：`world_hash` + `NarrativeLog` 哈希一致；miss 报错；content/rule 不一致拒载（D10） | — | `[待验证]` |
| `wb_headless bench --persons 2000 --size 1024 --years 50`（阶段 7 探针） | 默认档 | 阶段 7 `BUD-CYC` 常规 ≤0.20 / 峰值 ≤0.30 ms（`C-04/STG-7`）；整步 P95 ≤4.00 ms（`GATE-09`）；PathQueue p95 ≤1.0 ms（`GATE-08`）；含降级切换计数 | 中位数+p95 | `[待验证]` |

**过程指标（必须输出 JSON）**：`events_by_kind_per_year`、`life_events_fired`/`life_events_blocked`、`relations_active`、`chronicle_len_max`、`sift_threads_new`、`market_updates_ms`、`restock_jobs_spawned`、`territory_recompute_count`、`territory_visited_cells`、`eco_active_chunks`、`auto_evo_ms`、`npp_recompute_ms`、`llm_calls`/`llm_tokens`/`llm_fallback_rate`/`llm_breaker_tripped`、`deferred_count`。

## E. 开放冲突明细（主册 §10 的展开；R0 v0.3.1 对齐后的状态）

> 主进程已在 `CONTRACTS-R0.md` v0.2→v0.3.1（`R0-DEC-01…21`、F-01…F-12）与 `SHARED_CONTEXT.md` §9（M-01…M-06）中裁决/吸收：**E.1/E.2/E.3/E.4/E.5/E.8 已关闭**；**E.6/E.7 为遗留开放项**；E.9…E.12 为次要待澄清。下文保留原问题的证据与落点，便于 R2 审校回溯；已关闭项不再需要主进程动作。

### E.1 O-04-01 领土暖层与 `dist`（已关闭）

- **原问题**：`TerritoryChunk{settlement_owner u32, dist u8}` 5 B/格未进 `PERF_BUDGET.md` §3.1 内存表列；`dist` 是否入档/入哈希未定。
- **裁决落点**：`〔R0:C-01/W-03〕` 冻结 `TerritoryChunk` 为可选暖层（5 B/格，仅聚落块分配）；**仅 `settlement_owner` 入档（18B）并进 `world_hash`**；`dist` 为传播距离缓存，**不入档、不入哈希**（`C-01/D-06`），读档/聚落变化后重算。`C-04/MEM` 引言按“仅聚落块”另计（全分配 1024² +5 MiB、2048² +20 MiB，仍在 512 MiB/1 GiB 内）。
- **遗留提醒**：`C-04/MEM-01…04` 表列未单列 5 B 列（引言已注），13 章引用内存时注明“另计”，不擅改 R0 数字；读档重算 `dist` 耗时 `[待验证]`。
- **重访**：2048² 压力档内存逼近 2 GiB；读档重算 >3 s；密集城市群占用块 >80%。

### E.2 O-04-02 生态分频与 `BUD-CYC` 线项（已关闭）

- **原问题**：`PERF_BUDGET.md` §3.4 “生态分频（周期 4 或 10，待 C-11 注册表统一）”与专题 02/第 02 册不一致；`cycles` 0.40 ms 未给生态/承载量线项；Auto-Evo 后台预算未列。
- **裁决落点**：`〔R0:C-02/SYS-0060…0062、0073…0077、0017、0018〕` 与 `C-02/SYNC` 统一：`ECOLOGY` 4、`VEGETATION`/`GRAZE` 10、`LIFE_EVENT`/`SEASON`/`MIGRATION` 100、`YEAR_LEDGER` 400、`EVO` 400（可选默认关）、`CLIMATE` 100、`INTEGRATE` 8；`C-04/STG-7`、`BUD-CYC` 常规 0.20 / 峰值 0.30 ms（旧 0.40 废弃）；`EVO` 启用时计入 `BUD-CYC`，以固定工作量分片/可取消、未完成 `deferred`（`C-04/DEG-05` 原则）。
- **遗留提醒**：R0 只到 `BUD-CYC` 级；主册 §1.6 的 0.30/0.20 子分配为 `[推断]`，需 `wb_headless` 校准并在超限时按 `C-04/DEG-*` 处理。
- **重访**：阶段 7 实测超 0.30 ms 峰值；生态活跃块 >20%；NPP 每季 >2 ms。

### E.3 O-04-03 LLM 存档段与校验（已关闭）

- **原问题**：段 21/22 与 12 章段表对齐；`NarrativeLog` 的校验口径未定。
- **裁决落点**：`〔R0:C-03/SAVE-21 `narrative_log`、SAVE-22 `external_inputs`、SAVE-FOOTER `file_hash`、R0-DEC-08、C-04/GATE-06/15〕`（`CONFLICT_ADJUDICATION §F/F-07`）；段 0–22 唯一（BL-C-26 的 23–28 与 BL-C-23 段 26 `ops_receipts` 作废）；两段**不入 `world_hash`、入整档 `file_hash` 与回放等式（D11）**；`--llm-replay strict` 进 CI；旧档迁移由 12 章迁移器与金样负责（`R0-OPEN-06`）。
- **遗留提醒**：录制 JSONL 与段 22 是否去重 `raw`（段 22 只留 `key/parsed/prompt_hash/model`、`raw` 留在录制文件）属 24 章优化项，不影响本册契约。
- **重访**：录制体积 >存档预算 10%；回放 miss 率上升。

### E.4 O-04-04 Sifting 时机与预算（已关闭）

- **原问题**：sifting 在线增量 vs 离线查询；预算归哪一相位。
- **裁决落点**：`〔R0:C-02/SYS-0089 `STORY_SIFT`：阶段 8 `Phase::Event`、事件驱动 + 可选 400、只读事件账本、`BUD-EVT`〕`（`CONFLICT_ADJUDICATION §F/F-06`）；`CHRONICLE` 0x0082、`EVENT` 0x0080、`FACT_ARCHIVE` 0x0081、`HASH` 0x0086 同属阶段 8。**不占阶段 7 `Cycle`**。主册 §6.3 的在线增量（`seq > cursor`，游标入档）落在阶段 8 / 每 400 tick 或事件驱动；全量重算/新规则回填/LLM 扩写只在面板或 `wb_headless` 离线。
- **遗留提醒**：`BUD-EVT` 0.10/0.15 ms 内的 sift 预算 `[推断]` ≤0.05 ms 摊薄；超限按 `C-04/DEG-05` deferred。
- **重访**：`BUD-EVT` 同 tick 拥塞；100 年历史首开面板 >200 ms；规则数 >50。

### E.5 O-04-05 人口术语（已关闭）

- **原问题**：默认档 20,000 是否叫“统计群体”还是“抽象乡民”；压力档 200,000 的口径。
- **裁决落点**：`〔R0:C-04/TIER-01…04〕` 与主进程裁决：**默认档 20,000 = 统计群体（单位）**（聚合层、无个体名册行）；**压力档 200,000 = 抽象人口（AbstractCitizen）**（仅压力档、HUD 显式标注）；只有 2,000 `Named` 具名个体持 `PersonId` 名册行与逐人 LifeEvent。本册已全文改写，不再用“抽象乡民”指代默认档。
- **遗留提醒**：术语表登记由主进程完成（本册不碰其他文档）；统计群体按需“提前物化/晋升”走 `SPAWN`（0x008D，经 `DeferredOps`）/`DEFERRED`（0x0054）。
- **重访**：需求“点开统计群体成员查一生”；压力档预算变化。

### E.6 O-04-06 饥荒/瘟疫/个体病亡跨章“一状态一写者”（PARTIAL / OPEN）

- **证据**：草案 08 §2 `FamineState`（`:113-127`）；`research-weather-disaster-powers.md` §3.8 说“不新建状态机，复用 08 的 FamineState”，§3.9 定义 `PlagueRun` 与“具名个体 sick 标记”；15 章（战斗/疾病）与 06 章也涉及 `DeathCause`/`sick`。R0 已定天气灾害→段 16C、信仰→段 16D、`FAITH` 结算 owner＝21 章（`C-02/SYS-006E`、`R0-DEC-06`）。
- **建议**：冻结：**08/经济**唯一拥有 `FamineState`；**21 章**唯一拥有 `PlagueRun`/`Drought`/`Locust` 实例，只向经济输出 `short`/`target_pop`/`crop`；**06/15** 唯一拥有具名 `sick` 与 `kill`；所有面板只读；跨章 `Fact` 共用 `EventId`。
- **需主进程行动**：把“一状态一写者”写入 `CONFLICT_ADJUDICATION.md` 或 08/21/15 章交叉引用。
- **重访**：出现“同一聚落两套饥荒/瘟疫计数”或面板与账本不一致；21 与 08 并行实现时。

### E.7 O-04-07 文化对象范围（OPEN）

- **证据**：`research-humans-labor-civ-economy.md` §4.5(a) 建议 `Culture{prefs[8], activities[6], knowledge[8], discoveries}` 双缓冲 + 渐变；专题 08 C7 裁决“个体层为唯一事实，聚落→格只读派生覆盖层，不另立逐格文化模拟”。R0 只定 `CULTURE` 0x006D（阶段 7、周期 40）为文化扩散系统、`FAITH` 0x006E owner＝21 章，未定 `Culture` 是否持可变向量。
- **建议**：轻量 `Culture` 定义对象（名称/语言/颜色/`NameBase`/`taboo_tags`/父文化），个体持 `CultureId`；**不设逐格文化场、不设 knowledge/discoveries 向量**（知识归 `Person.skills`＋政权 `TechState`/`tech.ron`）；偏好若需要作 `Culture` 数据表只读修正项；不加每格字节、不双缓冲。
- **需主进程行动**：08 章 R1 owner 确认，避免 08/22 章两套文化模型。
- **重访**：需要“文化渐变/同化进度条”或“文化圈覆盖层连续权重”；M12+ 宗教/文化扩展。

### E.8 O-04-08 Auto-Evo 默认值与开局预热（已关闭·默认值）

- **裁决落点**：`〔R0:C-02/SYS-0076 `EVO`：阶段 7 `Cycle`、周期 400、可选默认关 `enabled=false`、`BUD-CYC`；R0-DEC-07〕`；`freq.ron` 中 `EVO` 条目保留并置 `enabled=false`（`C-02/§2.3`）。本册默认 `prewarm_generations=0`（开局只做 NPP/植被/存量初始化，不跑 Auto-Evo；此默认值为本册建议，非 R0 明文）。启用走显式配置或“纪元/编辑器/时间跳跃”，以固定工作量分片/可取消；`ExternalEffect` 契约与“固定种子 100 代金值”先于启用完成。
- **重访**：玩家反馈“物种永不变化”；需要“开局已有千年演化史”的剧本；Auto-Evo 影响 `world_hash` 的开关语义需回归。

### E.9–E.12 次要待澄清（OPEN）

- **E.9（O-04-09）科技/时代**：R0 未展开；建议 08 章 R1 owner 明确“首版只有 `tech.ron` DAG + 时代作为数据标签，不做知识分层”或给出最小增量（研究稿 D-08-11，P2）。
- **E.10（O-04-10）外交日志压缩**：折中为压缩条目保留 `tick_min..tick_max`/`count`/`amount_sum`，`opinion_is_explainable` 对压缩前后都成立；或仅压缩 `Decay`；需草案 §6 补注。
- **E.11（O-04-11）出征士兵归属**：建议仍计入原聚落 `members`、状态 `OnCampaign`、军粮由军队补给扣、不重复领聚落口粮；06/08 章各加测试。
- **E.12（O-04-12）Sifting 输入粒度**：R0 `STORY_SIFT` 只读事件账本、`CHRONICLE` 仅索引/投影，未定粒度；建议从全量 `EventRecord` 匹配、展示优先引用编年史条目；性能不足可降为编年史优先。

## F. 锚点全表（按主题分组；合计 155 条）

### F.1 文明/政治/外交/战争/命名

| # | 锚点 | 符号/内容 |
|---|---|---|
| 1 | `草案:08-文明经济与政权.md:23-50` | 名册派生 `members`/`population` |
| 2 | `草案:08-文明经济与政权.md:52-129` | 40 tick 周期、`floor/target/ceiling`、`plan_restock`、四过滤、`distribute_food`、饥荒 |
| 3 | `草案:08-文明经济与政权.md:168-198` | 文化四路径、`trade_diffusion` |
| 4 | `草案:08-文明经济与政权.md:200-276` | 成立六条件、忠诚、密谋、继承 |
| 5 | `草案:08-文明经济与政权.md:278-291` | `opinions`、`OpinionDelta`、`Treaty` |
| 6 | `草案:08-文明经济与政权.md:292-356` | 议案迟滞/宽限/证据 |
| 7 | `草案:08-文明经济与政权.md:357-443` | 动员、接触战、占领/迁都/分裂、`SurvivorFate` |
| 8 | `草案:08-文明经济与政权.md:445-481` | 灭亡归档、`RealmArchive` |
| 9 | `草案:08-文明经济与政权.md:483-523` | 181 桶距离场、双归属、局部重算、四图层 |
| 10 | `草案:08-文明经济与政权.md:539-546` | 政权闭环六测试 |
| 11 | `03-worlds:Assets/Scripts/WorldEngine/Polities/PolityProminence.cs:12-31` | prominence 向量 |
| 12 | `03-worlds:Assets/Scripts/WorldEngine/Polities/PolityProminenceCluster.cs:73-88` | `RunCensus` 赋值覆盖（反例） |
| 13 | `03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265-2476` | 自适应跨度、闭式人口 |
| 14 | `03-worlds:Assets/Scripts/WorldEngine/Territory.cs:166-268` | 领土增量维护 |
| 15 | `03-worlds:Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecision.cs:191-294` | 加权随机决策 DSL |
| 16 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:1347-1496` | 事件循环/跳日期 |
| 17 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:2272-2285` | 瞬态 toast、无持久历史（反例） |
| 18 | `25-fantasy-map-generator:src/model/political/states-generator.ts:456-522,733-736` | 预算 Dijkstra、附庸采样 |
| 19 | `25-fantasy-map-generator:src/model/society/religions-generator.ts:1071-1080,1215-1222` | 宗教三值扩张、`getPassageCost` |
| 20 | `25-fantasy-map-generator:src/model/society/names/meanings.ts:163-196` | `Meaning.compose` |
| 21 | `25-fantasy-map-generator:src/model/society/names/toponyms-generator.ts:717-725` | 盐值重抽/重名 |
| 22 | `25-fantasy-map-generator:src/model/story/events.ts:248-258` | 事件账本单写入/二分/自愈 |
| 23 | `25-fantasy-map-generator:src/data/diplomacy.ts:13-70` | 9 态关系、逆关系、关税表 |
| 24 | `25-fantasy-map-generator:src/model/political/stability.ts:23-34` | 静态线性稳定度（反例） |
| 25 | `33-zhulu-rebuild:Scripts/Domain/StabilityManager.cs:68,163-172` | 稳定度惯性、税收/忠诚管道 |
| 26 | `33-zhulu-rebuild:Scripts/Domain/OrthodoxMandateManager.cs:226-346,330-335` | 天命目标/惯性/六档 |
| 27 | `33-zhulu-rebuild:Scripts/Domain/ChronicleManager.cs:9-31,75-130,176-214` | 编年史分级/25 年桶/软上限 600 |
| 28 | `33-zhulu-rebuild:Scripts/Domain/WarScoreRules.cs:11-71` | 战争分数/白和/求和意愿 |
| 29 | `33-zhulu-rebuild:Scripts/Domain/VassalManager.cs:34-55,131-149` | 附庸防链式、随宗主参战 |
| 30 | `33-zhulu-rebuild:Scripts/Domain/NoHeirResolver.cs:61-75` | 无嗣三结局 |
| 31 | `33-zhulu-rebuild:Scripts/Domain/DynastyObserver.cs:90-104` | 改朝清理 |
| 32 | `33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-40` | FNV 稳定随机 |
| 33 | `33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:68-96,220-262` | 异步队列/主线程落库/熔断 |
| 34 | `33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:24-46` | 评语入快照、读档不翻变 |
| 35 | `33-zhulu-rebuild:Scripts/Interop/LlmPromptBuilder.cs:6-24,95-124` | 只给事实、候选集 |
| 36 | `33-zhulu-rebuild:Scripts/Interop/LlmResponseValidator.cs:60-92` | 候选集 `⊆` 校验 |
| 37 | `33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:294-306` | LLM 段入快照 |
| 38 | `17-project-alice:src/ai/ai_campaign.cpp:83-104` | 宿敌条件恒假（反例） |
| 39 | `17-project-alice:src/gamestate/dcon_generated.txt:6207-6290` | POP 汇总数组 |
| 40 | `32-worldbox-mcp:docs/game-api-notes.md:15-183,326` | WorldBox 对象面（第三方观测） |
| 41 | `34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:395-439` | 文明对象钩子面（第三方） |
| 42 | `16-veloren:rtsim/src/data/actor.rs:38-52` | `ActorId` 跨模式保身份 |
| 43 | `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-120` | 错峰 + 累计 dt |
| 44 | `16-veloren:world/src/civ/mod.rs:34-42` | 生成期 48 文明/16 阵营 |
| 45 | `01-ashfolk:src/simulation/society/rivalry/relations.ts:20-45,59-73,105-116` | 立场滞回、指数回归 |
| 46 | `13-widelands:src/logic/player.h:222-238` | 军事影响场领土 |
| 47 | `02-gaia-maker:src/planet/civ.rs:176-200` | `OnceLock` 双重 init/反向选表（反例） |
| 48 | `02-gaia-maker:src/planet/war.rs:8-30` | 简化战争机 |
| 49 | `04-songs-of-foss:sote/game/entities/world.lua:137-148,772-773` | 经度错峰月结 |
| 50 | `w06-modloader-wiki:web_refs/w06-modloader-wiki/Mod进阶教程2-监听与处理.md:22-28` | 官方事件面 |
| 51 | `36-df-structures:df.army.xml:30-40` | 轻量军队成员 |
| 52 | `18-cataclysm-dda:src/horde_entity.h:18-45` | 离屏代理 |
| 53 | `reports/33-zhulu-rebuild/REPORT.md:141-155,291,299-308,331-349` | 年度分帧、防振荡、赔款、详细个人史 |

### F.2 经济/贸易/生产

| # | 锚点 | 符号/内容 |
|---|---|---|
| 54 | `17-project-alice:src/economy/price.hpp:13-51,59-88` | 价格反馈环、速度/平滑、数值范围 |
| 55 | `17-project-alice:src/economy/economy.cpp:1051-1070` | `presimulate`（NDEBUG 730 步） |
| 56 | `17-project-alice:src/economy/economy.cpp:4338-4367,4966,4983` | 期望/实际购买概率、满意度 |
| 57 | `17-project-alice:src/economy/economy.cpp:5776-5787` | 价格/置信度更新、ratio 先算 |
| 58 | `17-project-alice:src/economy/economy.cpp:3121` | 国家×国家贸易矩阵（O(nation²) 反例） |
| 59 | `17-project-alice:src/economy/economy_trade_routes.cpp:165-312` | 贸易路线调量 |
| 60 | `17-project-alice:src/economy/economy_production.cpp:2040-2055` | 就业梯度/满意度门槛 |
| 61 | `17-project-alice:src/economy/demographics.cpp:2113-2137` | 交错月更、POP 量化 |
| 62 | `16-veloren:world/src/site/economy/mod.rs:851-852,886-910,912-954` | 价值迭代、surplus 重复库存、站间贸易 |
| 63 | `16-veloren:world/src/site/economy/context.rs:37-38,211` | 离线 2000 步、`Economy::tick` |
| 64 | `16-veloren:world/src/lib.rs:169-171` | 运行期空 tick（反例） |
| 65 | `16-veloren:world/src/site/economy/map_types.rs:25-120` | `GoodMap` 定长 24 |
| 66 | `12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1933-1935,1950-2011,655-672` | `Consume` 效率、进度、休眠 |
| 67 | `09-goblin-camp:Source/Mechanism/StockManager.cpp:130-260` | 最低库存派单、80% 扣减、每坊 10 |
| 68 | `09-goblin-camp:Source/Mechanism/Construction.cpp:795-866` | 搬运前置链、缺料 `pop_front`（反例） |
| 69 | `09-goblin-camp:Source/Task/JobManager.cpp:376-518` | 有界匈牙利匹配 |
| 70 | `10-project-porcupine:Assets/Scripts/Models/Buildable/Components/Workshop.cs:177-288` | 输入槽→加工→输出槽 |
| 71 | `10-project-porcupine:Assets/Scripts/Models/Inventory/Inventory.cs:23,102-140` | 120 s TTL 认领 |
| 72 | `06-rim-rs:crates/rimworld_sim/src/reservation.rs:84-124` | 预留管理 |
| 73 | `06-rim-rs:crates/rimworld_sim/src/work.rs:129-173,534-656` | 工作优先级、`try_issue_job` |
| 74 | `13-widelands:src/economy/economy.cc:1370-1389` | 旗路网平衡 |
| 75 | `13-widelands:src/economy/request.cc:282-323` | 请求优先级公式 |
| 76 | `13-widelands:src/logic/map_objects/tribes/production_program.cc:1231` | 生产程序 DSL |
| 77 | `25-fantasy-map-generator:src/model/economy/trade.ts:19-27` | 纯函数价格 |
| 78 | `25-fantasy-map-generator:src/model/economy/markets-generator.ts:13-17,344-355` | 订单簿/毛利上限 |
| 79 | `08-dwarfcorp:DwarfCorp/Components/AI/DwarfAI.cs:458-528,609-622` | 欠薪→想法→罢工/离职 |
| 80 | `19-citybound:cb_simulation/src/economy/households/mod.rs:321-456` | 家庭 top5 缺口→市场 |
| 81 | `19-citybound:cb_simulation/src/economy/market/mod.rs:10-34,148-233` | 固定报价、deal_usefulness |
| 82 | `23-thrive:src/auto-evo/simulation/MichePopulation.cs:289-447` | 能量守恒式人口（邻域） |
| 83 | `reports/17-project-alice/DEEP_DIVE_pop_economy_threads_SUMMARY.md` | NDEBUG 纠错来源（以源码 1058-1062 为准） |
| 84 | `synthesis/blueprint/research-humans-labor-civ-economy.md:735-792` | T0–T3、价格公式、贸易、税 |

### F.3 生态/演化

| # | 锚点 | 符号/内容 |
|---|---|---|
| 85 | `23-thrive:src/auto-evo/Miche.cs:213-309` | `InsertSpecies`/`WeightedComparedScores` |
| 86 | `23-thrive:src/auto-evo/steps/GenerateMiche.cs:43-73` | Miche 骨架与压力权重 |
| 87 | `23-thrive:src/auto-evo/simulation/MichePopulation.cs:399-447` | 叶能量→人口、`min_viable=5` |
| 88 | `23-thrive:src/auto-evo/steps/ModifyExistingSpecies.cs:30,82-117` | 定向突变、20 候选、递归 3 |
| 89 | `23-thrive:src/auto-evo/AutoEvoRun.cs:53-89,336-379,673` | 状态机、ExternalEffect、并发与默认随机 |
| 90 | `23-thrive:src/auto-evo/steps/CalculatePopulation.cs:67-69` | 未设种子（反例） |
| 91 | `23-thrive:simulation_parameters/Constants.cs:1331,1576,1603-1604,1637,1661,1690` | 突变/存活/能量/多细胞/递归/告警常量 |
| 92 | `23-thrive:src/general/utils/WorldSeed.cs:33,46` | `WorldSeed.Derive` |
| 93 | `24-alien:source/Data/EngineConstants.h:7-29` | 分频 3/6/10/100、神经网 16/12 |
| 94 | `24-alien:source/Engine/Impl/Kernels/MutationProcessor.cuh:2576-2599` | 谱系阈值 0.25 |
| 95 | `24-alien:source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:104-130` | 原子随机/不可复现（反例） |
| 96 | `24-alien:source/Data/SimulationParameters.h:121-123,133` | 死亡概率、能量、谱系阈值 |
| 97 | `24-alien:source/Engine/Impl/Kernels/NeuronProcessor.cuh:143-175` | 12×16 int8 神经网络 |
| 98 | `02-gaia-maker:src/planet/animal.rs:44-158,212-260` | 存量 Logistic、`evolve_from`、适宜度 |
| 99 | `02-gaia-maker:src/planet/sim.rs:198-240` | 演化表加载/触发 |
| 100 | `02-gaia-maker:src/planet/biome.rs:194-265` | 组系迟滞相变 |
| 101 | `02-gaia-maker:assets/planet.params.ron:200-217` | 演化概率/经验/灭绝阈值 |
| 102 | `01-ashfolk:src/simulation/nature/succession.ts:25-34,72,185-193` | 顶极哈希、72 天、访问预算 |
| 103 | `01-ashfolk:docs/plan.md:685-694` | 数据表非模块、不做 GPU compute |
| 104 | `04-songs-of-foss:sote/game/ecology/plant-simulation.lua:38-60` | 四类 PFT 乘子 |
| 105 | `04-songs-of-foss:sote/game/entities/world.lua:412-415` | 月度弛豫 0.005 |
| 106 | `04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-472` | 42 群系有序表（后匹配覆盖） |
| 107 | `04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109` | 后匹配覆盖实现 |
| 108 | `04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:65-113` | NPP/觅食/`foragers_limit` |
| 109 | `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:390-451,632-698,961-980` | 承载力、迁徙、局部哈希 RNG |
| 110 | `05-stella-dei:src/simulation/planet.zig:786-796` | 并行写-写竞争（反例） |
| 111 | `26-worldengine:worldengine/generation.py:218-233` | 100 子种子 |
| 112 | `26-worldengine:worldengine/simulations/biome.py:10-116` | Holdridge 7×8 分类 |
| 113 | `21-sandspiel:crate/src/lib.rs:28-36,41-48,180-232` | 4B Cell、`Math.random`（反例）、写戳 |
| 114 | `22-sands-of-rust:src/rules.rs:14-62` | 2×2 BCA 四相位 |
| 115 | `37-procgen-links:reports/37-procgen-links/external/_extracted/50.md:140-152` | LV 扩散公式（仅参考） |
| 116 | `synthesis/blueprint/research-worldgen-climate-gridphysics.md:420-474` | 演替/NPP/生态事件 |
| 117 | `synthesis/blueprint/research-weather-disaster-powers.md:625-653` | 干旱/饥荒/瘟疫/蝗灾 |

### F.4 社会叙事/编年史/观察者/LLM

| # | 锚点 | 符号/内容 |
|---|---|---|
| 118 | `27-neighborly:src/neighborly/life_event.py:288-331,351-473` | LifeEvent 三件套、历史优先、个人史 |
| 119 | `27-neighborly:src/neighborly/systems.py:621-672,782-835` | 关系漂移、月度抽签 |
| 120 | `27-neighborly:src/neighborly/components/relationship.py:20-70` | 有向关系边 |
| 121 | `27-neighborly:src/neighborly/helpers/relationship.py:74-97,206` | 查询即建边、移除 bug（反例） |
| 122 | `27-neighborly:src/neighborly/effects/effects.py:180-249` | 可逆效果束 |
| 123 | `27-neighborly:src/neighborly/data_analysis.py:128-150` | 导出丢 payload（反例） |
| 124 | `27-neighborly:src/neighborly/plugins/default_events.py:400-425,612-630` | 无冷却/互斥反例 |
| 125 | `28-cultivation-world-sim:src/classes/event.py:14-45` | `is_major/is_story` |
| 126 | `28-cultivation-world-sim:src/classes/event_storage.py:91-150` | 事件/观察者四表 |
| 127 | `28-cultivation-world-sim:src/classes/close_relation_event_service.py:15-58` | 1 跳传播 90/70 |
| 128 | `28-cultivation-world-sim:src/classes/event_renderer.py:10-42` | 观察者视角重写 |
| 129 | `28-cultivation-world-sim:static/config.yml:105-122,147-175` | 故事概率、关系阈值/迟滞/冷却 |
| 130 | `28-cultivation-world-sim:src/classes/ai.py:50-120` | 单次 JSON 提案 |
| 131 | `28-cultivation-world-sim:src/classes/action/param_options.py:11-40,220-247` | 动态参数候选上限 20 |
| 132 | `28-cultivation-world-sim:src/classes/core/avatar/action_mixin.py:74-124` | 二次 `can_start` |
| 133 | `28-cultivation-world-sim:src/utils/llm/client.py:281-293,325,380,444,473-496` | 网关/信号量/超时/重试/test_mode |
| 134 | `28-cultivation-world-sim:src/utils/llm/test_mode_fallbacks.py:41-77` | 失败封闭 fallback |
| 135 | `28-cultivation-world-sim:src/classes/story_event_service.py:16-60` | 故事扩写（非 sifting） |
| 136 | `29-phos:backend/app/services/ai_service.py:622-701,847-921,924-960` | 解析层钳制、外交表演/裁判、摘要 |
| 137 | `29-phos:backend/app/services/game_engine.py:212-318,296-318,580-640,743-773` | 引擎层 clamp、延迟后果、外交效果 |
| 138 | `30-worldbox-llm:server.js:167-272,326-348,380-421` | 三级降级、双 system 隔离、诊断 |
| 139 | `30-worldbox-llm:test/server.test.js:370-378` | 格式隔离测试 |
| 140 | `36-df-structures:df.history_event.xml:153-292` | 134 类历史事件 |
| 141 | `36-df-structures:df.history.xml:233-252` | `world_history` 索引向量 |
| 142 | `36-df-structures:df.history_collection.xml:28-70` | 事件集合 |
| 143 | `36-df-structures:df.personality.xml:1326-1340,1408-1415,1462-1467` | 需求/情绪/记忆槽 |
| 144 | `36-df-structures:df.region.xml:449-466` | `entity_population` |
| 145 | `08-dwarfcorp:DwarfCorp/Components/AI/DwarfThoughts.cs:55-72` | `Happiness=50+ΣThought` |
| 146 | `16-veloren:rtsim/src/data/report.rs:25-63`、`sentiment.rs:109-150` | TTL/容量上限 |
| 147 | `35-dfhack:library/modules/EventManager.cpp:427-440,1300-1312` | 轮询差分（仅兜底） |
| 148 | `13-widelands:src/logic/replay.cc:53-268`、`src/logic/game.h:67-107` | 回放 + 同步校验 |
| 149 | `17-project-alice:tests/determinism_tests.cpp:95-119` | 双实例确定性测试 |
| 150 | `06-rim-rs:crates/rimworld_sim/src/sim.rs:1356-1460`、`hash.rs:8-39` | 哈希错峰 |
| 151 | `reports/27-neighborly/DEEP_DIVE_social_events_story.md:67-91,649-701` | 抽签细节、sifting 建议 |
| 152 | `reports/37-procgen-links/external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21` | Tarn Adams 一手出处缺失 |
| 153 | `synthesis/blueprint/research-multiplayer-mod-llm.md:931-1288` | LLM 叙述层：定位/数据流/接口/回放/预算/安全 |
| 154 | `synthesis/blueprint/PERF_BUDGET.md:119-208` | 三档内存/预算/降级 |
| 155 | `synthesis/blueprint/prototype-results.md:7-68` | sim-core 微基准与待验证 |

*（合计 155 条；其中 `project_id:path:line` 形式 130+ 条，覆盖 32 个项目 id、5 个专题与 4 份蓝图研究；契约引用以 CONTRACTS-R0 v0.3.1 为准。核验列见主册 §13.4 与专题原文；`32-worldbox-mcp`/`34-worldbox-multiplayer` 为第三方观测，`w06-modloader-wiki` 为社区文档，均只作旁证。）*

> 修订记录（2026-12-18，final-signoff 机械同步）：锚点全表标题改“合计 155 条”；`F-06/F-07` 移出 `〔R0:…〕` 括号；版本引用统一 R0 v0.3.1 / PB v1.1。
