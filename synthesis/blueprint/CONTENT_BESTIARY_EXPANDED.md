# 20 章内容设计文档：生物图鉴与交互规则（CONTENT_BESTIARY_EXPANDED）

> **文档性质**：蓝图第 20 章《内容数据大全-生物图鉴与交互规则》的正式内容设计稿（供 R1 第 20 章章节子进程直接引用/裁剪，不直接改写蓝图正文）。它在 `research-content-creature-rules.md`（下称 [R-CR]）给出的六轴分类、148 候选清单、RON Schema、规则 DSL 与交互矩阵之上，补齐**可直接入库的 189 条生物总表、22 个深描、96 条交互规则、群系分布矩阵、成长链 DAG、6 个群系食物网骨架、量产与校验口径**，并附两份结构化样例 `data/creatures.sample.ron`（62 条）与 `data/rules.sample.ron`（96 条）。
> **版本**：v1.0（2026-12-17）。**读者**：R1-20 章节子进程、`wb_data`/`wb_sim` 内容与生态实现者、美术（25 章）与 Mod 工具链（23 章）维护者、R2/R3 审校。
> **上游依据**：[R-CR]（六轴、LOD 0–3、Schema、DSL、24 条规则、148 候选、平衡区间、三层门禁）；`CONFLICT_ADJUDICATION.md`（D-07 三层生态、C-01 个体 AI 分层、C-02 术语与定点、C-03 LOD 不由相机决定、A-01/A-02/A-03、D-01、D-02、D-05、D-10）；`SHARED_CONTEXT.md` §1/§5–§8；`ART_CONTENT_PIPELINE_PLAN.md`（下称 [ART-P]：五轴复用、T0–T3、两套 LOD、动画帧数表、Mythic 规格）；`research-weather-disaster-powers.md` §5（神祇/信仰/神话召唤）；`synthesis/volumes/04-macro-civilization-economy-ecology-narrative.md` §4（物种目录 + `evolve_from` 加权 DAG + 表型带）；`research-worldgen-climate-gridphysics.md` §3.5（26 生境 id）；`reports/{01-ashfolk,07-keeperrl,08-dwarfcorp,25-fantasy-map-generator,27-neighborly}/SUMMARY.md`（生物字段、命名、特质可逆性）。
> **证据与推断标记**：引用 [R-CR] 已有锚点的结论沿用其证据等级；凡本文新增的数值、概率、权重、条目与估算，一律标 `[设计]`（可直接施工的初值，待 `wb_data --lint` 与 `eco-run` 回归校准）或 `[估算]`；来自裁决/上游文档的标 `[裁决]`/`[上游]`。**本文所有 `[设计]` 数值都不是实测值**，不得写成“已平衡”。
> **口径约定**：全文 `id` 为 snake_case 稳定字符串（存档/事件/Mod 只认 `id`）；“六轴”顺序固定为 `生态位·体型·智慧·阵营·神话层级`，总表里以紧凑码书写（见 §1.1）；“群系”只用 03 章 26 个生境 id（§1.4），不再出现 `taiga`/`cave` 等别名（`taiga→pine`，`cave` 是层不是群系）。

---

## 0. 执行摘要

1. **规模**：生物总表 **189 条**（原 148 候选全部保留或修订，新增 41 条），覆盖 12 个主类目；九条覆盖口径全部达标（普通动物 81 ≥ 50、群居/迁徙 64 ≥ 20、捕食者 78 ≥ 20、幻想生物 25 ≥ 25、亡灵/元素 17 ≥ 15、巨兽/龙/海怪 23 ≥ 20、智慧种族 12 ≥ 10、神祇/半神/天使/恶魔 19 ≥ 10、特殊/环境生物 12 ≥ 10；计数口径见 §7.1）。其中 LOD0 15 条、LOD1 37 条、LOD2 108 条、LOD3 29 条。
2. **分类仍是“六轴 + 标签 + LOD”，不是单一枚举**：主类目（A–L）只承担**预算与默认值**（默认 LOD、默认数量上限、默认标签集、默认美术模板），任何行为都不允许写 `if kind == "dragon"` 式分支（[R-CR] §1.1 铁律）；判定一律落到 `tags` 与显式字段（`niche/body_class/sapience/faction_kind/myth_tier` + `lod_class`）。
3. **LOD 口径与裁决一致**：`LOD 0` 纯统计（区域×物种计数 + 能量标量）、`LOD 1` 群代理、`LOD 2` 完整个体、`LOD 3` 英雄级；档位由持久模拟状态决定、入档，**不由渲染相机决定**（[裁决] C-03 / D-02）；渲染 LOD 与模拟 LOD 是两套东西（[ART-P] §3.2）。龙/海怪/神祇/恶魔领主/巫妖永不降级。
4. **规则**：给出 **96 条**交互规则（R-01…R-96），全部写成 `on → when → then` 的闭合变体伪 DSL，并按 22 个交互类分组；其中 24 条沿用 [R-CR] §3.4 的 R-01…R-24（保持编号可追溯），新增 72 条覆盖群体警报、驯化/骑乘、拟态、领地、啃食作物、传播种子、污染/净化、元素反应、神话灾厄、天气/地形、文化传播等。`rules.sample.ron` 含全部 96 条的 RON 形态。
5. **六类交互 + 扩展类**：捕食/被捕食、共生/寄生、恐惧/驯化、传播（疾病/火/文化）、战斗克制、元素反应为原六类；新增领地争夺、拟态、啃食植被/作物、传播种子、污染/净化、群体警报、驯化/骑乘、神话灾厄八类玩法接口，均给出载体与存储键（§4.1）。
6. **数万条规则的来源不变**：顶层手写 96 条（其中 36 条为模板/派生），经 `Derived` 模板 × 标签对展开、状态效果 × 抗性实例化、群系/天气修正、元素反应、变体/阶段补丁，编译期展开到约 2 万–3 万条可求值条目（含子句展开 3.5 万–6 万）；每条保留 `source` 以便 `rule_id` 溯源（[R-CR] §3.5）。
7. **群系与成长**：26 群系全部有物种分布（§5.1 自动生成矩阵，最少 8 种、最多 24 种）；`evolve_from` 加权 DAG 给出 9 条谱系、66 条有向边（权重千分比，出边权重和 ≤ 1000，环由校验器拒绝）；DAG 只在默认关闭的离屏 Auto-Evo-lite 中生效（[裁决] D-07）。
8. **食物网骨架**：给出温带阔叶林、稀树草原、苔原、深海、火山、沼泽 6 个典型群系的营养级骨架（生产者 → 食草/滤食 → 捕食/食腐 → 顶级/神话），与 04 册“食性掩码 + 能量层级配额”口径一致，不做运行期 Lotka–Volterra。
9. **结构化样例**：`data/creatures.sample.ron` 62 条（覆盖 A–L 全部类目与 4 档 LOD，含 13 条 LOD3：6 条 H 类神话 + 4 条 I 类神祇/天使 + 九头蛇/巫妖/恶魔领主）；`data/rules.sample.ron` 96 条；两者均按 [R-CR] §2/§3 的字段与语法书写，并在文件头逐条列出与完整 Schema 的 7 项/4 项差异（精简字段、十进制度量、DSL 扩展原子等），差异均为有意且自洽。
10. **量产与门禁**：命名规范（中文名 / 英文 id / 文化命名三层）、数值分档表（生命/攻击/速度/防御/占格/体型）、L1 Schema / L2 引用与一致性 / L3 三组测试 + smoke + 规则覆盖 + 确定性六类检查，以及“新增一个生物 ≤ 0.5 人日、神话 ≤ 2 人日”的最小改动路径；与 [R-CR] §6.6/§6.7 完全对齐。

---

## 1. 设计总则与口径

### 1.1 六轴分类（值域、编码与用途）

六轴沿用 [R-CR] §1.1，不再新增第七轴；总表中的紧凑码为 `生态位·体型·智慧·阵营·层级`，例如 `G·M·I·wild·T0` 读作“食草·中型·本能·野生·神话层级 0”。

| 轴 | 字段 | 值域（总表紧凑码） | 作用 | 与下游的接口 |
|---|---|---|---|---|
| 生态位 | `niche` | `G` 食草 grazer、`B` 食叶/果 browser、`P` 捕食 predator、`A` 顶级捕食 apex、`S` 食腐 scavenger、`Pa` 寄生 parasite、`Sy` 共生 symbiont、`O` 杂食 omnivore、`F` 滤食 filter、`Sp` 智慧 sapient | 决定食性、营养级、默认关系、规则模板匹配 | 04 册 `SpeciesPrototype.diet` 掩码；§5.3 食物网 |
| 体型 | `body_class` | `T` tiny(≤0.3 m)、`S` small(0.3–1)、`M` medium(1–2.5)、`L` large(2.5–5)、`H` huge(5–12)、`C` colossal(>12) | 决定血量/伤害/击退/可否被骑乘/碰撞半径/占格 | [ART-P] §3.1 九体型模板；09 章碰撞盒 |
| 智慧 | `sapience` | `I` 本能 instinct、`Sm` 聪明 smart（工具/记忆/幻术）、`Sa` 智慧 sapient（可成族/可外交）、`D` 神性 divine | 决定能否进入 06 人类系统、LOD 下限、语言与阵营 | 06 章 `Person`/聚落；21 章信仰 |
| 阵营 | `faction_kind` | `wild`、`neutral`、`hostile`、`player`、`undead`、`demon`、`divine`、`tribe` | 初始态度、可否驯化/召唤、声望表、默认 `temperament` | 08 章阵营/外交；21 章神祇-信仰 |
| 栖息地 | `habitat` | 26 个生境 id 列表（§1.4）+ 感知层 `Ground/Water/Air/Cave/Sky` | 承载量 `K = Σ habitat_score × per_cell`、刷新表、迁徙目标 | 03/04 章群系；04 册 `habitat_score_q10` |
| 神话层级 | `myth_tier` | `0` 普通、`1` 幻想、`2` 传说（巨兽/亡灵领主/元素领主/幻兽）、`3` 神话（龙/海怪/鹏/凤凰/麒麟/骨龙等）、`4` 半神/神祇/神使/天使 | 决定 LOD 下限、可否被击杀、是否有状态机表、是否计入承载量/账本 | 05 章神话状态表；21 章 `SummonMyth`/`max_active` |

**主类目 A–L 的定位**（只作默认档案，不是运行时分支）：

| 码 | 主类目 | 条目 | 默认 LOD | 默认数量预算（1024² 世界） | 默认标签集（节选） |
|---|---|---:|---|---|---|
| A | 普通动物·食草与小型 | 50 | 0（近景 2） | 2,000–6,000（多数在 LOD0） | `mammal/bird/fish`、`herbivore/omnivore`、`prey`、`huntable` |
| B | 群居/迁徙/群集 | 9 | 1（近景 2） | 60–180 群（每群 3–40，总量 800–4,000） | `swarm/flock`、`migratory`、`pollinator/crop_pest` |
| C | 捕食者 | 22 | 2 | 80–250 个体 | `carnivore`、`ambush/pack`、`predator/apex` |
| D | 幻想生物 | 25 | 2 | 15–60 | `fey`、`smart`、`shapeshifter/regenerator` |
| E | 亡灵 | 8 | 2（巫妖 3） | 事件期 50–500；平时 0–30 | `undead`、`no_breed`、`holy_weak` |
| F | 元素生物 | 9 | 2 | 0–40（事件/召唤） | `elemental`、`no_breed`、单通道免疫 + 对偶通道 `-20` |
| G | 巨兽 | 8 | 2 | 1–12 | `giant`、`no_breed`、`heavy` |
| H | 龙/海怪等神话生物 | 15 | 3 | 1–8（全图；每种 `max_active` 1–2） | `mythic`、`dragon`、`boss`、`no_breed` |
| I | 神祇/半神/神使/天使 | 10 | 3 | 0–6（全图） | `divine`、`mythic`、`domain_aura`、`phases`、`no_breed` |
| J | 恶魔 | 9 | 2（领主/炎魔 3） | 事件期 20–300；平时 0–20 | `demon`、`mythic`、`no_breed`、`fire_immune`（多数） |
| K | 智慧种族/类人 | 12 | 2（领袖 3） | 走 06 人口预算（500–5,000） | `sapient`、`humanoid`、`tribe` |
| L | 特殊/环境生物 | 12 | 2 | 0–60（群系/事件相关） | `mimic`、`construct`、`symbiont`、`ecosystem_engineer` |

> **口径**：主类目仅用于“新条目默认值 + 预算表 + 图鉴分组”。运行时只读 `tags`、`lod_class`、`niche`、`myth_tier` 等数据字段；`cat` 不入 `CreatureDef`（它是编辑/统计侧的分组元数据）。

### 1.2 LOD 0–3：定义、数量预算与升降

| LOD | 名称 | 表示 | 每实体成本 `[估算]` | 感知/决策/移动 | 本表条目 |
|---|---|---|---:|---|---:|
| **0** | 纯统计 | 每 `(region, species)` 计数 + 能量/饱腹标量（或每格存量 `n∈0..1`） | ~2–10 ns（每 100–400 tick 一次） | 无实体；承载量 `K`、Logistic 增长、栖息评分、食物网能量流求解；玩家靠近时物化 | 15 |
| **1** | 群代理 | 一个定长代理代表群（群心 `pos/heading/goal/hunger/count/kind`） | ~0.5–2 µs（每 4–10 tick，哈希错峰） | 群级 FSM：吃草→移动→（威胁）逃→繁殖→扩散 | 37 |
| **2** | 完整个体 | `Fauna` SoA：位置/层/高度/血量/饥饿/精力/`Intent`/`Belief` | ~5–20 µs（每 tick 或每 2 tick） | 05 章九阶段循环；效用选目标 + 小 FSM；boids；完整感知 | 108 |
| **3** | 英雄级 | 完整个体 + 持久 `MythState`/长 TTL `Belief`/个人史/状态机表/事件订阅 | ~50–200 µs（每 tick，单独配额） | 显式 `StateTableDef`（每物种一张）；跨 tick 记忆与计划；写 `Event::Myth` | 29 |

**升降规则（与 [R-CR] §1.2 一致，不另设）**：`0→1` 由关注窗口 + 存量 ≥ `herd_min` 触发（每日每 `(region, species)` 评估一次）；`1→2` 由代理距观察者 ≤ `sight_cells + 4` 或显式“关注”命令触发（**不是相机**，[裁决] C-03）；`2→1/1→0` 需离开关注窗口持续 `demote_ttl`（200–600 tick），并经唯一闸门 `LodGate::coalesce` 写回且守恒校验（`closing == live`）；**LOD 3 永不降级**，数量由 `myth.max_active` 与内容表硬上限约束。LOD0/1 物种不建 `Fauna` 个体列，只写区域账本与群代理表（04 册 L-A/L-B 层）。

### 1.3 与主进程裁决、三层生态和美术管线的对齐

| 上游口径 | 本文落点 | 说明 |
|---|---|---|
| **D-07 三层生态** | §2 总表每条有 `evolve_from` 归属（§5.2 DAG）；§1.2 LOD0 对应区域存量 `stock_q16`；`[设计]` 数值全部可用 `SpeciesPrototype` 承载 | 物种目录（`SpeciesPrototype` + `evolve_from` 加权 DAG + `variant_bands`）是权威；Auto-Evo-lite 默认关闭，只在离屏年度触发；本表不承诺实时逐个体演化 |
| **C-01 个体 AI 分层** | LOD2 = 效用/权重 + 纯数据 Job（阶段枚举）；LOD3 = 显式状态表；LOD1 = 群级 FSM；LOD0 = Logistic/能量流 | 行为原型（§1.5）只是“默认 FSM/状态表名”，不是新 AI 架构；GOAP/HTN 不进本表 |
| **C-02 术语与定点** | 总表 `atk/def/hp` 为整数；规则 `weight` 源码十进制、编译期 ×4096 转 Q12；`Hunger(> 0.30)` 是 Q12 阈值的可读写法 | 规则求值不出现 `f32`；`stream(seed, SystemId::Rule, subject, tick, hash(rule_id))` 派生随机 |
| **C-03 LOD 不由相机决定** | §1.2 升降判据只有“关注窗口/显式关注命令/持久状态” | 渲染 LOD 归 `wb_render`（[ART-P] §3.2 两套 LOD） |
| **A-01/A-02/A-03** | 啃食/放牧写暖层 `EcoDynamic.grazed`（§4 R-56/R-58）；火/水/元素反应只发 `Ignite/Extinguish/FreezeCell/Spread` 事件，不直写热层；传播速率写成每 tick 概率并附 `p = v/40` 换算 | 例：R-12 火蔓延 `weight 0.08` 对应 `p=0.08·fuel^1.5·wind_f` 的范本；R-65 冰水冻结 `cd 10` 与熔岩 0.5 m/s→1/80 同口径 |
| **D-01 热层 16 B** | 物种不占每格字节；`grazed/recover` 入 64×64 暖层；物种分布用区域存量表 | 新增物种不需要改 `CellFields` |
| **D-10 / PERF_BUDGET** | §7.5 给出规则求值预算引用（≤0.5 ms/tick 目标，[R-CR] §7.2）；本文不给新的性能数字 | 性能数字唯一来源为 13 章/`PERF_BUDGET.md` |
| **[ART-P] 五轴复用 + T0–T3** | 总表 `art` 列给“模板/资产分级”；每条 `art.template` 取 9 类骨架之一或 mythic/divine 专用模板 | 变体只换调色板槽（`recolor.palette_slots`）；Mythic 一律 T0+ 独立图标；两套 LOD 见 §1.6 |
| **21 章神祇/信仰** | I 类 10 条对应 `deities.ron`/`faiths.ron` 的领域光环与 `SummonMyth`；`max_active` 与 21 章 §5.4 一致 | 神祇 `myth_tier 4` 不参与常规伤害结算，`phases` 1–3；半神（valkyrie）可被 `holy` 克制 |

### 1.4 群系名表（26 生境 id，唯一合法值域）

`habitat` 字段只允许下列 26 个 id（与 `biomes.ron` 一致；[上游] `research-worldgen-climate-gridphysics.md` §3.5、`DECISIONS-BASELINE.md`）：10 个水体/冰 + 16 个陆地。总表已按此清洗：`taiga → pine`（针叶林）、`cave` 不是群系（是感知层 `Cave`，已并入 `mountain/alpine/forest` 等）、`ruins_any/battlefield` 等叙事名不入 `habitat`。

| 组 | 数量 | id（中文） |
|---|---:|---|
| 水体/冰 | 10 | `deep_sea` 深海、`shallow_sea` 浅海、`reef` 珊瑚礁、`lake` 湖泊、`pond` 池塘、`falls` 瀑布、`river` 河流、`stream` 溪流、`estuary` 河口（归浅海、保留 `BRACKISH`）、`ice` 冰原 |
| 陆地 | 16 | `swamp` 沼泽、`volcano` 火山、`alpine` 高山、`mountain` 山地、`plateau` 高原、`beach` 海滩、`tundra` 苔原、`pine` 针叶林、`rainforest` 雨林、`forest` 阔叶林、`grove` 疏林、`desert` 沙漠、`badlands` 荒原、`savanna` 稀树草原、`grassland` 草原、`meadow` 草甸 |

> **校验**：`habitat` 中任一 id 不在 26 表内 → 加载期 `validate()` 报错并给出 `creature.<id>.habitat[k]` 路径（与 [R-CR] §6.6 L2 一致）。`falls` 是微生境（水元素、风母、仙子、河童、河神、蓝龙、蛟龙、鬼火、绿头鸭、气元素），承载量 `per_cell` 取最低档。

### 1.5 读表约定：行为原型、tags、稀有度、数值列

- **行为原型（`beh`，28 个受控词）**：食草游荡、群居迁徙、群居防御、群猎、独行伏击、追猎、食腐清道、筑巢护巢、护崽、穴居冬眠、夜行游猎、树栖、水生游弋、空中盘旋、俯冲掠食、拟态伪装、元素吸收、筑坝改河、群体警报、领地巡守、领域光环、神话状态机、聚落建造、游牧骑射、寄生附着、共生清洁、授粉、传播种子、啃食作物、掘土打洞、召唤亡灵、感染转化、群体意识、筑丘、结网伏击、储食、徘徊引路。原型只映射到 4 种执行器：`GroupFsm`（LOD1）、`Utility+fsm`（LOD2）、`StateTable`（LOD3，`beh=神话状态机` 者）、`Stat`（LOD0）。新增原型必须同时给出“进入/退出条件 + 对应规则模板”，否则 lint 报 warning。
- **关键特质 tags**：每条 4–8 个，取自闭合词表（约 70 个）；最热 ≤ 64 个映射为 `u64` 位集（[R-CR] §4.2）。编译期还会按 `niche` 自动注入派生标签：`predator`（P/A）、`grazer`（G/B）、`browser`（B）、`omnivore`（O）、`scavenger`（S）、`filter`（F）、`sapient`（Sp），因此规则里的 `Tag("predator")`/`Tag("herbivore")` 可直接命中；`hibernator` 为显式标签（旱獭/熊/刺猬/洞蝠）。高频词：`mammal/bird/reptile/fish/insect/plant_like/undead/elemental/dragon/fey/demon/angel/divine/mythic`（类群/层级）；`herbivore/carnivore/omnivore/scavenger/filter/parasite/symbiont`（食性）；`herd/flock/swarm/pack/solitary/migratory`（群居）；`nocturnal/aquatic/amphibious/volant/arboreal/burrower`（习性）；`venomous/poison/fire_immune/fire_weak/cold_immune/holy_weak/armored/regenerator/shapeshifter/stealth/ambush/fast/heavy/giant`（战斗）；`domesticable/rideable/livestock/pack_animal/mount/war_beast`（文明）；`huntable/prey/crop_pest/pollinator/seed_disperser/ecosystem_engineer`（生态）；`no_breed/boss/elite/rare/phases/summoner`（神话）。
- **稀有度**：`common`（权重 100）→ `uncommon`（30）→ `rare`（8）→ `epic`（2）→ `legendary`（0.3，全图 ≤1–3）→ `mythic`（0，仅事件/投放）；与 [R-CR] §6.4 一致。
- **数值列**：`HP` 为 `u32` 生命；`移速` 为 `走/跑` 格每 tick（1 格 = 4 m，10 tick/s；例如 `1.2/3.0` = 走 4.8 m/s、跑 12 m/s）；`攻/防` 为单次平均伤害 `atk` 与 8 通道护甲的综合档位 `def`（0–30；`armor` 的 bash/pierce/cut 各取 `def/2`，magic 取 `def/3`，元素通道由 tags 覆盖为 `100` 或 `-20`，完整 8 通道见 `creatures.sample.ron`）；`占格` 为碰撞/精灵占格（`0.25–1.3` 格或 `2.0–4.0` 格）；`驯/骑/掉落` 中 `tame:Y/N`、`ride:Y/N`、`drop:` 为产出物。
- **规则数**：该条目的估算可求值规则数，公式见 §7.1：`4 + 2×|tags| + 2×LOD + 3×tier + (6 若 legendary/mythic) + (3 若 habitat>3) + (4 若 H/I/J 类)`，取值 17–60。

### 1.6 与 25 章美术管线的衔接（五轴复用、资产分级、两套 LOD）

| 概念 | 本文列 | 美术侧（[ART-P] §3） | 衔接要点 |
|---|---|---|---|
| 体型/骨架模板 | `art` 列斜杠前的 `template`（`quadruped_s/m`、`avian`、`aquatic`、`serpent`、`swarm`、`biped_s/m`、`giant`、`construct`、`plant_like`、`spirit`、`mythic_dragon/aquatic/bird/divine`、`swarm/blob+fx`、`quadruped_m+翼` 等） | 9 类基础骨架 + mythic/divine 专用；`species.ron.art = {template, palette_series, parts, scale, anims, hit_body}` | 总表 `art` 只是 seed；正式 `species_art.ron` 以 [ART-P] §3.5 的 16 条示例为格式样板；`art` 字段任一缺失即 `validate()` 失败 |
| 表型色系/变体 | `成长阶段/变体` 列（中文名 + 权重） | 8–12 个 ramp × 5 阶；变体只换 `palette_slots`（`recolor`） | 变体不复制精灵；`creatures.sample.ron` 的 `variants[].patch: Replace(palette, "vN")` + 注释中文名即此意 |
| 资产分级 T0–T3 | `art` 列斜杠后的 `T0/T1/T2/T3` | T0 核心 ≤40 种（~34 帧×3 向）、T1 ≤80（~18 帧）、T2 180（~7 帧）、T3 仅数据/图鉴文本 | 本表 T0 约 62 条（含 14 神话/10 神祇/12 智慧种族），与 [ART-P] §3.5 的 40 种 T0 有差异：**以 [ART-P] 的 T0 40 种预算为准**，其余 T0 标记降级为 T1/T2 时只改 `species_art.ron`，不改本表 `art.template` |
| 两套 LOD | §1.2 模拟 LOD0–3 | 渲染 LOD：近景 ≥16 px/格全动画、中景 6–16 px/格 1 帧+状态色点、远景 <6 px/格 聚合块；LOD3 视野内恒近景全动画不参与聚合 | 两套 LOD 解耦：`lod_class` 只进 `wb_sim`；渲染 LOD 阈值唯一来源为 [ART-P] §3.2 / 10 章 §4 |
| 动画必备 tag | 深描 §3 的“美术规格” | 全动画含 `idle/walk(游/飞)/fight(含 hit)/hurt/dead` 5 个必备 tag；神祇可省 `walk/dead` 但须 `manifest/wrath/bless`；巨兽/神话附属肢分段（翼/尾/触腕） | 状态帧数表与 `events`（`hit` 对齐裁决 tick）沿用 [ART-P] §2.2；`altitude` 只改影偏移不改锚点 |
| 图鉴图标 | 每条 1 个 `icon_species_<id>`（32×32） | 剪影 + 1 特征器官；描边 P02；每图标 ≤16 色 | 189 条 → 189 个物种图标（其中 mythic/divine 必须独立图标） |


---

## 2. 生物总表（189 条，12 个主类目）

### 2.0 读表说明

- **列含义**：`id`（全局主键，snake_case）｜`中文名 / English`｜`六轴`（紧凑码：生态位·体型·智慧·阵营·层级，见 §1.1）｜`LOD`（默认档；`0/1` 表示“默认 0、近景升 2、可建群代理 1”）｜`HP`｜`移速 走/跑`（格/tick）｜`攻/防`（单次平均伤害 / 综合护甲档）｜`占格`｜`食性`｜`群系`（26 生境 id，逗号分隔）｜`行为原型`（§1.5 受控词）｜`关键特质 tags`｜`稀有度`｜`特殊能力 / 交互要点`｜`驯/骑/掉落`｜`成长阶段 / 变体`｜`规则数`（§7.1 公式估算）。
- **编号**：每个类目内从 1 重新编号；`id` 全局唯一。共 189 行，其中 A 50、B 9、C 22、D 25、E 8、F 9、G 8、H 15、I 10、J 9、K 12、L 12。
- **与 148 候选的关系**：原 148 条保留 144 条（其中 `bone_dragon` 由 E 类改入 H 类；`spider/shark/crocodile/octopus` 由“群居/水生”归入 C 捕食者；`seagull` 归入 B 群集），移除/合并 4 条（`moray` 海鳝并入 `octopus` 礁缝变体；`salamander` 洞螈并入 `cave_worm` 幼体生态位；`skeleton_knight` 改为 `skeleton` 的精英变体；`djinn` 风灵移出首批，列为 H 类后续扩展候选），新增 45 条（A 类 22、B 类 2、D 类 5、I 类 2、J 类 1、K 类 1、L 类 12）。逐类对账见 §2.13。
- **样例**：`data/creatures.sample.ron` 收录 62 条（每个类目 3–12 条）的完整 `CreatureDef`；其余 127 条按同模板由 `wb_data` 生成器（表 → RON）批量 seed，不手写重复字段。

### 2.1 A. 普通动物·食草与小型（50）

| # | id | 中文名 / English | 六轴（生态位·体型·智慧·阵营·层级） | LOD | HP | 移速 走/跑 | 攻/防 | 占格 | 食性 | 群系 | 行为原型 | 关键特质 tags | 稀有度 | 特殊能力 / 交互要点 | 驯/骑/掉落 | 成长阶段 / 变体 | 规则数 |
|---:|---|---|---|---:|---:|---|---|---:|---|---|---|---|---|---|---|---|---:|
| 1 | `deer` | 斑鹿 / Deer | G·M·I·wild·T0 | 0/1 | 65 | 1.2/3.0 | 6/1 | 1.0 | 草/叶/果 | forest,grove,meadow,savanna,pine | 食草游荡 | mammal, herbivore, herd, huntable, domesticable, prey | common | 鹿群核心猎物，受惊全群奔逃 | tame:Y ride:N drop:肉/皮/骨 | 幼→成;变体:白化(0.02)/雪原亚种 | 19 |
| 2 | `hare` | 白兔 / Hare | G·T·I·wild·T0 | 0 | 14 | 1.4/3.0 | 2/0 | 0.5 | 草/叶/果 | meadow,grassland,forest,grove,tundra | 食草游荡 | mammal, herbivore, fast, huntable, prey | common | 高产小型猎物，之字变向闪避 | tame:N ride:N drop:肉/皮 | 幼→成;变体:白化(0.02) | 17 |
| 3 | `sheep` | 绵羊 / Sheep | G·M·I·wild·T0 | 1 | 70 | 1.0/2.2 | 5/1 | 0.9 | 草/叶/果 | meadow,grassland,alpine,plateau | 群居迁徙 | mammal, herbivore, herd, domesticable, livestock, prey | common | 可驯化群居，早期文明粮与毛 | tame:Y ride:N drop:肉/毛/皮 | 幼→成;变体:剪毛/未剪毛/黑羊 | 21 |
| 4 | `goat` | 野山羊 / Wild Goat | G·S·I·wild·T0 | 1 | 45 | 1.2/2.8 | 5/1 | 0.7 | 草/叶/果 | alpine,mountain,plateau,badlands | 食草游荡 | mammal, herbivore, herd, domesticable, climber, prey | common | 岩坡攀爬，可在陡崖取食 | tame:Y ride:N drop:肉/皮/角 | 幼→成;变体:岩羊亚种 | 21 |
| 5 | `ibex` | 岩羊 / Ibex | G·M·I·wild·T0 | 1 | 58 | 1.3/3.0 | 7/1 | 0.8 | 草/叶/果 | alpine,mountain | 食草游荡 | mammal, herbivore, herd, climber, prey | uncommon | 高山猎物，雪豹/狼/鹏的目标 | tame:Y ride:N drop:肉/皮/角 | 幼→成;变体:长角精英 | 16 |
| 6 | `boar` | 野猪 / Wild Boar | O·M·I·wild·T0 | 2 | 85 | 1.3/3.4 | 14/3 | 0.9 | 草/果/腐肉/根茎 | forest,pine,swamp,grove,rainforest | 食草游荡 | mammal, omnivore, herd, crop_pest, prey, domesticable | common | 杂食，受威胁会冲锋 | tame:Y ride:N drop:肉/皮/獠牙 | 幼→成;变体:巨猪(精英) | 23 |
| 7 | `bison` | 野牛 / Bison | G·L·I·wild·T0 | 1 | 140 | 1.2/3.2 | 16/3 | 1.2 | 草/叶/果 | grassland,savanna,meadow,pine | 群居防御 | mammal, herbivore, herd, migratory, heavy, prey | common | 大群迁徙，遇袭围成防御圈 | tame:Y ride:N drop:肉/皮/骨 | 幼→成;变体:白野牛(0.005)/冬毛 | 21 |
| 8 | `reindeer` | 驯鹿 / Reindeer | G·M·I·wild·T0 | 1 | 75 | 1.3/3.2 | 8/1 | 1.0 | 草/叶/苔/果 | tundra,pine,alpine,ice | 群居迁徙 | mammal, herbivore, herd, migratory, domesticable, prey | common | 苔原季节性迁徙群 | tame:Y ride:Y drop:肉/皮/角 | 幼→成;变体:苔原亚种(耐寒+10) | 21 |
| 9 | `moose` | 驼鹿 / Moose | B·L·I·wild·T0 | 2 | 120 | 1.2/3.0 | 20/2 | 1.3 | 叶/果/水生植物 | pine,forest,swamp,lake,river | 食草游荡 | mammal, herbivore, browser, solitary, heavy, prey | uncommon | 湿地巨蹄，单挑可逼退狼 | tame:N ride:N drop:肉/皮/大角 | 幼→成;变体:巨型(精英) | 23 |
| 10 | `muskox` | 麝牛 / Muskox | G·L·I·wild·T0 | 1 | 130 | 0.9/2.2 | 14/4 | 1.1 | 草/叶/苔 | tundra,alpine,ice | 群居防御 | mammal, herbivore, herd, armored, prey | uncommon | 冻原环形防御群 | tame:Y ride:N drop:肉/皮/毛 | 幼→成;变体:长毛冬态 | 16 |
| 11 | `marmot` | 旱獭 / Marmot | G·T·I·wild·T0 | 0 | 12 | 1.0/2.0 | 2/0 | 0.4 | 草/种子/果 | alpine,mountain,meadow | 穴居冬眠 | mammal, herbivore, burrower, huntable, prey, hibernator | common | 高山打洞者，冬眠 | tame:N ride:N drop:肉/皮 | 幼→成 | 16 |
| 12 | `vole` | 田鼠 / Vole | G·T·I·wild·T0 | 0 | 6 | 1.2/2.4 | 1/0 | 0.3 | 草/种子 | meadow,grassland,forest,swamp | 食草游荡 | mammal, herbivore, crop_pest, fast, prey | common | 草甸底层小兽，繁殖极快 | tame:N ride:N drop:肉 | 幼→成;变体:灰背/褐背 | 17 |
| 13 | `jerboa` | 跳鼠 / Jerboa | O·T·I·wild·T0 | 0 | 8 | 1.6/3.4 | 2/0 | 0.3 | 种子/昆虫/草 | desert,badlands | 夜行游猎 | mammal, omnivore, nocturnal, burrower, fast, prey | uncommon | 沙漠夜行，跳跃闪避 | tame:N ride:N drop:肉 | 幼→成 | 16 |
| 14 | `warthog` | 疣猪 / Warthog | O·M·I·wild·T0 | 2 | 75 | 1.3/3.3 | 13/2 | 0.8 | 草/果/腐肉/根茎 | savanna,grassland,desert | 食草游荡 | mammal, omnivore, herd, tusked, prey | uncommon | 稀树草原杂食，能反击 | tame:N ride:N drop:肉/皮/獠牙 | 幼→成;变体:巨疣猪(精英) | 18 |
| 15 | `zebra` | 斑马 / Zebra | G·M·I·wild·T0 | 1 | 80 | 1.4/3.6 | 10/1 | 1.0 | 草 | savanna,grassland | 群居迁徙 | mammal, herbivore, herd, migratory, fast, prey | common | 草原条纹群，易受狮群伏击 | tame:Y ride:N drop:肉/皮 | 幼→成;变体:白化(0.01) | 18 |
| 16 | `giraffe` | 长颈鹿 / Giraffe | B·L·I·wild·T0 | 1 | 110 | 1.2/2.6 | 14/2 | 1.3 | 叶/果 | savanna,grassland,grove | 群居迁徙 | mammal, herbivore, browser, herd, heavy, prey | common | 高大食叶，可先发现远处捕食者 | tame:Y ride:N drop:肉/皮/骨 | 幼→成;变体:网纹/暗纹 | 18 |
| 17 | `kangaroo` | 袋鼠 / Kangaroo | G·M·I·wild·T0 | 1 | 70 | 1.5/3.6 | 12/1 | 0.9 | 草/叶/果 | grassland,savanna,badlands | 群居迁徙 | mammal, herbivore, herd, fast, prey | uncommon | 跳跃群，育儿袋护幼 | tame:N ride:N drop:肉/皮 | 幼→成;变体:红袋鼠(精英) | 16 |
| 18 | `sloth` | 树懒 / Sloth | B·M·I·wild·T0 | 1 | 60 | 0.3/0.5 | 5/2 | 0.8 | 叶/果 | rainforest,forest,grove | 树栖 | mammal, herbivore, browser, arboreal, slow, prey | uncommon | 树冠慢速，藻类伪装 | tame:N ride:N drop:肉/毛 | 幼→成 | 18 |
| 19 | `lemur` | 狐猴 / Lemur | O·S·I·wild·T0 | 1 | 32 | 1.2/2.8 | 4/0 | 0.6 | 果/昆虫/叶 | rainforest,grove | 树栖 | mammal, omnivore, herd, arboreal, fast, prey | uncommon | 雨林树冠群居，灵长近亲 | tame:N ride:N drop:肉/皮 | 幼→成;变体:环尾/冕狐猴 | 18 |
| 20 | `capybara` | 水豚 / Capybara | G·M·I·wild·T0 | 1 | 70 | 1.0/2.4 | 6/1 | 0.9 | 草/水生植物 | swamp,river,lake,pond,rainforest | 食草游荡 | mammal, herbivore, herd, amphibious, prey | common | 湿地巨型啮齿，温顺群居 | tame:Y ride:N drop:肉/皮 | 幼→成 | 19 |
| 21 | `beaver` | 河狸 / Beaver | B·S·I·wild·T0 | 2 | 48 | 1.0/2.0 | 6/1 | 0.6 | 树皮/叶/水生植物 | river,stream,lake,pond,forest,pine | 筑坝改河 | mammal, herbivore, browser, amphibious, ecosystem_engineer, burrower, prey | uncommon | 筑坝者，改写河流与湿地 | tame:N ride:N drop:肉/皮/齿 | 幼→成;变体:巨河狸(精英) | 25 |
| 22 | `rhino` | 犀牛 / Rhinoceros | G·L·I·wild·T0 | 2 | 190 | 1.1/3.0 | 24/6 | 1.3 | 草/叶/果 | savanna,grassland,badlands | 食草游荡 | mammal, herbivore, armored, heavy, solitary, prey | uncommon | 重甲草食，冲撞成线 | tame:N ride:N drop:肉/皮/角 | 幼→成;变体:白犀/黑犀 | 20 |
| 23 | `camel` | 骆驼 / Camel | G·L·I·wild·T0 | 1 | 105 | 1.2/2.8 | 10/2 | 1.2 | 草/叶/刺灌 | desert,badlands,savanna | 群居迁徙 | mammal, herbivore, herd, migratory, domesticable, rideable, pack_animal, prey | uncommon | 沙漠商队坐骑，耐渴 | tame:Y ride:Y drop:肉/皮/毛 | 幼→成;变体:单峰/双峰 | 22 |
| 24 | `alpaca` | 羊驼 / Alpaca | G·S·I·wild·T0 | 1 | 48 | 1.1/2.4 | 5/1 | 0.7 | 草/叶 | alpine,plateau,grassland | 群居迁徙 | mammal, herbivore, herd, domesticable, livestock, prey | common | 可驯化毛用，群体温顺 | tame:Y ride:N drop:肉/毛/皮 | 幼→成;变体:白/棕/黑毛色 | 18 |
| 25 | `penguin` | 企鹅 / Penguin | F·S·I·wild·T0 | 1 | 40 | 1.0/2.4 | 5/1 | 0.6 | 鱼/磷虾 | ice,beach,shallow_sea | 群居迁徙 | bird, herbivore, flock, amphibious, migratory, prey | uncommon | 冰岸群居，滑雪式移动 | tame:N ride:N drop:肉/羽 | 幼→成;变体:帝企鹅(精英) | 18 |
| 26 | `ostrich` | 鸵鸟 / Ostrich | O·L·I·wild·T0 | 2 | 85 | 1.5/4.0 | 16/1 | 1.1 | 草/种子/昆虫 | savanna,grassland,desert | 群居迁徙 | bird, omnivore, flock, fast, prey | uncommon | 草原跑鸟，踢击自卫 | tame:Y ride:Y drop:肉/羽/蛋 | 幼→成;变体:黑羽/灰羽 | 18 |
| 27 | `dodo` | 渡渡鸟 / Dodo | G·S·I·wild·T0 | 1 | 35 | 0.7/1.2 | 4/0 | 0.6 | 果/种子/草 | grove,forest,beach | 食草游荡 | bird, herbivore, flock, flightless, prey | rare | 孤岛无防，易被猎绝（灭绝叙事标本） | tame:N ride:N drop:肉/羽 | 幼→成 | 16 |
| 28 | `flamingo` | 火烈鸟 / Flamingo | F·S·I·wild·T0 | 1 | 38 | 1.0/2.4 | 4/0 | 0.6 | 藻/虾/水生植物 | pond,lake,estuary,shallow_sea | 群居迁徙 | bird, filter, flock, migratory, amphibious, prey | uncommon | 浅水滩群居，湿地指示种 | tame:N ride:N drop:羽 | 幼→成;变体:粉/朱红 | 21 |
| 29 | `elk` | 马鹿 / Elk | G·L·I·wild·T0 | 1 | 110 | 1.3/3.4 | 16/2 | 1.2 | 草/叶/果 | forest,pine,grove,alpine | 群居迁徙 | mammal, herbivore, herd, huntable, prey | common | 林地大鹿，秋日鸣角 | tame:Y ride:N drop:肉/皮/大角 | 幼→成;变体:巨型马鹿(精英) | 19 |
| 30 | `antelope` | 羚羊 / Antelope | G·M·I·wild·T0 | 1 | 62 | 1.4/3.8 | 8/1 | 0.9 | 草/叶 | savanna,grassland,desert | 群居迁徙 | mammal, herbivore, herd, migratory, fast, prey | common | 草原疾奔群，靠速度求生 | tame:N ride:N drop:肉/皮/角 | 幼→成;变体:剑羚/跳羚 | 18 |
| 31 | `gazelle` | 瞪羚 / Gazelle | G·S·I·wild·T0 | 1 | 45 | 1.5/4.0 | 6/0 | 0.7 | 草/叶 | savanna,grassland,desert | 群居迁徙 | mammal, herbivore, herd, migratory, fast, prey | common | 弹跳示警，猎豹的主要目标 | tame:N ride:N drop:肉/皮 | 幼→成 | 18 |
| 32 | `wild_horse` | 野马 / Wild Horse | G·L·I·wild·T0 | 1 | 115 | 1.4/3.8 | 12/2 | 1.2 | 草/叶 | grassland,savanna,plateau | 群居迁徙 | mammal, herbivore, herd, migratory, domesticable, rideable, mount, prey | uncommon | 骑乘与役用祖先，可驯化 | tame:Y ride:Y drop:肉/皮/鬃 | 幼→成;变体:白/黑/枣红 | 22 |
| 33 | `yak` | 牦牛 / Yak | G·L·I·wild·T0 | 1 | 135 | 0.9/2.4 | 14/3 | 1.2 | 草/苔/叶 | alpine,plateau,tundra | 群居迁徙 | mammal, herbivore, herd, cold_immune, domesticable, pack_animal, prey | uncommon | 高原驮兽，耐寒 | tame:Y ride:Y drop:肉/毛/皮 | 幼→成;变体:白牦牛(0.02) | 20 |
| 34 | `bighorn_sheep` | 大角羊 / Bighorn Sheep | G·M·I·wild·T0 | 1 | 70 | 1.2/3.0 | 10/1 | 0.9 | 草/叶 | alpine,mountain,plateau | 食草游荡 | mammal, herbivore, herd, climber, prey | uncommon | 岩壁斗角争偶 | tame:Y ride:N drop:肉/皮/大角 | 幼→成;变体:巨角(精英) | 16 |
| 35 | `tapir` | 貘 / Tapir | B·M·I·wild·T0 | 1 | 72 | 1.0/2.6 | 8/2 | 0.9 | 叶/果/水生植物 | rainforest,swamp,grove | 食草游荡 | mammal, herbivore, browser, amphibious, solitary, prey | rare | 雨林夜行，幼崽花纹伪装 | tame:N ride:N drop:肉/皮 | 幼→成 | 18 |
| 36 | `okapi` | 霍加狓 / Okapi | B·M·I·wild·T0 | 1 | 68 | 1.1/2.6 | 7/1 | 0.9 | 叶/果/菌 | rainforest | 食草游荡 | mammal, herbivore, browser, solitary, prey | rare | 雨林隐士，斑马纹腿部 | tame:N ride:N drop:肉/皮 | 幼→成 | 16 |
| 37 | `peccary` | 西貒 / Peccary | O·S·I·wild·T0 | 1 | 46 | 1.3/3.2 | 8/1 | 0.7 | 果/根茎/昆虫/腐肉 | savanna,rainforest,desert | 群居防御 | mammal, omnivore, herd, prey | uncommon | 成群巡游，遇敌喷臭 | tame:N ride:N drop:肉/皮 | 幼→成 | 14 |
| 38 | `porcupine` | 豪猪 / Porcupine | G·S·I·wild·T0 | 1 | 42 | 0.9/1.6 | 8/2 | 0.6 | 树皮/果/根茎 | forest,pine,savanna,badlands | 食草游荡 | mammal, herbivore, solitary, spiny, prey | uncommon | 棘刺反伤，捕食者忌口 | tame:N ride:N drop:肉/棘刺 | 幼→成 | 19 |
| 39 | `hedgehog` | 刺猬 / Hedgehog | O·T·I·wild·T0 | 0 | 10 | 0.8/1.6 | 2/1 | 0.3 | 昆虫/果/种子 | meadow,forest,grove,grassland | 夜行游猎 | mammal, omnivore, nocturnal, spiny, prey, hibernator | common | 缩球防御，吃虫护园 | tame:Y ride:N drop:肉 | 幼→成 | 19 |
| 40 | `squirrel` | 松鼠 / Squirrel | O·T·I·wild·T0 | 0 | 8 | 1.4/3.0 | 1/0 | 0.3 | 种子/果/昆虫 | forest,pine,grove | 储食 | mammal, omnivore, arboreal, seed_disperser, fast, prey | common | 埋种过冬，森林再生功臣 | tame:N ride:N drop:肉/皮 | 幼→成;变体:红松鼠/灰松鼠 | 16 |
| 41 | `house_mouse` | 小家鼠 / House Mouse | O·T·I·wild·T0 | 0 | 5 | 1.2/2.6 | 1/0 | 0.25 | 种子/谷物/昆虫 | grassland,meadow,forest,desert | 啃食作物 | mammal, omnivore, crop_pest, burrower, fast, prey | common | 粮仓害虫，携带疫病 | tame:N ride:N drop:肉 | 幼→成 | 19 |
| 42 | `prairie_dog` | 草原犬鼠 / Prairie Dog | G·T·I·wild·T0 | 1 | 10 | 1.1/2.4 | 2/0 | 0.35 | 草/种子 | grassland,meadow,plateau | 群体警报 | mammal, herbivore, herd, burrower, alarm, prey | common | 地洞聚落，哨兵鸣叫警报 | tame:N ride:N drop:肉/皮 | 幼→成 | 18 |
| 43 | `junglefowl` | 原鸡 / Junglefowl | O·T·I·wild·T0 | 0 | 8 | 1.1/2.4 | 2/0 | 0.35 | 种子/昆虫/草 | forest,grove,rainforest | 食草游荡 | bird, omnivore, flock, domesticable, prey | common | 家鸡祖先，可驯化为家禽 | tame:Y ride:N drop:肉/羽/蛋 | 幼→成;变体:红原鸡/灰原鸡 | 14 |
| 44 | `mallard` | 绿头鸭 / Mallard | O·T·I·wild·T0 | 0 | 10 | 1.2/2.8 | 2/0 | 0.4 | 草/种子/昆虫/鱼 | pond,lake,river,stream,estuary,swamp,falls | 群居迁徙 | bird, omnivore, flock, amphibious, migratory, domesticable, prey | common | 候鸟，湿地种子传播者 | tame:Y ride:N drop:肉/羽/蛋 | 幼→成;变体:绿头/褐羽 | 21 |
| 45 | `wild_turkey` | 野火鸡 / Wild Turkey | O·S·I·wild·T0 | 1 | 28 | 1.1/2.6 | 4/0 | 0.5 | 种子/果/昆虫 | forest,grove,grassland | 食草游荡 | bird, omnivore, flock, domesticable, prey | uncommon | 林缘群行，可驯化 | tame:Y ride:N drop:肉/羽 | 幼→成 | 16 |
| 46 | `quail` | 鹌鹑 / Quail | O·T·I·wild·T0 | 0 | 7 | 1.2/2.8 | 1/0 | 0.3 | 种子/昆虫 | grassland,meadow,savanna | 群居迁徙 | bird, omnivore, flock, fast, prey | common | 草丛惊飞，小型猎物 | tame:Y ride:N drop:肉/蛋 | 幼→成 | 14 |
| 47 | `panda` | 大熊猫 / Giant Panda | B·L·I·wild·T0 | 1 | 120 | 0.8/1.6 | 14/2 | 1.1 | 竹/叶 | mountain,forest | 食草游荡 | mammal, herbivore, browser, solitary, rare, prey | rare | 食竹隐士，外交象征 | tame:N ride:N drop:肉/皮 | 幼→成 | 18 |
| 48 | `koala` | 考拉 / Koala | B·S·I·wild·T0 | 1 | 40 | 0.5/0.9 | 4/1 | 0.6 | 桉叶 | forest,grove | 树栖 | mammal, herbivore, browser, arboreal, slow, prey | rare | 桉树专食，树栖慢生活 | tame:N ride:N drop:肉/皮 | 幼→成 | 18 |
| 49 | `platypus` | 鸭嘴兽 / Platypus | O·T·I·wild·T0 | 0 | 12 | 1.0/2.2 | 3/0 | 0.35 | 水生昆虫/虾/鱼 | river,stream,pond,lake | 水生游弋 | mammal, omnivore, amphibious, venomous, prey | rare | 卵生带毒距，溪流隐者 | tame:N ride:N drop:肉/皮 | 幼→成 | 17 |
| 50 | `armadillo` | 犰狳 / Armadillo | O·T·I·wild·T0 | 0 | 14 | 1.0/2.0 | 3/3 | 0.4 | 昆虫/腐肉/果 | savanna,desert,badlands,grassland | 食腐清道 | mammal, omnivore, burrower, armored, prey | common | 甲壳缩球，掘土翻虫 | tame:N ride:N drop:肉/甲 | 幼→成 | 17 |

### 2.2 B. 群居/迁徙/群集（9）

| # | id | 中文名 / English | 六轴（生态位·体型·智慧·阵营·层级） | LOD | HP | 移速 走/跑 | 攻/防 | 占格 | 食性 | 群系 | 行为原型 | 关键特质 tags | 稀有度 | 特殊能力 / 交互要点 | 驯/骑/掉落 | 成长阶段 / 变体 | 规则数 |
|---:|---|---|---|---:|---:|---|---|---:|---|---|---|---|---|---|---|---|---:|
| 1 | `bee` | 蜜蜂 / Bee | Sy·T·I·wild·T0 | 1 | 4 | 1.2/2.2 | 2/0 | 0.2 | 花蜜/花粉 | meadow,forest,grove,grassland,rainforest | 授粉 | insect, flock, pollinator, symbiont, venomous, domesticable, swarm | common | 蜂群授粉与蜂蜜，受袭群攻 | tame:Y ride:N drop:蜂蜜/蜂蜡 | 幼→成;变体:熊蜂/杀人蜂(精英) | 23 |
| 2 | `locust` | 蝗虫 / Locust | G·T·I·wild·T0 | 1 | 3 | 1.8/3.6 | 1/0 | 0.2 | 作物/草/叶 | grassland,savanna,desert,badlands | 啃食作物 | insect, herbivore, swarm, crop_pest, migratory, fast | common | 蝗灾群，吞噬作物（灾害事件） | tame:N ride:N drop:无 | 幼→成;变体:群居相/散居相 | 21 |
| 3 | `ant` | 蚂蚁 / Ant | O·T·I·wild·T0 | 1 | 3 | 1.2/2.4 | 2/0 | 0.2 | 种子/昆虫/蜜露/腐肉 | forest,grove,grassland,rainforest,savanna | 群体意识 | insect, omnivore, swarm, burrower, symbiont, ecosystem_engineer | common | 蚁群筑丘搬运，牧放蚜虫 | tame:N ride:N drop:无 | 幼→成;变体:兵蚁/工蚁/蚁后 | 21 |
| 4 | `termite` | 白蚁 / Termite | G·T·I·wild·T0 | 1 | 3 | 0.8/1.6 | 2/0 | 0.2 | 枯木/草 | savanna,rainforest,forest,grove | 筑丘 | insect, herbivore, swarm, ecosystem_engineer, crop_pest | uncommon | 筑丘分解枯木，可毁木构建筑 | tame:N ride:N drop:无 | 幼→成;变体:兵蚁/有翅繁殖蚁 | 19 |
| 5 | `bat` | 洞蝠 / Cave Bat | P·T·I·wild·T0 | 2 | 12 | 1.8/4.2 | 4/0 | 0.35 | 昆虫/果/血 | forest,rainforest,desert,mountain,alpine | 夜行游猎 | mammal, carnivore, flock, volant, nocturnal, fast, hibernator | common | 洞穴群居，回声定位 | tame:N ride:N drop:肉/皮 | 幼→成;变体:果蝠/吸血蝠 | 25 |
| 6 | `piranha` | 食人鱼 / Piranha | P·T·I·wild·T0 | 1 | 10 | 1.6/3.8 | 4/0 | 0.3 | 鱼/肉 | river,stream,lake,pond | 群猎 | fish, carnivore, swarm, aquatic, fast | uncommon | 河流群体撕咬（水中群攻） | tame:N ride:N drop:肉 | 幼→成;变体:红腹/黑食人鱼 | 19 |
| 7 | `anchovy` | 鳀鱼群 / Anchovy School | F·T·I·wild·T0 | 0 | 4 | 1.6/3.6 | 1/0 | 0.2 | 浮游生物 | shallow_sea,deep_sea,estuary,reef | 漂浮滤食 | fish, filter, swarm, aquatic, school | common | 海中鱼球，鲸与海鸟的食粮 | tame:N ride:N drop:鱼 | 幼→成 | 17 |
| 8 | `blindfish` | 盲鱼 / Blind Cavefish | F·T·I·wild·T0 | 0 | 6 | 1.0/2.0 | 1/0 | 0.25 | 浮游/菌膜 | pond,lake | 漂浮滤食 | fish, filter, swarm, aquatic, cave | common | 洞穴水域基础生产者入口 | tame:N ride:N drop:鱼 | 幼→成 | 14 |
| 9 | `seagull` | 海鸥 / Seagull | S·T·I·wild·T0 | 1 | 12 | 1.4/3.6 | 3/0 | 0.4 | 鱼/腐肉/贝/薯条 | beach,shallow_sea,estuary,pond,reef | 食腐清道 | bird, scavenger, flock, volant, coastal | common | 海岸食腐/抢食，群聚 | tame:N ride:N drop:羽 | 幼→成 | 19 |

### 2.3 C. 捕食者（22）

| # | id | 中文名 / English | 六轴（生态位·体型·智慧·阵营·层级） | LOD | HP | 移速 走/跑 | 攻/防 | 占格 | 食性 | 群系 | 行为原型 | 关键特质 tags | 稀有度 | 特殊能力 / 交互要点 | 驯/骑/掉落 | 成长阶段 / 变体 | 规则数 |
|---:|---|---|---|---:|---:|---|---|---:|---|---|---|---|---|---|---|---|---:|
| 1 | `wolf` | 灰狼 / Grey Wolf | P·M·I·wild·T0 | 2 | 45 | 1.5/3.8 | 11/1 | 0.8 | 肉(鹿/兔/羊/野猪/驯鹿)/腐肉 | pine,grove,savanna,tundra,forest,alpine | 群猎 | mammal, carnivore, pack, territorial, huntable, prey | common | 群猎犬科模板，狼群≥2才猎大型猎物 | tame:Y ride:N drop:肉/皮/骨 | 幼→成;变体:白化(0.02)/恐狼(精英)/雪原狼 | 23 |
| 2 | `bear` | 棕熊 / Brown Bear | O·L·I·wild·T0 | 2 | 150 | 1.3/3.4 | 26/4 | 1.3 | 果/鱼/肉/蜜/根茎 | forest,pine,alpine,rainforest | 食草游荡 | mammal, omnivore, solitary, heavy, apex, hibernator | uncommon | 独居全能，冬眠与浆果 | tame:N ride:N drop:肉/皮/掌 | 幼→成;变体:灰熊/柯迪亚克棕熊(精英) | 23 |
| 3 | `polar_bear` | 北极熊 / Polar Bear | P·L·I·wild·T0 | 2 | 170 | 1.2/3.2 | 30/4 | 1.3 | 肉(海豹/鱼/驯鹿) | ice,tundra,beach | 追猎 | mammal, carnivore, solitary, cold_immune, apex | rare | 冰原顶级，耐寒 | tame:N ride:N drop:肉/皮/脂 | 幼→成 | 18 |
| 4 | `lynx` | 猞猁 / Lynx | P·M·I·wild·T0 | 2 | 50 | 1.5/3.8 | 12/1 | 0.8 | 肉(兔/鼠/鸟/鹿崽) | pine,forest,tundra,alpine | 独行伏击 | mammal, carnivore, solitary, nocturnal, ambush, stealth | uncommon | 针叶林独行伏击 | tame:N ride:N drop:肉/皮 | 幼→成;变体:雪原亚种 | 23 |
| 5 | `fox` | 赤狐 / Red Fox | O·S·I·wild·T0 | 2 | 38 | 1.5/3.9 | 8/0 | 0.6 | 鼠/兔/鸟/蛋/果/腐肉 | forest,grove,meadow,tundra,desert,savanna | 独行伏击 | mammal, omnivore, solitary, nocturnal, fast, smart | common | 机会主义杂食，偷蛋 | tame:Y ride:N drop:肉/皮 | 幼→成;变体:银狐(0.01)/沙狐 | 23 |
| 6 | `fennec` | 沙狐 / Fennec Fox | O·T·I·wild·T0 | 2 | 22 | 1.5/3.9 | 5/0 | 0.4 | 昆虫/鼠/果/蛋 | desert,badlands | 夜行游猎 | mammal, omnivore, solitary, nocturnal, fast | uncommon | 沙漠小猎手，大耳散热 | tame:Y ride:N drop:肉/皮 | 幼→成 | 18 |
| 7 | `leopard` | 花豹 / Leopard | P·M·I·wild·T0 | 2 | 85 | 1.5/4.0 | 22/2 | 0.9 | 肉(鹿/野猪/猴/羊) | forest,rainforest,savanna,grove | 独行伏击 | mammal, carnivore, solitary, arboreal, ambush, climber | rare | 树栖捕食，拖猎物上树 | tame:N ride:N drop:肉/皮 | 幼→成;变体:黑豹(0.05)/雪豹 | 23 |
| 8 | `tiger` | 虎 / Tiger | A·L·I·wild·T0 | 2 | 140 | 1.5/4.0 | 34/2 | 1.2 | 肉(鹿/野猪/牛) | forest,rainforest,pine,swamp | 独行伏击 | mammal, carnivore, solitary, ambush, apex, territorial | rare | 林地独行顶级 | tame:N ride:N drop:肉/皮/骨 | 幼→成;变体:白虎(0.02)/剑齿虎(精英) | 23 |
| 9 | `lion` | 狮 / Lion | A·L·I·wild·T0 | 2 | 130 | 1.5/4.0 | 28/2 | 1.2 | 肉(斑马/羚羊/野牛/野猪) | savanna,grassland | 群猎 | mammal, carnivore, pack, apex, territorial | rare | 草原群居捕食（狮群分工） | tame:N ride:N drop:肉/皮/鬃 | 幼→成;变体:白狮(0.01)/雄狮鬃 | 18 |
| 10 | `cheetah` | 猎豹 / Cheetah | P·M·I·wild·T0 | 2 | 60 | 1.6/4.6 | 20/0 | 0.9 | 肉(瞪羚/兔/羚羊) | savanna,grassland | 追猎 | mammal, carnivore, solitary, fast, ambush | uncommon | 高速冲刺，短时爆发 | tame:N ride:N drop:肉/皮 | 幼→成;变体:王猎豹(0.03) | 18 |
| 11 | `hyena` | 鬣狗 / Hyena | S·M·I·wild·T0 | 2 | 70 | 1.4/3.6 | 16/1 | 0.9 | 腐肉/肉(羚羊/斑马)/骨 | savanna,grassland,desert | 食腐清道 | mammal, scavenger, pack, nocturnal | uncommon | 群聚食腐，围抢猎物 | tame:N ride:N drop:肉/骨 | 幼→成;变体:斑鬣狗/缟鬣狗 | 16 |
| 12 | `honey_badger` | 蜜獾 / Honey Badger | O·S·I·wild·T0 | 2 | 40 | 1.3/3.2 | 10/3 | 0.6 | 蜜/昆虫/蛇/腐肉/鼠 | savanna,grassland,badlands,forest | 食草游荡 | mammal, omnivore, solitary, fearless, venom_resist, burrower | uncommon | 高勇低血，几乎不畏任何东西 | tame:N ride:N drop:肉/皮 | 幼→成 | 23 |
| 13 | `wildcat` | 野猫 / Wildcat | P·T·I·wild·T0 | 2 | 26 | 1.5/3.8 | 6/0 | 0.45 | 鼠/鸟/兔崽/昆虫 | forest,grove,meadow,grassland,savanna | 独行伏击 | mammal, carnivore, solitary, nocturnal, domesticable, ambush | common | 小型伏击捕食，家猫祖先 | tame:Y ride:N drop:肉/皮 | 幼→成;变体:虎斑/黑猫 | 23 |
| 14 | `eagle` | 金雕 / Golden Eagle | A·S·I·wild·T0 | 2 | 55 | 1.4/4.2 | 18/1 | 0.7 | 肉(兔/旱獭/狐崽/羊羔) | alpine,mountain,plateau,grassland | 空中盘旋 | bird, carnivore, solitary, volant, apex | uncommon | 空中捕食者，俯冲抓取 | tame:Y ride:N drop:肉/羽 | 幼→成;变体:白尾海雕/巨鹰(精英) | 21 |
| 15 | `falcon` | 游隼 / Peregrine Falcon | P·T·I·wild·T0 | 2 | 30 | 1.6/5.0 | 12/0 | 0.5 | 肉(鸟/鼠/兔) | alpine,mountain,beach,grassland,forest | 俯冲掠食 | bird, carnivore, solitary, volant, fast | uncommon | 俯冲高速猎鸟 | tame:Y ride:N drop:肉/羽 | 幼→成 | 21 |
| 16 | `owl` | 猫头鹰 / Owl | P·S·I·wild·T0 | 2 | 36 | 1.2/3.0 | 10/0 | 0.6 | 肉(鼠/兔/鸟/虫) | forest,pine,grove,tundra,desert | 夜行游猎 | bird, carnivore, solitary, volant, nocturnal, stealth | common | 夜行猎手，视线不依赖光 | tame:Y ride:N drop:肉/羽 | 幼→成;变体:雪鸮/雕鸮 | 23 |
| 17 | `scorpion` | 蝎子 / Scorpion | P·T·I·wild·T0 | 2 | 18 | 1.0/2.0 | 6/2 | 0.3 | 昆虫/鼠崽/蜥蜴 | desert,badlands,savanna | 独行伏击 | arachnid, carnivore, solitary, venomous, nocturnal, burrower | common | 毒尾小型捕食，夜行 | tame:N ride:N drop:毒囊 | 幼→成;变体:巨蝎(精英)/黑蝎 | 20 |
| 18 | `spider` | 蜘蛛 / Spider | P·T·I·wild·T0 | 2 | 20 | 1.2/2.6 | 7/1 | 0.4 | 昆虫/鼠/鸟 | forest,rainforest,pine,swamp | 结网伏击 | arachnid, carnivore, solitary, venomous, ambush, nocturnal | common | 织网伏击，毒牙麻痹 | tame:N ride:N drop:丝/毒囊 | 幼→成;变体:巨蛛(精英)/捕鸟蛛 | 23 |
| 19 | `shark` | 灰鲨 / Grey Shark | A·L·I·wild·T0 | 2 | 140 | 1.6/4.2 | 30/2 | 1.4 | 肉(鱼/海豹/鲸崽)/腐肉 | deep_sea,shallow_sea,reef,estuary | 水生游弋 | fish, carnivore, solitary, aquatic, apex, smell | uncommon | 海洋游弋捕食 | tame:N ride:N drop:肉/鳍/齿 | 幼→成;变体:大白鲨(精英)/双髻鲨 | 23 |
| 20 | `crocodile` | 沼鳄 / Crocodile | A·L·I·wild·T0 | 2 | 130 | 1.1/3.0 | 26/5 | 1.3 | 肉(鱼/鹿/斑马/羊/人) | swamp,river,lake,estuary,stream | 独行伏击 | reptile, carnivore, solitary, amphibious, ambush, apex | uncommon | 河岸伏击，拖入水中 | tame:N ride:N drop:肉/皮/齿 | 幼→成;变体:巨鳄(精英)/白鳄(0.01) | 23 |
| 21 | `octopus` | 章鱼 / Octopus | P·S·I·wild·T0 | 2 | 45 | 1.0/2.6 | 12/1 | 0.6 | 蟹/贝/鱼/虾 | reef,deep_sea,shallow_sea | 拟态伪装 | mollusk, carnivore, solitary, aquatic, smart, shapeshifter, stealth | uncommon | 底栖高智猎手，喷墨遁走 | tame:N ride:N drop:肉/墨囊 | 幼→成;变体:巨章鱼(精英)/蓝环(毒) | 22 |
| 22 | `otter` | 水獭 / Otter | P·S·I·wild·T0 | 2 | 34 | 1.3/3.2 | 8/0 | 0.55 | 鱼/蟹/贝 | river,stream,lake,pond,estuary,beach | 水生游弋 | mammal, carnivore, pack, amphibious, fast, smart | uncommon | 水生/岸线猎手，群居 | tame:Y ride:N drop:肉/皮 | 幼→成;变体:海獭/巨獭 | 23 |

### 2.4 D. 幻想生物（25）

| # | id | 中文名 / English | 六轴（生态位·体型·智慧·阵营·层级） | LOD | HP | 移速 走/跑 | 攻/防 | 占格 | 食性 | 群系 | 行为原型 | 关键特质 tags | 稀有度 | 特殊能力 / 交互要点 | 驯/骑/掉落 | 成长阶段 / 变体 | 规则数 |
|---:|---|---|---|---:|---:|---|---|---:|---|---|---|---|---|---|---|---|---:|
| 1 | `unicorn` | 独角兽 / Unicorn | G·L·I·neutral·T1 | 2 | 150 | 1.4/3.8 | 16/3 | 1.1 | 草/果/净水 | forest,grove,meadow,alpine | 领地巡守 | mammal, herbivore, fey, holy, regenerator, rare, elite | rare | 纯洁象征，圣泉守护者，额角净化 | tame:N ride:N drop:角/鬃毛 | 幼→成;变体:暗黑独角兽(0.02) | 28 |
| 2 | `griffin` | 狮鹫 / Griffin | A·L·I·wild·T1 | 2 | 180 | 1.5/4.2 | 30/4 | 1.2 | 肉(马/羊/野山羊) | alpine,mountain,plateau | 空中盘旋 | bird, carnivore, volant, apex, territorial | rare | 鹰首狮身，山崖猎手 | tame:Y ride:Y drop:羽/爪/皮 | 幼→成;变体:皇家狮鹫(精英)/黑羽 | 21 |
| 3 | `pegasus` | 飞马 / Pegasus | G·L·I·neutral·T1 | 2 | 110 | 1.4/3.6 | 14/2 | 1.2 | 草/果 | alpine,plateau,meadow,grassland | 空中盘旋 | mammal, herbivore, volant, herd, domesticable, rideable, mount | rare | 云上群居，可驯化为坐骑 | tame:Y ride:Y drop:羽/毛 | 幼→成;变体:天马(精英)/暗夜飞马 | 28 |
| 4 | `manticore` | 人面狮 / Manticore | P·L·I·hostile·T1 | 2 | 120 | 1.4/3.8 | 24/2 | 1.1 | 肉(人/羊/鹿) | badlands,desert,mountain | 独行伏击 | mammal, carnivore, venomous, ambush, hostile | rare | 毒尾/刺，废墟游荡 | tame:N ride:N drop:毒刺/皮 | 幼→成;变体:双尾(精英) | 21 |
| 5 | `chimera` | 奇美拉 / Chimera | A·L·I·hostile·T1 | 2 | 160 | 1.3/3.6 | 28/3 | 1.2 | 肉(羊/鹿/人) | mountain,badlands,volcano | 追猎 | mammal, carnivore, fire_immune, hostile | epic | 多首组合兽，喷火 | tame:N ride:N drop:皮/角/火囊 | 幼→成;变体:三首/五首(精英) | 19 |
| 6 | `hydra` | 九头蛇 / Hydra | A·H·I·hostile·T2 | 3 | 900 | 1.0/2.4 | 55/6 | 2.4 | 肉(鱼/鹿/牛/人) | swamp,lake,river | 神话状态机 | reptile, carnivore, regenerator, venomous, boss, amphibious, no_breed | epic | 断头再生，沼泽霸主 | tame:N ride:N drop:毒血/鳞 | 无;变体:五头/九头(阶段) | 30 |
| 7 | `medusa` | 蛇发女妖 / Medusa | P·M·Sm·hostile·T1 | 2 | 90 | 1.2/2.6 | 16/2 | 0.9 | 肉(人/石化的猎物) | mountain,alpine,badlands | 领地巡守 | fey, carnivore, petrify, hostile, smart | rare | 凝视石化，遗迹守卫 | tame:N ride:N drop:蛇发/石心 | 幼→成;变体:戈尔贡三姐妹(精英) | 21 |
| 8 | `harpy` | 鹰身女妖 / Harpy | P·M·Sm·hostile·T1 | 2 | 60 | 1.4/3.8 | 12/0 | 0.8 | 肉/果/抢来的食物 | alpine,beach,reef,grassland | 俯冲掠食 | fey, carnivore, volant, pack, hostile, smart | uncommon | 风暴之女，抢食 | tame:N ride:N drop:羽/爪 | 幼→成;变体:风暴女妖(精英) | 26 |
| 9 | `treant` | 树精 / Treant | Sy·H·Sm·neutral·T1 | 2 | 420 | 0.5/1.2 | 36/8 | 2.2 | 水/阳光/腐殖质 | forest,grove,rainforest,pine | 拟态伪装 | plant_like, symbiont, armored, mimic, regenerator, territorial, no_breed | rare | 森林守卫，伪装成树 | tame:N ride:N drop:硬木/树心 | 无;变体:古树精(精英)/枯树精 | 28 |
| 10 | `dryad` | 树妖 / Dryad | Sy·M·Sm·neutral·T1 | 2 | 80 | 1.2/2.4 | 10/2 | 0.9 | 水/阳光/果 | forest,grove,rainforest | 共生清洁 | fey, symbiont, smart, plant_like | rare | 林木共生，唤醒森林 | tame:N ride:N drop:花露/木心 | 幼→成 | 19 |
| 11 | `fairy` | 仙子 / Fairy | Sy·T·Sm·neutral·T1 | 2 | 22 | 1.6/3.4 | 4/0 | 0.3 | 花蜜/露水/花粉 | meadow,forest,grove,rainforest,falls | 授粉 | fey, symbiont, volant, flock, smart | rare | 花粉/祝福，小型光环 | tame:N ride:N drop:仙尘 | 幼→成;变体:花仙/光仙 | 24 |
| 12 | `slime` | 史莱姆 / Slime | S·S·I·wild·T1 | 2 | 60 | 0.7/1.4 | 8/2 | 0.6 | 腐肉/有机物/矿物 | swamp,lake,river | 元素吸收 | ooze, scavenger, shapeshifter, acid, split, regenerator | uncommon | 腐蚀/分裂，洞窟清道夫 | tame:N ride:N drop:凝胶 | 幼→成;变体:绿/蓝/红(元素)/巨史莱姆 | 23 |
| 13 | `cyclops` | 独眼巨人 / Cyclops | A·H·Sm·hostile·T2 | 3 | 1400 | 1.0/2.4 | 75/8 | 2.6 | 肉(羊/牛/人) | mountain,badlands,alpine | 神话状态机 | giant, humanoid, carnivore, boss, hostile, no_breed | epic | 砸村取粮的巨怪 | tame:N ride:N drop:巨棒/皮 | 无;变体:独眼酋长(精英) | 28 |
| 14 | `mushroomfolk` | 蘑菇人 / Mushroomfolk | Sy·S·Sm·neutral·T1 | 2 | 40 | 0.8/1.6 | 5/1 | 0.6 | 腐殖质/孢子/水 | rainforest,forest,swamp,grove | 群体意识 | fungus, symbiont, flock, spore, smart, plant_like | rare | 菌丝网络，孢子共生 | tame:N ride:N drop:孢子/菌盖 | 幼→成;变体:毒伞/发光菌 | 26 |
| 15 | `kitsune` | 九尾狐 / Kitsune | P·M·Sm·neutral·T1 | 2 | 95 | 1.5/3.8 | 14/1 | 0.9 | 肉/果/魔力 | forest,grove,pine,meadow | 拟态伪装 | fey, carnivore, shapeshifter, smart, illusion, no_breed | rare | 幻术与魅惑，狐群之主 | tame:N ride:N drop:狐火/尾毛 | 无;变体:三尾/九尾(阶段) | 26 |
| 16 | `kappa` | 河童 / Kappa | O·S·Sm·neutral·T1 | 2 | 55 | 1.2/2.6 | 9/2 | 0.6 | 鱼/瓜/果/水 | pond,lake,river,stream,swamp,falls | 水生游弋 | fey, omnivore, amphibious, smart, water_weak | uncommon | 水域精怪，怕干涸 | tame:N ride:N drop:甲壳/皿 | 幼→成 | 24 |
| 17 | `yeti` | 雪人 / Yeti | A·L·Sm·neutral·T1 | 2 | 180 | 1.2/2.8 | 26/3 | 1.2 | 肉/果/苔 | alpine,tundra,ice | 领地巡守 | humanoid, carnivore, cold_immune, smart, fire_weak, territorial | rare | 雪山隐士，怕火 | tame:N ride:N drop:厚毛/皮 | 幼→成;变体:雪怪首领(精英) | 23 |
| 18 | `bandersnatch` | 荒原怪兽 / Bandersnatch | P·M·I·hostile·T1 | 2 | 95 | 1.6/4.2 | 18/1 | 0.9 | 肉/腐肉 | badlands,desert,savanna | 追猎 | beast, carnivore, fearless, fast, hostile | rare | 凶狠疯兽，无视恐惧 | tame:N ride:N drop:皮/齿 | 幼→成 | 21 |
| 19 | `jabberwock` | 贾巴沃克 / Jabberwock | A·L·Sm·hostile·T2 | 2 | 260 | 1.4/3.6 | 36/4 | 1.3 | 肉/腐肉 | badlands,swamp,volcano | 追猎 | beast, carnivore, volant, terror_roar, hostile, no_breed | epic | 传说怪鸟，吐息恐惧 | tame:N ride:N drop:翼膜/利齿 | 无 | 26 |
| 20 | `will_o_wisp` | 鬼火 / Will-o'-Wisp | Sy·T·Sm·neutral·T1 | 2 | 15 | 1.4/2.4 | 4/0 | 0.3 | 魔力/恐惧/沼气 | swamp,pond,lake,badlands,falls | 徘徊引路 | spirit, elemental, fire, volant, illusion, invisible | uncommon | 引路或引人入沼泽 | tame:N ride:N drop:鬼火 | 无;变体:引路灵/诱魂火 | 26 |
| 21 | `kelpie` | 凯尔派 / Kelpie | P·M·Sm·hostile·T1 | 2 | 70 | 1.5/4.0 | 14/1 | 0.9 | 肉(人/羊)/水草 | lake,river,pond,estuary | 拟态伪装 | fey, carnivore, shapeshifter, amphibious, ambush, lure | rare | 化作骏马诱人骑乘，入水现形 | tame:N ride:N drop:水鬃/鳞 | 无;变体:水马/水鬼 | 26 |
| 22 | `basilisk` | 蛇怪 / Basilisk | A·M·Sm·hostile·T2 | 2 | 130 | 1.1/2.6 | 24/4 | 0.9 | 肉/石化猎物 | badlands,desert,swamp | 独行伏击 | reptile, carnivore, petrify, venomous, hostile, ambush | epic | 凝视石化，毒息腐蚀 | tame:N ride:N drop:毒囊/冠羽 | 幼→成;变体:蛇王(精英) | 26 |
| 23 | `sphinx` | 斯芬克斯 / Sphinx | P·L·Sm·neutral·T2 | 2 | 220 | 1.3/3.2 | 28/5 | 1.2 | 肉/谜题失败者 | desert,badlands,plateau | 领地巡守 | fey, carnivore, smart, riddle, territorial, no_breed | epic | 遗迹守谜者，答错者受罚 | tame:N ride:N drop:谜石板/金饰 | 无 | 26 |
| 24 | `cockatrice` | 鸡蛇兽 / Cockatrice | P·S·I·hostile·T1 | 2 | 45 | 1.2/2.8 | 10/1 | 0.5 | 种子/昆虫/小兽 | badlands,grassland,mountain | 独行伏击 | bird, reptile, carnivore, petrify, venomous, hostile | rare | 鸡身蛇尾，瞪视石化 | tame:N ride:N drop:毒腺/羽 | 幼→成 | 23 |
| 25 | `warg` | 座狼 / Warg | P·L·Sm·hostile·T1 | 2 | 110 | 1.6/4.2 | 20/2 | 1.1 | 肉(鹿/羊/人) | pine,tundra,badlands,mountain | 群猎 | mammal, carnivore, pack, rideable, mount, smart, hostile | rare | 兽人/哥布林的骑乘战狼 | tame:Y ride:Y drop:肉/皮/齿 | 幼→成;变体:头狼(精英)/霜狼 | 28 |

### 2.5 E. 亡灵（8）

| # | id | 中文名 / English | 六轴（生态位·体型·智慧·阵营·层级） | LOD | HP | 移速 走/跑 | 攻/防 | 占格 | 食性 | 群系 | 行为原型 | 关键特质 tags | 稀有度 | 特殊能力 / 交互要点 | 驯/骑/掉落 | 成长阶段 / 变体 | 规则数 |
|---:|---|---|---|---:|---:|---|---|---:|---|---|---|---|---|---|---|---|---:|
| 1 | `skeleton` | 骷髅兵 / Skeleton | P·M·I·undead·T1 | 2 | 45 | 1.1/2.6 | 10/3 | 0.8 | 无(魔力驱动) | swamp,badlands,mountain | 召唤亡灵 | undead, humanoid, carnivore, poison_immune, holy_weak, blunt_weak, no_breed | uncommon | 基础亡灵，受圣光/钝击克制 | tame:N ride:N drop:骨/锈剑 | 无;变体:持盾/弓手/骷髅骑士(精英) | 25 |
| 2 | `zombie` | 行尸 / Zombie | P·M·I·undead·T1 | 2 | 55 | 0.6/1.4 | 8/0 | 0.8 | 肉(活物)/腐肉 | swamp,forest,grassland,badlands | 感染转化 | undead, humanoid, slow, infectious, holy_weak, fire_weak, no_breed | common | 被咬传染的慢速群 | tame:N ride:N drop:腐肉 | 无;变体:疾行尸/巨尸(精英)/溺尸 | 28 |
| 3 | `ghoul` | 食尸鬼 / Ghoul | S·M·I·undead·T1 | 2 | 50 | 1.4/3.4 | 14/1 | 0.8 | 腐肉/尸/活物 | badlands,swamp,desert,grassland | 食腐清道 | undead, humanoid, scavenger, fast, infectious, nocturnal, no_breed | uncommon | 高速撕咬，食腐 | tame:N ride:N drop:腐肉/骨 | 无;变体:食尸鬼王(精英) | 28 |
| 4 | `wraith` | 幽魂 / Wraith | P·M·I·undead·T2 | 2 | 70 | 1.3/2.8 | 16/0 | 0.8 | 灵魂/恐惧 | swamp,badlands,forest,mountain | 夜行游猎 | undead, spirit, incorporeal, nocturnal, fire_weak, holy_weak, no_breed | rare | 无视物理，怕火把/圣光 | tame:N ride:N drop:魂尘 | 无;变体:怨魂/缚魂 | 31 |
| 5 | `banshee` | 怨灵 / Banshee | S·M·I·undead·T2 | 2 | 60 | 1.2/2.6 | 8/0 | 0.8 | 恐惧/哀恸 | swamp,mountain,badlands | 夜行游猎 | undead, spirit, incorporeal, terror_roar, nocturnal, holy_weak, no_breed | rare | 哀嚎恐惧，不物理攻击 | tame:N ride:N drop:魂尘/泪晶 | 无 | 28 |
| 6 | `vampire` | 吸血鬼 / Vampire | P·M·Sm·undead·T2 | 2 | 110 | 1.4/3.8 | 20/2 | 0.9 | 血/活物 | mountain,forest,grove,badlands | 夜行游猎 | undead, humanoid, smart, nocturnal, regenerator, shapeshifter, sun_weak, no_breed | epic | 昼弱夜强，可转化他人 | tame:N ride:N drop:血晶/斗篷 | 无;变体:吸血鬼领主(精英)/蝠化 | 33 |
| 7 | `wight` | 尸妖 / Wight | P·M·I·undead·T1 | 2 | 80 | 1.0/2.2 | 14/4 | 0.8 | 无(墓地守卫) | swamp,badlands,mountain | 筑巢护巢 | undead, humanoid, armored, guardian, cold_immune, no_breed | uncommon | 墓地守卫，带墓碑护甲 | tame:N ride:N drop:墓碑石/骨 | 无;变体:尸妖守卫长 | 23 |
| 8 | `lich` | 巫妖 / Lich | P·M·Sm·undead·T3 | 3 | 600 | 1.0/2.2 | 42/5 | 0.9 | 灵魂/魔力/生者 | swamp,badlands,mountain | 神话状态机 | undead, humanoid, smart, boss, summoner, magic, phases, holy_weak, no_breed | legendary | 亡灵领主，召唤与诅咒 | tame:N ride:N drop:命匣/法杖/魂晶 | 无;变体:大巫妖(精英)/半巫妖 | 43 |

### 2.6 F. 元素生物（9）

| # | id | 中文名 / English | 六轴（生态位·体型·智慧·阵营·层级） | LOD | HP | 移速 走/跑 | 攻/防 | 占格 | 食性 | 群系 | 行为原型 | 关键特质 tags | 稀有度 | 特殊能力 / 交互要点 | 驯/骑/掉落 | 成长阶段 / 变体 | 规则数 |
|---:|---|---|---|---:|---:|---|---|---:|---|---|---|---|---|---|---|---|---:|
| 1 | `fire_elemental` | 火元素 / Fire Elemental | P·M·I·neutral·T2 | 2 | 140 | 1.2/2.8 | 24/2 | 0.8 | 燃素/木/油 | volcano,badlands,desert | 元素吸收 | elemental, fire, fire_immune, fire_weak_water, volant, no_breed | uncommon | 点燃/免疫火，遇水转化蒸汽 | tame:N ride:N drop:火核 | 无;变体:烈焰/余烬 | 26 |
| 2 | `water_elemental` | 水元素 / Water Elemental | P·M·I·neutral·T2 | 2 | 160 | 1.2/2.6 | 20/2 | 0.9 | 水/湿气/血 | river,lake,pond,swamp,reef,falls | 元素吸收 | elemental, water, amphibious, heal_ally, shock_weak, no_breed | uncommon | 淹没/治疗，遇电导电 | tame:N ride:N drop:水核 | 无;变体:清泉/浊流 | 29 |
| 3 | `earth_elemental` | 土元素 / Earth Elemental | P·L·I·neutral·T2 | 2 | 280 | 0.8/1.8 | 26/10 | 1.3 | 岩石/矿/土 | mountain,alpine,badlands,plateau | 元素吸收 | elemental, earth, armored, heavy, slow, blunt_weak, no_breed | uncommon | 高护甲慢速，重塑土地 | tame:N ride:N drop:岩核/矿石 | 无;变体:花岗岩/砂岩 | 31 |
| 4 | `air_elemental` | 气元素 / Air Elemental | P·M·I·neutral·T2 | 2 | 100 | 1.6/3.8 | 16/0 | 0.8 | 风/风暴/飞鸟 | alpine,mountain,plateau,grassland,falls | 元素吸收 | elemental, air, volant, fast, evasive, storm_boost, no_breed | uncommon | 高速闪避，风暴增益 | tame:N ride:N drop:风核 | 无;变体:清风/飓风 | 31 |
| 5 | `ice_elemental` | 冰元素 / Ice Elemental | P·M·I·neutral·T2 | 2 | 150 | 1.0/2.2 | 22/3 | 0.9 | 水/寒/冰 | ice,tundra,alpine | 元素吸收 | elemental, ice, cold_immune, fire_weak, freeze, no_breed | uncommon | 冻结/减速，怕火 | tame:N ride:N drop:冰核 | 无;变体:霜魂/冰晶 | 26 |
| 6 | `lightning_elemental` | 雷元素 / Lightning Elemental | P·M·I·neutral·T2 | 2 | 120 | 1.8/4.2 | 26/0 | 0.8 | 雷云/金属/湿气 | mountain,plateau,grassland,volcano | 元素吸收 | elemental, lightning, fast, chain_shock, storm_boost, earth_weak, no_breed | rare | 链式伤害，雨/湿地强化 | tame:N ride:N drop:雷核 | 无;变体:球状闪电 | 31 |
| 7 | `magma_elemental` | 熔岩元素 / Magma Elemental | P·L·I·neutral·T2 | 2 | 320 | 0.8/1.6 | 34/8 | 1.3 | 岩石/熔岩/金属 | volcano,mountain,badlands | 元素吸收 | elemental, fire, earth, fire_immune, heavy, slow, water_weak, no_breed | rare | 岩浆泼溅，火山生成 | tame:N ride:N drop:熔核/黑曜石 | 无;变体:黑曜岩/熔流 | 30 |
| 8 | `shadow_elemental` | 暗影元素 / Shadow Elemental | P·M·I·hostile·T2 | 2 | 90 | 1.4/3.0 | 18/1 | 0.8 | 光/生命/恐惧 | swamp,forest,badlands,mountain | 拟态伪装 | elemental, shadow, stealth, drain, light_weak, nocturnal, no_breed | rare | 怕光，持续偷取 | tame:N ride:N drop:影核 | 无;变体:影卫/夜魔 | 31 |
| 9 | `crystal_golem` | 水晶魔像 / Crystal Golem | P·L·I·neutral·T2 | 2 | 300 | 0.7/1.4 | 28/12 | 1.3 | 魔力/矿脉 | mountain,alpine,badlands,desert | 领地巡守 | construct, elemental, armored, slow, magic_reflect, blunt_weak, no_breed | rare | 反射魔法，脆于钝击 | tame:N ride:N drop:魔晶/石核 | 无;变体:紫晶/翡翠 | 31 |

### 2.7 G. 巨兽（8）

| # | id | 中文名 / English | 六轴（生态位·体型·智慧·阵营·层级） | LOD | HP | 移速 走/跑 | 攻/防 | 占格 | 食性 | 群系 | 行为原型 | 关键特质 tags | 稀有度 | 特殊能力 / 交互要点 | 驯/骑/掉落 | 成长阶段 / 变体 | 规则数 |
|---:|---|---|---|---:|---:|---|---|---:|---|---|---|---|---|---|---|---|---:|
| 1 | `mammoth` | 猛犸 / Mammoth | G·H·Sm·wild·T2 | 2 | 1300 | 0.9/2.2 | 60/6 | 2.2 | 草/叶/树皮 | tundra,pine,ice,alpine | 群居防御 | mammal, herbivore, herd, giant, cold_immune, heavy, ecosystem_engineer, domesticable | epic | 苔原巨兽，可被驯化 | tame:Y ride:Y drop:肉/象牙/厚皮 | 幼→成;变体:长毛/战象(精英)/猛犸战兽 | 33 |
| 2 | `whale` | 巨鲸 / Great Whale | F·H·Sm·neutral·T2 | 2 | 2600 | 0.9/2.0 | 45/4 | 2.6 | 浮游/鱼群/磷虾 | deep_sea,shallow_sea | 水生游弋 | mammal, filter, giant, aquatic, smart, whale_song, no_breed | epic | 深海巨兽，可被捕鲸 | tame:N ride:N drop:鲸油/肉/骨 | 幼→成;变体:蓝鲸/抹香鲸 | 28 |
| 3 | `giant_turtle` | 巨龟 / Giant Turtle | G·H·I·neutral·T2 | 2 | 3200 | 0.4/0.8 | 55/18 | 2.6 | 水草/果/贝 | shallow_sea,beach,reef,deep_sea | 水生游弋 | reptile, herbivore, giant, armored, amphibious, slow, no_breed | epic | 慢速高甲，驮岛 | tame:N ride:Y drop:龟甲/肉 | 幼→成;变体:岛龟(精英) | 31 |
| 4 | `cave_worm` | 洞穴巨蠕 / Cave Worm | P·H·I·wild·T2 | 2 | 1100 | 1.0/2.2 | 70/6 | 2.4 | 肉/土/矿 | mountain,badlands,desert,swamp | 掘土打洞 | worm, carnivore, giant, burrower, tremor_sense, ambush, no_breed | rare | 隧道蠕动，撞墙破坏 | tame:N ride:N drop:皮/齿/矿 | 幼→成;变体:紫虫/沙虫(精英) | 31 |
| 5 | `giant_ape` | 巨猿 / Giant Ape | O·H·Sm·wild·T2 | 2 | 1400 | 1.1/2.6 | 72/6 | 2.2 | 果/叶/竹/肉 | rainforest,forest,mountain | 群居防御 | mammal, omnivore, giant, smart, herd, thrower, no_breed | epic | 丛林巨兽，投掷 | tame:N ride:N drop:肉/皮/骨 | 幼→成;变体:白猿(0.01)/银背(精英) | 28 |
| 6 | `great_elk` | 巨鹿 / Great Elk | G·H·I·wild·T2 | 2 | 1000 | 1.2/3.2 | 58/5 | 2.2 | 草/叶/果 | forest,pine,tundra | 领地巡守 | mammal, herbivore, giant, herd, antler_charge, territorial, no_breed | epic | 森林王兽，角冲撞 | tame:N ride:N drop:肉/巨角/皮 | 幼→成;变体:森林之主(精英) | 28 |
| 7 | `megalodon` | 巨齿鲨 / Megalodon | A·H·I·wild·T2 | 2 | 2400 | 1.5/4.0 | 95/6 | 2.6 | 肉(鲸/鲨/鱼/船) | deep_sea,shallow_sea,reef | 追猎 | fish, carnivore, giant, aquatic, apex, no_breed | legendary | 海洋霸主，咬断船 | tame:N ride:N drop:齿/肉/鳍 | 幼→成;变体:上古巨齿鲨 | 32 |
| 8 | `mumak` | 猛犸战兽 / Mumak | G·H·I·player·T2 | 2 | 1800 | 1.0/2.4 | 78/8 | 2.4 | 草/叶/饲料 | grassland,savanna,badlands | 群居迁徙 | mammal, herbivore, giant, war_beast, rideable, mount, armored | epic | 可驯化的战争巨兽 | tame:Y ride:Y drop:肉/象牙/战甲 | 幼→成;变体:披甲战兽(精英) | 28 |

### 2.8 H. 龙/海怪等神话生物（15）

| # | id | 中文名 / English | 六轴（生态位·体型·智慧·阵营·层级） | LOD | HP | 移速 走/跑 | 攻/防 | 占格 | 食性 | 群系 | 行为原型 | 关键特质 tags | 稀有度 | 特殊能力 / 交互要点 | 驯/骑/掉落 | 成长阶段 / 变体 | 规则数 |
|---:|---|---|---|---:|---:|---|---|---:|---|---|---|---|---|---|---|---|---:|
| 1 | `red_dragon` | 赤龙 / Red Dragon | A·C·Sm·hostile·T3 | 3 | 2600 | 1.2/2.0 | 110/14 | 3.5 | 肉(羊/鹿/野猪/狼/人)/腐肉 | volcano,alpine,mountain | 神话状态机 | dragon, mythic, volant, fire, fire_immune, boss, apex, no_breed | legendary | 火息/低飞恐惧 | tame:N ride:N drop:龙鳞/龙心/肉 | 无;变体:远古赤龙(0.05)/龙王 | 45 |
| 2 | `blue_dragon` | 蓝龙 / Blue Dragon | A·C·Sm·hostile·T3 | 3 | 2400 | 1.2/2.0 | 100/12 | 3.5 | 肉(鱼/鲸崽/羊/人) | mountain,lake,river,beach,plateau,falls | 神话状态机 | dragon, mythic, volant, lightning, storm_boost, boss, apex, no_breed | legendary | 雷息/水边巢穴 | tame:N ride:N drop:龙鳞/雷囊/肉 | 无;变体:远古蓝龙 | 48 |
| 3 | `ice_dragon` | 冰龙 / Ice Dragon | A·C·Sm·hostile·T3 | 3 | 2500 | 1.1/1.8 | 95/15 | 3.5 | 肉(驯鹿/羊/熊/人) | ice,tundra,alpine | 神话状态机 | dragon, mythic, volant, ice, cold_immune, fire_weak, boss, apex, no_breed | legendary | 冰息/冻结，高山雪原 | tame:N ride:N drop:龙鳞/冰心/肉 | 无;变体:霜龙/远古冰龙 | 47 |
| 4 | `black_dragon` | 黑龙 / Black Dragon | A·C·Sm·hostile·T3 | 3 | 2700 | 1.1/1.9 | 105/14 | 3.5 | 肉(人/牲畜)/腐肉 | swamp,badlands,volcano | 神话状态机 | dragon, mythic, volant, acid, swamp_dweller, boss, apex, no_breed | legendary | 酸息/腐化沼泽 | tame:N ride:N drop:龙鳞/酸囊/肉 | 无;变体:腐沼黑龙 | 45 |
| 5 | `wyvern` | 双足飞龙 / Wyvern | A·L·Sm·hostile·T2 | 2 | 420 | 1.4/4.0 | 40/4 | 1.6 | 肉(羊/鹿/人) | mountain,alpine,badlands,volcano | 俯冲掠食 | dragon, mythic, volant, venomous, pack, no_breed | epic | 毒尾，群居的次级龙 | tame:Y ride:Y drop:毒刺/翼膜/鳞 | 幼→成;变体:毒翼/火翼 | 33 |
| 6 | `jiao` | 蛟龙 / Jiao | A·H·Sm·neutral·T3 | 3 | 2200 | 1.0/2.2 | 85/12 | 3.0 | 肉(鱼/牛/人)/珠 | river,lake,deep_sea,estuary,swamp,falls | 神话状态机 | dragon, mythic, aquatic, amphibious, water, storm_boost, boss, no_breed | legendary | 东方水龙，深潭潜伏 | tame:N ride:N drop:龙珠/鳞/须 | 无;变体:走蛟/化龙(阶段) | 48 |
| 7 | `roc` | 鹏 / Roc | A·C·Sm·wild·T3 | 3 | 3000 | 1.2/3.0 | 120/10 | 3.6 | 肉(羊/牛/象崽/鲸) | alpine,mountain,plateau,tundra | 神话状态机 | bird, mythic, volant, giant, migratory, boss, apex, no_breed | legendary | 高空抓羊，季节迁徙 | tame:N ride:N drop:巨羽/爪/蛋 | 无;变体:金翅大鹏 | 48 |
| 8 | `kraken` | 海怪 / Kraken | A·C·Sm·hostile·T3 | 3 | 3200 | 1.0/2.4 | 115/12 | 3.8 | 肉(鲸/鱼/船员)/船 | deep_sea,shallow_sea | 神话状态机 | mythic, aquatic, giant, tentacle, boss, apex, no_breed | legendary | 深水翻船 | tame:N ride:N drop:触腕/墨囊/喙 | 无;变体:远古海怪 | 43 |
| 9 | `leviathan` | 利维坦 / Leviathan | A·C·Sm·hostile·T3 | 3 | 4200 | 1.2/2.6 | 140/14 | 4.0 | 肉(鲸/船队)/鱼群 | deep_sea,shallow_sea | 神话状态机 | mythic, aquatic, giant, whale_song, swallow, boss, apex, no_breed | legendary | 吞噬船队的海兽（鲸歌/漩涡） | tame:N ride:N drop:利维坦之心/鳞 | 无;变体:深渊利维坦 | 45 |
| 10 | `sea_serpent` | 海蛇 / Sea Serpent | A·H·Sm·hostile·T3 | 3 | 2000 | 1.5/3.2 | 80/10 | 3.0 | 肉(鱼/船员) | deep_sea,shallow_sea,reef,estuary | 神话状态机 | mythic, aquatic, serpent, constrict, boss, no_breed | legendary | 缠绕船只，岛屿间游弋 | tame:N ride:N drop:鳞/毒牙/筋 | 无;变体:双头海蛇 | 44 |
| 11 | `phoenix` | 凤凰 / Phoenix | A·M·Sm·neutral·T3 | 3 | 1600 | 1.4/3.6 | 90/8 | 1.8 | 灵火/果实/香木 | volcano,alpine,mountain,forest | 涅槃重生 | bird, mythic, volant, fire, fire_immune, regenerator, rebirth, holy, boss, no_breed | legendary | 浴火重生，火焰治疗 | tame:N ride:N drop:凤羽/火种/蛋 | 无;变体:朱雀/青鸾 | 52 |
| 12 | `qilin` | 麒麟 / Qilin | Sy·L·Sm·divine·T3 | 3 | 1800 | 1.3/3.2 | 70/10 | 1.6 | 草/灵果/露水 | forest,meadow,grassland,alpine | 祥瑞赐福 | mythic, herbivore, holy, volant, bless, fertility, boss, no_breed | legendary | 祥瑞，治愈土地与丰产 | tame:N ride:N drop:麟角/鳞/仁心 | 无;变体:火麒麟/水麒麟 | 48 |
| 13 | `naga` | 娜迦 / Naga | A·L·Sm·hostile·T3 | 3 | 1500 | 1.2/3.0 | 66/9 | 2.2 | 肉(人/牲畜)/鱼 | river,lake,estuary,shallow_sea,swamp | 领地巡守 | mythic, serpent, humanoid, aquatic, smart, venomous, guardian, boss, no_breed | legendary | 河海交界的蛇形守卫 | tame:N ride:N drop:蛇鳞/毒牙/宝珠 | 无;变体:黑娜迦/娜迦女皇 | 50 |
| 14 | `vulture` | 峰巅鹫 / Peak Vulture | S·H·Sm·neutral·T3 | 3 | 1300 | 1.4/3.8 | 64/8 | 2.6 | 腐肉/羊崽/骨 | alpine,mountain,plateau,desert | 空中盘旋 | bird, mythic, scavenger, volant, giant, boss, no_breed | legendary | 高山腐食巨鸟，搜巢 | tame:N ride:N drop:巨羽/喙/爪 | 无;变体:秃鹫王 | 46 |
| 15 | `bone_dragon` | 骨龙 / Bone Dragon | A·C·I·undead·T3 | 3 | 2200 | 1.0/1.8 | 92/12 | 3.4 | 灵魂/腐肉/生者 | badlands,swamp,mountain,volcano | 神话状态机 | undead, dragon, mythic, volant, boss, apex, poison_immune, holy_weak, no_breed | legendary | 亡灵巨兽，可飞 | tame:N ride:N drop:龙骨/魂火 | 无;变体:远古骨龙(精英) | 50 |

### 2.9 I. 神祇/半神/神使/天使（10）

| # | id | 中文名 / English | 六轴（生态位·体型·智慧·阵营·层级） | LOD | HP | 移速 走/跑 | 攻/防 | 占格 | 食性 | 群系 | 行为原型 | 关键特质 tags | 稀有度 | 特殊能力 / 交互要点 | 驯/骑/掉落 | 成长阶段 / 变体 | 规则数 |
|---:|---|---|---|---:|---:|---|---|---:|---|---|---|---|---|---|---|---|---:|
| 1 | `mountain_spirit` | 山神 / Mountain Spirit | Sp·C·D·divine·T4 | 3 | 8000 | 1.0/2.0 | 180/30 | 4.0 | 信仰/山灵/祭品 | mountain,alpine,plateau,volcano | 领域光环 | divine, spirit, mythic, territorial, domain_aura, phases, no_breed | mythic | 山岳领域，庇佑/惩罚登者 | tame:N ride:N drop:无 | 无;变体:春山/怒山(阶段) | 49 |
| 2 | `river_god` | 河神 / River God | Sp·C·D·divine·T4 | 3 | 7000 | 1.2/2.4 | 160/24 | 4.0 | 信仰/河水/鱼 | river,lake,stream,estuary,falls | 领域光环 | divine, spirit, mythic, aquatic, domain_aura, phases, no_breed | mythic | 河流领域，防洪/泛滥 | tame:N ride:N drop:无 | 无;变体:安澜/洪怒(阶段) | 49 |
| 3 | `sea_god` | 海神 / Sea God | Sp·C·D·divine·T4 | 3 | 9000 | 1.2/2.6 | 200/28 | 4.0 | 信仰/海灵/船祭 | deep_sea,shallow_sea,reef,estuary | 领域光环 | divine, spirit, mythic, aquatic, domain_aura, storm, phases, no_breed | mythic | 海洋领域，风暴与禁渔 | tame:N ride:N drop:无 | 无;变体:静海/怒海(阶段) | 51 |
| 4 | `solar_avatar` | 太阳神使 / Solar Avatar | Sp·L·D·divine·T4 | 3 | 6500 | 1.5/3.2 | 170/22 | 2.4 | 信仰/日光 | plateau,desert,grassland,mountain | 领域光环 | divine, angel, mythic, holy, fire, domain_aura, volant, no_breed | mythic | 日光领域，灼烧亡灵 | tame:N ride:N drop:日晶 | 无;变体:晨曦/正午/日蚀(阶段) | 51 |
| 5 | `storm_avatar` | 雷神使 / Storm Avatar | Sp·L·D·divine·T4 | 3 | 6800 | 1.6/3.6 | 185/20 | 2.4 | 信仰/雷云 | mountain,plateau,grassland,volcano | 领域光环 | divine, angel, mythic, lightning, storm, domain_aura, volant, no_breed | mythic | 暴风领域，闪电裁决 | tame:N ride:N drop:雷晶 | 无;变体:积云/雷暴(阶段) | 51 |
| 6 | `forest_mother` | 森林之母 / Forest Mother | Sp·C·D·divine·T4 | 3 | 7500 | 0.8/1.6 | 150/26 | 4.0 | 信仰/森林/生灵 | forest,rainforest,grove,pine | 领域光环 | divine, spirit, mythic, plant_like, domain_aura, regenerator, phases, no_breed | mythic | 森林领域，复苏林木 | tame:N ride:N drop:无 | 无;变体:春生/枯荣(阶段) | 51 |
| 7 | `plague_avatar` | 瘟疫使者 / Plague Avatar | Sp·L·D·divine·T4 | 3 | 6000 | 1.2/2.6 | 150/18 | 2.4 | 信仰/疫病/腐 | swamp,badlands,desert,forest | 领域光环 | divine, mythic, disease, plague, domain_aura, phases, no_breed | mythic | 瘟疫领域，传播疾病 | tame:N ride:N drop:疫核 | 无;变体:潜伏/蔓延(阶段) | 49 |
| 8 | `harvest_guardian` | 丰收守护 / Harvest Guardian | Sp·L·D·divine·T4 | 3 | 6200 | 1.2/2.6 | 140/22 | 2.4 | 信仰/谷物/祭品 | meadow,grassland,savanna,plateau | 领域光环 | divine, mythic, domain_aura, fertility, phases, no_breed | mythic | 农业领域，丰产/歉收 | tame:N ride:N drop:麦穗金冠 | 无;变体:丰年/荒年(阶段) | 47 |
| 9 | `seraph` | 炽天使 / Seraph | Sp·L·D·divine·T4 | 3 | 7000 | 1.6/3.8 | 200/26 | 2.2 | 信仰/圣光 | plateau,alpine,mountain,meadow | 领域光环 | divine, angel, mythic, holy, volant, judgment, phases, no_breed | mythic | 六翼圣使，裁决邪祟，净化腐化 | tame:N ride:N drop:圣羽/圣火 | 无;变体:六翼/千眼(阶段) | 51 |
| 10 | `valkyrie` | 瓦尔基里 / Valkyrie | P·M·Sm·divine·T3 | 3 | 900 | 1.6/4.0 | 48/8 | 1.0 | 英灵/信仰 | alpine,mountain,plateau,grassland | 神话状态机 | divine, angel, mythic, volant, smart, chooser, war_maiden, no_breed | legendary | 战场遴选英灵，引渡亡魂 | tame:N ride:Y drop:银翼/长矛 | 无;变体:女武神首领 | 48 |

### 2.10 J. 恶魔（9）

| # | id | 中文名 / English | 六轴（生态位·体型·智慧·阵营·层级） | LOD | HP | 移速 走/跑 | 攻/防 | 占格 | 食性 | 群系 | 行为原型 | 关键特质 tags | 稀有度 | 特殊能力 / 交互要点 | 驯/骑/掉落 | 成长阶段 / 变体 | 规则数 |
|---:|---|---|---|---:|---:|---|---|---:|---|---|---|---|---|---|---|---|---:|
| 1 | `imp` | 小恶魔 / Imp | P·T·Sm·demon·T1 | 2 | 30 | 1.5/3.6 | 7/0 | 0.45 | 肉/恶作剧/契约 | volcano,badlands,swamp,desert | 群体意识 | demon, mythic, carnivore, flock, smart, trickster, fire_immune, no_breed | uncommon | 低阶捣蛋，成群 | tame:N ride:N drop:硫磺/小角 | 无;变体:捣蛋鬼/火imp | 34 |
| 2 | `hellhound` | 深渊魔犬 / Hellhound | P·M·I·demon·T1 | 2 | 70 | 1.6/4.2 | 15/1 | 0.9 | 肉/灵魂 | volcano,badlands,swamp | 群猎 | demon, mythic, carnivore, pack, fire_immune, fast, no_breed | uncommon | 火免/追猎，群体 | tame:N ride:N drop:魔犬齿/火腺 | 无;变体:三头魔犬(精英) | 29 |
| 3 | `fiend` | 恶魔 / Fiend | P·M·Sm·demon·T2 | 2 | 150 | 1.3/3.0 | 24/3 | 0.9 | 肉/灵魂/契约 | volcano,badlands,swamp,mountain | 领地巡守 | demon, mythic, humanoid, carnivore, smart, contract, fire_immune, no_breed | rare | 中阶战士，契约交换 | tame:N ride:N drop:魔角/契约卷 | 无;变体:契约魔/战魔 | 37 |
| 4 | `succubus` | 魅魔 / Succubus | P·M·Sm·demon·T2 | 2 | 95 | 1.4/3.2 | 14/1 | 0.9 | 精魄/欲望/契约 | badlands,swamp,volcano | 附身魅惑 | demon, mythic, humanoid, smart, charm, volant, shapeshifter, no_breed | rare | 魅惑/操控，不直接战斗 | tame:N ride:N drop:魅羽/心晶 | 无;变体:梦魇/夜魅 | 34 |
| 5 | `balrog` | 炎魔 / Balrog | A·L·Sm·demon·T3 | 3 | 900 | 1.2/2.8 | 70/8 | 1.8 | 肉/灵魂/熔岩 | volcano,mountain,badlands | 神话状态机 | demon, mythic, fire, fire_immune, flame_whip, boss, volant, no_breed | epic | 高阶恶魔，火焰鞭 | tame:N ride:N drop:炎魔角/火鞭 | 无;变体:深渊炎魔 | 39 |
| 6 | `shadow_demon` | 暗影魔 / Shadow Demon | P·M·I·demon·T1 | 2 | 65 | 1.5/3.6 | 16/0 | 0.8 | 恐惧/暗影/灵魂 | swamp,forest,badlands,mountain | 拟态伪装 | demon, mythic, shadow, stealth, nocturnal, light_weak, no_breed | uncommon | 潜伏/暗杀 | tame:N ride:N drop:影核/暗爪 | 无;变体:影魔刺客(精英) | 32 |
| 7 | `demon_lord` | 恶魔领主 / Demon Lord | A·H·Sm·demon·T3 | 3 | 2400 | 1.2/2.8 | 110/12 | 2.6 | 肉/灵魂/恐惧 | volcano,badlands,swamp | 神话状态机 | demon, mythic, humanoid, boss, summoner, aura, phases, fire_immune, no_breed | legendary | 入侵统领，LOD3 状态机 | tame:N ride:N drop:领主之心/魔角/战甲 | 无;变体:深渊领主/炼狱领主 | 47 |
| 8 | `cultist_summoner` | 邪教徒召唤师 / Cultist Summoner | Sp·M·Sm·hostile·T1 | 2 | 60 | 1.2/2.6 | 10/1 | 0.8 | 肉/契约/祭品 | swamp,badlands,mountain,forest | 召唤亡灵 | humanoid, mythic, carnivore, smart, summoner, hostile | uncommon | 人形召唤者，可被击杀以终止恶魔潮 | tame:N ride:N drop:祭刀/契约书 | 无;变体:高阶祭司 | 30 |
| 9 | `plague_demon` | 疫魔 / Plague Demon | P·M·I·demon·T2 | 2 | 120 | 1.1/2.4 | 18/2 | 0.9 | 腐肉/病气/灵魂 | swamp,badlands | 感染转化 | demon, mythic, disease, plague, poison, no_breed | rare | 散播疫病，死亡时爆出毒雾 | tame:N ride:N drop:疫核/腐角 | 无;变体:大疫魔(精英) | 30 |

### 2.11 K. 智慧种族/类人（12）

| # | id | 中文名 / English | 六轴（生态位·体型·智慧·阵营·层级） | LOD | HP | 移速 走/跑 | 攻/防 | 占格 | 食性 | 群系 | 行为原型 | 关键特质 tags | 稀有度 | 特殊能力 / 交互要点 | 驯/骑/掉落 | 成长阶段 / 变体 | 规则数 |
|---:|---|---|---|---:|---:|---|---|---:|---|---|---|---|---|---|---|---|---:|
| 1 | `elf` | 精灵 / Elf | Sp·M·Sa·tribe·T0 | 2 | 85 | 1.3/3.2 | 14/1 | 0.9 | 果/谷/肉/蜜 | forest,grove,meadow,pine | 聚落建造 | sapient, humanoid, mammal, archer, magic, long_lived, forest_folk | uncommon | 森林长寿，弓术/自然魔法 | tame:N ride:Y drop:装备/粮 | 幼→成→长老;变体:木精灵/高等精灵 | 25 |
| 2 | `dark_elf` | 黑暗精灵 / Dark Elf | Sp·M·Sa·tribe·T0 | 2 | 80 | 1.3/3.2 | 16/1 | 0.9 | 菌/肉/果 | mountain,swamp,badlands,forest | 聚落建造 | sapient, humanoid, mammal, nocturnal, assassin, magic, subterranean | rare | 地下/夜行，契约与刺客 | tame:N ride:Y drop:装备/毒药 | 幼→成→主母;变体:卓尔/影精灵 | 25 |
| 3 | `dwarf` | 矮人 / Dwarf | Sp·S·Sa·tribe·T0 | 2 | 120 | 1.0/2.2 | 15/3 | 0.8 | 谷/肉/酒/菌 | mountain,alpine,plateau,badlands | 聚落建造 | sapient, humanoid, mammal, miner, smith, armored, mountaineer | uncommon | 山地矿工，重甲/锻造 | tame:N ride:N drop:装备/矿/酒 | 幼→成→族长;变体:山丘矮人/深炉矮人 | 25 |
| 4 | `orc` | 兽人 / Orc | Sp·M·Sa·tribe·T0 | 2 | 110 | 1.2/2.8 | 20/2 | 0.9 | 肉/谷/酒 | grassland,mountain,badlands,savanna | 游牧骑射 | sapient, humanoid, mammal, warrior, tribal, raider | uncommon | 草原/山地，好战部落 | tame:N ride:Y drop:装备/牙饰 | 幼→成→酋长;变体:铁颚/血斧氏族 | 23 |
| 5 | `goblin` | 哥布林 / Goblin | Sp·S·Sa·tribe·T0 | 2 | 50 | 1.4/3.2 | 9/0 | 0.65 | 肉/菌/腐食/偷来的粮 | badlands,forest,pine,mountain,swamp | 游牧骑射 | sapient, humanoid, mammal, trickster, trapper, stealth, raider | common | 小型群居，偷窃/陷阱 | tame:N ride:Y drop:装备/零件 | 幼→成→头目;变体:哥布林萨满/狼骑手 | 25 |
| 6 | `halfling` | 半身人 / Halfling | Sp·S·Sa·tribe·T0 | 2 | 55 | 1.0/2.2 | 7/0 | 0.65 | 谷/果/肉/酒/茶 | meadow,grassland,grove,forest | 聚落建造 | sapient, humanoid, mammal, farm, festive, stealth, lucky | uncommon | 田园小民，农业/宴饮 | tame:N ride:N drop:装备/粮/茶 | 幼→成→长老;变体:河岸/丘陵半身人 | 25 |
| 7 | `centaur` | 半人马 / Centaur | Sp·L·Sa·tribe·T0 | 2 | 130 | 1.5/4.2 | 18/1 | 1.3 | 谷/果/肉/酒 | grassland,savanna,meadow,plateau | 游牧骑射 | sapient, humanoid, mammal, mounted_archer, nomad, fast | rare | 草原游牧，骑射 | tame:N ride:N drop:装备/弓/蹄铁 | 幼→成→酋长;变体:战马/重装 | 23 |
| 8 | `merfolk` | 鱼人 / Merfolk | Sp·M·Sa·tribe·T0 | 2 | 80 | 1.3/3.2 | 12/1 | 0.9 | 鱼/海藻/贝/珍珠 | shallow_sea,reef,estuary,deep_sea | 聚落建造 | sapient, humanoid, amphibious, aquatic, tide, trident, merchant | rare | 水下城邦，潮汐 | tame:N ride:Y drop:装备/珍珠 | 幼→成→祭司;变体:深海/珊瑚鱼人 | 25 |
| 9 | `lizardfolk` | 蜥蜴人 / Lizardfolk | Sp·M·Sa·tribe·T0 | 2 | 95 | 1.3/3.2 | 16/2 | 0.9 | 肉/鱼/蛋/虫 | swamp,desert,badlands,rainforest | 聚落建造 | sapient, humanoid, reptile, cold_blooded, ambusher, tribal | uncommon | 沼泽/荒漠，冷血 | tame:N ride:N drop:装备/鳞 | 幼→成→萨满;变体:沼鳞/沙鳞 | 23 |
| 10 | `ratfolk` | 鼠人 / Ratfolk | Sp·S·Sa·tribe·T0 | 2 | 55 | 1.3/3.0 | 9/0 | 0.7 | 谷/腐食/菌/垃圾 | badlands,swamp,forest,mountain | 聚落建造 | sapient, humanoid, mammal, plague_carrier, burrower, trader, pack | rare | 下水道/废墟，疫病 | tame:N ride:N drop:装备/零件 | 幼→成→鼠王;变体:疫鼠/工鼠 | 25 |
| 11 | `giantborn` | 巨人族 / Giantborn | Sp·H·Sa·tribe·T0 | 2/3 | 420 | 1.0/2.4 | 36/5 | 2.0 | 肉/谷/奶/酒 | mountain,alpine,tundra,plateau | 聚落建造 | sapient, humanoid, giant, tribal, herder, raider | rare | 山地/霜原，部落（巨魔/食人魔合并分支） | tame:N ride:N drop:装备/骨/皮 | 幼→成→族长;变体:霜巨人/食人魔/巨魔 | 23 |
| 12 | `minotaur` | 牛头人 / Minotaur | Sp·L·Sa·tribe·T1 | 2 | 220 | 1.3/3.4 | 32/3 | 1.3 | 肉/谷/酒 | mountain,badlands,alpine | 领地巡守 | humanoid, sapient, mammal, horned, labyrinth, berserk, smart | rare | 迷宫守卫，冲撞 | tame:N ride:N drop:牛角/战斧 | 幼→成→牛头王;变体:牛头领主 | 25 |

### 2.12 L. 特殊/环境生物（12）

| # | id | 中文名 / English | 六轴（生态位·体型·智慧·阵营·层级） | LOD | HP | 移速 走/跑 | 攻/防 | 占格 | 食性 | 群系 | 行为原型 | 关键特质 tags | 稀有度 | 特殊能力 / 交互要点 | 驯/骑/掉落 | 成长阶段 / 变体 | 规则数 |
|---:|---|---|---|---:|---:|---|---|---:|---|---|---|---|---|---|---|---|---:|
| 1 | `mimic` | 拟态怪 / Mimic | P·S·Sm·wild·T1 | 2 | 60 | 0.6/1.6 | 14/2 | 0.6 | 肉/宝箱中的宝物 | badlands,mountain,swamp,forest | 拟态伪装 | mimic, ooze, carnivore, ambush, shapeshifter, construct, smart | rare | 伪装成宝箱/门/矿石，近身突袭 | tame:N ride:N drop:宝箱内容/粘液 | 无;变体:宝箱怪/门怪/矿怪 | 28 |
| 2 | `coral_crab` | 珊瑚蟹 / Coral Crab | Sy·S·I·neutral·T1 | 2 | 55 | 0.9/1.8 | 8/4 | 0.6 | 藻/碎屑/浮游 | reef,shallow_sea,beach | 共生清洁 | crustacean, symbiont, aquatic, armored, reef_builder, ecosystem_engineer | uncommon | 礁石建造者，与珊瑚共生 | tame:N ride:N drop:蟹壳/珊瑚 | 幼→成;变体:巨礁蟹(精英) | 23 |
| 3 | `carrion_bloom` | 腐花 / Carrion Bloom | S·M·I·wild·T1 | 2 | 45 | 0.0/0.0 | 6/1 | 0.8 | 腐肉/尸骸 | grassland,forest,savanna,swamp | 食腐清道 | plant_like, scavenger, static, corpse_flower, spore | uncommon | 只在尸骸上开花，吸引食腐者 | tame:N ride:N drop:腐花蜜/孢子 | 幼→成 | 24 |
| 4 | `spore_crawler` | 孢子行者 / Spore Crawler | S·S·I·wild·T1 | 2 | 38 | 1.0/2.0 | 6/1 | 0.6 | 腐殖质/菌丝/植物 | rainforest,forest,swamp,grove | 拟态伪装 | fungus, scavenger, spore, blight, spreader, smart | uncommon | 游走散播孢子，使林地枯萎 | tame:N ride:N drop:孢子囊 | 幼→成;变体:毒孢/腐孢 | 26 |
| 5 | `magma_slug` | 熔岩蛞蝓 / Magma Slug | O·M·I·neutral·T1 | 2 | 130 | 0.5/1.0 | 16/6 | 0.9 | 岩石/矿/灰 | volcano,mountain,badlands | 元素吸收 | elemental, mollusk, omnivore, fire_immune, slow, miner, ecosystem_engineer | uncommon | 吞石吐火成岩，走过留熔痕 | tame:N ride:N drop:火成岩/熔核 | 幼→成;变体:巨熔蛞 | 25 |
| 6 | `moss_golem` | 苔藓魔像 / Moss Golem | Sy·L·Sm·neutral·T2 | 2 | 360 | 0.5/1.1 | 30/10 | 1.3 | 阳光/水/苔 | forest,grove,rainforest,swamp | 拟态伪装 | construct, plant_like, symbiont, armored, slow, guardian, mimic, no_breed | rare | 古林守卫，伪装成覆苔岩丘 | tame:N ride:N drop:苔石/木心 | 无;变体:古苔/花苔 | 33 |
| 7 | `sandworm` | 沙虫 / Sandworm | A·H·I·wild·T2 | 2 | 1100 | 1.2/3.0 | 72/5 | 2.4 | 肉(骆驼/人/牲畜) | desert,badlands,beach | 独行伏击 | worm, carnivore, giant, burrower, tremor_sense, ambush, no_breed | rare | 沙下伏击，感知地面震动 | tame:N ride:N drop:沙晶/齿/皮 | 幼→成;变体:沙王(精英) | 28 |
| 8 | `glowmoth` | 荧光蛾 / Glowmoth | Sy·T·I·neutral·T1 | 2 | 8 | 1.6/3.0 | 1/0 | 0.25 | 花蜜/露/菌 | forest,rainforest,swamp,grove | 授粉 | insect, symbiont, flock, volant, nocturnal, light_source, pollinator | uncommon | 洞穴/夜林光源，为菌类授粉 | tame:N ride:N drop:荧光粉 | 幼→成;变体:幽蓝/暖黄 | 28 |
| 9 | `deep_lantern` | 深海灯笼鱼 / Deep Lanternfish | P·S·I·wild·T1 | 2 | 36 | 1.2/2.8 | 8/0 | 0.5 | 小鱼/虾/浮游 | deep_sea,reef | 独行伏击 | fish, carnivore, aquatic, lure, bioluminescent, ambush | uncommon | 额灯诱饵，深海微光 | tame:N ride:N drop:灯腺/肉 | 幼→成;变体:巨型灯笼鱼 | 23 |
| 10 | `frost_mite` | 霜螨 / Frost Mite | Pa·T·I·wild·T1 | 2 | 10 | 1.2/2.4 | 3/1 | 0.25 | 体温/皮毛/苔 | ice,tundra,alpine | 寄生附着 | insect, parasite, swarm, cold_immune, frost, burrower | uncommon | 附着取暖，吸热致冻伤 | tame:N ride:N drop:霜壳 | 幼→成;变体:冰螨群 | 23 |
| 11 | `tar_blob` | 沥青团 / Tar Blob | S·M·I·wild·T1 | 2 | 90 | 0.4/0.8 | 8/3 | 0.9 | 腐物/油/动物 | swamp,badlands,desert | 拟态伪装 | ooze, scavenger, slow, sticky, flammable, amphibious | uncommon | 伪装成沥青坑，粘住猎物 | tame:N ride:N drop:沥青/焦油 | 幼→成;变体:油沼巨团 | 23 |
| 12 | `wind_jelly` | 风母 / Wind Jelly | F·S·I·neutral·T1 | 2 | 28 | 1.6/3.2 | 2/0 | 0.5 | 浮游/风灵/花粉 | alpine,plateau,grassland,beach,falls | 空中盘旋 | spirit, filter, volant, flock, storm_rider, passive | uncommon | 随风漂游，风暴前成群升空 | tame:N ride:N drop:风囊 | 幼→成;变体:雷母(精英) | 26 |

### 2.13 原 148 候选修订对账表

| 变更类型 | 条目 | 说明 |
|---|---|---|
| 原样保留（仅补全六轴/数值/tags） | 144 条 | 见各类目表；id 不变（`wolf` 对应原 `wolf`，`red_dragon` 对应原 `red_dragon` 等） |
| 改主类目 | `spider`、`shark`、`crocodile`、`octopus`（→ C）；`seagull`（→ B）；`bone_dragon`（E→H） | 行为是捕食/群集/神话巨兽，主类目按“默认 LOD 与预算”重排；id 不变 |
| 合并为变体 | `skeleton_knight` → `skeleton` 的 `elite` 变体（持盾/骑士）；`moray` → `octopus` 的 `reef` 变体；`salamander` → `cave_worm` 的幼体阶段；`djinn` → H 类扩展候选（`air_elemental` 的 `elite` 变体暂代） | 避免“同骨架同行为仅换皮”的条目膨胀；图鉴仍可通过变体页展示 |
| 新增·A 类（22） | `elk`、`antelope`、`gazelle`、`wild_horse`、`yak`、`bighorn_sheep`、`tapir`、`okapi`、`peccary`、`porcupine`、`hedgehog`、`squirrel`、`house_mouse`、`prairie_dog`、`junglefowl`、`mallard`、`wild_turkey`、`quail`、`panda`、`koala`、`platypus`、`armadillo` | 补“可驯化祖先/骑乘/家禽/种子传播/粮仓害虫/高山与雨林生态位”空白；其中 `wild_horse/camel/reindeer/ostrich/warg/mumak` 构成骑乘链 |
| 新增·B 类（2） | `termite`（筑丘分解者）、`anchovy`（海中鱼球） | 补分解者与海洋滤食群 |
| 新增·D 类（5） | `kelpie`（诱骑水马）、`basilisk`（石化）、`sphinx`（守谜）、`cockatrice`（石化）、`warg`（骑乘战狼） | 补“诱饵/石化/谜题/坐骑”四种幻想交互原型 |
| 新增·I 类（2） | `seraph` 炽天使、`valkyrie` 瓦尔基里 | 补“天使”覆盖；与 21 章信仰/神恩、`holy` 克制链对接 |
| 新增·J 类（1） | `plague_demon` 疫魔 | 与 R-11/R-39/R-62 疾病与腐化规则闭环 |
| 新增·K 类（1） | `minotaur` 牛头人 | 补“迷宫守卫/冲撞”类人生态位 |
| 新增·L 类（12） | `mimic`、`coral_crab`、`carrion_bloom`、`spore_crawler`、`magma_slug`、`moss_golem`、`sandworm`、`glowmoth`、`deep_lantern`、`frost_mite`、`tar_blob`、`wind_jelly` | 补“拟态/礁石建造/腐花/枯萎传播/熔岩改造/苔藓守卫/沙下伏击/授粉光源/深海诱饵/霜害寄生/沥青粘滞/风暴前兆”十二种环境交互 |
| 配套抽象模板 | `template:grazer_base`、`template:canid_base`、`template:dragon_base`、`template:undead_base`、`template:elemental_base`、`template:sapient_base`（[R-CR] §6.3 注）+ 本表 `art.template` 同名模板 | 正式 `assets/species/_templates.ron` 提供 6 个语义模板；样例 `extends` 用 `template:<art_template>_base` 便于美术侧对齐（见 §6 差异说明） |


---

## 3. 代表性生物深描（22 个）

> 选取原则：覆盖 12 个主类目、4 档 LOD、9 类骨架模板与 6 类交互；“生态位—行为循环—关键交互—文明/玩家意义—美术规格”五段式。行为循环用状态机/触发条件表述，交互给规则编号（§4），美术规格给尺寸/帧数/调色板方向（细节以 [ART-P] §2–§3 与 25 章为准）。

### 3.1 `deer` 斑鹿（LOD0/1，普通动物模板）

林地基础猎物与鹿群核心。平时以 3–12 只群为单位在草甸/疏林游荡取食，秋季发情争斗，冬季向低海拔迁移；个体只保存“群心 + 饥饿 + 数量”，近景才物化为完整个体。它把植被、狼群与人类狩猎串成最基础的一条能量链，也是玩家第一次投放动物时看到的“生态会自己跑”的样板。
- **行为循环**：`Graze → HerdMove → (感知捕食者≤8 格) Flee → (安全) Regroup → (春季/密度<K) Breed`；触发 R-02 逃跑、R-29 哨兵警报、R-21 迁徙（变体 `reindeer`）。
- **关键交互**：R-56 放牧啃草（写暖层 `grazed`）；R-01 被狼/虎追猎；R-86 被人类屠宰（肉 21、皮 1、骨 1）；R-13 喂食驯化（`tame:Y`）。
- **文明/玩家意义**：早期食物与皮革来源；过度放牧（R-59）会让草甸退化，玩家需用狼/猎人或神力调控鹿群。
- **美术规格**：`quadruped_m`，画布 20×14 px，e/n/s 三向；T0 必备 `idle4/walk8/run6/fight4/hurt2/dead3/eat4`；调色板 `fur #8a6a48`、`belly #e6dcc6`，冬季变体换雪地 ramp；成年雄鹿加角部件。

### 3.2 `sheep` 绵羊（LOD1，可驯化群居）

草甸与高原的群居食草者，早期文明“粮—毛—皮”三合一。野生群在威胁下向中心聚拢；被喂食驯化后转为 `livestock`，每 200 tick 产毛/奶，剪毛与未剪毛只是叠加层差异。它是“驯化—役用—产出”整条链最便宜的教学物种。
- **行为循环**：`Graze → HerdMove → (威胁) HerdCluster/Flee → (tamed) Follow → Produce`；群规模 3–20，`herd_min=3` 决定繁殖门槛。
- **关键交互**：R-13 喂食驯化、R-33 幼体印随、R-37 家畜产出、R-38 驯兽叛逃（饥饿>0.8 或受虐时 35% 概率野化）；被 R-01 狼群捕食。
- **文明/玩家意义**：定居点畜牧业的起点；羊群密度过高触发 R-59 草地退化，逼迫玩家轮牧或扩张。
- **美术规格**：`quadruped_m` 18×12 px，T0 全套帧（idle4/walk8/eat4/hurt2/dead3）；剪毛/未剪毛为叠加层；群心标记 3 点品字；白/黑/棕三套 ramp。

### 3.3 `wolf` 灰狼（LOD2，群猎模板）

捕食者模板物种：饥饿 >0.30 且 9 格内嗅/视到猎物才追猎，≥2 只时才围猎大型猎物；带 `territorial` 与 `pack`，狼群≥2 是林区生态的“健康阀”。群猎失败会触发饥饿上升→更冒险，形成可观测的“狼群逼近村庄”压力。
- **行为循环**：`Wander → (Hunger>0.30 & 感知猎物) Hunt → (Dist≤1) Fight → (进食) Sated → Rest`；`PackSize≥2 & 猎物 large_prey` 进入 `PackHunt`；夜间/受伤时 `Rally`（R-31）。
- **关键交互**：R-01/R-03 追猎与群猎；R-22 领地威吓（对非同类非猎物）；R-13 可驯化（概率 0.15，驯后 `pet`）；R-02 被更强者/火焰驱赶。
- **文明/玩家意义**：控制鹿/羊数量、给猎人提供皮与肉；村庄附近狼群≥3 时触发“猎狼”事件；`warg`/`hellhound` 是它的幻想/恶魔变体。
- **美术规格**：`quadruped_m` 16×12 px，T0 全套（含 `run8/fight5`，命中帧 `(2,"hit")`）；`fur #6a6a62`、`belly #cfc8b8`；变体白化/冬毛/恐狼（精英，加颈甲）。

### 3.4 `bison` 野牛（LOD1，群居防御）

草原大群迁徙者（每群 5–20）。受袭时不逃而围成防御圈：幼体居中、成体角朝外，狼群必须靠数量优势才能得手。它把“群居防御”（R-32）与“迁徙”（R-21）两条规则演示得最清楚，也是草原 NPP 的主要消费者。
- **行为循环**：`Graze → Migrate(季节) → (捕食者≤8 且 PackSize≥3) RingDefense → (威胁离开) Graze`。
- **关键交互**：R-32 防御圈、R-45 灾害惊群、R-03 被狼群围猎、R-86 人类狩猎（肉 46、皮、骨）。
- **文明/玩家意义**：草原文明的主要肉源；`muskox` 是苔原版的同一原型，`mumak` 是可驯化战争巨兽版。
- **美术规格**：`quadruped_m`（scale 1.15）22×14 px，T0/T1 之间；`idle4/walk8/run6/fight5/hurt2/dead3`；棕褐 ramp + 冬季加厚毛叠加层；群心标记。

### 3.5 `beaver` 河狸（LOD2，生态工程师）

唯一会改写地形的普通动物：在河流/溪流旁筑坝（R-85），把上游变成湿地、下游变浅滩，改变 `water`/`moist` 与周边 `habitat_score`。玩家砍坝或投狼会立刻看到“湿地退化→河狸迁走→鱼群减少”的连锁。
- **行为循环**：`Forage → (河岸 & 无坝) BuildDam → Lodge → (受袭) FleeToWater → (冬季) Cache`；`ecosystem_engineer + amphibious`。
- **关键交互**：R-85 筑坝、R-58 啃树（15% 伐倒概率）、R-46 被狼/熊捕食；与 `water_elemental`、`piranha` 共享水岸领地（R-54）。
- **文明/玩家意义**：改变河流与湿地，是“生态工程师”卖点；可被玩家利用来造湿地，也可能淹掉农田。
- **美术规格**：`quadruped_s` 14×10 px，T1；`idle4/walk6/swim4/fight4/hurt2/dead2`；棕褐 `fur #7a5a3a` + 齿白高光；坝体为独立建筑/地形叠加件（16×16 两帧）。

### 3.6 `bee` 蜜蜂（LOD1，授粉共生）

蜂群以 8–60 只代理存在，白天在草甸/疏林授粉（R-50），使 `bloom` 扩散、周边果/蜜产量上升；巢受袭时全群攻击（R-30，`swarmed` 减益）。驯化后成为 `livestock` 产蜜。它是“共生收益可见化”的最小闭环。
- **行为循环**：`Hive → Forage(授粉) → Return → (巢受损) SwarmAttack → (冬) Cluster`。
- **关键交互**：R-50 授粉、R-30 群攻、R-46 巨兽惧蜂（`giant` 对 `swarm+venomous` 逃跑）、R-13 驯化（蜂箱）。
- **文明/玩家意义**：农业增产的关键共生体；森林被烧后蜂群消失→果树结实率下降，玩家可投放蜂群恢复。
- **美术规格**：`swarm` 8×8 px，T1；`idle4/fly6` 两套外观（工蜂/熊蜂）；群心 3 点品字；黄黑 ramp；蜂蜜/蜂蜡为掉落图标。

### 3.7 `locust` 蝗虫（LOD1，灾害群）

“散居相→群居相”转换的灾害物种：密度超过阈值后代理切换为 `swarm` 群居相，沿 `crop_pest` 标签在 8 格内寻找农田并啃食（R-57），所过之处 `veg` 下降、饥荒风险上升。它是 21 章灾害与 08 章饥荒之间的活体接口。
- **行为循环**：`Solitary → (密度阈值) Gregarious → Migrate → RaidCrop → (食物耗尽/降温) Die`。
- **关键交互**：R-57 啃食作物、R-21 迁徙、R-59 过牧退化（共享退化标记）、被鸟/蝙蝠大量捕食（R-01）。
- **文明/玩家意义**：可被玩家“投放”为灾害武器，也可用鸟群/药剂/神力扑灭；粮仓与灌溉科技降低损失。
- **美术规格**：`swarm` 8×8 px，T1；`idle4/fly6`；散居相绿褐、群居相黄褐两套 ramp（只换色）；群心移动时加 1 px 抖动拖尾。

### 3.8 `crocodile` 沼鳄（LOD2，水岸伏击）

河岸/沼泽的顶级伏击者：静伏水边（`stealth`），猎物进入 2 格内才扑咬并拖入水中（R-25）；水中移速高于陆地。它会与河狸、水獭、鱼人争夺水岸（R-54），也是村庄“取水点风险”的来源。
- **行为循环**：`Lurk(岸边/半潜) → (猎物≤2 格) Ambush → Grapple → Feed → ReturnLurk`；受重创时 `Submerge` 逃离。
- **关键交互**：R-25 伏击扑击、R-54 水岸领地冲突、R-02 被大型猎物/象群反制；`crocodile` 的卵是 R-28/R-89 的护巢对象。
- **文明/玩家意义**：河道危险源与皮革/肉来源；鱼人聚落会主动猎鳄；玩家可投放鳄鱼封锁渡口。
- **美术规格**：`aquatic/serpent` 28×12 px，T0；`idle4/walk6/swim6/fight5/hurt2/dead3`；背甲深绿 `#4f6a3a`、腹部黄 `#cfc58f`；巨鳄变体加背棘部件。

### 3.9 `octopus` 章鱼（LOD2，底栖高智/拟态）

礁石与深海的聪明猎手：会用变色伪装（R-48 `camouflage/stealthed`）接近贝类与蟹，受威胁时喷墨（`Emit("ink_cloud")`）加速遁走；能短暂离水攀爬。它是“拟态/伪装”机制在普通动物里的代表。
- **行为循环**：`Hide(伪装) → (猎物≤2) Strike → Feed → (威胁) Ink & Flee → Den`；`smart` 使其会记住失败的捕猎点（`Belief` 短 TTL）。
- **关键交互**：R-48 变色伪装、R-25 伏击、R-01 捕食贝/蟹/鱼；被鲨、海鳝、海怪捕食。
- **文明/玩家意义**：鱼人渔场的高价值渔获与竞争者；玩家投放章鱼可清理礁区贝类，也可能让珍珠减产。
- **美术规格**：`aquatic` 18×14 px，T1；`idle4/swim6/fight4/hurt2/dead2` + 变色叠加层（4 帧）；体色随 `biome` 取 reef 暖橙/深海冷紫两套 ramp。

### 3.10 `eagle` 金雕（LOD2，空中捕食）

高空盘旋（`altitude 30–90 m`）搜索兔、旱獭与羊羔，进入 6 格后俯冲（R-25 变体 + 俯冲 `hit` 帧）；`sight_cells 14`、`senses_layers Ground|Air`。它是山地/高原食物链的空中顶点，也是“翼生物刷新”约束（高差 ≥60）的指示种。
- **行为循环**：`Soar(Circle) → (发现猎物) Dive → Grab → (成功) Feed / (失败) Climb → Soar`。
- **关键交互**：R-01 追猎、R-25 俯冲扑击、R-72 与 `roc` 共享“抓牲畜”模板；被 `griffin`/`roc` 压制。
- **文明/玩家意义**：山地牧民损失羊羔的原因；驯化后（`tame:Y`）可作侦查/猎鹰；`griffin` 是它的幻想放大版。
- **美术规格**：`avian` 20×16 px，T1；`idle4/fly6/walk4/fight4/hurt2/dead2`；翼 8 帧相位差；金褐背 `#8a6a3a`、翼尖深褐、喙黄 `#d9a441`。

### 3.11 `treant` 树精（LOD2，拟态守卫）

森林守卫：平时以“树”的外观静止（`disguised`），敌对生物进入 5 格才显形攻击（R-49），受致命伤后 6 格内若有成熟林可缓慢再生；不繁殖（`no_breed`），由 `dryad` 唤醒或古树事件产生。它让“森林本身会反击”成为可玩事实。
- **行为循环**：`Disguise(树形) → (入侵者≤5) Reveal → Fight → (威胁离开) Root & Regrow → Disguise`；`plant_like + mimic + regenerator`。
- **关键交互**：R-49 树精伪装、R-63 净化光环（与 `qilin`/`unicorn` 同标签）、R-12 怕火（`fire` 伤害 ×1.5）；与 `dryad` 共生（R-51）。
- **文明/玩家意义**：砍伐森林会触发树精敌意；精灵/森林之母阵营的天然盟友；玩家可用火攻但会引发林火。
- **美术规格**：树/giant 混合 48×64 px，T0；`idle4/walk6/fight5/hurt2/dead3` + 伪装态静态树帧；3 季树冠 ramp（春绿/秋橙/冬枯）；古树精变体加发光树心。

### 3.12 `slime` 史莱姆（LOD2，腐蚀/分裂）

洞窟与湿地的清道夫：吞食腐肉与有机物，酸液攻击可腐蚀护甲（R-64 同类效果），受击过半时分裂成两个小个体（R-84）；元素变体（绿/蓝/红）分别带毒/水/火抗性。它是“可被击杀但很难清光”的低威胁刷怪模板。
- **行为循环**：`Ooze(Wander) → (腐物≤4) Absorb → (受击<50% 且未冷却) Split → Ooze`。
- **关键交互**：R-84 分裂、R-64 酸液腐蚀、R-62 腐化扩散（红史莱姆）；被火/冰克制（蓝史莱姆遇火蒸发）。
- **文明/玩家意义**：下水道/地牢的入门怪；玩家可投放史莱姆清理尸体，防止亡灵转化（R-16）。
- **美术规格**：`swarm/blob` 12×10 px，T0；`idle4/walk6/fight3/hurt2/dead2`；半透明凝胶绿 `#6fbf5a`（高光 2 像素），蓝/红为换色 ramp；分裂时 2 帧挤压。

### 3.13 `hydra` 九头蛇（LOD3，再生神话）

沼泽霸主：`myth_tier 2`、`boss`，不繁殖。每损失 25% 生命触发一次再生（R-74），血量 <60% 时进入 `Regrow` 状态并长出新头（`phases` 3 段：五头→七头→九头），火伤可抑制再生。它把“神话状态表 + 阶段化战斗”讲得最完整。
- **行为循环**：`Lurk(沼泽) → (猎物/船只≤8) Emerge → MultiBite → (HP<60%) Regrow(阶段+1) → (HP<20%) Enrage → (重伤) Submerge`。
- **关键交互**：R-74 再生、R-18 火息克制（火伤 ×1.5 并禁止再生 40 tick）、R-77 发水（与 `jiao` 共享 `water` 标签）；毒血掉落。
- **文明/玩家意义**：沼泽区域的“关卡 Boss”；讨伐可获毒血/鳞片，失败则沼泽航线被封锁。
- **美术规格**：`serpent` 多段 48×48 px，T0；头节 3–5 段（每段 16×16，相位差 0.15 s 摆动）；`idle4/swim6/fight5/hurt2/dead3` + 断头再生 2 帧 + 粒子；鳞 `#5c7a4a`、腹 `#cfc58f`，毒绿高光。

### 3.14 `skeleton` 骷髅兵（LOD2，基础亡灵）

最基础的亡灵单位：由死灵法师、墓地或 `lich` 唤醒（R-78），不繁殖、不吃喝；钝击与圣光克制（`blunt_weak`/`holy_weak`，R-08 伤害 ×1.5），毒免疫。白天不受伤但移动略慢；被击杀后若 `reanimation_pending` 未清除，有概率被再次唤醒。
- **行为循环**：`Idle → (感知生者≤8 或受令) Advance → Fight → (目标死亡) Patrol → (日光/圣光) Cower`。
- **关键交互**：R-08 圣光克制、R-16 亡灵转化（被亡灵击杀的哺乳动物变僵尸）、R-78 巫妖唤亡；`skeleton_knight` 为其精英变体。
- **文明/玩家意义**：亡灵潮的基础单位，可用圣光/钝器/净化祝福（R-44）成片清理；玩家也可用死灵神力投放。
- **美术规格**：`biped_m` 16×24 px，T0；`idle4/walk8/run6/fight5/hurt2/dead3`；骨白 ramp `#e6dcc6` + 锈铁灰；持盾/弓手/骑士为武器部件变体。

### 3.15 `zombie` 行尸（LOD2，感染链）

被咬传染的慢速群：`infectious` 标签使其攻击附带 `plagued`（R-11 的载体之一），被它杀死的哺乳动物按 25% 概率转化为僵尸（R-16，非晴天）。单体弱但会滚雪球，是“疾病传播 + 亡灵转化”两条规则的交叉点。
- **行为循环**：`Shamble → (感知活物≤6) Chase → Bite(ApplyEffect plagued) → (目标死亡) Feed → (晴天/正午) Sluggish`。
- **关键交互**：R-11 瘟疫接触、R-16 亡灵转化、R-42 疫后免疫（幸存者获 `immune_plague`）、R-44 净化祝福。
- **文明/玩家意义**：聚落瘟疫失控的终点形态；隔离/焚尸/净化可阻断，玩家可用“治愈”神力止损。
- **美术规格**：`biped_m` 16×24 px，T0；`idle4/walk6/fight4/hurt2/dead2`；腐绿皮肤 `#7a8a5a` + 破衣灰；疾行尸/巨尸/溺尸为换色+缩放变体。

### 3.16 `fire_elemental` 火元素（LOD2，元素反应）

由火山、火场或法术召唤的短命元素（`no_breed`）：火免、近战附带 `burning`；遇水/冰触发反应（R-09/R-23）转化为蒸汽并生成 `steam_cloud`；在干燥林地会点燃周围（R-18 同模板）。它是“元素反应表 + 地形改写”的最小样本。
- **行为循环**：`Drift → (可燃物≤2) Ignite → (敌人≤2) FlameTouch → (遇水/冰) Quench→SteamWisp → (寿命尽) Collapse`。
- **关键交互**：R-09 遇水转化、R-23 火水成汽、R-12 火焰蔓延、R-69 风助火势；被水元素/冰龙克制。
- **文明/玩家意义**：玩家可投放它烧林/攻城，也会反噬自己的聚落；灭火需雨/水元素/消防队（21 章）。
- **美术规格**：`swarm/blob+fx` 16×20 px，T0；`idle4/move6/attack4/hurt1/dead2`；橙红 `#ff7a2a`→黄 `#ffd24a` 渐变 ramp，常驻火苗 fx 叠加层（不烘进主体帧）。

### 3.17 `mammoth` 猛犸（LOD2，巨兽/可驯化）

苔原巨兽：`huge` 体型、高血量、慢速；用象牙推倒树木、踏出兽道（生态工程师），可被驯化为骑乘/战争巨兽（`mumak` 为其披甲版）。群体在寒潮时南迁，是“巨兽改变地貌 + 文明驯化”的桥梁。
- **行为循环**：`Graze → HerdMove → (寒潮) Migrate → (受袭) RingDefense → (tamed) Follow/Labor`。
- **关键交互**：R-21 迁徙、R-32 防御圈、R-58 推树、R-34 骑乘 / R-36 战兽冲锋（`mumak`）；被 `roc` 抓幼崽（R-72）。
- **文明/玩家意义**：骨/象牙/肉资源；驯化后成为文明的重型劳力与战兽，是“巨兽可被文明吸收”的代表。
- **美术规格**：`giant` 48×32 px，T0；`idle4/walk8/run6/fight5/hurt2/dead3`；棕灰厚毛 `#6a5a4a`、象牙 `#e9e2cf`；雪地 ramp；精英加长象牙部件。

### 3.18 `red_dragon` 赤龙（LOD3，神话生物模板）

四色龙的原型：`myth_tier 3`、`LOD 3` 永不降级、不繁殖，全图 `max_active=1`。四状态表 `sm_red_dragon`：`Circle → LowFly（≤20 m 触发半径 12 格恐惧，R-07）→ Attack（fire_breath 冷却 240 tick，点燃并蔓延 R-18）→ Rest（崖顶/废墟回血）`；受伤 ≥3 处进 `Rest`、≥6 处死亡（05 章规则）。它是“神话状态机 + 灾害 + 信仰”三线的交汇点。
- **行为循环**：`Circle(高空盘旋) → (发现聚落/牲畜或 Hunger>0.4) LowFly/Approach → Attack(fire_breath/claw/bite) → (受伤/饱食) Rest → Circle`；受 `Cue::Hazard` 影响 `LowFly` 不进危险区。
- **关键交互**：R-07 低飞恐惧、R-18 龙息点燃、R-70 龙袭聚落、R-24 目睹神话恐惧转告、R-80 神罚（若被神祇敌视）。
- **文明/玩家意义**：玩家投放的“终极灾害”，也是 21 章 `SummonMyth`/信仰讨伐的对象；击杀掉落龙鳞/龙心（传说材料）。
- **美术规格**：`mythic_dragon` 主体 64×48 px + 双翼 32×32×2 + 尾 24×16，T0 神话规格；e/n/s 三向、每状态 4–8 帧、翼 8 帧相位差；鳞 `#a8342a`、翼 `#6e1f1a`、角 `#e6d6b0`；吐息 4–6 帧锥形 fx + 余烬粒子；低飞加地面大影（`altitude` 偏移）。

### 3.19 `kraken` 海怪（LOD3，海怪状态机）

深海霸主（`depth ≥ 8` 可活动，`max_active=1`）：船只进入 24 格且水深足够时从 `Lurk` 转 `Emerge`（R-19），靠近 6 格缠绕/拍击，血量 <30% 转 `Submerge` 遁走并 400 tick 内不再浮现。它把“海上贸易风险”变成可观测、可规避、可讨伐的对象。
- **行为循环**：`Lurk(深水) → (感知船只≤24 & depth≥8) Emerge → Grapple/Slam → (船只沉没) Feed / (重伤) Submerge → Lurk`；海啸时提前 `Submerge`。
- **关键交互**：R-19 海怪浮现、R-71 利维坦吞船（同 `naval` 模板）、R-96 鲸歌远传（与 `whale` 共享 `whale_song` 标签的变体）、被 `megalodon` 抢食。
- **文明/玩家意义**：深海航线的“关卡”；鱼人/海神信仰的敌对或崇拜对象；讨伐可获触腕/墨囊/喙。
- **美术规格**：`mythic_aquatic` 主体 64×48 px + 触腕×4（每段 32×24，4–8 帧），T0；浮出/缠绕/拍击各 4–6 帧；触腕 8 相位；体色 `#3d5a6e`、触腕 `#7a4a5a`；漩涡贴花 4 帧旋转 + 墨雾粒子。

### 3.20 `mountain_spirit` 山神（LOD3，tier4 神祇/领域）

`myth_tier 4`、`sapience: divine` 的领域存在：不参与常规伤害结算、不吃喝、不繁殖，以“领域光环 + 阶段”影响区域。四阶段：`Dormant → Manifest（登山者进入神域/祭祀）→ Wrath（Favor 低/被冒犯：落石、雪崩、迷雾）→ Bless（Favor 高：矿脉显露、草药丰产）`；由 21 章 `FaithState.favor` 驱动，所有神迹走同一 `PowerOp` 命令通道。
- **行为循环**：`Dormant → (信徒祭祀/ Favor 变化) Manifest → (Favor<阈值) Wrath / (Favor≥阈值) Bless → Dormant`；每阶段 4–6 帧。
- **关键交互**：R-80 神罚/神谕、R-87 神迹见证·神恩、R-24 目睹神话恐惧转告；与 `seraph`（裁决）/`plague_avatar`（降疫）共享 `domain_aura` 模板。
- **文明/玩家意义**：信仰系统的“可见神”；玩家可借祭祀/神力抬高或激怒它，获得山脉资源或承受落石灾害；也是编年史“神谕”事件源。
- **美术规格**：`mythic_divine` 64×64 px 半抽象神体 + 领域光环 fx，T0；仅 `Dormant/Manifest/Wrath/Bless` 四状态各 4–6 帧；`aura #ffe9b4`、`body #d8ccb0`，落石/雪粒/金矿微光三类领域粒子；图标为山形剪影 + 单眼。

### 3.21 `elf` 精灵（LOD2，智慧种族/06 系统）

森林长寿的智慧种族：走 06 的 `Person` 系统，`CreatureDef` 只提供种族共享属性（`sapient/humanoid/long_lived/archer/magic`）与默认 LOD；聚落选址偏好 `forest/grove/meadow`，人口由 06 预算约束。作为 K 类模板，它演示“同一套规则如何让智慧种族与动物共享生态规则（狩猎、放牧、驯化、被龙袭击）”。
- **行为循环**：不设独立动物 FSM；日常由 06 的效用 + Job（采集/狩猎/建造/巡林）驱动；遇袭时走 `Raider/Defend` 聚落状态；领袖为 LOD3。
- **关键交互**：R-13/R-34 驯化与骑乘、R-86 采集屠宰、R-24/R-87 目睹神话与神恩、R-57 作物被蝗虫啃食（聚落饥荒输入）。
- **文明/玩家意义**：玩家可投放的文明种族；精灵与树精/独角兽天然友好（`forest_folk` 标签），可成为“森林联盟”外交起点。
- **美术规格**：`biped_m` 16×24 px，T0；复用成人骨架 + 长耳/斗篷/弓部件；8 套衣色 ramp + 4 肤色 ramp；`idle4(+眨眼2)/walk8/run6/fight5/hurt2/dead3`；领袖加冠部件与光环 fx。

### 3.22 `mimic` 拟态怪（LOD2，拟态伏击）

伪装成宝箱/门/矿石的伏击者：未暴露时（`disguised`）不进入敌对列表，猎物进入 2 格才显形扑咬（R-47），显形后 40 tick 内不能再伪装。它把“拟态”规则与“遗迹/地牢探索”的玩家体验直接挂钩，也是 L 类特殊生物的设计母版。
- **行为循环**：`Disguise(static prop) → (猎物≤2) Reveal → Bite/Grapple → (目标死亡) Re-disguise`；被识破（`Detect`）时保持静默 10 秒。
- **关键交互**：R-47 拟态伏击、R-49 树精伪装（共享 `mimic` 标签的植物版）、R-86 击杀掉落“宝箱内容/粘液”；对 `smart` 观察者有 30% 被识破概率。
- **文明/玩家意义**：遗迹/宝库的守卫；玩家可投放它守护宝箱，也可能在探索时被它偷袭；`kitsune`/`kelpie` 是其“生物拟态”远亲。
- **美术规格**：`swarm/blob` 14×12 px，T1；`idle4/walk6/fight4/hurt2/dead2`；宝箱/门/矿石三套静态伪装帧（每套 1 帧）+ 显形 2 帧；木褐 `#7a5a3a` + 金边 `#efd196` + 粘液绿高光。


---

## 4. 交互规则清单（96 条，六类 + 扩展类）

### 4.1 交互语义、载体与存储键

| 交互类 | 方向 | 语义/关键字段 | 数据载体 | 存储键 | 代表规则 |
|---|---|---|---|---|---|
| **捕食 / 被捕食** | 有向（A→B 吃；反向由推导得出） | `Hunt { range, when, weight, tier }`；`diet`/`prey_of` 自动推导 | `ReactionTable` 稀疏行 + 标签对模板 | `(src_tag, dst_tag, Hunt)` 与 `(species_A, species_B)` 两级 | R-01/02/03/25/26/27 |
| **群体警报** | 广播（哨兵/头领 → 同群/同域盟友） | `Alarm { radius, call_kind, fear_ttl }`；由 `Event("sense")` 或受伤触发 | `RuleDef` + `Emit("alarm_call")`；群代理（LOD1）走群级 FSM | `(tag:sentinel, tag:predator, alarm)` | R-28/29/30/31/32/95/96 |
| **驯化 / 骑乘** | 有向（喂养者 → 动物） | `Domesticate { item, chance, age, becomes_tag, rideable }`；`mount/ride` 状态 | `CreatureDef.tame` + `RuleDef`（R-13/33/34/35/36/37/38） | `(species, tamed_flag)` | R-13/33/34/35/36/37/38 |
| **疾病传播** | 无源向（携带者 → 易感），有 `rate/radius/immunity` | `SpreadDef { channel: Disease, rate_per_tick, triggers, resist_channel, max_infected }` | `rules/spread.ron` + `StatusEffect.contagion` | 按 `channel × tag` 建向量表；活跃感染源集合 | R-11/39/40/41/42/43 |
| **恐惧逃跑** | 有向（A 怕 B/火/灾害） | `Fear { range, weight, when }`；进入/退出阈值带迟滞 | `ReactionTable` + 规则 `PushIntent("flee")` | `(src_tag, threat_tag, Fear)` | R-02/06/07/45/46 |
| **拟态** | 单向（伪装者 → 环境/猎物） | `Mimic { disguise_kind, reveal_range, reveal_cond, cooldown }` | 规则 `SetFlag("disguised")` + `ClearFlag`；渲染读 `disguised` | `(tag:mimic, disguise_kind)` | R-47/48/49 |
| **共生** | 双向（受益方 ↔ 宿主/伙伴） | `Symbiosis { benefit_a, benefit_b, break_cond }` | `ReactionTable` 新 `kind`（需双向条目） | `(src_tag, dst_tag, Symbiosis)` | R-14/50/51/52 |
| **寄生** | 单向（寄生者 → 宿主） | `Parasite { drain_rate, attach_slot, cure }` | `ReactionTable` 新 `kind` + `StatusEffect.parasitized` | `(src_tag, dst_tag, Parasite)` | R-15 |
| **领地争夺** | 有向/对等（领地主 → 入侵者） | `Territory { radius, mark_ttl, display_kind }` | 规则 `Enter("territory")` + `SetFlag("territory_marked")` | `(species/tag, territory)` | R-22/53/54/55/85 |
| **啃食植被 / 作物** | 单向（动物 → 地块/农田） | `Graze { rate, cell_flag, recover }`；写暖层 `EcoDynamic.grazed` | 规则 `GrazeCell/DamageCrop`（只发事件，热层由 04 章写） | `(tag:herbivore/crop_pest, biome/crop)` | R-56/57/58/59/90 |
| **传播种子** | 单向（动物 → 远处地块） | `Dispersal { range, plant_kind, chance }` | 规则 `CacheSeed/PlantSeed` | `(tag:seed_disperser/frugivore, biome)` | R-60/61 |
| **污染 / 净化** | 双向（腐化源 ↔ 净化源） | `SpreadDef { channel: Corruption }` + `Purify { radius, rate }` | 稀疏覆盖层 `elem`/`ground_mod` + 规则 `Spread("corruption"/"purify")` | `(cell.corruption, tag:holy)` | R-44/62/63 |
| **元素反应** | 对称（接触的两种元素/状态） | `Reaction { a_tag, b_tag, result, requires }` | `data/element_reactions.ron` + 规则 `Contact` | `(elem_a, elem_b)` 规范序哈希 | R-09/10/23/64/65/66/67/68/69 |
| **战斗克制** | 有向（伤害类型 → 抗性通道） | `damage_type × armor(8 通道)`；`ScaleDamage` | `CreatureDef.armor` + `damage_types.ron` + 规则 | 每个 `CreatureDef` 的 `[i16; 8]` | R-08/64/66/88/90 |
| **神话灾厄** | 状态机/事件（LOD3 → 聚落/船只/地形） | `MythState { state, altitude, hunger, wound, cooldown }` | `StateTableDef` + 规则（`StateEnter/Event`） | `(species, state, target)` | R-07/18/19/70/71/72/73/74/75/76/77/78/79/80/81 |
| **迁徙 / 节律 / 成长 / 天气 / 文化** | 周期或事件 | `migration { season, target_biome }`；`stages`；`WeatherMod`；`Belief` 一跳转告 | `Event("season_changed")`/`Tick(every:N)`；`weather_mods.ron`；`GiveBelief` | 按 `event × tag` 倒排 | R-20/21/24/82/83/84/87/89/91/92/93/94 |
| **采集 / 掉落** | 事件（击杀/屠宰 → 物品） | `drops { meat, hide, bones, rare[] }` + `butcher` | `RuleDef(on: Event("killed"))` + `drops` 表 | `(species, item)` | R-86 |

> **对称性校验**（沿用并扩展 [R-CR] §4.1）：`Hunt(A→B)` ⇔ `diet[A]` 含 `Prey(B)`；`Fear(A→B)` 不要求反向；`Pack` 双向；`Symbiosis` 双向；`Parasite` 单向；`Domesticate(A→B)` 要求 B 有 `tame` 字段；`Mimic`/`Territory` 单向即可。

### 4.2 规则清单（96 条，按交互类分组）

> 写法：`on`（触发器）→ `when`（条件）→ `then`（效果列表）→ `priority · weight · cooldown` → `tags` → `source`（`Derived(tpl)` 表示模板展开，`Handwritten` 为手写例外）。全部规则与 `data/rules.sample.ron` 一一对应；`weight` 为源码十进制，编译期 ×4096 转 Q12；`cooldown` 单位 tick（10 tick = 1 s）。

### 4.2.1 规则类目分布

| 交互类 | 条数 | 规则编号 |
|---|---:|---|
| 捕食 | 5 | R-01…R-27 |
| 恐惧逃跑 | 5 | R-02…R-46 |
| 群体 | 3 | R-04…R-89 |
| 战斗克制 | 3 | R-08…R-90 |
| 元素反应 | 9 | R-09…R-69 |
| 疾病传播 | 7 | R-11…R-43 |
| 驯化/骑乘 | 7 | R-13…R-38 |
| 共生 | 4 | R-14…R-52 |
| 寄生 | 1 | R-15…R-15 |
| 亡灵 | 2 | R-16…R-17 |
| 神话灾厄 | 14 | R-18…R-81 |
| 天气/地形 | 5 | R-20…R-94 |
| 迁徙/节律 | 2 | R-21…R-82 |
| 领地 | 5 | R-22…R-85 |
| 文化/传播 | 2 | R-24…R-87 |
| 群体警报 | 7 | R-28…R-96 |
| 污染/净化 | 3 | R-44…R-63 |
| 拟态 | 3 | R-47…R-49 |
| 啃食植被/作物 | 4 | R-56…R-59 |
| 传播种子 | 2 | R-60…R-61 |
| 成长/繁殖 | 2 | R-83…R-84 |
| 采集/掉落 | 1 | R-86…R-86 |
| **合计** | **96** | — |

### 4.2.2 捕食（5 条）

- **R-01 捕食·追猎**｜`on: Tick(every: 8)`｜`when: All([Tag("carnivore"), Hunger(> 0.30), Not(HasEffect("sated")), Exists(Nearest(Tag("prey"), 9), CanSense(Other)), Dist(Other, <= 9), LineOfSight(Other)])`｜`then: [PushIntent("hunt", Other, 120), Log("rule", "creature.reason.hunt")]`｜priority 100 · weight 0.80 · cd 8｜tags: `predation,carnivore,prey`｜source: `Derived("tpl_predation")`
- **R-03 群猎·大型猎物**｜`on: Tick(every: 8)`｜`when: All([Tag("pack"), Tag("predator"), Hunger(> 0.45), PackSize(>= 2), CanSense(Other), TagOf(Other, "large_prey")])`｜`then: [PushIntent("hunt", Other, 120), ApplyEffect("pack_fervor", 0.3, 80)]`｜priority 110 · weight 0.60 · cd 12｜tags: `predation,pack`｜source: `Handwritten`
- **R-25 伏击扑击**｜`on: Tick(every: 4)`｜`when: All([Tag("ambush"), Tag("predator"), HasFlag("stealthed"), Dist(Other, <= 2), Not(HasFlag(Other, "aware"))])`｜`then: [ClearFlag("stealthed"), Damage("pierce", Dice(2, 8, 4)), ApplyEffectTo(Other, "stunned", 0.5, 15), PushIntent("fight", Other, 60)]`｜priority 160 · weight 0.85 · cd 60｜tags: `predation,ambush,stealth`｜source: `Derived("tpl_predation")`
- **R-26 食腐清道**｜`on: Tick(every: 16)`｜`when: All([Tag("scavenger"), Hunger(> 0.35), Exists(Nearest(Tag("carrion"), 12), CanSense(Other))])`｜`then: [PushIntent("scavenge", Other, 180), Log("rule", "creature.reason.scavenge")]`｜priority 70 · weight 0.90 · cd 24｜tags: `scavenge,carrion`｜source: `Derived("tpl_scavenge")`
- **R-27 困兽反杀**｜`on: Event("damaged")`｜`when: All([Tag("prey"), HealthPct(< 0.30), Not(Tag("timid")), Dist(Other, <= 2)])`｜`then: [PushIntent("fight", Other, 80), ApplyEffect("last_stand", 1.0, 60)]`｜priority 170 · weight 0.60 · cd 120｜tags: `predation,desperate`｜source: `Handwritten`

### 4.2.3 恐惧逃跑（5 条）

- **R-02 被捕食·恐惧逃跑**｜`on: Event("sense")`｜`when: All([Tag("prey"), CanSense(Other), TagOf(Other, "predator"), Dist(Other, <= 8), Not(HasEffect("berserk"))])`｜`then: [PushIntent("flee", Other, 150), ApplyEffect("panicked", 0.5, 60)]`｜priority 200 · weight 1.00 · cd 30｜tags: `predation,fear,prey`｜source: `Derived("tpl_fear")`
- **R-06 火恐惧**｜`on: Event("sense")`｜`when: All([Any([Tag("herbivore"), Tag("pack"), Not(Tag("fire_immune"))]), CanSenseZone("fire", 6), Not(Tag("aquatic_only"))])`｜`then: [PushIntent("flee", Zone("fire"), 90), ApplyEffect("feared", 1.0, 90)]`｜priority 180 · weight 1.00 · cd 20｜tags: `fear,fire`｜source: `Handwritten`
- **R-07 龙低飞恐惧**｜`on: StateEnter("low_fly")`｜`when: All([Tag("mythic"), Altitude(0, 20)])`｜`then: [ForEach(AllIn(12, Tag("herbivore")), PushIntent("flee", Self, 150)), Log("myth", "event.dragon_lowfly")]`｜priority 220 · weight 1.00 · cd 0｜tags: `mythic,fear,dragon`｜source: `Handwritten`
- **R-45 灾害惊群**｜`on: Event("hazard")`｜`when: All([Tag("herd"), Dist(Zone("hazard"), <= 16), Not(Tag("fearless"))])`｜`then: [ForEach(Allies(10), PushIntent("flee", Zone("hazard"), 180)), ApplyEffect("stampede", 0.6, 120)]`｜priority 230 · weight 1.00 · cd 60｜tags: `fear,hazard,stampede`｜source: `Handwritten`
- **R-46 巨兽惧蜂**｜`on: Event("sense")`｜`when: All([Tag("giant"), TagOf(Other, "swarm"), TagOf(Other, "venomous"), Dist(Other, <= 4)])`｜`then: [PushIntent("flee", Other, 100), ApplyEffect("agitated", 1.0, 60)]`｜priority 150 · weight 0.80 · cd 80｜tags: `fear,giant,swarm`｜source: `Handwritten`

### 4.2.4 群体（3 条）

- **R-04 群聚分离**｜`on: Tick(every: 2)`｜`when: All([Dist(Other, < 1.5), SameSpecies(Other)])`｜`then: [SteerAway(Other, 0.5), Emit("sep_jitter")]`｜priority 50 · weight 1.00 · cd 0｜tags: `movement,flock`｜source: `Handwritten`
- **R-05 护幼**｜`on: Event("damaged")`｜`when: All([Exists(Child, Wounded), Dist(Child, < 6), Tag("parent")])`｜`then: [If(Hunger(< 0.9), PushIntent("fight", Other, 60), PushIntent("lead_away", Child, 80))]`｜priority 300 · weight 1.00 · cd 20｜tags: `social,defense,parent`｜source: `Handwritten`
- **R-89 筑巢护卵**｜`on: Tick(every: 50)`｜`when: All([Tag("nest_guard"), InBiome("beach"), Season(Spring), Not(HasFlag("nesting"))])`｜`then: [SetFlag("nesting"), PlaceStructure("nest", 1), Spawn("egg", 2, 1)]`｜priority 55 · weight 0.80 · cd 200｜tags: `nest,egg,reproduce`｜source: `Handwritten`

### 4.2.5 战斗克制（3 条）

- **R-08 圣光克亡灵**｜`on: Event("damage_calc")`｜`when: All([Tag("undead"), DamageType("holy")])`｜`then: [ScaleDamage(1.5), ApplyEffect("smoldering_light", 0.5, 40), ClearFlag("reanimation_pending")]`｜priority 90 · weight 1.00 · cd 0｜tags: `combat,counter,undead,holy`｜source: `Handwritten`
- **R-88 毒液施加**｜`on: Event("damage_calc")`｜`when: All([Tag("venomous"), Any([TagOf(Other, "mammal"), TagOf(Other, "humanoid")]), Not(HasTag(Other, "venom_resist"))])`｜`then: [ApplyEffectTo(Other, "poisoned", 0.5, 120), Log("rule", "combat.envenom")]`｜priority 85 · weight 0.50 · cd 0｜tags: `venom,poison,combat`｜source: `Handwritten`
- **R-90 巨兽践踏**｜`on: Tick(every: 6)`｜`when: All([Tag("giant"), Exists(Nearest(Tag("crop"), 2), True)])`｜`then: [ForEach(AllIn(2, Tag("crop")), DamageCrop(2)), ShakeCamera(2)]`｜priority 70 · weight 0.60 · cd 12｜tags: `giant,trample,crop`｜source: `Handwritten`

### 4.2.6 元素反应（9 条）

- **R-09 火元素遇水**｜`on: Event("damaged")`｜`when: All([Tag("elemental"), Tag("fire"), DamageType("water")])`｜`then: [ApplyEffect("quenched", 1.0, 120), Transform("steam_wisp"), Spawn("steam_cloud", 3, 1)]`｜priority 400 · weight 1.00 · cd 0｜tags: `elemental,reaction,fire,water`｜source: `Handwritten`
- **R-10 雷电湿传导**｜`on: Event("damage_calc")`｜`when: All([DamageType("lightning"), Any([HasEffect("wet"), Biome("swamp"), Weather("rainstorm")])])`｜`then: [ScaleDamage(1.5), ApplyEffect("stunned", 0.4, 20)]`｜priority 95 · weight 1.00 · cd 0｜tags: `combat,element,lightning,wet`｜source: `Handwritten`
- **R-23 火水成汽**｜`on: Contact`｜`when: All([Tag("fire"), HasTag(Other, "water")])`｜`then: [Extinguish(Self), ApplyEffect("scalded", 0.8, 30), Spawn("steam_cloud", 4, 1)]`｜priority 500 · weight 1.00 · cd 0｜tags: `element,reaction,fire,water`｜source: `Handwritten`
- **R-64 酸液腐蚀**｜`on: Event("damage_calc")`｜`when: All([DamageType("acid"), Any([Tag("armored"), HasTag(Other, "construct"), HasTag(Other, "metal")])])`｜`then: [ScaleDamage(1.8), ReduceArmor(Other, 2), ApplyEffectTo(Other, "corroded", 0.6, 60)]`｜priority 88 · weight 1.00 · cd 0｜tags: `acid,corrode,armor`｜source: `Handwritten`
- **R-65 冰水冻结**｜`on: Contact`｜`when: All([Tag("ice"), HasTag(Other, "water")])`｜`then: [FreezeCell(Other, 1), ApplyEffectTo(Other, "chilled", 0.8, 40)]`｜priority 300 · weight 1.00 · cd 10｜tags: `element,reaction,ice,water`｜source: `Handwritten`
- **R-66 雷电铁甲传导**｜`on: Event("damage_calc")`｜`when: All([DamageType("lightning"), Any([Tag("armored"), TagOf(Other, "metal")])])`｜`then: [ScaleDamage(1.3), ApplyEffectTo(Other, "stunned", 0.35, 20)]`｜priority 92 · weight 1.00 · cd 0｜tags: `element,lightning,armor`｜source: `Handwritten`
- **R-67 土水成沼**｜`on: Contact`｜`when: All([Tag("earth"), HasTag(Other, "water")])`｜`then: [Transform("mud_patch"), ApplyEffectTo(Other, "slowed", 0.8, 40)]`｜priority 260 · weight 1.00 · cd 20｜tags: `element,reaction,earth,water`｜source: `Handwritten`
- **R-68 光暗湮灭**｜`on: Contact`｜`when: All([Tag("light"), HasTag(Other, "shadow")])`｜`then: [Damage("holy", Dice(3, 6, 4)), Extinguish(Self), ApplyEffectTo(Other, "blinded", 0.5, 20)]`｜priority 350 · weight 1.00 · cd 20｜tags: `element,reaction,light,shadow`｜source: `Handwritten`
- **R-69 风助火势**｜`on: Tick(every: 4)`｜`when: All([Tag("air"), HasEffect("burning"), Weather("windy")])`｜`then: [Spread("fire", 3, 0.6), Extinguish(Self)]`｜priority 200 · weight 0.80 · cd 10｜tags: `element,reaction,air,fire`｜source: `Handwritten`

### 4.2.7 疾病传播（7 条）

- **R-11 瘟疫接触传播**｜`on: Contact`｜`when: All([HasEffect("plagued"), TagOf(Other, "mammal"), Not(TagOf(Other, "undead")), Not(ResistOf(Other, "poison", >= 50)), Not(HasTag(Other, "immune_plague"))])`｜`then: [ApplyEffectTo(Other, "plagued", 1.0, 600), Log("rule", "disease.contagion")]`｜priority 120 · weight 0.25 · cd 20｜tags: `disease,spread,contagion`｜source: `Derived("tpl_contagion")`
- **R-12 火焰蔓延**｜`on: Tick(every: 4)`｜`when: All([HasEffect("burning"), Any([Biome("pine"), Biome("grove"), Biome("rainforest"), Tag("flammable")]), Weather("dry"), Not(Weather("rain"))])`｜`then: [PickNeighbor(1, 4, ApplyEffect("burning", 1.0, 30), require: Any([Tag("plant_like"), HasEffect("wet") == false]))]`｜priority 60 · weight 0.08 · cd 4｜tags: `fire,spread`｜source: `Handwritten`
- **R-39 蚊虫媒介**｜`on: Contact`｜`when: All([Tag("vector"), HasEffect("carrier_plague"), TagOf(Other, "mammal"), Not(HasEffect("plagued"))])`｜`then: [ApplyEffectTo(Other, "plagued", 0.8, 600), Log("rule", "disease.vector")]`｜priority 110 · weight 0.20 · cd 20｜tags: `disease,vector,insect`｜source: `Derived("tpl_contagion")`
- **R-40 水源污染**｜`on: Event("drink")`｜`when: All([InWater, HasFlag("water_tainted"), Not(Tag("undead"))])`｜`then: [ApplyEffect("plagued", 0.7, 400), Log("rule", "disease.waterborne")]`｜priority 105 · weight 0.30 · cd 40｜tags: `disease,water,spread`｜source: `Derived("tpl_contagion")`
- **R-41 腐肉致病**｜`on: Event("ate")`｜`when: All([Tag("scavenger"), EventArg("food") == "carrion", Not(HasTag("immune_rot"))])`｜`then: [If(Chance(0.25), ApplyEffect("sickened", 1.0, 200))]`｜priority 50 · weight 0.25 · cd 0｜tags: `disease,scavenge,food`｜source: `Handwritten`
- **R-42 疫后免疫**｜`on: Event("effect_expired")`｜`when: All([EventArg("effect") == "plagued", HealthPct(> 0.3)])`｜`then: [AddTrait("immune_plague"), Log("rule", "disease.recovered")]`｜priority 95 · weight 1.00 · cd 0｜tags: `disease,immunity`｜source: `Handwritten`
- **R-43 商队远距传疫**｜`on: Event("caravan_arrived")`｜`when: All([TagOf(Other, "pack_animal"), HasEffect("plagued"), InBiome("grassland")])`｜`then: [ApplyEffect("plagued", 0.15, 600), Log("rule", "disease.caravan")]`｜priority 80 · weight 0.15 · cd 100｜tags: `disease,trade,caravan`｜source: `Handwritten`

### 4.2.8 驯化/骑乘（7 条）

- **R-13 喂食驯化**｜`on: Event("fed_by")`｜`when: All([Tag("domesticable"), Any([Tag("young"), Dist(Other, < 2)]), Not(HasEffect("feared"))])`｜`then: [If(Chance(0.15), Chain([SetFlag("tamed_by_player"), AddTrait("pet"), ClearIntent])), PushIntent("approach", Other, 40)]`｜priority 80 · weight 1.00 · cd 40｜tags: `tame,social`｜source: `Handwritten`
- **R-33 幼体印随**｜`on: Event("fed_by")`｜`when: All([Tag("domesticable"), Age(< 0.15), Not(HasFlag("imprinted"))])`｜`then: [SetFlag("imprinted"), SetFlag("follows", Other), AddTrait("tame_young")]`｜priority 85 · weight 1.00 · cd 0｜tags: `tame,imprint,young`｜source: `Handwritten`
- **R-34 骑乘**｜`on: Event("mount")`｜`when: All([Tag("rideable"), HasTrait("tamed"), TagOf(Other, "sapient"), Not(HasEffect("exhausted"))])`｜`then: [SetFlag("ridden_by", Other), MultiplySpeed(1.6), SetMounted(Other)]`｜priority 140 · weight 1.00 · cd 20｜tags: `mount,ride,domestic`｜source: `Handwritten`
- **R-35 役用驮运**｜`on: Event("assigned_labor")`｜`when: All([Tag("pack_animal"), HasTrait("tamed"), TagOf(Other, "sapient")])`｜`then: [AddTrait("labor_pack"), ModifyCarry(2.0), Log("rule", "creature.reason.pack")]`｜priority 60 · weight 1.00 · cd 0｜tags: `domestic,labor,caravan`｜source: `Handwritten`
- **R-36 战兽冲锋**｜`on: Tick(every: 6)`｜`when: All([Tag("war_beast"), HasFlag("ridden_by"), Exists(Nearest(Tag("enemy"), 8), CanSense(Other)), Dist(Other, <= 8)])`｜`then: [PushIntent("charge", Other, 60), ApplyEffect("trample", 0.6, 20)]`｜priority 150 · weight 0.80 · cd 30｜tags: `mount,war,charge`｜source: `Handwritten`
- **R-37 家畜产出**｜`on: Tick(every: 200)`｜`when: All([Tag("livestock"), HasTrait("tamed"), Age(>= 1.0)])`｜`then: [Produce("wool_or_milk_or_egg", 1), AddMorale(1)]`｜priority 40 · weight 1.00 · cd 200｜tags: `domestic,produce,livestock`｜source: `Handwritten`
- **R-38 驯兽叛逃**｜`on: Event("mishandled")`｜`when: All([Tag("domesticable"), HasTrait("tamed"), Any([Hunger(> 0.8), HasEffect("feared"), HealthPct(< 0.2)])])`｜`then: [If(Chance(0.35), Chain([RemoveTrait("tamed"), ClearFlag("tamed_by_player"), PushIntent("flee", Other, 200)])), AddMorale(-2)]`｜priority 100 · weight 0.35 · cd 60｜tags: `domestic,abandon,morale`｜source: `Handwritten`

### 4.2.9 共生（4 条）

- **R-14 清洁共生**｜`on: Contact`｜`when: All([Tag("cleaner_fish"), TagOf(Other, "predator"), Not(HungerOf(Other, > 0.9))])`｜`then: [RemoveEffectFrom(Other, "parasites"), Heal(Other, "hp", 5), SetFlag("protected_by", Other)]`｜priority 150 · weight 1.00 · cd 60｜tags: `symbiosis,cleaner`｜source: `Handwritten`
- **R-50 授粉共生**｜`on: Tick(every: 20)`｜`when: All([Tag("pollinator"), InBiome("meadow"), Any([Biome("meadow"), Biome("grove"), Biome("forest")])])`｜`then: [Spread("bloom", 2, 0.5), Log("rule", "eco.pollination")]`｜priority 50 · weight 0.70 · cd 20｜tags: `symbiosis,pollination,plant`｜source: `Handwritten`
- **R-51 菌根网络**｜`on: Tick(every: 40)`｜`when: All([Tag("fungus"), Tag("symbiont"), InBiome("forest")])`｜`then: [Spread("fertility", 3, 0.3), Heal("hp", 2)]`｜priority 45 · weight 0.60 · cd 40｜tags: `symbiosis,fungus,soil`｜source: `Handwritten`
- **R-52 驱虫共生**｜`on: Contact`｜`when: All([Tag("cleaner_bird"), TagOf(Other, "herbivore"), TagOf(Other, "large")])`｜`then: [RemoveEffectFrom(Other, "parasites"), ApplyEffectTo(Other, "calm", 0.5, 60), SetFlag("protected_by", Other)]`｜priority 120 · weight 0.90 · cd 60｜tags: `symbiosis,cleaner`｜source: `Handwritten`

### 4.2.10 寄生（1 条）

- **R-15 寄生附着**｜`on: Contact`｜`when: All([Tag("parasite"), TagOf(Other, "host"), Not(HasEffectOf(Other, "parasitized"))])`｜`then: [ApplyEffectTo(Other, "parasitized", 1.0, 3600), SetFlag("attached_to", Other), ChangeSize(0.6), DisableIntent]`｜priority 100 · weight 0.40 · cd 30｜tags: `parasite,attach`｜source: `Handwritten`

### 4.2.11 亡灵（2 条）

- **R-16 亡灵转化**｜`on: Event("killed_by_tag:undead")`｜`when: All([Tag("mammal"), Not(Tag("holy")), Not(Weather("sunny"))])`｜`then: [SpawnCorpseVariant("zombie_of", Self), ApplyEffect("rot", 1.0, 300)]`｜priority 70 · weight 0.25 · cd 0｜tags: `undead,transform,rise`｜source: `Handwritten`
- **R-17 吸血鬼日灼**｜`on: Tick(every: 20)`｜`when: All([Tag("vampire"), Day, Not(InShade), Weather("clear")])`｜`then: [Damage("holy", 4), ApplyEffect("weakened", 0.5, 40), PushIntent("seek_shade", None, 30)]`｜priority 85 · weight 1.00 · cd 20｜tags: `undead,weather,sunburn`｜source: `Handwritten`

### 4.2.12 神话灾厄（14 条）

- **R-18 龙息点燃**｜`on: Event("ability:fire_breath")`｜`when: All([Tag("dragon"), Any([Biome("pine"), Biome("grove"), TagOf(Other, "flammable")])])`｜`then: [Ignite(Other, 0.8), Spread("fire", 3, 0.4), Log("rule", "myth.fire_breath")]`｜priority 100 · weight 0.80 · cd 60｜tags: `mythic,fire,dragon`｜source: `Handwritten`
- **R-19 海怪浮现**｜`on: Tick(every: 10)`｜`when: All([Tag("kraken"), Depth(>= 8), CanSenseTarget("vessel"), Dist(Target, <= 24)])`｜`then: [SetState("surface"), Emit("kraken_surfaced"), PushIntent("strike_vessel", Target, 600)]`｜priority 130 · weight 1.00 · cd 100｜tags: `mythic,naval,kraken`｜source: `Handwritten`
- **R-70 龙袭聚落**｜`on: StateEnter("attack_settlement")`｜`when: All([Tag("dragon"), Exists(Nearest(Tag("settlement"), 16), True), Hunger(> 0.4)])`｜`then: [SetGoal("raid", Nearest(Tag("granary"), 16)), PushIntent("burn", Target, 300), Emit("dragon_raid")]`｜priority 200 · weight 0.70 · cd 200｜tags: `mythic,dragon,raid,settlement`｜source: `Handwritten`
- **R-71 利维坦吞船**｜`on: Tick(every: 10)`｜`when: All([Tag("leviathan"), Depth(>= 16), CanSenseTarget("vessel"), Dist(Target, <= 6)])`｜`then: [SwallowVessel(Target, 0.5), Emit("leviathan_song"), PushIntent("ram_vessel", Target, 300)]`｜priority 210 · weight 0.80 · cd 120｜tags: `mythic,naval,leviathan`｜source: `Handwritten`
- **R-72 鹏抓牲畜**｜`on: Tick(every: 12)`｜`when: All([Tag("roc"), Altitude(20, 120), Exists(Nearest(Tag("livestock"), 12), CanSense(Other))])`｜`then: [PushIntent("dive", Other, 80), If(Chance(0.5), CarryOff(Other)), Emit("roc_shadow")]`｜priority 170 · weight 0.60 · cd 80｜tags: `mythic,roc,livestock`｜source: `Handwritten`
- **R-73 独眼巨人砸村**｜`on: Tick(every: 16)`｜`when: All([Tag("cyclops"), Hunger(> 0.5), Exists(Nearest(Tag("granary"), 10), True)])`｜`then: [PushIntent("raid_granary", Target, 200), DamageStructure("granary", Dice(2, 10, 8))]`｜priority 180 · weight 0.70 · cd 120｜tags: `mythic,giant,raid`｜source: `Handwritten`
- **R-74 九头蛇再生**｜`on: Event("damaged")`｜`when: All([Tag("regenerator"), Tag("hydra"), HealthPct(< 0.6)])`｜`then: [Heal("hp", Dice(1, 10, 5)), ApplyEffect("regrowing", 0.5, 40)]`｜priority 150 · weight 0.50 · cd 60｜tags: `mythic,regenerate,hydra`｜source: `Handwritten`
- **R-75 凤凰涅槃**｜`on: Event("would_die")`｜`when: All([Tag("rebirth"), Tag("fire_immune"), Not(HasFlag("reborn_once"))])`｜`then: [SetFlag("reborn_once"), Heal("hp", 9999), ApplyEffect("rebirth_flame", 1.0, 120), Spawn("fire_burst", 5, 2), Log("myth", "myth.phoenix_rebirth")]`｜priority 400 · weight 1.00 · cd 0｜tags: `mythic,rebirth,phoenix`｜source: `Handwritten`
- **R-76 麒麟祥瑞**｜`on: Tick(every: 50)`｜`when: All([Tag("qilin"), InBiome("meadow")])`｜`then: [Spread("fertility", 4, 0.6), ApplyEffect("blessed_land", 0.6, 400), Emit("qilin_blessing")]`｜priority 60 · weight 0.80 · cd 100｜tags: `mythic,bless,fertility`｜source: `Handwritten`
- **R-77 蛟龙发水**｜`on: StateEnter("wrath")`｜`when: All([Tag("jiao"), Weather("rainstorm"), Depth(>= 4)])`｜`then: [Spread("flood", 5, 0.4), Emit("jiao_flood"), Log("myth", "myth.jiao_wrath")]`｜priority 190 · weight 0.70 · cd 400｜tags: `mythic,water,flood,jiao`｜source: `Handwritten`
- **R-78 巫妖唤亡**｜`on: Tick(every: 30)`｜`when: All([Tag("summoner"), Tag("undead"), Exists(Nearest(Tag("corpse"), 8), True), Count(AllIn(8, Tag("undead")), True) < 8])`｜`then: [Spawn("skeleton", 2, 3), Emit("lich_summon"), ApplyEffect("necrosis", 0.3, 60)]`｜priority 160 · weight 0.60 · cd 60｜tags: `mythic,undead,summon`｜source: `Handwritten`
- **R-79 恶魔裂隙**｜`on: StateEnter("rift_open")`｜`when: All([Tag("demon_lord"), Exists(Nearest(Tag("cultist"), 10), True)])`｜`then: [Spawn("imp", 4, 4), Spawn("hellhound", 2, 4), Spread("corruption", 4, 0.5), Emit("demon_rift")]`｜priority 200 · weight 0.80 · cd 300｜tags: `mythic,demon,rift,summon`｜source: `Handwritten`
- **R-80 神罚神谕**｜`on: Tick(every: 100)`｜`when: All([Tag("divine"), Exists(Nearest(Tag("shrine"), 20), True)])`｜`then: [If(Hunger(> 0.6), Emit("divine_wrath"), Emit("divine_oracle"))]`｜priority 100 · weight 0.50 · cd 100｜tags: `mythic,divine,wrath,oracle`｜source: `Handwritten`
- **R-81 天使裁决**｜`on: Event("sense")`｜`when: All([Tag("angel"), Exists(Nearest(Tag("demon"), 10), CanSense(Other))])`｜`then: [PushIntent("smite", Other, 120), Damage("holy", Dice(4, 10, 10)), ApplyEffectTo(Other, "smitten", 0.6, 60)]`｜priority 240 · weight 0.90 · cd 60｜tags: `mythic,angel,holy,judgment`｜source: `Handwritten`

### 4.2.13 天气/地形（5 条）

- **R-20 暴风飞行惩罚**｜`on: Tick(every: 20)`｜`when: All([Tag("flying"), Weather("storm")])`｜`then: [MultiplySpeed(0.6), ApplyEffect("buffeted", 0.3, 40)]`｜priority 40 · weight 1.00 · cd 20｜tags: `weather,movement,flying`｜source: `Handwritten`
- **R-91 寒潮冻伤**｜`on: Tick(every: 20)`｜`when: All([Not(Tag("cold_immune")), Weather("coldwave"), Not(InShade)])`｜`then: [Damage("ice", 3), ApplyEffect("chilled", 0.4, 40)]`｜priority 60 · weight 1.00 · cd 20｜tags: `weather,cold,damage`｜source: `Handwritten`
- **R-92 热浪中暑**｜`on: Tick(every: 20)`｜`when: All([Not(Tag("fire_immune")), Weather("heatwave"), Not(InWater)])`｜`then: [ApplyEffect("heatstroke", 0.4, 40), Thirst(+0.02)]`｜priority 60 · weight 1.00 · cd 20｜tags: `weather,heat,damage`｜source: `Handwritten`
- **R-93 暴雨灭火**｜`on: Tick(every: 10)`｜`when: All([HasEffect("burning"), Weather("rain")])`｜`then: [Extinguish(Self), RemoveEffect("burning")]`｜priority 300 · weight 1.00 · cd 10｜tags: `weather,rain,fire`｜source: `Handwritten`
- **R-94 沙漠昼夜温差**｜`on: Tick(every: 40)`｜`when: All([InBiome("desert"), Tag("nocturnal")])`｜`then: [MultiplySpeed(1.2), AddTrait("night_advantage")]`｜priority 35 · weight 0.80 · cd 40｜tags: `weather,desert,night`｜source: `Handwritten`

### 4.2.14 迁徙/节律（2 条）

- **R-21 季节迁徙**｜`on: Event("season_changed")`｜`when: All([Tag("migratory"), Season(Any: [Autumn, Spring]), PackSize(>= 4), InBiome("tundra")])`｜`then: [SetGoal("migrate", Biome("pine")), PushIntent("migrate", None, 2400), ApplyEffect("travel_worn", 0.2, 300)]`｜priority 55 · weight 0.90 · cd 0｜tags: `migration,season`｜source: `Handwritten`
- **R-82 冬眠**｜`on: Event("season_changed")`｜`when: All([Tag("hibernator"), Season(Winter), InBiome("tundra")])`｜`then: [SetState("hibernate"), DisableIntent, ApplyEffect("torpor", 1.0, 2400)]`｜priority 45 · weight 1.00 · cd 0｜tags: `hibernation,season,weather`｜source: `Handwritten`

### 4.2.15 领地（5 条）

- **R-22 领地威吓**｜`on: Enter("territory")`｜`when: All([Tag("territorial"), Not(SameSpecies(Other)), Not(TagOf(Other, "pack_mate")), Not(TagOf(Other, "predator"))])`｜`then: [Emit("threat_display"), ApplyEffectTo(Other, "intimidated", 0.6, 60), PushIntent("patrol", None, 80)]`｜priority 75 · weight 0.70 · cd 40｜tags: `social,territory`｜source: `Handwritten`
- **R-53 领地嚎叫**｜`on: Tick(every: 40)`｜`when: All([Tag("territorial"), Tag("pack"), Not(HasFlag("territory_marked"))])`｜`then: [SetFlag("territory_marked"), Emit("territory_howl"), ForEach(AllIn(10, Not(Tag("pack_mate"))), ApplyEffect("wary", 0.4, 80))]`｜priority 70 · weight 0.80 · cd 80｜tags: `territory,pack,alarm`｜source: `Handwritten`
- **R-54 水岸领地冲突**｜`on: Enter("territory")`｜`when: All([Tag("territorial"), Tag("amphibious"), TagOf(Other, "territorial"), Dist(Other, <= 4)])`｜`then: [Emit("territory_clash"), PushIntent("fight", Other, 90)]`｜priority 130 · weight 0.60 · cd 60｜tags: `territory,aquatic`｜source: `Handwritten`
- **R-55 头领争位**｜`on: Event("challenge")`｜`when: All([Tag("herd"), Tag("leader"), TagOf(Other, "same_species"), HealthPct(> 0.5)])`｜`then: [PushIntent("duel", Other, 80), ApplyEffect("contested", 0.5, 60)]`｜priority 110 · weight 0.50 · cd 200｜tags: `territory,social,leader`｜source: `Handwritten`
- **R-85 河狸筑坝**｜`on: Tick(every: 40)`｜`when: All([Tag("ecosystem_engineer"), Tag("amphibious"), InBiome("river"), Not(HasFlag("dam_built"))])`｜`then: [SetFlag("dam_built"), PlaceStructure("beaver_dam", 1), Emit("river_dammed")]`｜priority 65 · weight 0.70 · cd 400｜tags: `engineer,dam,water`｜source: `Handwritten`

### 4.2.16 文化/传播（2 条）

- **R-24 目睹神话·恐惧转告**｜`on: Event("witnessed:mythic")`｜`when: All([Tag("sapient"), Dist(Other, <= 8), Not(HasEffect("terrified_myth"))])`｜`then: [ApplyEffect("terrified_myth", 1.0, 600), GiveBelief(Other, Self, 600), ForEach(Allies(6), GiveBelief(Other, Self, 300))]`｜priority 65 · weight 0.50 · cd 120｜tags: `culture,fear,rumor`｜source: `Handwritten`
- **R-87 神迹见证·神恩**｜`on: Event("witnessed:miracle")`｜`when: All([Tag("sapient"), Dist(Other, <= 16)])`｜`then: [AddFaithFavor(Other, 3), GiveBelief(Other, Self, 900), Log("faith", "faith.miracle_witnessed")]`｜priority 70 · weight 1.00 · cd 0｜tags: `faith,favor,miracle`｜source: `Handwritten`

### 4.2.17 群体警报（7 条）

- **R-28 护巢反击**｜`on: Event("damaged")`｜`when: All([Tag("nest_guard"), Exists(Nearest(Tag("egg"), 6), True)])`｜`then: [PushIntent("fight", Other, 120), Emit("alarm_call")]`｜priority 280 · weight 1.00 · cd 15｜tags: `nest,defense,alarm`｜source: `Handwritten`
- **R-29 哨兵警报**｜`on: Event("sense")`｜`when: All([Tag("sentinel"), CanSense(Other), TagOf(Other, "predator"), Dist(Other, <= 12)])`｜`then: [Emit("alarm_call"), ForEach(Allies(14), PushIntent("flee", Other, 90))]`｜priority 240 · weight 1.00 · cd 30｜tags: `alarm,herd,fear`｜source: `Handwritten`
- **R-30 蜂蚁群攻**｜`on: Event("damaged")`｜`when: All([Tag("swarm"), Tag("venomous"), Exists(Nearest(Tag("nest"), 8), True)])`｜`then: [ForEach(Allies(8), PushIntent("fight", Other, 90)), ApplyEffectTo(Other, "swarmed", 0.7, 30)]`｜priority 260 · weight 1.00 · cd 20｜tags: `swarm,alarm,venom`｜source: `Handwritten`
- **R-31 长啸集结**｜`on: Tick(every: 30)`｜`when: All([Tag("pack"), Tag("leader"), Any([Night, Wounded])])`｜`then: [Emit("rally_call"), ForEach(Allies(20), PushIntent("regroup", Self, 120)), ApplyEffect("rally", 0.5, 90)]`｜priority 90 · weight 0.70 · cd 60｜tags: `alarm,pack,leader`｜source: `Handwritten`
- **R-32 兽群防御圈**｜`on: Event("sense")`｜`when: All([Tag("herd_defender"), CanSense(Other), TagOf(Other, "predator"), Dist(Other, <= 8), PackSize(>= 3)])`｜`then: [SetState("ring_defense"), ForEach(Allies(6), PushIntent("guard", Self, 120))]`｜priority 210 · weight 0.90 · cd 40｜tags: `herd,defense,alarm`｜source: `Handwritten`
- **R-95 渡鸦引路**｜`on: Event("sense")`｜`when: All([Tag("sentinel"), Tag("volant"), CanSense(Other), TagOf(Other, "predator"), Dist(Other, <= 14)])`｜`then: [Emit("alarm_call"), ForEach(AllIn(10, Tag("herbivore")), PushIntent("flee", Other, 80))]`｜priority 190 · weight 0.80 · cd 40｜tags: `alarm,bird,fear`｜source: `Handwritten`
- **R-96 鲸歌远传**｜`on: Tick(every: 40)`｜`when: All([Tag("whale_song"), InBiome("deep_sea")])`｜`then: [Emit("whale_song"), ForEach(Allies(30), PushIntent("gather", Self, 200))]`｜priority 50 · weight 0.70 · cd 80｜tags: `alarm,whale,social`｜source: `Handwritten`

### 4.2.18 污染/净化（3 条）

- **R-44 净化祝福**｜`on: Event("ability:cleanse")`｜`when: All([Any([HasEffect("plagued"), HasEffect("cursed"), HasEffect("blighted")])])`｜`then: [RemoveEffect("plagued"), RemoveEffect("cursed"), RemoveEffect("blighted"), Heal("hp", 10)]`｜priority 160 · weight 1.00 · cd 120｜tags: `cleanse,holy,heal`｜source: `Handwritten`
- **R-62 腐化扩散**｜`on: Tick(every: 20)`｜`when: All([Any([Tag("demon"), HasEffect("corrupted")]), Not(InBiome("volcano"))])`｜`then: [Spread("corruption", 2, 0.15), Log("rule", "eco.corruption")]`｜priority 55 · weight 0.30 · cd 20｜tags: `corruption,spread,demon`｜source: `Handwritten`
- **R-63 净化光环**｜`on: Tick(every: 20)`｜`when: All([Any([Tag("holy"), Tag("qilin"), Tag("unicorn")]), Exists(Nearest(Tag("corrupted"), 6), True)])`｜`then: [ForEach(AllIn(6, Tag("corrupted")), ClearCellFlag("corruption")), Spread("purify", 3, 0.5)]`｜priority 75 · weight 0.80 · cd 20｜tags: `purify,holy,aura`｜source: `Handwritten`

### 4.2.19 拟态（3 条）

- **R-47 拟态伏击**｜`on: Tick(every: 6)`｜`when: All([Tag("mimic"), Not(HasFlag("revealed")), Exists(Nearest(Tag("prey"), 2), CanSense(Other))])`｜`then: [ClearFlag("disguised"), SetFlag("revealed"), Damage("pierce", Dice(2, 6, 3)), PushIntent("fight", Other, 80)]`｜priority 190 · weight 1.00 · cd 40｜tags: `mimic,ambush`｜source: `Handwritten`
- **R-48 变色伪装**｜`on: Tick(every: 10)`｜`when: All([Tag("shapeshifter"), Not(HasEffect("revealed")), InBiome("reef")])`｜`then: [AddTrait("camouflage"), ApplyEffect("stealthed", 1.0, 40)]`｜priority 60 · weight 0.90 · cd 40｜tags: `mimic,stealth,shapeshifter`｜source: `Handwritten`
- **R-49 树精伪装**｜`on: Enter("near")`｜`when: All([Tag("mimic"), Tag("plant_like"), Not(Tag("mythic")), Dist(Other, <= 5), TagOf(Other, "hostile")])`｜`then: [SetFlag("disguised"), ApplyEffect("surprise", 1.0, 60), PushIntent("fight", Other, 100)]`｜priority 180 · weight 0.85 · cd 60｜tags: `mimic,ambush,plant`｜source: `Handwritten`

### 4.2.20 啃食植被/作物（4 条）

- **R-56 放牧啃草**｜`on: Tick(every: 10)`｜`when: All([Tag("herbivore"), InBiome("meadow"), Not(HasFlag("grazed_recently"))])`｜`then: [GrazeCell(1), SetCellFlag("grazed", 60), SetFlag("grazed_recently")]`｜priority 40 · weight 1.00 · cd 10｜tags: `graze,veg,eco`｜source: `Derived("tpl_graze")`
- **R-57 啃食作物**｜`on: Tick(every: 8)`｜`when: All([Tag("crop_pest"), Exists(Nearest(Tag("crop"), 3), True)])`｜`then: [ForEach(AllIn(2, Tag("crop")), DamageCrop(1)), PushIntent("raid_crop", Other, 80), Log("rule", "eco.crop_raided")]`｜priority 90 · weight 0.75 · cd 8｜tags: `crop,pest,raid`｜source: `Handwritten`
- **R-58 啃树毁林**｜`on: Tick(every: 20)`｜`when: All([Tag("browser"), Any([Tag("ecosystem_engineer"), Tag("giant")]), Exists(Nearest(Tag("tree"), 2), True)])`｜`then: [ForEach(AllIn(1, Tag("tree")), FelledChance(0.15)), GrazeCell(1)]`｜priority 60 · weight 0.40 · cd 20｜tags: `browser,tree,eco`｜source: `Derived("tpl_graze")`
- **R-59 过度放牧退化**｜`on: Tick(every: 100)`｜`when: All([Tag("herbivore"), PackSize(>= 8), Biome("grassland")])`｜`then: [If(Chance(0.2), SetCellFlag("degrade", 400)), Log("rule", "eco.overgraze")]`｜priority 35 · weight 0.20 · cd 100｜tags: `graze,degrade,eco`｜source: `Handwritten`

### 4.2.21 传播种子（2 条）

- **R-60 松鼠贮种**｜`on: Tick(every: 60)`｜`when: All([Tag("seed_disperser"), InBiome("forest"), Season(Autumn)])`｜`then: [CacheSeed(1), If(Chance(0.3), PlantSeed("tree", 2))]`｜priority 50 · weight 0.60 · cd 60｜tags: `seed,dispersal,forest`｜source: `Handwritten`
- **R-61 食果排种**｜`on: Event("ate")`｜`when: All([Tag("frugivore"), EventArg("food") == "fruit", Not(HasFlag("seed_pending"))])`｜`then: [SetFlag("seed_pending"), PushIntent("wander", None, 60)]`｜priority 45 · weight 0.70 · cd 0｜tags: `seed,dispersal,frugivore`｜source: `Handwritten`

### 4.2.22 成长/繁殖（2 条）

- **R-83 蜕变成长**｜`on: Tick(every: 100)`｜`when: All([Tag("metamorphic"), Age(>= 0.5), Not(HasFlag("matured"))])`｜`then: [SetFlag("matured"), Transform("adult_form"), Relative(Size, 1.5)]`｜priority 30 · weight 1.00 · cd 0｜tags: `growth,stage,metamorphosis`｜source: `Handwritten`
- **R-84 史莱姆分裂**｜`on: Event("damaged")`｜`when: All([Tag("split"), HealthPct(< 0.5), Not(HasFlag("split_recently"))])`｜`then: [SetFlag("split_recently"), Spawn("slime", 2, 1), ChangeSize(0.7)]`｜priority 80 · weight 0.40 · cd 120｜tags: `split,ooze,reproduce`｜source: `Handwritten`

### 4.2.23 采集/掉落（1 条）

- **R-86 采集屠宰**｜`on: Event("killed")`｜`when: All([Any([Tag("huntable"), Tag("beast")]), Exists(Nearest(Tag("butcher"), 1), True)])`｜`then: [Produce("meat", 1), Produce("hide", 1), Produce("bone", 1)]`｜priority 20 · weight 1.00 · cd 0｜tags: `harvest,butcher,drop`｜source: `Handwritten`


### 4.3 从 96 条到 2 万–3 万条：模板 × 标签对展开

沿用 [R-CR] §3.5 的展开口径，本文 96 条中 **36 条为模板/派生**（`source: Derived(...)`，覆盖 `tpl_predation/tpl_fear/tpl_scavenge/tpl_contagion/tpl_graze` 五类），其余 60 条为手写例外。编译期展开公式（`[估算]`，与 [R-CR] §3.5 同口径）：

```text
顶层规则（本文 96 条 + 后续 05/21 章补充）                       ≈ 300 – 500 条
  · tpl_predation  × (carnivore 标签 45 × prey 标签 51 × 2 变体)     → 4,590 条（去重后 ~3,000–4,000）
  · tpl_fear       × (prey 标签 51 × threat 标签 30)                → ≈ 1,500 条
  · tpl_contagion  × (30 病 × 易感物种标签 20)                       → ≈ 600 – 1,500 条
  · tpl_graze      × (herbivore 标签 43 × 可食群系 26 × 季节 4)      → 4,472 条（按可食群系交集去重 ~1,500–2,500）
  · tpl_scavenge   × (scavenger 标签 8 × 尸骸/腐物类型 30)           → ≈ 240 条
  · 元素反应 9 条 × (元素/状态 12 × 12 稀疏对)                       → ≈ 1,000 – 2,000 条
  · 状态效果 × 抗性通道实例化（60 buff × 60 物种×通道）              → ≈ 3,000 – 6,000 条
  · 群系/天气修正（26 生境 × 40 tag × 2 天气/季节覆盖）              → ≈ 2,000 – 5,000 条
  · 变体/成长阶段补丁实例化                                          → ≈ 1,500 – 3,000 条
  · 神话/技能/能力（80 ability × ~3 条件/效果）                       → ≈ 500 – 1,200 条
  · 手写规则 × 目标标签实例化（60 条 × 平均 35 目标标签）            → ≈ 2,000 – 3,000 条
─────────────────────────────────────────────────────────────
合计（编译后可求值条目）：≈ 1.7 万 – 3 万条（含子句展开 3.5 万–6 万）
```

**规则 ID 规范**：手写规则用 `R-NN`（文档编号）+ 语义 id `r_<class>_<verb>`（如 `r_predation_pursue`）双键；`Derived` 实例化后 `rule_id = <template>#<subject_tag>#<target_tag>#<variant>`，`source` 字段保留模板名与参数，账本事件写 `rule_id` 以支持“每个生物都有自己的理由”的回溯（[裁决] C-01、[R-CR] CR-16）。

### 4.4 优先级、冲突裁决与确定性

1. **同事件多规则命中**：按 `priority` 降序、`(rule_id, subject_id, target_id)` 升序稳定排序；抢占级建议：`元素反应 400–500 > 神话状态 200–400 > 恐惧/逃跑 180–240 > 群体警报 190–280 > 捕食 100–160 > 驯化/骑乘 60–140 > 环境/天气 35–90 > 周期维护 20–60`。
2. **效果只入队**：`then` 只写 `EffectQueue`，在串行 commit 阶段应用；同一规则对同一 `(subject, target)` 每 tick 至多生效一次（`Once` 集合）。
3. **冷却**：`cooldown` 以 `(rule_id, subject, Option<target>)` 为键的环形表（`Vec<(u32,u16)>` 槽位，不占 `HashMap`）；`cooldown=0` 表示由事件频率自然节流。
4. **随机**：`stream(seed, SystemId::Rule, subject, tick, hash(rule_id))`；`Chance(p)`、`weight` 掷骰同源；同种子同 tick 可重放。
5. **周期规则**：`on: Tick(every: N)` 不进 `ev_index`，按 `(tick + hash_offset(subject_id)) % N == 0` 错峰（[R-CR] §4.4）；传播类（疾病/火/文化）用“活跃源集合”事件驱动，不每格扫描。
6. **fail-closed**：未命中任何规则不做任何事；非法规则在加载期 `validate()` 报错，不在运行时抛异常。
7. **扩展原子登记**：`rules.sample.ron` 头注释列出的 `TagOf/HasFlag/Exists/ForEach/ScaleDamage/Spread/GrazeCell/...` 等扩展原子必须在 `wb_data` 的 `Condition`/`Effect` 枚举登记并各有 1 个执行器与 1 条单元测试（对齐 C-04 五条硬约束：脚本/数据只扩展四类、不改世界、不持引用）。


---

## 5. 分布矩阵、成长链与食物网骨架

### 5.1 群系 × 物种分布矩阵（26 群系，自动由 §2 总表生成）

下表由 189 条总表的 `habitat` 字段自动汇总：物种数为“可在此群系生存”的条目数；代表物种按稀有度从高到低取前 8（同稀有度按主类目、id 排序）；“刷新/生态约束”为编辑口径，正式权重表 `biome_fauna.ron` 按 [R-CR] CR-13 的 `weight/cost_multiplier/starts/ends` 字段落地（`[设计]` 初值：common 100、uncommon 30、rare 8、epic 2、legendary 0.3、mythic 0 仅事件）。

| 群系 id | 中文 | 物种数 | 稀有度分布 c/u/r/e/l/m | 代表物种（按稀有度取前 8） | 刷新/生态约束 |
|---|---|---:|---|---|---|
| `deep_sea` | 深海 | 13 | 1/3/1/2/5/1 | 海神(sea_god)、巨齿鲨(megalodon)、蛟龙(jiao)、海怪(kraken)、利维坦(leviathan)、海蛇(sea_serpent)、巨龟(giant_turtle)、巨鲸(whale) | 需 depth ≥20（生境）；海怪/利维坦/巨鲸/巨齿鲨 |
| `shallow_sea` | 浅海 | 16 | 2/5/1/2/5/1 | 海神(sea_god)、巨齿鲨(megalodon)、海怪(kraken)、利维坦(leviathan)、娜迦(naga)、海蛇(sea_serpent)、巨龟(giant_turtle)、巨鲸(whale) | 浅海；鲨、鳀鱼群、鱼人 |
| `reef` | 珊瑚礁 | 13 | 2/6/1/1/2/1 | 海神(sea_god)、巨齿鲨(megalodon)、海蛇(sea_serpent)、巨龟(giant_turtle)、鱼人(merfolk)、章鱼(octopus)、灰鲨(shark)、鹰身女妖(harpy) | 珊瑚礁；珊瑚蟹、章鱼、海鳝、娜迦 |
| `lake` | 湖泊 | 20 | 3/10/2/1/3/1 | 河神(river_god)、蓝龙(blue_dragon)、蛟龙(jiao)、娜迦(naga)、九头蛇(hydra)、鸭嘴兽(platypus)、凯尔派(kelpie)、河狸(beaver) | 淡水湖；水元素、河童、蛟龙 |
| `pond` | 池塘 | 13 | 4/7/2/0/0/0 | 鸭嘴兽(platypus)、凯尔派(kelpie)、河狸(beaver)、火烈鸟(flamingo)、食人鱼(piranha)、水獭(otter)、河童(kappa)、鬼火(will_o_wisp) | 小水体；绿头鸭、河童、盲鱼 |
| `falls` | 瀑布 | 10 | 1/5/1/0/2/1 | 河神(river_god)、蓝龙(blue_dragon)、蛟龙(jiao)、仙子(fairy)、河童(kappa)、鬼火(will_o_wisp)、气元素(air_elemental)、水元素(water_elemental) | 瀑布微生境；水元素/风母 |
| `river` | 河流 | 17 | 2/8/2/1/3/1 | 河神(river_god)、蓝龙(blue_dragon)、蛟龙(jiao)、娜迦(naga)、九头蛇(hydra)、鸭嘴兽(platypus)、凯尔派(kelpie)、河狸(beaver) | 线性廊道；河狸筑坝、食人鱼、沼鳄 |
| `stream` | 溪流 | 8 | 1/5/1/0/0/1 | 河神(river_god)、鸭嘴兽(platypus)、河狸(beaver)、食人鱼(piranha)、沼鳄(crocodile)、水獭(otter)、河童(kappa)、绿头鸭(mallard) | 溪流；河狸、水獭、鸭嘴兽 |
| `estuary` | 河口 | 14 | 3/4/2/0/3/2 | 河神(river_god)、海神(sea_god)、蛟龙(jiao)、娜迦(naga)、海蛇(sea_serpent)、凯尔派(kelpie)、鱼人(merfolk)、火烈鸟(flamingo) | 咸淡水交汇；鱼人、娜迦、海蛇 |
| `ice` | 冰原 | 9 | 1/4/2/1/1/0 | 冰龙(ice_dragon)、猛犸(mammoth)、北极熊(polar_bear)、雪人(yeti)、麝牛(muskox)、企鹅(penguin)、冰元素(ice_elemental)、霜螨(frost_mite) | 冰原；企鹅、北极熊、冰龙、猛犸 |
| `swamp` | 沼泽 | 49 | 7/18/14/3/6/1 | 瘟疫使者(plague_avatar)、巫妖(lich)、黑龙(black_dragon)、骨龙(bone_dragon)、蛟龙(jiao)、娜迦(naga)、恶魔领主(demon_lord)、蛇怪(basilisk) | 移动 ×0.6；疾病 ×1.5；亡灵/沼鳄/九头蛇 |
| `volcano` | 火山 | 19 | 0/4/4/4/5/2 | 山神(mountain_spirit)、雷神使(storm_avatar)、黑龙(black_dragon)、骨龙(bone_dragon)、凤凰(phoenix)、赤龙(red_dragon)、恶魔领主(demon_lord)、奇美拉(chimera) | 全图最高峰；火免模板；熔岩/火元素 |
| `alpine` | 高山 | 43 | 8/15/8/3/7/2 | 山神(mountain_spirit)、炽天使(seraph)、冰龙(ice_dragon)、凤凰(phoenix)、麒麟(qilin)、赤龙(red_dragon)、鹏(roc)、峰巅鹫(vulture) | 高差 ≥60；翼生物与雪线物种 |
| `mountain` | 山地 | 54 | 4/13/19/6/8/4 | 山神(mountain_spirit)、炽天使(seraph)、太阳神使(solar_avatar)、雷神使(storm_avatar)、巫妖(lich)、蓝龙(blue_dragon)、骨龙(bone_dragon)、凤凰(phoenix) | 洞穴入口、矿脉；矮人/巨人族聚居 |
| `plateau` | 高原 | 27 | 4/8/5/1/4/5 | 丰收守护(harvest_guardian)、山神(mountain_spirit)、炽天使(seraph)、太阳神使(solar_avatar)、雷神使(storm_avatar)、蓝龙(blue_dragon)、鹏(roc)、峰巅鹫(vulture) | 高原草甸/湖泊；牦牛、飞马 |
| `beach` | 海滩 | 12 | 1/6/3/1/1/0 | 蓝龙(blue_dragon)、巨龟(giant_turtle)、渡渡鸟(dodo)、北极熊(polar_bear)、沙虫(sandworm)、企鹅(penguin)、游隼(falcon)、水獭(otter) | 海陆交错；海龟产卵、海鸥食腐 |
| `tundra` | 苔原 | 18 | 5/5/4/2/2/0 | 冰龙(ice_dragon)、鹏(roc)、巨鹿(great_elk)、猛犸(mammoth)、北极熊(polar_bear)、座狼(warg)、雪人(yeti)、巨人族(giantborn) | 冬季食物减半；耐寒需求；驯鹿迁徙 |
| `pine` | 针叶林 | 23 | 10/6/4/2/0/1 | 森林之母(forest_mother)、巨鹿(great_elk)、猛犸(mammoth)、虎(tiger)、九尾狐(kitsune)、树精(treant)、座狼(warg)、河狸(beaver) | 冬季降雪、狼群≥2 才群猎；针叶林留种率 0.60 |
| `rainforest` | 雨林 | 26 | 7/8/9/1/0/1 | 森林之母(forest_mother)、巨猿(giant_ape)、霍加狓(okapi)、貘(tapir)、花豹(leopard)、虎(tiger)、树妖(dryad)、仙子(fairy) | 疾病传播 ×1.5；高植被、高 NPP |
| `forest` | 阔叶林 | 60 | 19/17/17/3/2/2 | 森林之母(forest_mother)、瘟疫使者(plague_avatar)、凤凰(phoenix)、麒麟(qilin)、吸血鬼(vampire)、巨猿(giant_ape)、巨鹿(great_elk)、渡渡鸟(dodo) | 火险高；树精需成熟林；阔叶林留种率 0.45 |
| `grove` | 疏林 | 35 | 14/8/11/1/0/1 | 森林之母(forest_mother)、吸血鬼(vampire)、渡渡鸟(dodo)、考拉(koala)、貘(tapir)、花豹(leopard)、树妖(dryad)、仙子(fairy) | 疏林过渡带，食果/食叶物种多；火险中 |
| `desert` | 沙漠 | 31 | 9/12/5/2/1/2 | 瘟疫使者(plague_avatar)、太阳神使(solar_avatar)、峰巅鹫(vulture)、蛇怪(basilisk)、斯芬克斯(sphinx)、荒原怪兽(bandersnatch)、人面狮(manticore)、水晶魔像(crystal_golem) | 白天高温惩罚、夜行增益；需 depth 无关 |
| `badlands` | 荒原 | 61 | 6/22/19/9/4/1 | 瘟疫使者(plague_avatar)、巫妖(lich)、黑龙(black_dragon)、骨龙(bone_dragon)、恶魔领主(demon_lord)、蛇怪(basilisk)、奇美拉(chimera)、独眼巨人(cyclops) | 矿产/遗迹；腐化与恶魔事件高发 |
| `savanna` | 稀树草原 | 34 | 14/14/4/1/0/1 | 丰收守护(harvest_guardian)、猛犸战兽(mumak)、花豹(leopard)、狮(lion)、荒原怪兽(bandersnatch)、半人马(centaur)、骆驼(camel)、袋鼠(kangaroo) | 旱季迁徙；火蔓延快 |
| `grassland` | 草原 | 48 | 19/18/5/1/2/3 | 丰收守护(harvest_guardian)、太阳神使(solar_avatar)、雷神使(storm_avatar)、麒麟(qilin)、瓦尔基里(valkyrie)、猛犸战兽(mumak)、狮(lion)、鸡蛇兽(cockatrice) | 放牧/迁徙主舞台；过度放牧退化 |
| `meadow` | 草甸 | 23 | 13/2/5/0/1/2 | 丰收守护(harvest_guardian)、炽天使(seraph)、麒麟(qilin)、仙子(fairy)、九尾狐(kitsune)、飞马(pegasus)、独角兽(unicorn)、半人马(centaur) | 默认开局群系；授粉与放牧核心 |

**读表要点**：
- 26 个群系全部有 ≥8 个物种（`falls` 为微生境，10 种）；物种最丰富的是 `lake`/`river`/`forest`/`meadow`（17–22 种），最稀疏的是 `ice`（9 种）与 `stream`（8 种）。
- 水体群系（`deep_sea/shallow_sea/reef/estuary`）集中了 H 类海怪与 `merfolk/naga`，陆地群系以 A/B/C 为主；`volcano` 是 F 类元素与四色龙的核心刷新点。
- **刷新约束**（`[设计]`）：`deep_sea` 需 `depth ≥ 20`（生境判定，非 `habitat` 字段）；`alpine` 需高差 ≥ 60；`volcano` 仅全图最高峰/火山区；`pine/forest` 的火险与 `swamp/rainforest` 的疾病 ×1.5 由 04/21 章 `WeatherMod`/`TerrainMod` 给出，不在本表重复。
- **季节窗**：迁徙类（`reindeer/bison/zebra/antelope`、`mallard/flamingo`）在 `starts/ends` 用 `Season(Autumn/Spring)`；`hibernator`（`marmot/bear` 等）冬季权重 ×0.2。

### 5.2 稀有度、成长阶段与 `evolve_from` 加权 DAG

**稀有度与出现规则**（与 [R-CR] §6.4 一致）：

| 稀有度 | 标签 | 基础权重 | 出现规则 | 典型条目 |
|---|---|---:|---|---|
| `common` | — | 100 | 每群系 5–15 种；无时间窗 | `deer/hare/sheep/wolf/bee/ant` |
| `uncommon` | — | 30 | 特定群系，白昼/黄昏 | `boar/fox/lynx/crocodile/eagle` |
| `rare` | `rare` | 8 | 特定群系 + 季节窗；有刷新上限 | `bear/tiger/unicorn/griffin/yeti` |
| `epic` | `elite` | 2 | 夜间/深山/洞穴/深海；全图上限 | `lion/mammoth/hydra/cyclops/vampire` |
| `legendary` | `boss` | 0.3 | 一次性/事件；全图 ≤1–3 | `red_dragon/kraken/lich/demon_lord` |
| `mythic` | `mythic` | 0 | 神祇/半神/神使；由事件/神迹/投放出现 | `mountain_spirit/sea_god/seraph` |

**成长阶段**：可繁殖物种统一两段 `juvenile(age 0–0.25, scale 0.5, DisableReproduce) → adult(0.25–1.0, scale 1.0)`；昆虫/两栖类可用 `metamorphic` 标签在三段（幼体→若虫/蝌蚪→成体）间 `Transform`（R-83）；神话/亡灵/元素/神祇/智慧种族无 `stages`（`no_breed` 或走 06 年龄段）。**变体**只写 `patch`（`Replace(palette, …)`、`Relative(hp, …)`、`Replace(body_class, …)`），编译后 id 为 `父id.变体名`（Neighborly 约定，[R-CR] §2.1）。

**`evolve_from` 加权 DAG（[裁决] D-07 口径，仅离屏 Auto-Evo-lite 使用，默认关闭）**：

```ron
// assets/species/_lineage.ron —— 加权有向无环图；权重为千分比（‰），同一父节点出边权重和 ≤ 1000；
// 子节点可多父（取最大边权作为演化命中概率），环由 validate() 拒绝；空 evolve_from = 谱系顶端。
Lineage(
  edges: [
    // 鹿科谱系
    ("template:deer_base", "deer", 300), ("template:deer_base", "elk", 200),
    ("template:deer_base", "moose", 150), ("template:deer_base", "reindeer", 150),
    ("deer", "great_elk", 20),
    // 牛科谱系
    ("template:bovine_base", "sheep", 200), ("template:bovine_base", "goat", 200),
    ("template:bovine_base", "bison", 150), ("template:bovine_base", "yak", 100),
    ("template:bovine_base", "muskox", 80), ("template:bovine_base", "antelope", 120),
    ("bison", "mumak", 10),
    // 马科谱系
    ("template:equine_base", "wild_horse", 400), ("template:equine_base", "zebra", 150),
    ("template:equine_base", "tapir", 60),
    ("wild_horse", "pegasus", 10), ("wild_horse", "unicorn", 8), ("wild_horse", "kelpie", 12),
    // 犬科/猫科谱系
    ("template:canid_base", "wolf", 300), ("template:canid_base", "fox", 250),
    ("template:canid_base", "fennec", 100), ("template:canid_base", "wildcat", 150),
    ("wolf", "warg", 20), ("wolf", "hellhound", 5),
    ("wildcat", "lynx", 80), ("wildcat", "lion", 40), ("wildcat", "tiger", 40),
    ("wildcat", "leopard", 50), ("wildcat", "cheetah", 30),
    ("bear", "polar_bear", 200),
    // 龙/蛇谱系
    ("template:reptile_base", "crocodile", 200), ("template:reptile_base", "basilisk", 30),
    ("template:reptile_base", "wyvern", 40),
    ("wyvern", "red_dragon", 20), ("wyvern", "blue_dragon", 10),
    ("wyvern", "ice_dragon", 10), ("wyvern", "black_dragon", 10),
    ("template:serpent_base", "jiao", 60), ("template:serpent_base", "naga", 60),
    ("jiao", "sea_serpent", 30), ("jiao", "leviathan", 10),
    // 鸟类谱系
    ("template:bird_base", "eagle", 250), ("template:bird_base", "falcon", 200),
    ("template:bird_base", "owl", 150), ("template:bird_base", "vulture", 60),
    ("eagle", "griffin", 20), ("eagle", "roc", 10), ("eagle", "phoenix", 5),
    // 海洋谱系
    ("template:fish_base", "shark", 200), ("template:fish_base", "anchovy", 300),
    ("shark", "megalodon", 20), ("template:octopus_base", "octopus", 100),
    ("octopus", "kraken", 10), ("whale", "leviathan", 5),
    // 人形谱系（K 类走 variant_bands，不新建物种，除非跨档）
    ("template:sapient_base", "elf", 100), ("template:sapient_base", "dwarf", 100),
    ("template:sapient_base", "orc", 100), ("template:sapient_base", "goblin", 120),
    ("template:sapient_base", "halfling", 100), ("template:sapient_base", "centaur", 60),
    ("template:sapient_base", "merfolk", 60), ("template:sapient_base", "lizardfolk", 60),
    ("template:sapient_base", "ratfolk", 60), ("template:sapient_base", "giantborn", 40),
    // 亡灵/元素：由事件而非演化产生（不设入边，保留墓碑）
    ("template:undead_base", "skeleton", 0), ("template:undead_base", "lich", 0),
  ],
)
```

**DAG 规则**（与 04 册 §4.2 对齐）：① 只有命中表中父→子边才可能演化出目标物种（基础概率 `0.01 × 滑块`，`needed_evo_exp=100` 参考 Gaia Maker）；② 默认变异只产生 `VariantId`（沿用父 `SpeciesId`），仅当食性/栖息地/体型跨档或累计 `GenomeLite` 距离 ≥ 0.25 才新建 `SpeciesId` 并写编年史；③ 物种总数上限默认 512（含变体 2,048），灭绝物种留墓碑；④ 权重 0 的边（如亡灵/元素）表示“仅事件产生，不走演化”；⑤ 权重和校验：同一父节点出边权重和 > 1000 → `validate()` 报错；⑥ 环检测 DFS，发现环即 `panic!`（[R-CR] §2.1 合并语义第 3 条）。

### 5.3 群系生态位食物网骨架（6 个典型群系）

> 口径：箭头 `→` 为能量流（被吃 → 吃者）；每群系给“生产者（PFT）→ 初级消费者 → 次级消费者 → 顶级/神话”四层，并标注关键规则。与 04 册“食性掩码 + 能量层级配额、不做运行期 Lotka–Volterra”一致；`[设计]` 占比为 `diet` 权重初值。

**① 温带阔叶林 `forest`（NPP 中高，火险中，留种率 0.45）**
```text
阔叶/灌木/草(PFT) ─┬→ deer(0.35) / hare(0.25) / boar(0.15) / squirrel(0.10) / mouse(0.10) / bee(0.05 授粉)
                   ├→ 种子/果 → squirrel、mouse、wild_turkey、mallard（R-60/R-61 传播种子）
                   └→ 枯木 → termite（白蚁分解）→ 腐殖质 → mushroomfolk、moss_golem（R-51 菌根网络）
deer/hare/boar → wolf(群猎 R-03)、bear(杂食 R-26)、tiger(独行 R-25)、fox(偷蛋 R-01)、eagle(幼崽)
狼/熊/虎 → （无天敌）→ 死亡后 carcass → hyena/ghoul/carrion_bloom/slime（R-26/R-41）
神话位：treant/dryad（守卫，R-49/R-51）、unicorn（净化 R-63）、forest_mother（领域光环）
扰动：R-12 火蔓延 → 火后 1–2 季 veg 恢复；R-57 作物（林缘农田）被 boar/mouse 啃食
```

**② 稀树草原 `savanna`（NPP 高、季节性强、火蔓延快）**
```text
草/灌木(PFT) → zebra(0.25)、antelope/gazelle(0.25)、bison(0.15)、giraffe(0.15 食叶)、ostrich(0.10)、locust(0.10 蝗灾 R-57)
斑马/羚羊/瞪羚 → lion(群猎 R-03)、cheetah(追猎 R-01)、hyena(围抢 R-26)、leopard(伏击 R-25)、vulture(食腐)
野牛/犀牛/大象位(mammoth) → 成年个体仅幼崽可被 lion/ hyena 捕食；R-32 防御圈
顶级/神话：roc（抓牲畜 R-72）、sphinx（守谜）、qilin（祥瑞 R-76）
扰动：R-21 旱季迁徙 → 猎物离开则捕食者 Hunger 上升→袭村；R-45 灾害惊群（雷暴/野火）
```

**③ 苔原 `tundra`（NPP 低、冬季食物减半、耐寒需求）**
```text
地衣/苔/草(PFT) → reindeer(0.40 迁徙 R-21)、muskox(0.25 防御圈 R-32)、marmot(0.15 冬眠 R-82)、hare(0.20)
驯鹿/麝牛/野兔 → wolf(雪原变体)、polar_bear(追猎 R-01)、lynx、eagle
腐食：vulture、carrion_bloom（夏季）
巨兽/神话：mammoth（推树/迁徙，可驯化）、yeti（领地 R-22）、ice_dragon（冰息，冬季活跃）
扰动：R-91 寒潮冻伤（非 cold_immune 每 20 tick 受 3 冰伤）；R-82 冬眠期间不进食不繁殖
```

**④ 深海 `deep_sea`（需 depth ≥ 20，无光，鲸落事件）**
```text
浮游植物/磷虾 → anchovy(鱼球 0.40)、whale(滤食 0.30)、deep_lantern(次级 0.20)
鳀鱼/小鱼 → shark(0.25)、megalodon(0.15 顶级)、deep_lantern(诱饵 R-25)、octopus(礁缘)
鲸/巨兽 → 幼鲸被 megalodon/kraken 捕食；鲸落 → 食腐(scavenger) 群落 + carrion_bloom 深海变体
神话位：kraken（R-19 翻船）、leviathan（R-71 吞船）、sea_serpent（缠船）、jiao（深潭）、sea_god（领域）
扰动：R-96 鲸歌远传；海啸/风暴时 kraken 提前 Submerge（21 章 Cue::Hazard）
```

**⑤ 火山 `volcano`（全图最高峰，火免模板，熔岩/硫磺）**
```text
热泉菌膜/矿物 → magma_slug(吞石吐岩 0.40)、fire_elemental(燃素 0.30)、earth_elemental(0.30)
小型火元素/熔岩蛞蝓 → magma_elemental（吸收合并 R-09 同模板）、red_dragon（捕食，火免）
神话位：red_dragon、black_dragon（酸息）、phoenix（涅槃 R-75）、balrog（炎魔）、demon_lord 裂隙（R-79）
扰动：R-18 龙息点燃（火山周边可燃物少，主要威胁下山方向）；R-62 腐化扩散（恶魔/黑龙）
```

**⑥ 沼泽 `swamp`（移动 ×0.6、疾病 ×1.5、亡灵与九头蛇）**
```text
芦苇/水生植物/藻 → capybara(0.20)、mallard(0.20)、flamingo(浅水)、moose(0.15)、tapir(0.10)
鱼/两栖 → piranha(群攻 R-03)、crocodile(伏击 R-25)、otter(水岸 R-01)
腐肉/尸 → ghoul、slime、tar_blob、carrion_bloom（R-41 腐肉致病）
亡灵位：skeleton/zombie/wight（R-16 转化）、lich（R-78 唤亡）、bone_dragon
神话位：hydra（再生 R-74）、jiao（发水 R-77）、kelpie（诱骑 R-49 同模板）、will_o_wisp（引路）、black_dragon
扰动：R-40 水源污染（下游聚落饮水）；R-62 腐化；R-51 菌根/腐殖
```

**跨群系共同规则**：所有群系的“生产者 → 初级消费者”占比之和 = 1.0（`diet` 权重），营养级按“最长路径”计算并校验无环且 ≤ 6；捕食者 `Hunger > 0.30/0.45` 进入捕猎、`sated` 退出（R-01/R-03）；食腐者优先 `carrion`（R-26）；每个群系至少 1 个 `ecosystem_engineer`（河狸/猛犸/白蚁/珊瑚蟹/熔岩蛞蝓）与 1 个神话位（`[设计]` 检查项，见 §7.4）。

---

## 6. 结构化样例：`creatures.sample.ron` 与 `rules.sample.ron`

### 6.1 文件与覆盖

| 文件 | 条目 | 覆盖 | 说明 |
|---|---:|---|---|
| `synthesis/blueprint/data/creatures.sample.ron` | 62 条 `CreatureDef` | A 12、B 4、C 8、D 6、E 4、F 4、G 3、H 6、I 4、J 3、K 4、L 4；LOD0 3、LOD1 9、LOD2 37、LOD3 13 | 每条含 25 个字段行：`id/extends/tags/lod_class/taxonomy/sprite+palette+loc/hp/armor/attack/diet/habitat/reproduce/brain/locomotion/social/perception/temperament/drops/tame/variants/stages/recolor/art` |
| `synthesis/blueprint/data/rules.sample.ron` | 96 条 `RuleDef` | 22 个交互类；`Derived` 36 条 + `Handwritten` 60 条 | 每条：`id/on/priority/weight/cooldown/when/then/tags/source`；单行 4 行格式便于 diff |

### 6.2 与 [R-CR] §2/§3 完整 Schema 的差异（有意精简，均自洽）

| # | 样例做法 | 完整 Schema（20 章正式数据） | 原因 |
|---:|---|---|---|
| 1 | `extends: ["template:<art_template>_base"]`，父模板文件不随样例提供 | 6 个语义模板（`grazer_base/canid_base/dragon_base/undead_base/elemental_base/sapient_base`）+ 美术模板 | 样例自包含；正式数据 `_templates.ron` 提供抽象父 |
| 2 | 省略 `needs/skills/migration/myth/signature_abilities/faction_goals/dominion/hated_by/butcher/capacity/habitat_weights/prey_of` | 全量 12 组字段 | 这些字段要么取模板默认（needs/skills），要么只在 LOD0/1（capacity）或 LOD3（myth/state_table）出现；样例用 `brain.state_table: "sm_<id>"` 占位 |
| 3 | 数值无 `hunger_rate/thirst_rate/lifespan_days/thermo` | 按类目默认（§7.3） | 样例只保留“区分物种”的字段；默认值由模板给出 |
| 4 | `attack` 仅 1 个基础 `AttackDef`；`dmg` 由总表 `atk` 反推（`Dice(1,8,atk-4)` 等） | 每物种 1–3 个 `AttackDef`（含 `reach/effects`）+ `AbilityDef` | 文档总表只给单次平均伤害；正式数据按 [R-CR] §2.4 示例写 |
| 5 | `diet` 用 `Prey("prey_tag")` 标签化简写；`Plant(browse/nectar/fungi/aquatic)` 为 `Plant(veg)` 的细分参数 | `Prey(<species_id>)` 或 `Prey("tag:…")`；`Plant(veg)` | 样例不依赖具体猎物 id 即可解析 |
| 6 | `armor` 由 `def` 推导（bash/pierce/cut=`def/2`、magic=`def/3`，元素通道由 tags 覆盖为 `100/-20`） | 每条 8 通道逐项手填 | 保证“总表 `def` ↔ `armor`”一致可复算 |
| 7 | `variants[].name` 用 `v1/v2` 占位，注释保留中文变体名；权重统一 0.02 | `name` 为 snake_case 变体名（如 `white/dire/ancient`），权重按稀有度 | RON 标识符不允许中文；正式数据按 [R-CR] §2.4 写 |
| 8 | 附 `art: (template, tier, size_cells)` 与 `recolor: (palette_slots: [...])` | [ART-P] §3.1 `art = {template, palette_series, parts, scale, anims, hit_body}` | 样例给美术侧最小 seed；正式 `species_art.ron` 六张 RON 双向覆盖（[ART-P] §0.2 不变量 5） |
| 9 | 规则 `weight` 十进制、`when/then` 单行、`R-NN` 作 id | `weight: Q12`、`r_<class>_<verb>` 语义 id、按类分文件 | 文档编号可追溯；编译期做 id 映射与 Q12 转换 |
| 10 | 使用 DSL 扩展原子（`TagOf/HasFlag/Exists/ForEach/ScaleDamage/Spread/GrazeCell/…`，文件头列全） | [R-CR] §3.2 闭集 + 登记后的扩展变体 | 扩展原子须在 `wb_data` 枚举登记并配执行器与单测（C-04） |

### 6.3 校验思路（与 §7.4 门禁一致）

1. **解析**：`ron::from_str::<Vec<CreatureDef>>`（或逐文件 `CreatureDef`）成功；`deny_unknown_fields` 抓拼写错误；错误带 `file:line:col`。
2. **引用**：`habitat ⊆ 26 生境 id`（已自动断言）；`tags ⊆ 词表`；`diet` 的 `Prey` 指向存在物种或 `tag:` 前缀；`drops.rare` 物品存在；`state_table` 在 `StateTableDef` 表中存在（LOD3）。
3. **一致性**：`lod_class` 与 `myth_tier` 匹配（tier 3/4 → Hero）；`no_breed` 物种 `reproduce.mode == None` 且 `stages == []`；`rideable == true` 仅在 `tame: Some` 时允许；`armor` 元素通道与 tags（`fire_immune` → fire 100）一致。
4. **规则**：`id` 唯一；`on` 的事件/状态在注册表；`when/then` 引用的 tag/effect/biome 存在；`weight ∈ [0,1]`（编译期 ×4096 ∈ [0,4096]）；`priority ∈ [-1000,1000]`；`cooldown ∈ [0,65535]`；每条 `Handwritten` 规则至少被 1 个测试夹具引用。

---

## 7. 内容量产与校验

### 7.1 分类统计、覆盖自检与规则数公式

**主类目统计**（由 §2 总表自动生成）：

| 主类目 | 条目数 | 占全部 | LOD0 | LOD1 | LOD2 | LOD3 | 稀有度 c/u/r/e/l/m | 平均 HP | 平均攻击 |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|
| A 普通动物·食草与小型 | 50 | 26.5% | 13 | 31 | 6 | 0 | 24/20/6/0/0/0 | 59 | 7.5 |
| B 群居/迁徙/群集 | 9 | 4.8% | 2 | 6 | 1 | 0 | 7/2/0/0/0/0 | 6 | 2.2 |
| C 捕食者 | 22 | 11.6% | 0 | 0 | 22 | 0 | 6/12/4/0/0/0 | 70 | 16.2 |
| D 幻想生物 | 25 | 13.2% | 0 | 0 | 23 | 2 | 0/4/15/6/0/0 | 203 | 21.4 |
| E 亡灵 | 8 | 4.2% | 0 | 0 | 7 | 1 | 1/3/2/1/1/0 | 134 | 16.5 |
| F 元素生物 | 9 | 4.8% | 0 | 0 | 9 | 0 | 0/5/4/0/0/0 | 184 | 23.8 |
| G 巨兽 | 8 | 4.2% | 0 | 0 | 8 | 0 | 0/0/1/6/1/0 | 1850 | 66.6 |
| H 龙/海怪等神话生物 | 15 | 7.9% | 0 | 0 | 1 | 14 | 0/0/0/1/14/0 | 2241 | 91.5 |
| I 神祇/半神/神使/天使 | 10 | 5.3% | 0 | 0 | 0 | 10 | 0/0/0/0/1/9 | 6490 | 158.3 |
| J 恶魔 | 9 | 4.8% | 0 | 0 | 7 | 2 | 0/4/3/1/1/0 | 432 | 31.6 |
| K 智慧种族/类人 | 12 | 6.3% | 0 | 0 | 12 | 0 | 1/5/6/0/0/0 | 125 | 17.0 |
| L 特殊/环境生物 | 12 | 6.3% | 0 | 0 | 12 | 0 | 0/9/3/0/0/0 | 163 | 14.5 |
| **合计** | **189** | 100% | 15 | 37 | 108 | 29 | — | — | — |

**覆盖自检**（九条口径，全部达标）：

| 覆盖口径 | 要求 | 实际 | 达标 | 说明（计数口径） |
|---|---:|---:|:---:|---|
| 普通动物 | ≥50 | **81** | ✓ | 主类目 A/B/C 且 myth_tier=0、sapience=instinct 的现实动物 |
| 群居/迁徙 | ≥20 | **64** | ✓ | 带 herd/flock/swarm/pack/migratory 标签，或行为原型为群居/群猎/群体警报/群体意识 |
| 捕食者 | ≥20 | **78** | ✓ | niche ∈ {predator, apex} 或带 carnivore 标签 |
| 幻想生物 | ≥25 | **25** | ✓ | 主类目 D |
| 亡灵/元素 | ≥15 | **17** | ✓ | 主类目 E + F |
| 巨兽/龙/海怪等神话生物 | ≥20 | **23** | ✓ | 主类目 G + H |
| 智慧种族/类人 | ≥10 | **12** | ✓ | 主类目 K 或带 sapient 标签 |
| 神祇/半神/天使/恶魔 | ≥10 | **19** | ✓ | 主类目 I + J |
| 特殊/环境生物 | ≥10 | **12** | ✓ | 主类目 L |

**规则数估算公式**（总表最后一列）：`rules(id) = 4 + 2×|tags| + 2×LOD + 3×myth_tier + (6 若 rarity ∈ {legendary, mythic}) + (3 若 |habitat| > 3) + (4 若 主类目 ∈ {H, I, J})`，取值 17–60；189 条合计约 5,200 条“物种级”规则实例，再乘以 §4.3 的标签对展开系数（约 4–8×）得到 2 万–3 万条可求值条目（子句展开 3.5 万–6 万）。

**稀有度/层级交叉**（`[设计]` 预算检查）：`legendary` 15 条（H 14 + 巫妖 1）与 `mythic` 9 条（I 类 9 条 tier4）——全图同屏 `legendary ≤ 8`、`mythic ≤ 6`（[R-CR] §1.3 第 8/9 类预算），超出即被 `validate()`/运行时预算拒绝。

### 7.2 命名规范

| 层 | 规范 | 示例 | 约束 |
|---|---|---|---|
| 英文 id | `snake_case`，`[a-z][a-z0-9_]*`，≤ 24 字符；用“通名”不用专名 | `red_dragon`、`honey_badger`、`will_o_wisp`、`house_mouse` | 全局唯一；改名必须写 `migration.ron`（旧 id → 新 id，`null` 删除，SS14 式）；禁止 `mob_01`、`creature2` 类占位名 |
| 中文名 | 2–4 字常用译名，优先《通用规范》/常见奇幻译名；同一物种只用一个主名 | 斑鹿、灰狼、九头蛇、炽天使、山神 | 不用生僻字/异体字；不与已有 id 中文名重复；变体名用“形容词+原型”（白化/远古/精英） |
| 英文显示名 | Title Case 通名；神话/神祇可首字母大写 | Grey Wolf、Mountain Spirit、Will-o'-Wisp | 与 `loc` 键 `creature.<id>.name` 一致（zh-CN/en 各 3 条：name/plural/desc） |
| 文化命名（个体/聚落/神祇） | `Meaning → NameBase` 两步法（[上游] 25-fantasy-map-generator：语义 pattern+tokens 与音系词库分离，按对象 id 隔离随机流，改名可级联） | 神名 = 文化词根 + 神名基；聚落名 = 地形/建城者/事件 pattern | 物种名不参与程序化生成；只有“个体名/聚落名/神祇尊号/神器名”走文化命名；`deities.ron` 的 `name` 是显示名，`id` 仍为 snake_case |
| 规则 id | `r_<class>_<verb>`（语义）+ 文档号 `R-NN` | `r_predation_pursue` / R-01 | `Derived` 实例：`<template>#<subject_tag>#<target_tag>#<variant>` |
| 本地化键 | `creature.<id>.{name,plural,desc}`、`rule.<rule_id>.reason`、`buff.<id>.{name,desc}` | `creature.red_dragon.desc` | zh-CN 与 en 缺一 → 校验失败（`--allow-missing-loc` 仅警告） |

**禁忌**：不直接使用商业作品专有名词（如宝可梦/魔兽特有族名）；不把现实保护动物学名当卖点；`djinn`、`kitsune`、`kappa`、`naga`、`qilin`、`jiao` 等文化借用名保留通用英文拼写并在 `loc.desc` 注明文化来源；同一 `id` 的变体不得另起新 id（除非 `evolve_from` 新物种）。

### 7.3 平衡数值区间与档位分档表（供 lint）

| 档位/类目 | `hp` | 单次伤害 `atk` | 移速 走 / 跑（格/tick） | `def`（综合护甲） | 占格 `size` | `sight_cells` | 备注 |
|---|---|---|---|---|---|---|---|
| T0 微型 tiny（兔/鼠/蜂/蚁/蝗） | 3–14 | 1–2 | 0.8–1.8 / 1.6–3.6 | 0–1 | 0.2–0.5 | 5–8 | 繁殖快（litter 2–4，密度上限 40） |
| T1 小型 small（狐/羊/豹崽/鱼群） | 18–60 | 4–12 | 1.0–1.6 / 2.0–4.2 | 0–3 | 0.4–0.8 | 6–10 | 群规模 2–20；`litter 1–3` |
| T2 中型 medium（鹿/狼/人形/多数亡灵/元素） | 40–150 | 5–30 | 0.8–1.6 / 2.2–4.0 | 0–6 | 0.6–1.0 | 7–12 | 捕食者 `Hunt` 阈值 0.30–0.45 |
| T3 大型 large（熊/虎/狮/牛/元素/巨兽幼体） | 90–420 | 12–55 | 0.8–1.5 / 2.2–4.0 | 2–12 | 0.9–1.6 | 9–14 | 群居防御/冲锋；可骑乘 |
| T4 巨型 huge（猛犸/巨鲸/巨龟/九头蛇/巨人族） | 900–3200 | 40–120 | 0.4–1.2 / 0.8–3.0 | 4–18 | 2.0–2.6 | 10–16 | 全图 1–12；`no_breed` 或极低密度 |
| T5 神话 mythic（tier3 龙/海怪/鹏/凤凰/骨龙） | 1300–4200 | 64–140 | 飞 2.5–4.0 | 8–15 | 2.6–4.0 | 14–24 | 状态机 8–15 态；`myth.immune ≥ 2`；`max_active` 1–2 |
| T6 神祇/神使（tier4） | 6000–9000 | 140–200 | —（领域/飞行） | 18–30 | 2.2–4.0 | 全局 | 不参与常规伤害结算；`phases` 1–3；全图 ≤6 |
| 亡灵（E） | 45–110（巫妖 600） | 8–20（巫妖 42） | 0.6–1.4 / 1.4–3.8 | 0–5 | 0.8–0.9 | 7–12 | `holy:-20`、`poison:100`、`fire:-10`；`no_breed` |
| 元素（F） | 90–320 | 16–34 | 0.7–1.8 / 1.4–4.2 | 0–12 | 0.8–1.3 | 8–14 | 一通道 `100`、对偶通道 `-20`；`no_breed` |
| 恶魔（J） | 30–900 | 7–70（领主 110） | 1.1–1.6 / 2.4–4.2 | 0–8（领主 12） | 0.45–1.8（领主 2.6） | 8–16 | 事件召唤；`max_active` 预算；多数 `fire_immune` |
| 智慧种族（K） | 50–130（巨人族 420） | 7–20（巨人族 36） | 1.0–1.5 / 2.2–4.2 | 0–5 | 0.65–1.3 | 9–12 | 走 06 `Person`；人口另计 |

**数值 lint 规则**（与 [R-CR] §6.5 一致，`[设计]` 阈值）：
- `DPS = atk_avg / (cooldown/10)`：普通 ≤ 3.0、神话 ≤ 20；`hp / atk_avg`（击杀所需击数）：普通 3–10、神话 15–40。
- 体速比 `run / body_size_m` ≤ 4.0（鸟/鱼/昆虫放宽至 6.0）；`sight_cells / body_size_m` ≤ 12。
- 繁殖：`litter / gestation_days` 与 `capacity.per_cell` 联动检查“50 年内是否必然灭绝/爆炸”（`eco-run` 5000 tick smoke）；`herd_min ≤ group_size.1`。
- 稀有度与档位匹配：`common` 不得出现在 T4+；`legendary` 必须 `myth_tier ≥ 2` 或 `boss`；`mythic` 必须 `tier == 4`。
- 元素/抗性对称：`fire_immune` 必有 `fire: 100`；`holy_weak` 必有 `holy: -20`；不得同时 `fire_immune` 与 `fire_weak`。
- 规则：`weight=0` 仅允许事件规则；`priority` 落在 §4.4 建议带宽；同一 `(on, subject_tag, target_tag)` 的 `Handwritten` 规则不得条件等价（死规则检测的静态近似）。

### 7.4 三层门禁与内容回归

| 层 | 检查项 | 本文新增的落点 | 先例 |
|---|---|---|---|
| **L1 Schema** | RON 可解析；必填字段；枚举合法；`deny_unknown_fields`；`habitat ⊆ 26`；`weight/priority/cooldown` 范围 | 总表 189 条 → `CreatureDef` 生成器产出；`creatures.sample.ron` 62 条为金样 | KeeperRL `PrettyArchive`、SS14 `YAMLLinter` |
| **L2 引用** | `tags/diet/habitat/drops/tame.item/state_table/ability/loc` 全部可达；`extends` 无环；`variants` 名唯一；`stages.age` 覆盖 `[0,1]` | `evolve_from` DAG 环检测 + 出边权重和 ≤ 1000；`myth.max_active` 与 21 章一致 | KeeperRL `KeyVerifier`、CDDA `generic_factory` |
| **L2 一致性** | `Hunt ⇔ diet`、`Pack/Symbiosis` 双向、`Domesticate ⇒ tame`；营养级无环 ≤ 6；`no_breed ⇒ mode None`；`rideable ⇒ tame Some` | §6.3 第 3/4 条 | [R-CR] §6.6 |
| **L2 数值 Lint** | §7.3 分档表 + DPS/击数/体速/繁殖/稀有度-层级/元素对称 | 每类目均值与极值见 §7.1 统计 | Ashfolk zod 参数范围 |
| **L3 三组测试** | 每条 `Hunt/Fear/Myth/Element` 关键规则附“触发 / 阻止 / 迟到失败”夹具 | 重点 12 条：R-01/02/03/07/11/13/16/19/23/47/74/75 | 05 章 §8.3 |
| **L3 smoke** | `wb_headless --eco-run --seed 135 --size 512 --ticks 10000 --no-towns`：账本 `balance_ok`、桶溢出 0、`closing == census`、无 panic | 26 群系各 1 个“动物园 + 元素场”沙盒地图；统计 `rule_hits[id]` 覆盖全部 96 条 | 04 章 §11 |
| **L3 确定性** | 同种子 1 vs 8 线程 `world_hash` 相同；`data_hash` 变化时旧档提示 | 规则 `stream(...)` 键；`R-01…R-96` 无 `HashMap` 迭代依赖 | 02 章 §5.6 |
| **L3 内容回归** | 新增/改名/删除物种后旧档可读：`migration.ron` 映射；新增物种不得改变旧种子生态平衡 | 45 条新增物种入 `migration` 白名单；旧档金样对比 | SS14 `migration.yml`、Mindustry `SaveVersion` |

### 7.5 新增一个生物/规则的最小改动路径与工作量

```text
① 立项：在 §2 对应类目表加 1 行（id/中文名/六轴/LOD/数值/群系/行为/tags/稀有度/能力/驯骑掉落/阶段变体）+ 1 句设计卡
② 选模板：extends 一个 template:*（6 个语义模板或 art 模板）；无合适先建 abstract
③ 填 RON：只写与父模板不同字段；变体写 variants（只换 palette_slots）；阶段写 stages
④ 规则：优先复用 Derived 模板；仅新行为写 Handwritten（≤ 3 条），并在 §4 加编号
⑤ 本地化：zh-CN/en 各 3 条（name/plural/desc）+ 可能的 1–2 条 buff 文本
⑥ 美术：在 species_art.ron 声明 template/palette_series/parts/tier；变体只换色；LOD0/1 只需剪影/群像
⑦ 门禁：wb_data --validate → --lint → --smoke creature:<id> → 三组测试 → eco-run 5000 tick
⑧ 入库：RON + 测试夹具 + 图鉴截图；CI 全绿；如需改 id，同步 migration.ron
```

**工作量 `[估算]`**（沿用 [R-CR] §6.7）：常见物种（复用模板 + 既有规则）≤ 0.5 人日；神话生物（状态表 + 3–5 条规则 + 测试）≤ 2 人日；新增 1 条手写规则 ≤ 0.2 人日；本表 189 条 + 96 条规则 + 校验器约 30–45 人周（相对 [R-CR] 的 148 条估算上调约 25%）。**新增 1 个物种的改动面**：1 个 `.ron`（40–120 行）+ 1 组本地化 + 可选 1 个精灵 + 0 行 Rust（若复用既有 `Effect`/`Condition` 变体）；若需新原子：`wb_data` 枚举 +1 变体 + `wb_sim` 执行器 +1 match 分支 + ≥1 单测。

---

## 8. 开放问题与依赖（承接 [R-CR] OQ-01…OQ-12）

| 编号 | 问题 | 本文处理 | 待谁裁决/依赖 |
|---|---|---|---|
| OQ-01 | 智慧种族归属（06 `Person` vs 独立 `CreatureDef`+简化 AI） | K 类 12 条只定义种族共享属性 + 默认 LOD2；不写独立 FSM | 主进程；06 章 |
| OQ-02 | “规则条数”口径（手写 vs 编译展开） | 双口径并列：手写 96 条 / 展开 2 万–3 万条（子句展开 3.5 万–6 万） | 主进程；16 章里程碑 |
| OQ-03 | 是否需要脚本逃生舱 | 主线只用闭合变体 DSL；扩展原子登记制（§4.4 第 7 条） | 23 章；I-01 |
| OQ-04 | 热重载 | 仅新世界生效；旧世界记 `data_hash` | 02/12 章 |
| OQ-05 | 规则优先级来源 | 显式 `priority` 为主；更具体标签可 +1 档（§4.4） | 20 章正式稿 |
| OQ-06 | LOD 阈值与守恒 | 沿用 [R-CR] §1.2；`herd_min` 已入总表变体字段 | 04/13 章 |
| OQ-07 | Auto-Evo 是否进主线 | 默认关闭；`evolve_from` DAG 已备好（§5.2） | D-07 已定 |
| OQ-08 | 疾病粒度 | 个体级 `StatusEffect` + 区域感染计数双层；R-11/39/40/41/42/43 已按此写 | 06/08 章 |
| OQ-09 | 元素反应规模 | “元素 × 状态”为主 + fire/water/ice/lightning 四元素特例（R-09/10/23/64–69） | 19 章 |
| OQ-10 | 本地化语言集 | 先 zh-CN + en；缺省回退 en | 11 章 |
| OQ-11 | 内容工作量 | 30–45 人周 `[估算]`；变体批量生成可压到 20 人周 | 主进程 |
| OQ-12 | 与 21/22 章接口 | `Weather/Hazard` 事件供 `WeatherMod`；`Event::Myth/Rule` 供编年史；R-24/80/87 为接口样例 | 21/22 章 |
| 新增 Q-20-1 | `rules.sample.ron` 的扩展原子清单谁维护 | 建议 `wb_data::dsl::atoms` 单一真源，文档自动生成 | 02/23 章 |
| 新增 Q-20-2 | 189 条中 45 条新增物种的美术 T0/T1 归属 | 建议按 [ART-P] T0 40 种预算裁剪；本表 `art.tier` 为编辑建议 | 25 章 |
| 新增 Q-20-3 | `evolve_from` 边的权威文件 | 建议 `assets/species/_lineage.ron`，与 `SpeciesPrototype.evolve_from` 双向校验 | 04 章/专题 10 |

---

## 9. 自测 10 问与交接清单

1. **六轴各驱动什么？** 生态位→食性/营养级/规则模板；体型→血量/伤害/占格/坐骑/美术骨架；智慧→是否进 06 系统与 LOD 下限；阵营→初始态度与驯化/召唤；栖息地→承载量与刷新；神话层级→LOD 下限/状态机/是否计账本。
2. **LOD 0–3 的表示与预算？** 见 §1.2；15/37/108/29 条；`1→2` 由关注窗口或显式关注命令触发、不从相机；合并经 `LodGate::coalesce` 且 `closing == live`；LOD3 永不降级。
3. **总表 189 条如何覆盖九条口径？** 见 §7.1：81/64/78/25/17/23/12/19/12，全部达标；45 条新增、4 条合并/移除、1 条改类（bone_dragon）、4 条改主类目。
4. **六类交互 + 扩展类各存在哪？** 见 §4.1：`ReactionTable` 稀疏行、`CreatureDef.tame/armor`、`SpreadDef`、`StatusEffect.contagion`、`element_reactions.ron`、`Emit/SetFlag` 规则、`StateTableDef`。
5. **96 条规则如何变成数万条？** §4.3：36 条模板 × 标签对（捕食 45×51×2、恐惧 51×30、放牧 43×26×4 等）+ 状态效果/天气/变体实例化 → 2 万–3 万（子句展开 3.5 万–6 万）。
6. **新增一条规则的完整步骤？** 选类 → 复用 `Derived` 模板或写 `Handwritten`（`on/when/then/priority/weight/cooldown/tags/source`）→ 在 §4.2 登记编号 → 若用新原子先在 `wb_data` 登记 + 执行器 + 单测 → 三组测试（触发/阻止/迟到失败）→ `rule_hits` 覆盖。
7. **`creatures.sample.ron` 与完整 Schema 的差异？** 见 §6.2 十项：父模板不展开、精简字段、`attack` 单条、`diet` 标签化简写、`armor` 由 `def` 推导、变体名占位、附 `art/recolor`、`weight` 十进制、`R-NN` 编号、扩展原子。
8. **群系分布与食物网如何保证一致？** 矩阵由总表 `habitat` 自动生成（26 群系、最少 8 种）；食物网 6 个骨架的每个物种都在总表中且 `diet` 权重和 = 1.0；每群系至少 1 个 `ecosystem_engineer` 与 1 个神话位（lint 检查）。
9. **`evolve_from` DAG 的约束？** 仅离屏 Auto-Evo-lite 使用且默认关闭；权重千分比、同父出边和 ≤ 1000；多父取最大边权；环 `panic!`；亡灵/元素入边权重 0（仅事件产生）；物种上限 512/变体 2,048/墓碑。
10. **R1-20 章节子进程应如何使用本文？** 直接吸收 §0–§1（口径）、§2（总表，可按需抽 20–30 条代表物种进正文，其余以“见附表/样例”引用）、§3（22 深描可抽 8–12 个）、§4（96 条规则全部入正文或拆附录）、§5–§7（矩阵/门禁/量产）；`data/*.ron` 作为第 20 章配套样例原样引用；不改 id 与数值，除非同步更新 `wb_data` 与测试夹具。

**交接清单**：① 本文 189 条总表、96 条规则、26 群系矩阵、9 条谱系 DAG、6 个食物网骨架、数值分档表、命名规范、三层门禁均已可施工；② `data/creatures.sample.ron`（62 条）与 `data/rules.sample.ron`（96 条）为配套样例，差异已在文件头与 §6.2 列明；③ 待主进程确认：Q-20-1（扩展原子真源）、Q-20-2（新增物种美术 T0/T1 归属）、Q-20-3（`_lineage.ron` 归属）以及 [R-CR] OQ-01/02/11；④ 建议下一步：`wb_data` 实现 `CreatureDef`/`RuleDef` 最小解析与 `validate()`，用 10 个物种 + 10 条规则跑通，再做 `eco-run` smoke 校准 `[设计]` 数值。

---

*—— 文档结束。本文仅写入 `synthesis/blueprint/CONTENT_BESTIARY_EXPANDED.md`、`CONTENT_BESTIARY_EXPANDED-SUMMARY.md`、`data/creatures.sample.ron`、`data/rules.sample.ron`，并在 `INBOX.md` 追加 1 条同步记录；未改动其他任何文件。*
