# 内容数据体系设计研究：生物图鉴与交互规则（蓝图第 20 章素材与设计依据）

> **文档定位**：本文是蓝图新增章节《20-内容数据大全-生物图鉴与交互规则》的素材与设计依据，不修改蓝图正文。它把 43 个开源项目调研中与“物种/生物/规则/交互/数据驱动”有关的证据，收敛成一套可施工的“数百种生物 × 数万条交互规则”数据体系方案，并给出对蓝图 03/04/05 章的修改建议清单（CR-01…）。
> **证据约定**：锚点写作 `project_id:路径:行号`（路径相对于 `repos/<project_id>/` 或 `reports/<project_id>/`）；凡属本文推导而非源码事实的，均标 `[推断]`、`[归纳]` 或 `[建议]`。统计数字（如 `creatures.txt` 顶层定义数、`MONSTER` 条目数）为 2026-12-17 用只读脚本对 `repos/` 的直接计数，可复算。
> **与草案的关系**：草案 `05-生物与神话生物AI.md` 给出“统一循环 + 效用 + 小 FSM + 有向关系表 + 6 个神话状态机”；`04-气候与生态.md` 给出“物种账本 + 承载量 + 密度桶 + 40 物种清单”；`03-世界生成与地形.md` 给出 `biomes.ron` 26 条生境规则。本文不推翻它们，而是在其上补齐**规模、schema、规则表达、索引与量产管线**五块缺口（对应基线审查 GAP-02/04/05/08/15）。

---

## 0. 执行摘要

1. **规模锚点可信**：开源世界里“数百生物”是常态而非夸张——WorldBox 0.51.x 约 **322 个 `ActorAsset`**（`32-worldbox-mcp:docs/game-api-notes.md:192`；`32-worldbox-mcp:reports/32-worldbox-mcp/REPORT.md:295`）；CDDA `data/json/monsters/*.json` 共 **1,213 个 `MONSTER` 条目**、其中 **827 个**用 `copy-from` 继承（本文只读统计）；KeeperRL `creatures.txt` **5,659 行 / 268 个顶层生物定义 / 111 处 `inherit`**；Goblin Camp `creatures.dat` **46 个 `npc_type`**；Thrive 微生物阶段 15 化合物、29 代谢过程、32 细胞器、14 群系。
2. **分类学用“六轴标签 + LOD 档位”而非单一枚举**：同一物种可同时是“捕食者 × 群居 × 陆地 × 普通层级”。类目只用于预算与默认值，真实约束落在 `tags` 与 `lod_class` 上；`LOD 0`（纯统计）到 `LOD 3`（英雄级）四级覆盖从“格级存量”到“龙/海怪/神祇/半神”的全部跨度，典型世界实体预算约为 LOD2+ ≤ 2,500、LOD3 ≤ 24。
3. **Schema 以“Def + 继承 + 变体 + 标签”为核心**：借鉴 KeeperRL 的 `Def…End` / `inherit` / `append`、CDDA 的 `abstract` / `copy-from` / `extend` / `delete` / `relative` / `proportional`、rim-rs 的 `ParentName` / `Abstract` / `Inherit="False"` 合并语义、SS14 的 `abstract` + `parent` 列表 + 组件、Neighborly 的 `extends` / `variants`（`父ID.变体名`）/ 标签并集。主格式选 **RON**（与草案 02 技术栈一致），并提供到 TOML/JSON 的无损导出。
4. **规则表达统一为“触发器 → 条件 → 效果”三元组 + 特质/标签**：`on(trigger)`、`when(condition)`、`then(effect[])` 三个原子；条件与效果做成**闭合变体**（类似 KeeperRL 80+ `Effect` 变体、`CreaturePredicate` 变体；SS14 `EntityEffect` + `EntityCondition`；CDDA `effect_on_condition`）。本文给出 RON 内嵌 DSL 语法草案与 **24 条示例规则**（R-01…R-24）。
5. **“数万条规则”靠“规则模板 × 标签组合”展开，而非手写**：顶层手写规则约 800–1,200 条，经标签对展开（如 40 个 `carnivore` 标签 × 120 个 `prey` 标签 × 关系种类）与变体/成长阶段实例化，编译期生成约 **20,000–50,000 条**求值规则，全部进入倒排索引；`[设计估算]`。
6. **稀疏存储 + 标签倒排 + 事件总线**是数万规则高性能求值的关键：规则按 `event × (subject_tag, target_tag)` 建倒排，实体只保留 `u64` 标签位集（热点标签 ≤ 64 个），事件到来时用位与一次过滤；借鉴 SS14 按原型（组件位掩码集合）缓存事件处理器表（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533,562`）与 CDDA `generic_factory` 的 `string_id` 版本缓存（`18-cataclysm-dda:src/generic_factory.h:167-182`）。
7. **性能上，全量轮询不可行**：单生物每 tick 全量扫描规则的成本随 `N×M` 线性增长；必须用“哈希错峰分频（rim-rs `hash_offset`）+ 事件驱动 + LOD + 空间桶 + 标签预过滤 + 预编译缓存”六件套，目标规则求值预算 ≤ **0.5 ms/tick**（10 TPS，1024² 世界，本文 §7 给出估算）。
8. **内容量产必须配自动化门禁**：schema 校验、引用完整性（物种/群系/物品/本地化键/变体名）、关系对称性、营养级无环、数值区间 lint、规则死代码检测、三组测试（触发/阻止/迟到失败）与无头 smoke test；参考 SS14 `Content.YAMLLinter`、Thrive 双测试栈 + 游戏内 benchmark、KeeperRL 启动期 `KeyVerifier` 与交叉引用检查、CDDA 未读字段审计。
9. **对蓝图 03/04/05 章的修改建议共 22 条（CR-01…CR-22）**：核心是把 04 的 40 物种静态表替换为“模板 + 生成表 + 校验”，把 05 的 RON `Relations`/`When` 升级为通用规则 DSL，把 6 个手写神话状态机改成数据表，并补 LOD、规则索引、量产管线三节；另列 12 个开放问题（OQ-01…OQ-12）。
10. **一句话结论**：以 `CreatureDef`（继承+标签+变体）为单一内容源，以 “trigger→when→then” 闭合变体 DSL 为规则语言，以编译期展开 + 倒排索引 + 事件总线为执行内核，以 `LOD 0–3` 为规模阀门，以 schema/引用/模拟三层门禁为质量底线——可以用约 25–40 人周的手写内容与 2–3 人周的编译器/校验器，支撑 300+ 生物、2 万–5 万条规则的可维护内容库。`[设计估算]`

---

## 1. 生物体系分类学

### 1.1 六个正交分类维度

单一枚举无法表达“狼既是捕食者又是群居动物又是陆地生物”。`[归纳]` 综合 WorldBox（`ActorAsset`: `race` / `subspecies` / `asset_type` / `water_walking`，`32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Discovery/ListActorsCommand.cs:15-24`）、CDDA（`species` + `categories` + `flags` + `bodytype`，`18-cataclysm-dda:data/json/monsters/mammal.json:2756`）、Goblin Camp（`tags` + `AI` + `faction`，`09-goblin-camp:Library/gcamp_core/creatures.dat:1-30`）、KeeperRL（`body.type` + `aiType` + `permanentEffects`，`07-keeperrl:data_free/game_config/creatures.txt:316-350`），本体系采用六轴：

| 维度 | 取值（枚举/标签） | 作用 | 证据锚点 |
|---|---|---|---|
| 生态位 `niche` | `grazer` 食草、`browser` 食叶/果、`predator` 捕食、`apex` 顶级捕食、`scavenger` 食腐、`parasite` 寄生、`symbiont` 共生、`omnivore` 杂食、`producer-like` 滤食、`sapient` 智慧 | 决定食性、营养级、默认关系、LOD 类 | `18-cataclysm-dda:data/json/monsters/mammal.json`（`default_faction: herbivore` 等）；`23-thrive:simulation_parameters/microbe_stage/bio_processes.json` 输入/输出型代谢 |
| 体型 `body_class` | `tiny`(≤0.3 m)、`small`(0.3–1)、`medium`(1–2.5)、`large`(2.5–5)、`huge`(5–12)、`colossal`(>12) | 决定血量/伤害/击退/可否被骑乘/碰撞半径 | `07-keeperrl:data_free/game_config/creatures.txt:322-335`（`body.type = FourLegged LARGE`，`HUGE` 龙）；`18-cataclysm-dda:data/json/monsters/mammal.json`（`volume`/`weight`） |
| 智慧度 `sapience` | `instinct` 本能、`smart` 聪明（工具/记忆）、`sapient` 智慧（可成族/可外交）、`divine` 神性 | 决定能否进入 06 的人类系统、LOD 下限、能否有语言与阵营 | `08-dwarfcorp:DwarfCorpContent/World/Races/Herbivore.json`（`IsIntelligent: false`）；`DwarfCorpContent/World/Races/Demon.json` |
| 阵营 `faction_kind` | `wild` 野生、`neutral` 中立、`hostile` 敌对、`player` 可调配、`undead` 亡灵、`demon` 恶魔、`divine` 神裔、`tribe` 部落 | 决定初始态度、能否被驯化/召唤、声望表 | `09-goblin-camp:Library/gcamp_core/factions.dat:1-98`（`goals` + `goalSpecifiers` + `activeTime` + `friends`）；`32-worldbox-mcp:docs/game-api-notes.md:192`（`ActorAsset.kingdom_id_wild`） |
| 栖息地 `habitat` | 群系 ID 列表 + 层（`Ground/Water/Bed/Air/Cave/Sky`），值域引用 03 的 26 个生境 ID（`deep_sea`…`meadow`） | 决定承载量、刷新表、迁徙 | 草案 `03` §4.10 生境判定表；`04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-472`（42 群系载入顺序） |
| 神话层级 `myth_tier` | `0` 普通、`1` 幻想、`2` 传说（巨兽/亡灵领主/元素领主）、`3` 神话生物（龙/海怪/鹏）、`4` 半神/神祇/恶魔领主 | 决定 LOD 下限、能否被击杀、是否有状态机表、是否计入承载量/账本 | 草案 `05` §6（6 个神话状态机）；`07-keeperrl:data_free/game_config/creatures.txt:1294-1337`（`RED_DRAGON` 带 `FIRE_IMMUNITY`、`STEED`、`spells`） |

**设计规则 `[建议]`**：类目名（如“亡灵”“元素生物”）仅作为**默认档案**（默认 LOD、默认数量预算、默认标签集合），最终行为由 `tags` 与显式字段决定；禁止用类目做 `if kind == "dragon"` 式分支（铁律 7，草案 05 §0）。这与 KeeperRL 的 `permanentEffects = { FIRE_IMMUNITY 1 ... }` 与 CDDA `flags` 列表同构：特性是数据，不是子类。

### 1.2 行为复杂度档位 LOD 0–3（定义与迁移）

`[归纳]` 业界已有四种成熟做法：① CDDA 离屏怪物压成 `horde_entity`（只留 `destination / tracking_intensity / moves / type_id / 可选 monster_data`，`18-cataclysm-dda:src/horde_entity.h:18-45`）；② Veloren `rtsim` 的 `Loaded / Simulated` 双模式（`16-veloren:reports/16-veloren/SUMMARY.md`）；③ Gaia Maker 每格每体型一个“物种存量 n∈0..1”（`02-gaia-maker:reports/02-gaia-maker/SUMMARY.md`）；④ rim-rs 按镜头缩放 5 档决定逻辑更新率（`06-rim-rs:crates/rimworld_sim/src/camera.rs:30-42`）。

本体系定义四级 LOD，由 `lod_class` 字段给出**默认档**并允许运行时升降：

| LOD | 名称 | 表示 | 每条生物的每 tick 成本 `[设计估算]` | 感知/决策/移动 | 适用类目 |
|---|---|---|---|---|---|
| **LOD 0** | 纯统计 | 每个 `(region, species)` 一个计数 + 能量/饱腹标量（或每格存量 `n∈0..1`） | ~2–10 ns（每 100–400 tick 一次 O(区域) 更新） | 无实体；用承载量 `K`、Logistic 增长、栖息评分、食物网能量流求解；玩家靠近时物化 | 普通动物主体（兔、田鼠、鹿群、鱼群）、鸟群、虫群 |
| **LOD 1** | 简化代理 | 一个代理实体代表群（群心 `pos`、`heading`、`goal`、`hunger`、`count`、`kind`） | ~0.5–2 µs（每 4–10 tick 思考一次，哈希错峰） | 群级 FSM：吃草→移动→ (威胁) 逃→繁殖→扩散；不建模个体路径、个体血量 | 群居动物（羊群、野牛群、驯鹿群、鱼群、蜂群）、小型捕食者 |
| **LOD 2** | 完整个体 | 与草案 05 的 `Fauna` SoA 同构：位置/层/高度/血量/饥饿/精力/`Intent`/`Belief` | ~5–20 µs（每 tick 或每 2 tick） | 走完 05 的九阶段循环（Cue→…→commit）；效用选目标 + 小 FSM 执行；boids；完整感知 | 捕食者、独居动物、幻想生物、亡灵、元素生物、恶魔、巨兽、智慧种族（非英雄） |
| **LOD 3** | 英雄级 | 完整个体 + 持久 `MythState` / `Belief` 长 TTL / 个人史 / 状态机表 / 事件订阅 | ~50–200 µs（每 tick 必算，单独配额） | 显式状态表（龙/海怪/神祇每个一张 RON 状态表）；跨 tick 记忆与计划；写 `Event::Myth`；可被观察器追踪 | 龙/海怪/鹏/独立神祇/恶魔领主/半神、少量传奇怪兽、智慧种族领袖 |

**升降规则 `[建议]`**（写入 20 章与 03/04 章）：
- **0 → 1**：区域进入“关注窗口”（相机可见 / 有人类或捕食者活动 / 季节事件）且该区域物种存量 ≥ `herd_min`；每日每 `(region, species)` 评估一次，不每 tick。
- **1 → 2**：代理距任一观察者/猎人 ≤ `sight_cells + 4`，或相机缩放到 `Close` 档以上（rim-rs `ZoomRange::Close`，`06-rim-rs:crates/rimworld_sim/src/camera.rs:30-42`）；展开时按 `count` 生成个体，并**从账本取数**（不得凭空增员）。
- **2 → 1 / 1 → 0**：离开关注窗口持续 `demote_ttl`（建议 200–600 tick）；合并必须经过唯一闸门 `LodGate::coalesce`，把个体状态（存活数、平均饥饿、伤口/疾病计数、位置）写回代理/统计，守恒校验（`closing == live`）照旧。
- **LOD 3 永不降级**：龙、海怪、神祇是玩家关注焦点，也是“每个生物都有自己的理由”的招牌；其数量由内容表硬上限（建议同屏/同世界 ≤ 8–24）约束。
- **反例警示**：CDDA 明确注释“overmap 里 horde_entity 太多导致内存压力”（`18-cataclysm-dda:src/horde_entity.h:16-45`），故代理必须**定长、无堆分配**（`count: u16`, `pos: u32`, `type: u16`, `flags: u8`，16 字节级）`[建议]`。

### 1.3 十一大类目 × LOD × 典型数量预算

下表“典型数量预算”指 1024² 世界、默认参数下同屏/同世界同时存在的实体或代理上限（不是物种数量）`[设计估算]`，依据 04 章承载量模型与上面各项目的量级锚点：

| # | 类目 | 典型 `niche`/`myth_tier` | 默认 LOD | 升级到 LOD3? | 典型数量预算（1024² 世界） | 备注 / 锚点 |
|---:|---|---|---|---|---|---|
| 1 | 普通动物（食草/小型） | `grazer`/`browser`，tier 0 | 0（近景 2） | 否 | 2,000–6,000（多数在 LOD0） | 主体走统计；近景物化为 LOD2，步 specimen 如 Ashfolk `ANIMALS` 的 `abundance/herdSizeRange/maximumHerdSize`（`01-ashfolk:src/content/animals.ts:19-152`）。 |
| 2 | 捕食者 | `predator`，tier 0 | 2 | 否 | 80–250 个体 | 独居；狼等群猎由 `Pack` 关系触发；`Hunt` 进入/退出阈值见草案 05 §3.2。 |
| 3 | 群居动物 | `grazer`/`predator` + `herd`/`flock`/`swarm` 标签 | 1（近景 2） | 否 | 60–180 群（每群 3–40，总量 800–4,000） | LOD1 代理：群心 + `count`；羊/野牛/驯鹿/鱼群/蜂群；`herd_min` 影响繁殖（草案 04 §8.1）。 |
| 4 | 幻想生物 | `myth_tier 1`（独角兽/狮鹫/史莱姆/小妖精/树精） | 2 | 少数「传说个体」可 | 15–60 | 稀有刷新；部分可驯化；参考 KeeperRL `UNICORN`（`07-keeperrl:data_free/game_config/creatures.txt:316-350`）与 Goblin Camp `unicorn/will o wisp/treeman`（`09-goblin-camp:Library/gcamp_core/creatures.dat:179,211,292`）。 |
| 5 | 亡灵 | `undead` + `faction_kind: undead`，tier 1–2 | 2 | 巫妖/骨龙/吸血鬼领主为 3 | 事件期 50–500；平时 0–30 | 由死灵法师/战场/墓地事件批量唤醒；可被 `holy`/`fire` 克制（R-16/R-17）；参考 Goblin Camp `skeleton`/`feral vampire`、KeeperRL `ZOMBIE/VAMPIRE`。 |
| 6 | 元素生物 | `elemental` + `fire/water/earth/air/ice/lightning` 标签，tier 2 | 2 | 元素领主 3 | 0–40（事件/召唤） | 短命、由环境或法术召唤；遇克制元素坍缩/蒸发（§4 元素反应）；参考 Goblin Camp `fire elemental/raw golem/fired golem`（`creatures.dat:1008,1036,1176`）。 |
| 7 | 巨兽 | `body_class huge/colossal`，tier 2 | 2 | 可（ specie 唯一则 3） | 1–12 | 猛犸/巨鲸/巨龟/巨猿/巨鹰/利维坦；高血量、低密度；参考 Goblin Camp `mumak/mastodon/Baluchitherium`（`creatures.dat:1208-1295`）。 |
| 8 | 龙/海怪等神话生物 | `myth_tier 3` | 3 | 是（默认） | 1–8（全图） | 6 个显式状态机（草案 05 §6）+ 扩展至 12–20 种；不繁殖、只由投放/事件改变数量；参考 KeeperRL `RED_DRAGON` 与草案 05 的 `dragon/kraken/roc/jiao/vulture/cyclops`。 |
| 9 | 半神/神祇 | `myth_tier 4`，`sapience: divine` | 3（近似全局） | 是 | 0–6 | 不参与常规生态；以“领域光环 + 神谕/神迹”影响区域，事件驱动；可参考 KeeperRL `haloedByEffect`/`hatedByEffect` 的阵营级效果字段。 |
| 10 | 恶魔 | `nbiche: predator` + `faction_kind: demon`，tier 2–3 | 2（恶魔领主 3） | 领主 3 | 事件期 20–300；平时 0–20 | 由召唤/裂隙/契约事件出现；有腐化/契约/恐惧光环；参考 Goblin Camp `imp`（`creatures.dat:1121`）与 DwarfCorp `Demon` 种族（`08-dwarfcorp:DwarfCorpContent/World/Races/Demon.json`）。 |
| 11 | 智慧种族（精灵/矮人/兽人/地精/鱼人/蜥蜴人…） | `sapience: sapient`，`faction_kind: tribe` | 2（复用 06 系统） | 领袖 3 | 总人口另由 06 预算约束（建议 500–5,000）；每个村落 1–3 个 LOD3 领袖 | 不走 `Fauna` SoA，走 06 的 `Person`；“种族”是 `CreatureDef` 的 `sapient` 变体 + `race` 标签；参考 DwarfCorp 10 个 `World/Races/*.json`、Goblin Camp `orc/goblin/elven scout/kobold`、WorldBox `ActorAsset.race/subspecies`。 |

> **注**：草案 04 §9 的“40 物种清单”只覆盖第 1/2/3/4/8 类中的一部分；本表是它的**超集**。`目标 ≥ 300 物种` 的分解见 §7.1：其中约 120 个为“可完整模拟的 LOD2+ 物种”（§7.3 清单），其余约 180 个为变体/亚种/近缘种（靠 `extends` + `variants` 生成，展示于图鉴与生态统计）。

### 1.4 类目与草案 04/05 的对账

- 草案 04 的 **40 物种**（10 食草 + 5 陆生捕食 + 5 水生捕食 + 3 水生 + 4 底栖 + 3 洞穴 + 4 飞行 + 6 神话）全部归入上表第 1/2/3/8 类，并新增 `tags`（`herd/flock/swarm/nocturnal/migratory/domesticable/venomous/aquatic/amphibious/volant/subterranean`）。
- 草案 05 的 **6 个神话生物**（dragon/kraken/cyclops/roc/jiao/vulture）是第 8 类的 LOD3 子集；本体系把 6 个状态机抽成 RON `StateMachineDef`（见 §8 CR-04）后，可扩到 12–20 个（§7.3：冰龙、黑龙、九头蛇、利维坦、海蛇、凤凰、麒麟、狮鹫、双足飞龙、骨龙、树精领主、巨魔领主、巫妖、山神等）。
- 草案 04 §9 说“★ 神话生物不繁殖、不计承载量”，与上表一致；但第 5/6/10/11 类需要**额外规则**：亡灵/恶魔/元素的数量由“事件预算 + 上限”控制而非承载量；智慧种族计入人口而非物种账本。`[建议]` 写入 04 §6 账本约束。

---

## 2. 生物数据 Schema

### 2.1 定义层：Def / 继承 / 变体 / 标签

所有生物定义都是 `CreatureDef`，由“定义头 + 12 组字段”组成。定义头模型直接借鉴 Neighborly 的 `ContentDefinition`（`definition_id / extends / variants / is_template / tags`，`27-neighborly:src/neighborly/defs/base_types.py:35-47`）与 CDDA 的 `abstract / copy-from`、`extend / delete / relative / proportional` 补丁指令（`18-cataclysm-dda:src/generic_factory.h:245-286,948-1019`），以及 KeeperRL 的 `inherit` + `append`（`07-keeperrl:pretty_archive.cpp:378-436`）和 rim-rs 的 XML 合并语义（`Inherit="False"` 替换、`<li>` 追加、子元素按名递归合并，`06-rim-rs:crates/rimworld_defs/src/inherit.rs:39-131`）。

| 定义头字段 | 类型 | 必填 | 语义 | 来源锚点 |
|---|---|---|---|---|
| `id` | `CreatureId`（snake_case 稳定字符串） | 是 | 全局主键；存档、事件、Mod 一律用它，不用数组下标 | CDDA `string_id` 版本缓存（`18-cataclysm-dda:src/generic_factory.h:167-182`）；rim-rs 警告 `DefId` 下标不可跨 Def 数据（`06-rim-rs:reports/06-rim-rs/SUMMARY.md`） |
| `abstract` | `bool` | 否（默认 false） | 抽象模板不生成实体，只供 `extends`；参考 CDDA `abstract` / SS14 `abstract: true` | `18-cataclysm-dda:data/json/monsters/bird.json:3`；`14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:144-150` |
| `extends` | `[CreatureId]` | 否 | 父定义列表，从左到右合并（后者覆盖前者）；父可跨文件/跨 Mod 包；缺失父→校验报错 | Neighborly `compile_definitions`（`27-neighborly:src/neighborly/defs/definition_compiler.py:26-118`）；SS14 `Parents` 数组（`EntityPrototype.cs:145`） |
| `patch` | `PatchOp[]` | 否 | `Replace / Append / Delete / Relative / Proportional` 五类补丁指令（对数值与列表） | CDDA `extend/delete/relative/proportional`（`18-cataclysm-dda:src/generic_factory.h:948-1019`）；KeeperRL `append`（`pretty_archive.cpp:378`） |
| `tags` | `[Tag]` | 是 | 行为与交互的**主索引键**（`herbivore`, `pack`, `flying`, `domesticable`, `venomous`, `undead`, `boss`, `aquatic`…）；子定义标签与父标签并集 | Neighborly 标签并集（`definition_compiler.py:80-83`）；Goblin Camp `tags = ["localWildlife","flying"]`（`09-goblin-camp:Library/gcamp_core/creatures.dat`） |
| `variants` | `Variant[]` | 否 | 变体：`name` + 覆盖补丁 + 权重/生态位；编译后 id 为 `父id.变体名`（Neighborly 约定，`definition_compiler.py:100-118`） | Neighborly `variants`；WorldBox `Subspecies`（`32-worldbox-mcp:docs/game-api-notes.md:192`）；Ashfolk `edgeBiomes` 边缘群系变体（`01-ashfolk:src/content/animals.ts:29-35`） |
| `lod_class` | `LodClass`（`Stat / Herd / Individual / Hero`） | 否 | 默认 LOD 档（见 §1.2）；可由 `myth_tier`/`body_class` 推导默认 | 本文 §1.2 `[建议]` |
| `loc` | `LocPrefix`（默认 `creature.<id>`） | 否 | 本地化键前缀；见 §2.5 | SS14 `name: reagent-name-*`、Fluent 键（`14-space-station-14:Resources/Prototypes/Reagents/toxins.yml:1-6`）；KeeperRL `BUFFS_SUPER_BONUS_NAME`（`07-keeperrl:data_free/game_config/translations/english.txt:1856`） |

**合并语义（写死，避免歧义）** `[建议]`：
1. 标量/结构体字段：子覆盖父（结构体**整体替换**，不做隐式深合并；要合并用 `append` 或 `patch`）。
2. 列表字段（`tags`、`spells`、`relations`）：列表整体替换，除非显式 `append`/`delete`（CDDA `extend/delete` 的语义）。
3. `extends` 列表按顺序处理，后者优先；环引用由校验器 `panic!`（Neighborly 的递归处理会因环栈溢出，我们显式检测）。
4. 加载顺序：按目录广度优先（CDDA `LOADING_ORDER.md` 原则）；Mod 后加载可覆盖同 `id`（Goblin Camp `Mods::Load` 顺序加载同名覆盖，`09-goblin-camp:reports/09-goblin-camp/SUMMARY.md`）。
5. 合并完成后再展开 `variants`，然后建倒排索引，最后 `validate()` 与内容哈希（`content_hash`）。

### 2.2 主体字段表（12 组）

| 组 | 字段 | 类型/单位 | 默认 | 说明 | 证据/来源 |
|---|---|---|---|---|---|
| **A. 身份** | `name_key` / `plural_key` / `desc_key` | `LocKey` | 由 `loc` 派生 | 名称/复数/图鉴描述 | KeeperRL `name = { name = ... }`（`creatures.txt:316`）；SS14 `name: reagent-name-*` |
| | `taxonomy` | `(niche, body_class, sapience, faction_kind, myth_tier)` | 由标签推导 | 图鉴分类与预算 | 本文 §1.1 |
| | `icon` / `sprite` / `palette` | `AssetId` | — | 图鉴图标、精灵表、调色板 | 草案 02 `art: Art(...)`；Ashfolk 调色板色槽（`01-ashfolk:reports/01-ashfolk/SUMMARY.md`） |
| **B. 基础属性** | `hp` | `u32` | 由 `body_class` 档 | 生命值 | CDDA `hp`（`mammal.json:1027` `mon_deer hp=65`）；KeeperRL `attr DEFENSE` |
| | `armor` | `{bash,pierce,cut,fire,ice,poison,magic,holy}` | 0 | 分伤害类型减伤（8 通道） | CDDA `armor`（`monster` 的 `armor: {bash: 1}`）、`damage_types.json` 20 种伤害；Goblin Camp `resistances {physical, magic, poison, bleeding}`（`creatures.dat:15-20`） |
| | `attack` | `AttackDef[]`（`id, type, dmg: Dice, range, cooldown, accuracy, effects[]`） | — | 骰子伤害如 `"1d10+5"` | Goblin Camp `attack "troll" { damage="1d30+15" cooldown=40 statusEffects=["Concussion"] effectChances=[33] }`（`creatures.dat:59-95`）；DwarfCorp `Bat.json` 的 `Weapons[].DamageAmount/Range/RechargeRate/DiseaseToSpread`（`08-dwarfcorp:DwarfCorpContent/World/Classes/Bat.json:2-36`） |
| | `xp` / `level` | `u16` | 0 | 击杀/击杀者成长（可选） | DwarfCorp `Levels[].XP/BaseStats`（`Bat.json:38-66`） |
| **C. 生理** | `hunger_rate` / `thirst_rate` / `energy_rate` | `Q12`（每 tick 增量，0–4096 定点） | 0.01–0.05 | 与草案 05 §3.1 定点一致 | 草案 05 §3.1；Goblin Camp `needsNutrition/needsSleep` 开关（`creatures.dat:3-4`） |
| | `hunger_start` | `Q12` | 普通 0.25 / 神话 0.45 | 投放时初始饥饿（前作教训：龙 42 秒才觅食） | 草案 05 §3.2、§9 |
| | `lifespan_days` | `(u16,u16)` 区间或 `u16` | 按体型 | 寿命（年/日）；`0 = 不老`（神话/元素） | Ashfolk `lifespanDays: [16,34] | null`（`animals.ts:47`）；Neighborly `DefaultSpeciesDef.lifespan`（`27-neighborly:src/neighborly/defs/defaults.py:111-125`） |
| | `mature_days` / `stages` | `u16` / `Stage[]` | — | 成长阶段：幼体→亚成→成体；阶段覆盖体型/速度/攻击/可繁殖 | CDDA `upgrades: {age_grow, into}`（`fungus_zombie.json` `mon_zombie_dusted`）；CDDA `reproduction.baby_type`；Neighborly 四个年龄段 `adolescent/young_adult/adult/senior_age`（`defaults.py:114-123`） |
| | `thermo` | `{min_c, max_c, comfort:(i8,i8), endotherm:bool}` | 由群系 | 温度耐受；影响冬眠/南迁/冻伤 | CDDA `WARM`/`COLDPROOF` flags；Thrive `biomes.json` 温度不适惩罚 |
| | `reproduce` | `{gestation, litter:(u8,u8), season, density_cap, herd_min, mode}` | `mode: none`（神话） | 繁殖参数；`none` 时由事件/投放控制 | 草案 04 §10.3 `Reproduce(...)`；CDDA `reproduction {baby_type, baby_count:6, baby_timer:365}`（`mammal.json` `mon_wolf`）；Ashfolk `breeding {litterSize, perDay, season}`（`animals.ts:14-18`） |
| **D. 生态** | `diet` | `[FoodSource]`：`Plant(veg)`、`Seeds`、`Fruit`、`Fish`、`Prey(species)`、`Carrion`、`Detritus`、`Plankton`、`Blood`、`Mana` | — | 食性/营养级图；营养级=最长路径 | 草案 04 §7.1、§9；SongsOfFOSS 8 类觅食资源 `fruit/seeds/shell/fish/game/fungi/wood/water`（`04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:116-152`）；DwarfCorp `EatsPlants/EatsMeat`（`Herbivore.json`/`Carnivore.json`） |
| | `habitat` | `[BiomeId]` | — | 仅列出的群系可生存；ID 必须存在于 `biome.ron` | 草案 04 §10.3；SongsOfFOSS `biomes_load_order`（`biomes-loader.lua:429`）；DwarfCorp `Biomes/*.json` 的 `Fauna`（`Boreal Forest.json:49-88`） |
| | `habitat_weights` | `{moist, temp, veg, depth}` 区间 | 全 0..255 | 五因子乘积算 `habitat_score` | 草案 04 §7.2 |
| | `capacity` | `{per_cell: Q12, global_cap: u32}` | — | 承载量 `K = Σ habitat_score × per_cell`，封顶 | 草案 04 §7.2；Thrive 每 patch 叶节点能量分给物种（`MichePopulation.cs:289-447`） |
| | `prey_of` / `predator_of` | `[CreatureId]` | 空 | 由 `Hunt` 关系反推并校验一致 | 草案 05 §4.2 |
| **E. 行为** | `brain` | `{model: Fsm|Utility, think_period, base_state, fsm, state_table}` | `Utility`（LOD2） | 决策模型；LOD3 用显式 `StateTableId` | 草案 05 §3.5；KeeperRL `aiType`（`creatures.txt:44`）；Goblin Camp `AI="HostileAnimal|HungryAnimal|PeacefulAnimal|PlayerNPC"`（`creatures.dat`） |
| | `needs` | `[NeedDef]`（营养/睡眠/精力/社交/安全/繁殖） | 按类目 | 每项含 `rate, enter, exit, weight`，带迟滞（进入/退出不同阈值） | 草案 05 §3.2；Goblin Camp `needsNutrition/needsSleep`；DF `personality_needst.focus_level 0..400`（`36-df-structures:df.personality.xml:1408-1413`） |
| | `skills` | `[SkillDef]`（`forage, hunt, fight, flee, swim, fly, dig, climb, magic`） | 按类目 | 影响成功率/速度 | DwarfCorp `BaseStats` 六属性（`Bat.json:50-64`）；DF `unit_attribute`（`df.creaturebody.xml:2-15`） |
| | `locomotion` | `{layers:[...], walk, run, swim, fly, climb, max_turn_deg, stride_m, altitude_max}` | — | 层与速度（格/tick，1 格=4 m）；与草案 05 §5.4 对齐 | 草案 05 §5.4；Goblin Camp `tags: flying / tunneler`；DwarfCorp `CreatureMovement` 能力表（`08-dwarfcorp:reports/08-dwarfcorp/SUMMARY.md`） |
| | `social` | `{group: Pack|Herd|Flock|Solitary|Swarm, group_size:(u8,u8), cohesion, separation, alignment, territorial:bool, fear_range, leader:bool}` | Solitary | 群聚（boids 三权 + 群大小）、领地、恐惧半径 | 草案 05 §5.1；Ashfolk `herdSizeRange/maximumHerdSize`（`animals.ts:51-58`）；`BeastInstincts` 群猎（`01-ashfolk:src/simulation/fauna/beast-instincts.ts:245`） |
| | `migration` | `{season, target_biome, radius, group_min}` | 无 | 季节迁徙（驯鹿/鸟群/鱼群/鹏） | 草案 04 §8.2 迁徙规则；草案 05 §6.7 `roc` 的 `Migrate` |
| **F. 感知** | `sight_cells` / `hearing_cells` / `night_sight` / `smell` / `stealth` | `u16` / `Q12` | 6 / 5 / 0.6 / 0 / 0 | 对应草案 05 §2.1–2.3 | 草案 05 §2；KeeperRL 无 vision 字段但 `permanentEffects` 可加；CDDA `vision_day/vision_night`（`mammal.json:1027` `mon_deer`） |
| | `eye_height` | `Q12`（=size×0.8） | 自动 | 视线遮挡判定（草案 05 §2.1） | 草案 05 §2.1 |
| | `senses_layers` | `bitflags`（Ground/Water/Bed/Air/Cave/Sky） | 按层 | 层兼容 | 草案 05 §2.4 |
| **G. 社会/阵营** | `faction` | `FactionId` | `wild` | 初始阵营/野生归属 | `32-worldbox-mcp:docs/game-api-notes.md:192`（`kingdom_id_wild`）；Goblin Camp `faction="Trolls"` |
| | `temperament` | `{aggression: i8, morale: i8, courage: Q12}` | 0 | 触发攻击/逃跑的基线 | CDDA `aggression` / `morale`（`mammal.json:1027` `mon_deer aggression:-99 morale:-5`） |
| | `faction_goals` | `[Goal]`（`idle|kill|steal|destroy|patrol` + `goalSpecifiers` + `activeTime`） | 空 | 阵营级目标机 | Goblin Camp `factions.dat:1-98`（`factions.dat:44` Kobolds `goals=["steal","steal","steal"] goalSpecifiers=["weapon","metal","food"]`） |
| | `dominion` / `hated_by` | `[Tag]` / `[BuffId]` | 空 | 阵营/种族级相性（如龙讨厌被猎） | KeeperRL `hatedByEffect = HATE_DRAGONS`（`creatures.txt:1334`） |
| **H. 神话能力** | `myth` | 可选 `{tier, altitude:(u16,u16), rest_sites:[...], immune:[...], phases, state_table: StateTableId, aura: AuraDef, summon: SummonDef, loot_special}` | 无 | 仅 `myth_tier ≥ 2` 使用；状态机、光环、免疫、召唤 | 草案 05 §6；KeeperRL `RED_DRAGON`（`FIRE_IMMUNITY`, `REGENERATION`, `spells`, `drops: RedDragonScales`） |
| | `signature_abilities` | `[AbilityDef]`（如 `fire_breath`, `terror_roar`, `summon_minions`） | 空 | 冷却 + 范围 + 效果 | KeeperRL `spells.txt`；Goblin Camp `spells.dat`（`spell_type "fireball"`，`09-goblin-camp:Library/gcamp_core/spells.dat:20-30`） |
| **I. 掉落/资源** | `drops` | `{meat: u16, hide: u16, bones: u16, rare: [(ItemId, Q12)]}` | — | 击杀/采集产出；进账本 `predated/harvested` | CDDA `harvest`/`death_drops`（`monsterdrops/zombie.json:1-15` `item_group` + `prob` + `count`）；KeeperRL `body.drops`（`creatures.txt:1311`）；Goblin Camp `death="Corpse"|"Wood log"` |
| | `butcher` | `{tier, time_ticks, tool_req}` | 无 | 是否需要工具/时间 | SS14 `ToolRefinable refineResult`（`carp.yml:36-42`）；CDDA `harvest` 表 |
| | `tame` | 可选 `{item, chance, min_age, becomes_tag, rideable}` | 无 | 驯化 | DwarfCorp `Races` 的 `LikedResources`；草案 05 关系 `FearIfArmed` 的对偶。`[推断]` |
| **J. 变体/成长** | `variants` | `[Variant {name, weight, biome, tags, patch}]` | — | 换色/换群系/稀有变体（白化、苔原亚种、精英） | Neighborly `variants`；WorldBox `Subspecies`；CDDA 用 `copy-from`+`extend` 做 `mon_zolf` 等亚种 |
| | `stages` | `[Stage {id, age:(u16,u16), scale, patch}]` | 无（或有幼/成） | 幼体→成体；`baby_type` 指向 `Stage` | CDDA `reproduction.baby_type` + `upgrades`；Neighborly 年龄段 |
| | `recolor` | `{palette_slots:[(name, color)], seasonal:[...]}` | 无 | 变体只换调色板槽，不复制精灵 | Ashfolk 调色板色槽（`01-ashfolk:reports/01-ashfolk/SUMMARY.md`）；DF tiletype variant（`36-df-structures:df.d_basics.xml:6146-6155`） |
| **K. 本地化** | `name`, `desc`, `verb_*`, `buff_*` | LocKey→文本 | — | 见 §2.5 | KeeperRL `translations/english.txt`；SS14 Fluent `.ftl`（1,250 个文件）；CDDA `name.str/str_sp` |
| **L. 出处/版本** | `source`, `content_hash`, `mod_id` | `string`/`u64` | — | 内容指纹与 Mod 归属；存档校验 | rim-rs `defs_fingerprint`（`06-rim-rs:reports/06-rim-rs/SUMMARY.md`）；SS14 `migration.yml`（`14-space-station-14:Resources/migration.yml:1-12`） |

### 2.3 格式选型：RON 主格式，TOML/JSON 为导出

| 格式 | 优势 | 劣势 | 代表项目 | 结论 |
|---|---|---|---|---|
| **RON**（Rusty Object Notation） | 与 Rust `serde` 原生一对一、支持枚举变体（`Effect::Heal{..}`）、注释、无引号键；类型安全；`deny_unknown_fields` 直接抓拼写错误 | 非 Rust 工具链解析成本高；编辑器支持弱 | 草案 02 已选 RON（`synthesis` 基线审查 §技术栈） | **主格式**（`.ron`），人类可读、可 diff、可审核 |
| TOML | 人类可读，编辑器多；适合扁平配置 | 表达嵌套枚举/变体很别扭（需 `type = "..."` 标签） | 草案提到的替代方案 | 仅作为**图鉴/参数表导出**与设计师填表入口 |
| JSON | 工具链最广、好抓取、好做 Mod/Web 工具 | 无注释、冗长、枚举要自造 tag | CDDA（`data/json/monsters/*.json`）、DwarfCorp（424 个 JSON） | 作为**编译产物**：给 Web 图鉴、Mod 编辑器、LLM/自动化工具消费；不手写 |
| YAML | 社区贡献友好、原型继承被 SS14 证明可支撑 1.1 万+原型 | 解析歧义（缩进/布尔）、无 schema 直连 | SS14（2,218 个 `.yml` 原型文件） | 不采用；需要 YAML 作者时用 JSON 中转 |
| 文本 DSL + 二进制同构 | 配置与存档同结构体、零漂移 | 需要手写文本 archive，扩展要改 C++ | KeeperRL `PrettyArchive` + cereal（`07-keeperrl:pretty_archive.cpp:378-436`） | 借鉴其“同结构体双序列化”思想：`CreatureDef` 同时可序列化为存档里的“实体快照基础” |

### 2.4 RON 示例（节选，可直接作为 20 章样板）

```ron
// assets/species/wolf_grey.ron —— 完整 LOD2 定义（含继承与变体）
CreatureDef(
  id: "wolf_grey",
  extends: ["template:canid_base"],
  tags: ["mammal", "carnivore", "pack", "ground", "hunted", "domesticable:false"],
  lod_class: Individual,

  // A 身份
  taxonomy: (niche: Predator, body_class: Medium, sapience: Instinct, faction_kind: Wild, myth_tier: 0),
  sprite: "wolf", palette: "grey", loc: "creature.wolf_grey",

  // B 基础属性（父模板给默认，这里覆盖）
  hp: 45,
  armor: (bash: 1, pierce: 2, cut: 0, fire: 0, ice: 0, poison: 0, magic: 0, holy: 0),
  attack: [
    AttackDef(id: "bite", dmg: Dice(2, 6, 3), reach: 1, cooldown: 12, accuracy: 0.75, effects: [ApplyEffect("bleeding", 0.35, 3)]),
    AttackDef(id: "pounce", dmg: Dice(1, 8, 2), reach: 2, cooldown: 40, accuracy: 0.6, effects: [Knockdown(1)]),
  ],

  // C 生理
  hunger_rate: 0.03, thirst_rate: 0.02, energy_rate: 0.01, hunger_start: 0.25,
  lifespan_days: (3650, 4380), mature_days: 730,
  thermo: (min_c: -40, max_c: 35, comfort: (-10, 25), endotherm: true),
  reproduce: (gestation: 60, litter: (2, 4), season: Spring, density_cap: 24, herd_min: 2, mode: Sexual),

  // D 生态
  diet: [Prey("deer"), Prey("hare"), Prey("sheep"), Prey("boar"), Prey("reindeer"), Scavenge(Carrion)],
  habitat: ["pine", "grove", "savanna", "tundra"],
  habitat_weights: (moist: (40, 180), temp: (-30, 30), veg: (0, 120), depth: (0, 0)),
  capacity: (per_cell: 0.004, global_cap: 400),
  prey_of: ["dragon"],

  // E 行为
  brain: (model: Utility, think_period: 8, base_state: "wander", fsm: "fsm_canid"),
  needs: [
    NeedDef(kind: Hunger, rate: 0.03, enter: 0.30, exit: 0.20, weight: 1.0),
    NeedDef(kind: Energy, rate: 0.01, enter: 0.30, exit: 0.70, weight: 0.6),
    NeedDef(kind: Safety, rate: 0.0, enter: 0.5, exit: 0.2, weight: 0.8),
  ],
  skills: [SkillDef(id: "hunt", base: 0.55), SkillDef(id: "flee", base: 0.5)],
  locomotion: (layers: [Ground], walk: 1.4, run: 3.2, swim: 0.6, fly: 0.0, climb: 0.3,
               max_turn_deg: 90, stride_m: 0.6, altitude_max: 0),
  social: (group: Pack, group_size: (3, 7), cohesion: 1200, separation: 2000, alignment: 800,
           territorial: true, fear_range: 6, leader: true),
  migration: None,

  // F 感知
  perception: (sight_cells: 9, hearing_cells: 7, night_sight: 0.6, smell: 0.4, stealth: 0.2,
               eye_height: 0.62, senses_layers: Ground),

  // G 社会/阵营
  faction: "wild", temperament: (aggression: 20, morale: 20, courage: 0.6),
  faction_goals: [], dominion: [], hated_by: [],

  // H 神话能力（普通物种为 None）
  myth: None,

  // I 掉落
  drops: (meat: 14, hide: 1, bones: 1, rare: [("pelt_white", 0.02)]),
  butcher: Some((tier: 1, time_ticks: 40, tool_req: Some("knife"))),
  tame: Some((item: "meat_raw", chance: 0.15, min_age: 2, becomes_tag: "pet", rideable: false)),

  // J 变体/成长
  variants: [
    Variant(name: "white", weight: 0.02, biome: Some("tundra"), tags: ["rare"],
            patch: [Replace(palette, "white"), Replace(hp, 40)]),
    Variant(name: "dire", weight: 0.004, biome: None, tags: ["elite"],
            patch: [Relative(hp, 40), Relative(attack[0].dmg.bonus, 3), Replace(body_class, Large)]),
  ],
  stages: [
    Stage(id: "pup", age: (0, 0.25), scale: 0.45, patch: [Replace(hp, 12), DisableReproduce]),
    Stage(id: "adult", age: (0.25, 1.0), scale: 1.0, patch: []),
  ],
  recolor: (palette_slots: [("fur", "#7a6a58"), ("belly", "#d9d2c4")], seasonal: [("winter", "fur", "#e8e4dc")]),
)
```

```ron
// assets/species/red_dragon.ron —— LOD3 神话生物（状态表外置）
CreatureDef(
  id: "red_dragon",
  extends: ["template:dragon_base"],
  tags: ["mythic", "dragon", "flying", "fire", "boss", "apex", "no_breed"],
  lod_class: Hero,
  taxonomy: (niche: Apex, body_class: Colossal, sapience: Smart, faction_kind: Hostile, myth_tier: 3),
  hp: 2600, armor: (bash: 12, pierce: 14, cut: 12, fire: 100, ice: -20, poison: 0, magic: 8, holy: -10),
  attack: [
    AttackDef(id: "bite", dmg: Dice(4, 10, 20), reach: 2, cooldown: 30, accuracy: 0.8, effects: [ApplyEffect("burning", 0.5, 5)]),
    AttackDef(id: "claw", dmg: Dice(2, 12, 10), reach: 2, cooldown: 20, accuracy: 0.85, effects: [ApplyEffect("bleeding", 0.6, 4)]),
  ],
  diet: [Prey("sheep"), Prey("deer"), Prey("boar"), Prey("wolf"), Prey("bear"), Prey("person"), Scavenge(Carrion)],
  habitat: ["volcano", "alpine", "mountain"],
  reproduce: (mode: None), lifespan_days: 0,
  brain: (model: Fsm, think_period: 1, base_state: "circle", state_table: "sm_red_dragon"),
  locomotion: (layers: [Ground, Air, Sky], walk: 1.2, run: 2.0, swim: 0.8, fly: 3.6, climb: 0.0,
               max_turn_deg: 30, stride_m: 2.0, altitude_max: 120),
  perception: (sight_cells: 20, hearing_cells: 14, night_sight: 1.5, smell: 0.9, stealth: 0.0,
               eye_height: 5.0, senses_layers: Ground | Air),
  temperament: (aggression: 70, morale: 90, courage: 1.0),
  myth: Some(MythDef(
    tier: 3, altitude: (0, 120), rest_sites: ["cliff", "ruin"], immune: ["fire", "burning", "fear"],
    state_table: "sm_red_dragon",
    aura: Some((kind: Terror, radius: 12, trigger: LowFly, fear: 1.0)),
    summon: None, phases: 2,
  )),
  signature_abilities: [
    AbilityDef(id: "fire_breath", cooldown: 240, range: 6, cone_deg: 35, effect: Damage(Dice(6, 8, 10), fire), ignite: 0.8),
    AbilityDef(id: "terror_roar", cooldown: 600, range: 16, effect: ApplyEffect("feared", 1.0, 200)),
  ],
  drops: (meat: 200, hide: 1, bones: 12, rare: [("red_dragon_scale", 1.0), ("dragon_heart", 0.05)]),
  variants: [Variant(name: "ancient", weight: 0.05, biome: None, tags: ["boss"],
                     patch: [Proportional(hp, 1.5), Relative(attack[0].dmg.bonus, 8)])],
  stages: [],
  loc: "creature.red_dragon",
)
```

```ron
// assets/species/mon_deer.ron —— LOD0 统计型（与 04 章承载量对接，字段大幅精简）
CreatureDef(
  id: "deer", extends: ["template:grazer_base"], tags: ["herbivore", "herd", "prey", "domesticable"],
  lod_class: Stat,
  taxonomy: (niche: Grazer, body_class: Medium, sapience: Instinct, faction_kind: Wild, myth_tier: 0),
  hp: 65, diet: [Plant(veg), Seeds], habitat: ["forest", "grove", "meadow", "savanna", "taiga"],
  capacity: (per_cell: 0.05, global_cap: 900),
  reproduce: (gestation: 330, litter: (1, 1), season: Spring, density_cap: 40, herd_min: 3, mode: Sexual),
  social: (group: Herd, group_size: (3, 12), cohesion: 1500, separation: 1800, alignment: 1000, territorial: false, fear_range: 8, leader: false),
  perception: (sight_cells: 8, hearing_cells: 8, night_sight: 0.7, smell: 0.5, stealth: 0.1, eye_height: 1.0, senses_layers: Ground),
  drops: (meat: 40, hide: 1, bones: 4, rare: []),
  loc: "creature.deer",
)
```

### 2.5 TOML / JSON 等价示例（导出形态）

```toml
# 图鉴/设计师表导出：只含“可调参”子集（编译进 RON 的 patch 层）
id = "wolf_grey"
extends = ["template:canid_base"]
hp = 45
[reproduce]
gestation = 60
litter = [2, 4]
season = "Spring"
[capacity]
per_cell = 0.004
global_cap = 400
```

```json
{
  "id": "wolf_grey", "extends": ["template:canid_base"],
  "tags": ["mammal", "carnivore", "pack", "ground", "hunted"],
  "lod_class": "Individual",
  "hp": 45,
  "attack": [{"id": "bite", "dmg": {"n": 2, "sides": 6, "bonus": 3}, "reach": 1, "cooldown": 12, "accuracy": 0.75}],
  "diet": [{"kind": "Prey", "species": "deer"}, {"kind": "Scavenge", "what": "Carrion"}],
  "habitat": ["pine", "grove", "savanna", "tundra"],
  "loc": "creature.wolf_grey"
}
```

> JSON 示例刻意与 CDDA `monster` JSON 同构（`id` / `copy-from` / `species` / `flags` / `attack` / `diet` / `habitat`），便于把 CDDA 式 Mod 或外部工具的输出直接映射；但运行时格式仍是 RON。

### 2.6 加载管线（8 步）与本地化

```
读目录(BFS) → 解析(RON, 记 file:line) → 合并 extends/patch → 展开 variants/stages
  → 建 TagIndex(倒排) → 校验 validate() → 生成 content_hash → 冻结(只读)
```

- **错误带位置**：参考 KeeperRL `PrettyArchive` 记录行/列（`07-keeperrl:pretty_archive.cpp:130-290`）与 Neighborly 加载错误附原始 JSON（`27-neighborly:reports/27-neighborly/SUMMARY.md`）。
- **延迟解析**：父定义可能后出现（CDDA `generic_factory` 的延迟队列重试，`18-cataclysm-dda:src/generic_factory.h:245-286`；Neighborly 递归 `_process_definition`，`definition_compiler.py:54`）。
- **未读字段审计**：启动期报告“定义了但代码没读”的字段（CDDA `flexbuffer_json.cpp:249-285`，见 `18-cataclysm-dda:reports/18-cataclysm-dda/SUMMARY.md` 精华 3）——避免 Neighborly 式“字段声明了却不接线”（`27-neighborly:reports/27-neighborly/SUMMARY.md` 避坑 1）。
- **本地化**：键采用 `creature.<id>.name`、`creature.<id>.plural`、`creature.<id>.desc`、`creature.<id>.buff.<buff_id>` 的命名空间约定；每个键必须在 `zh-CN` 与 `en` 各有一条（缺一 → 校验失败，或 `--allow-missing-loc` 让 CI 警告）。参考 SS14 的 Fluent `.ftl`（`Resources/Locale/en-US`，1,250 个 `.ftl` 文件）与 KeeperRL 的 `translations/english.txt`（`BUFFS_SUPER_BONUS_NAME "super bonus"`，`english.txt:1856`；`CREATURE_ATTRIBUTES_UNICORN_NAME "unicorn"`，`:2278`）。`[建议]` 中文名、英文名、图鉴一句话定位三份必须同时在表里给，避免策划与程序员各写一套。

---

## 3. 行为与规则表达：如何用数据定义数万条交互规则

### 3.1 规则的解剖

一条规则是五元组 + 元数据：

```
RuleDef(
  id: RuleId,                      // 全局唯一，事件与账本会写 rule_id 以便“可解释”
  on: Trigger,                     // 何时被唤起（事件 / 周期 / 接触 / 状态进入）
  when: Condition,                 // 条件表达式（闭合变体组合）
  then: [Effect],                  // 效果列表（闭合变体组合，原子 + 组合子）
  priority: i32,                   // 同事件多规则命中的裁决序（大者先）
  weight: Q12,                     // 概率权重（0=禁用，4096=1.0）
  cooldown: u16,                   // 同 (rule, subject[, target]) 冷却 tick
  tags: [Tag],                     // 规则自身标签（来源/类别/可被模组覆盖）
  source: Handwritten | Derived{from: RuleTemplateId} | Variant{def: CreatureId},
)
```

**为什么这样切** `[归纳]`：三个主流做法殊途同归——KeeperRL 用 `Effect`（80+ 变体）+ `CreaturePredicate`（`Not/And/Or/Distance/BodyMaterial/LastingEffect/Name/Flag/Kills`）+ buff 的 `startEffect/tickEffect/endEffect`（`07-keeperrl:effect_type.h:435-543`、`creature_predicate.h:24-120`、`buffs.txt:1-12`）；SS14 用 `EntityEffect`（39 个 System 文件：`Damage/`、`StatusEffects/`、`Body/`、`EntitySpawning/`…）+ `EntityCondition` + `MinScale/Probability/Conditions` 三段（`14-space-station-14:Content.Shared/EntityEffects/SharedEntityEffectsSystem.cs:113-135`、`EntityEffects/EntityEffect.cs:23-45`）；CDDA 用 `effect_on_condition` 的 `condition`（`and/not/math/test_eoc`）+ `effect`（`if/then` + `u_message/u_add_effect/u_add_morale`，`18-cataclysm-dda:data/json/effects_on_condition/addictions_eocs.json:41-90`）。把“何时/是否/做什么”三分，规则作者只写数据，执行器是唯一代码。

**三层边界（必须写进 20 章与 05 章）** `[建议]`：
1. **决策层**（可数据）：选目标、触发条件、权重、优先级、冷却（本 DSL）。
2. **条件层**（可注册变体）：谓词原子（`Tag`、`Hunger`、`Dist`、`HasEffect`…），新增谓词改 Rust 枚举 + 反序列化，不改规则。
3. **执行层**（代码）：移动、寻路、伤害结算、事务提交——规则只发 `Effect`，不直接写世界（符合草案 05 的“并行只产 Intent、串行提交”）。CDDA 的教训是“数据只驱动了目标选择，`mon::plan/move` 里仍是硬编码”（`18-cataclysm-dda:reports/18-cataclysm-dda/APPENDIX.md` 未验证项 4），所以**新行为维度出现时不要假定只改 JSON**。

### 3.2 DSL 语法草案（RON 内嵌）

```text
rule        := "RuleDef(" field,* ")"
field       := "id:" ident | "on:" trigger | "when:" cond | "then:" "[" effect,* "]"
             | "priority:" int | "weight:" num | "cooldown:" int | "tags:" "[" ident,* "]"
             | "source:" source
trigger     := "Tick(every:" int ")" | "Event(" ident ")" | "Enter(" ident ")" | "Leave(" ident ")"
             | "Contact" | "Death" | "Timer(" int ")" | "Zone(" ident ")"
cond        := "True" | "False" | "All([" cond,* "])" | "Any([" cond,* "])" | "Not(" cond ")"
             | "Tag(" ident ")" | "HasTag(" role "," ident ")" | "Trait(" ident ")"
             | "Hunger(" cmp ")" | "Energy(" cmp ")" | "HealthPct(" cmp ")" | "Age(" cmp ")"
             | "Altitude(" int "," int ")" | "InBiome(" ident ")" | "Layer(" ident ")"
             | "Dist(" role "," cmp ")" | "CanSense(" role ")" | "CanReach(" role ")" | "CanContact(" role ")"
             | "HasEffect(" ident ")" | "Immune(" ident ")" | "Resist(" dmgtype "," cmp ")"
             | "Time(" enum ")" | "Season(" enum ")" | "Weather(" enum ")" | "Biome(" ident ")"
             | "PackSize(" cmp ")" | "LineOfSight(" role ")" | "Chance(" num ")"
             | "Exists(" selector ")" | "First(" selector "," cond ")" | "Count(" selector "," cond ")"
             | "Math(" expr ")" | "EventArg(" ident ")" | "OnFire" | "InWater" | "Night" | "Day"
             | "Wounded" | "Armed" | "Domesticated" | "TamedBy(" role ")" | "IsSapient" | "IsMythic"
cmp         := ("<="|"<"|"="|">="|">") num
selector    := "Self" | "Target" | "Nearest(" ident "," radius ")" | "AllIn(" radius "," cond ")"
             | "Allies(" radius ")" | "Enemies(" radius ")" | "Prey(" radius ")" | "Killer" | "Parent" | "Child"
effect      := "Damage(" dmgtype "," expr ")" | "Heal(" dmgtype "," expr ")" | "Kill(" cause ")"
             | "ApplyEffect(" ident "," prob "," duration ")" | "RemoveEffect(" ident ")"
             | "AddTrait(" ident ")" | "RemoveTrait(" ident ")"
             | "SetIntent(" intent ")" | "PushIntent(" intent "," role "," ttl ")" | "ClearIntent"
             | "MoveTo(" selector ")" | "Flee(" selector "," speed ")" | "Teleport(" role "," radius ")"
             | "Spawn(" ident "," count "," radius ")" | "Summon(" ident "," count ")"
             | "Transform(" ident ")" | "Polymorph(" ident ")" | "Grow(" ident ")"
             | "Ignite(" role "," prob ")" | "Extinguish(" role ")" | "Spread(" field "," radius "," rate ")"
             | "Hurt/" | "Emit(" event ")" | "Log(" rule_id "," text_key ")" | "Consume(" item "," count ")"
             | "Produce(" item "," count ")" | "GiveBelief(" role "," subject "," ttl ")"
             | "AddMorale(" expr ")" | "SetFlag(" ident ")" | "ClearFlag(" ident ")"
             | "Chain(" effect,* ")" | "Choose(" effect,* ")" | "Chance(" prob "," effect ")"
             | "If(" cond "," effect "," effect ")" | "ForEach(" selector "," effect ")"
             | "Once(" id "," effect ")" | "WithCooldown(" id "," ticks "," effect ")"
```

**求值语义（写死）** `[建议]`：
- `All([...])` 按序短路；`Not(x)` 只有 x 为假时真；`Chance(p)` 使用确定性流 `stream(seed, SystemId::Rule, subject, tick, hash(rule_id))`，同一规则同 tick 同主体结果可重放（草案 02 §5）。
- `then` 按序执行；任一效果 `Kill` 后后续效果不再作用于该主体（与 CDDA 的 `death_function` 分槽一致）。
- `priority` 全局同事件内降序、同优先级按 `(rule_id, subject_id, target_id)` 升序稳定排序（草案 05 §3.4）。
- `cooldown` 以 `(rule_id, subject, Option<target>)` 为键的环形表，tick 粒度，不占 `HashMap`（用 `Vec<(u32,u16)>` 槽位）`[建议]`。
- 未命中任何规则不做任何事（fail-closed），不抛异常；非法规则在加载期 `validate()` 报错（不是运行时）。

### 3.3 五类规则载体（与任务要求逐项对应）

| 载体 | 数据形态 | 例子 | 装载位置 | 证据锚点 |
|---|---|---|---|---|
| **① 事件触发规则** | `RuleDef(on: Event("damaged"))` 等 | 受伤→记 attacker→反击或逃；进食→传播疾病 | `rules/events/*.ron` | 草案 05 §3.3 抢占表；KeeperRL `GameEvent` 24 变体事件总线（`07-keeperrl:reports/07-keeperrl/ESSENCE.md` 精华 11）；SS14 定向事件总线按原型分发表（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533,562`） |
| **② 特质标签** | `trait` 定义 = 可逆效果束 + 冲突 + 遗传率；`tags` 驱动规则匹配 | `venomous`（攻击附毒）、`flying`（免地面陷阱）、`pack`（群猎加成）、`domesticable`（可驯化） | `data/traits.ron` | Neighborly `traits.json`：51 条特质含 `effects`（`StatBuff/IncreaseSkill/AddLocationPreference/AddSocialRule`）、`preconditions`（6 种）、`conflicts_with`、`inheritance_chance_single/both`（`27-neighborly:src/neighborly/plugins/data/traits.json`、`effects/effects.py:27-249`、`preconditions/defaults.py:15-154`）；`effects` 的 `apply/remove` 可逆（`components/traits.py:87-107`） |
| **③ 反应表** | 稀疏三元组 `(source_tags, target_tags, channel) → ReactionEntry`；编译进倒排 | 捕食/被捕食、共生、寄生、恐惧、驯化、战斗克制 | `relations/*.ron`（草案 05 §4.1 的升级版） | KeeperRL `VillageBehaviour` 13 种 `AttackTrigger` 概率上界（`07-keeperrl:village_behaviour.cpp:169-256`）；Goblin Camp `factions.dat` 的 `goals × goalSpecifiers`（`factions.dat:1-98`）；DwarfCorp `NaturalEnemies` 数组（`Herbivore.json`） |
| **④ 免疫/抗性矩阵** | 每 `CreatureDef.armor`（8 通道）+ 全局 `DamageType` 表（20 种）+ `immune_flags`；规则用 `Immune(x)`/`Resist(x, >= n)` 查询 | 火元素 `fire:100`、亡灵 `holy:-20`、亡灵 `poison:100`、石像 `pierce:50`；CDDA 伤害类型自带 `immune_flags` | `data/damage_types.ron` + 每个 `CreatureDef.armor` | CDDA `damage_types.json`（20 条，`bash` 带 `immune_flags.character:["BASH_IMMUNE"]`）；Goblin Camp `resistances {physical magic poison bleeding}`（`creatures.dat:15-20`）；Thrive `membranes.json` 的 `PhysicalResistance/ToxinResistance`（`23-thrive:simulation_parameters/microbe_stage/membranes.json`）；KeeperRL `permanentEffects` 的 `FIRE_IMMUNITY/RANGED_VULNERABILITY`（`creatures.txt:1319-1324`） |
| **⑤ 状态效果 Buff/Debuff** | `StatusEffectDef { id, category, stacking, duration, max_stacks, tick_effect, on_apply, on_expire, resist_channel, contagion, dispel_by, visual }` | `burning`、`bleeding`、`poisoned`、`feared`、`stunned`、`wet`、`freezing`、`blessed`、`cursed`、`plagued` | `data/status_effects.ron` | KeeperRL `buffs.txt` 76 条：`startEffect = IncreaseAttr DAMAGE 30`、`endEffect = ... -30`、`tickEffect = Heal {FLESH 0.01}`、`combatConsumable`、`canWishFor`、`color`（`07-keeperrl:data_free/game_config/buffs.txt:1-12,27-37`）；Goblin Camp `StatusEffect.cpp` 以 `cooldown/statChanges[]/resistanceChanges[]/damage/contagionChance/applicableResistance` 建模（`09-goblin-camp:Source/Mechanism/StatusEffect.cpp:28-310`，`contagionChance` 见 `:35,64,270`）；CDDA `effects.json` `effect_type`（`flags: ["CANNOT_MOVE"]`、`rating: "bad"`） |
| **⑥ 地形/天气修正** | `TerrainMod` / `WeatherMod` 两张稀疏表：`(biome | tile_kind | weather | season) × tag → Modifier[]`（速度、vision、hunger、fear、隐蔽、着火率）；另可写 `RuleDef(on: Tick, when: InBiome("desert"), then: ...)` | 雨→火熄灭、湿→火伤减半；雪地→视距×0.7、狼隐蔽+0.3；沙漠→昼热夜寒、耐力消耗×1.3；暴风→飞行速度×0.6；沼泽→移动×0.6、疾病传播×1.5 | `data/terrain_mods.ron`、`data/weather_mods.ron` | Goblin Camp `Fire.cpp:84-88` 用全局风向决定火蔓延方向（`09-goblin-camp:Source/Mechanism/Fire.cpp:84-88`）；`04-songs-of-foss` 42 群系表与 `diet-breadth-model.lua` 的 NPP 气候权重；Ashfolk 灾害 `HazardMap` 被动物与人类共用（`01-ashfolk:reports/01-ashfolk/ESSENCE.md` 精华 8）；Powder Toy 四阈值相变 + 概率门（`20-powder-toy:reports/20-powder-toy/SUMMARY.md` 精华 3） |

**特质规则的可逆性**：Neighborly 的 `StatBuff` 在 `apply` 时加 `StatModifier(source=self)`、`remove` 时按 `source` 移除（`27-neighborly:src/neighborly/effects/effects.py:55-76`），是“可撤销”的正确姿势。本体系要求所有 `AddTrait` 的 `then` 必须能由 `on_expire` 的逆操作撤销；校验器检查特质有 `remove`。

### 3.4 示例规则（24 条，RON 草拟；每条标来源）

> 约定：`Self`=规则主体，`Other`=事件对象（如攻击者/猎物/邻居），`Target`=显式目标；`[R]` 表示被引用项目先例。

```ron
// R-01 捕食：狼式捕食者追猎小型猎物（模板，可由标签对展开成千百条）
RuleDef(id: "r_predation_pursue", on: Tick(every: 8), priority: 100, weight: 0.8,
  when: All([Tag("carnivore"), Hunger(> 0.30), Not(HasEffect("sated")),
             Exists(Nearest(Tag("prey"), 9), CanSense(Other)),
             Dist(Other, <= 9), LineOfSight(Other)]),
  then: [PushIntent("hunt", Other, 120), Log("rule", "creature.reason.hunt")],
  tags: ["predation", "derived"], source: Derived("tpl_predation"))       // 依据：草案 05 §4.1；KeeperRL 效用行为栈（monster_ai.cpp:1224-1262）

// R-02 被捕食：猎物感知到捕食者且进入恐惧半径 → 逃
RuleDef(id: "r_prey_flee", on: Event("sense"), priority: 200, weight: 1.0,
  when: All([Tag("prey"), CanSense(Other), TagOf(Other, "predator"), Dist(Other, <= 8), Not(HasEffect("berserk"))]),
  then: [PushIntent("flee", Other, 150), ApplyEffect("panicked", 0.5, 60)],
  tags: ["predation", "fear"], source: Derived("tpl_fear"))               // 依据：草案 05 §3.2 逃离进入/退出；Ashfolk fear.ts

// R-03 群猎：狼群 ≥2 只才猎大型猎物
RuleDef(id: "r_pack_hunt_large", on: Tick(every: 8), priority: 110, weight: 0.6,
  when: All([Tag("pack"), Tag("predator"), Hunger(> 0.45), PackSize(>= 2), CanSense(Other),
             TagOf(Other, "large_prey")]),
  then: [PushIntent("hunt", Other, 120), ApplyEffect("pack_fervor", 0.3, 80)],
  tags: ["predation", "pack"], source: Handwritten)                        // 依据：Goblin Camp Pack 行为；草案 05 §4.1 PackAtLeast(2)；Ashfolk BeastInstincts

// R-04 群聚分离：同坐标个体以 ID 派生方向散开（boids 分离永远开启）
RuleDef(id: "r_boids_separate", on: Tick(every: 2), priority: 50, weight: 1.0,
  when: All([Dist(Other, < 1.5), SameSpecies(Other)]),
  then: [SteerAway(Other, 0.5), Emit("sep_jitter")],
  tags: ["movement", "flock"], source: Handwritten)                        // 依据：草案 05 §5.2；KeeperRL 龙群重叠反例

// R-05 领地护幼：幼体被袭且有亲缘 → 攻击或带幼体撤离
RuleDef(id: "r_protect_young", on: Event("damaged"), priority: 300, weight: 1.0,
  when: All([Exists(Child, Wounded), Dist(Child, < 6), Tag("parent")]),
  then: [If(Hunger(< 0.9), PushIntent("fight", Other, 60), PushIntent("lead_away", Child, 80))],
  tags: ["social", "defense"], source: Handwritten)                        // 依据：草案 05 §3.3 抢占 2 级

// R-06 火恐惧：看到/接触明火 → 逃（火对不同类目权重不同）
RuleDef(id: "r_fire_fear", on: Event("sense"), priority: 180, weight: 1.0,
  when: All([Any([Tag("herbivore"), Tag("pack"), Not(Tag("fire_immune"))]), CanSenseZone("fire", 6),
             Not(Tag("aquatic_only"))]),
  then: [PushIntent("flee", Zone("fire"), 90), ApplyEffect("feared", 1.0, 90)],
  tags: ["fear", "fire"], source: Handwritten)                             // 依据：CDDA `fear_triggers: ["FIRE","HURT",...]`（bird.json mon_bird_flying_base）；草案 05 抢占 0 级

// R-07 龙低飞恐惧：龙进入 LowFly 且高度 ≤20m、半径 12 内食草动物逃
RuleDef(id: "r_dragon_lowfly_terror", on: StateEnter("low_fly"), priority: 220, weight: 1.0,
  when: All([Tag("mythic"), Altitude(0, 20)]),
  then: [ForEach(AllIn(12, Tag("herbivore")), PushIntent("flee", Self, 150)),
         Log("myth", "event.dragon_lowfly")],
  tags: ["mythic", "fear"], source: Handwritten)                          // 依据：草案 05 §6.2 恶龙状态表；KeeperRL RED_DRAGON `FIRE_IMMUNITY`/aura 思路

// R-08 亡灵克制：神圣伤害对亡灵 ×1.5，并阻止其复生
RuleDef(id: "r_holy_vs_undead", on: Event("damage_calc"), priority: 90, weight: 1.0,
  when: All([Tag("undead"), DamageType("holy")]),
  then: [ScaleDamage(1.5), ApplyEffect("smoldering_light", 0.5, 40), ClearFlag("reanimation_pending")],
  tags: ["combat", "counter"], source: Handwritten)                        // 依据：KeeperRL `hatedByEffect`/`FIRE_IMMUNITY`、CDDA damage_type 系统

// R-09 火元素：火焰伤害免疫并回血；遇水/冰则转化（元素反应，见 §4）
RuleDef(id: "r_fire_elemental_water", on: Event("damaged"), priority: 400, weight: 1.0,
  when: All([Tag("elemental"), Tag("fire"), DamageType("water")]),
  then: [ApplyEffect("quenched", 1.0, 120), Transform("steam_wisp"), Spawn("steam_cloud", 3, 1)],
  tags: ["elemental", "reaction"], source: Handwritten)                    // 依据：Goblin Camp `fire elemental` 与 `spells.dat`；Powder Toy 相变四阈值

// R-10 雷电传导：雨/湿地面上的目标受雷电伤害 ×1.5 且麻痹
RuleDef(id: "r_lightning_wet", on: Event("damage_calc"), priority: 95, weight: 1.0,
  when: All([DamageType("lightning"), Any([HasEffect("wet"), Biome("swamp"), Weather("rainstorm")])]),
  then: [ScaleDamage(1.5), ApplyEffect("stunned", 0.4, 20)],
  tags: ["combat", "element"], source: Handwritten)                         // 依据：Powder Toy/Sandspiel 导电与湿格；SS14 反应表能量守恒

// R-11 疾病传播：邻近感染个体打喷嚏/撕咬 → 接触传染
RuleDef(id: "r_spread_plague_contact", on: Contact, priority: 120, weight: 0.25,
  when: All([HasEffect("plagued"), TagOf(Other, "mammal"), Not(TagOf(Other, "undead")),
             Not(ResistOf(Other, "poison", >= 50)), Not(HasTag(Other, "immune_plague"))]),
  then: [ApplyEffectTo(Other, "plagued", 1.0, 600), Log("rule", "disease.contagion")],
  tags: ["disease", "spread"], source: Derived("tpl_contagion"))           // 依据：Goblin Camp StatusEffect `contagionChance/applicableResistance`（StatusEffect.cpp:35-36,270）；CDDA 用 `special_attacks` 传播；DwarfCorp `DiseaseToSpread: "Rabies"`（Bat.json）

// R-12 疾病火攻：燃烧状态在密集人群中以概率扩散（火的传播）
RuleDef(id: "r_fire_spread", on: Tick(every: 4), priority: 60, weight: 0.08,
  when: All([HasEffect("burning"), Any([Biome("pine"), Biome("grove"), Biome("rainforest"), Tag("flammable")]),
             Weather("dry"), Not(Weather("rain"))]),
  then: [PickNeighbor(1, 4, ApplyEffect("burning", 1.0, 30), require: Any([Tag("plant_like"), HasEffect("wet") == false]))],
  tags: ["fire", "spread"], source: Handwritten)                           // 依据：草案 04 §4 火蔓延；Goblin Camp Fire.cpp:84-88 风向；04 章 `wind_down=3.0` 等参数

// R-13 驯化：喂食+低恐惧+幼体 → 成为宠物
RuleDef(id: "r_tame_feed", on: Event("fed_by"), priority: 80, weight: 1.0,
  when: All([Tag("domesticable"), Any([Tag("young"), Dist(Other, < 2)]), Not(HasEffect("feared"))]),
  then: [If(Chance(0.15), Chain([SetFlag("tamed_by_player"), AddTrait("pet"), ClearIntent])),
         PushIntent("approach", Other, 40)],
  tags: ["tame", "social"], source: Handwritten)                           // 依据：草案 05 关系表 `FearIfArmed`；DwarfCorp `LikedResources`；Goblin Camp `friendly` tag/`friends`

// R-14 共生：清洁鱼为鲨鱼清除寄生虫，鲨鱼不攻击它
RuleDef(id: "r_cleaner_symbiosis", on: Contact, priority: 150, weight: 1.0,
  when: All([Tag("cleaner_fish"), TagOf(Other, "predator"), Not(HungerOf(Other, > 0.9))]),
  then: [RemoveEffectFrom(Other, "parasites"), Heal(Other, "hp", 5), SetFlag("protected_by", Other)],
  tags: ["symbiosis"], source: Handwritten)                                // 依据：草案 05 关系表仅有 Fear/Hunt/Pack/Raid，缺共生/寄生 → 本体系新增（见 §4.1）

// R-15 寄生：寄生虫附着宿主，按 tick 吸血并降低体力
RuleDef(id: "r_parasite_attach", on: Contact, priority: 100, weight: 0.4,
  when: All([Tag("parasite"), TagOf(Other, "host"), Not(HasEffectOf(Other, "parasitized"))]),
  then: [ApplyEffectTo(Other, "parasitized", 1.0, 3600), SetFlag("attached_to", Other),
         ChangeSize(0.6), DisableIntent],
  tags: ["parasite"], source: Handwritten)                                 // 依据：与 R-14 成对；疾病/寄生的可逆（on_expire 移除）

// R-16 亡灵转化：被亡灵击杀的哺乳动物按概率变为僵尸
RuleDef(id: "r_undead_rise", on: Event("killed_by_tag:undead"), priority: 70, weight: 0.25,
  when: All([Tag("mammal"), Not(Tag("holy")), Not(Weather("sunny"))]),
  then: [SpawnCorpseVariant("zombie_of", Self), ApplyEffect("rot", 1.0, 300)],
  tags: ["undead", "transform"], source: Handwritten)                      // 依据：CDDA `zombify_into`/`fungalize_into`/`burn_into` 字段（monster JSON）；Goblin Camp `Undead` 阵营

// R-17 吸血鬼怕阳光：白天且露天 → 持续灼烧，离开阴凉停止
RuleDef(id: "r_vampire_sunburn", on: Tick(every: 20), priority: 85, weight: 1.0,
  when: All([Tag("vampire"), Day, Not(InShade), Weather("clear")]),
  then: [Damage("holy", 4), ApplyEffect("weakened", 0.5, 40), PushIntent("seek_shade", None, 30)],
  tags: ["undead", "weather"], source: Handwritten)                        // 依据：Goblin Camp `feral vampire`；KeeperRL `VAMPIRE`；草案 05 天气修正

// R-18 龙息点燃：火焰吐息命中可燃地块，点燃并蔓延
RuleDef(id: "r_dragon_breath_ignite", on: Event("ability:fire_breath"), priority: 100, weight: 0.8,
  when: All([Tag("dragon"), Any([Biome("pine"), Biome("grove"), TagOf(Other, "flammable")])]),
  then: [Ignite(Other, 0.8), Spread("fire", 3, 0.4), Log("rule", "myth.fire_breath")],
  tags: ["mythic", "fire"], source: Handwritten)                           // 依据：KeeperRL RED_DRAGON `spells: fire breath`（creatures.txt:1330）；草案 04 火模型

// R-19 海怪翻船：船进入 24 格且深度足够 → 浮现；靠近 1.5 格掷骰翻船
RuleDef(id: "r_kraken_surface", on: Tick(every: 10), priority: 130, weight: 1.0,
  when: All([Tag("kraken"), Depth(>= 8), CanSenseTarget("vessel"), Dist(Target, <= 24)]),
  then: [SetState("surface"), Emit("kraken_surfaced"), PushIntent("strike_vessel", Target, 600)],
  tags: ["mythic", "naval"], source: Handwritten)                          // 依据：草案 05 §6.3 海怪状态表；"空港不产生虚假损失"测试

// R-20 风元素/飞行天气修正：暴风天飞行速度 ×0.6、转向减半
RuleDef(id: "r_flight_storm_penalty", on: Tick(every: 20), priority: 40, weight: 1.0,
  when: All([Tag("flying"), Weather("storm")]),
  then: [MultiplySpeed(0.6), ApplyEffect("buffeted", 0.3, 40)],
  tags: ["weather", "movement"], source: Handwritten)                     // 依据：Goblin Camp wind 影响弹道（Fire.cpp）；草案 05 §5.4 层速度

// R-21 迁徙：季节切换且群规模 ≥ N → 向目标群系迁移
RuleDef(id: "r_migrate_season", on: Event("season_changed"), priority: 55, weight: 0.9,
  when: All([Tag("migratory"), Season(Any: [Autumn, Spring]), PackSize(>= 4), InBiome("tundra")]),
  then: [SetGoal("migrate", Biome("taiga")), PushIntent("migrate", None, 2400), ApplyEffect("travel_worn", 0.2, 300)],
  tags: ["migration"], source: Handwritten)                                // 依据：草案 04 §8.2 迁徙；草案 05 §6.7 `roc` 迁徙；SongsOfFOSS 季节农业/迁徙

// R-22 领地驱逐：非同类进入领地且非捕食关系 → 威吓
RuleDef(id: "r_territorial_display", on: Enter("territory"), priority: 75, weight: 0.7,
  when: All([Tag("territorial"), Not(SameSpecies(Other)), Not(TagOf(Other, "pack_mate")),
             Not(TagOf(Other, "predator"))]),
  then: [Emit("threat_display"), ApplyEffectTo(Other, "intimidated", 0.6, 60), PushIntent("patrol", None, 80)],
  tags: ["social", "territory"], source: Handwritten)                      // 依据：Goblin Camp factions 的 `aggressive`/`friends`；WB `kingdom.wild`

// R-23 元素反应：火 + 水 → 蒸汽（体积膨胀、熄灭火焰、生成云）
RuleDef(id: "r_elem_fire_water", on: Contact, priority: 500, weight: 1.0,
  when: All([Tag("fire"), HasTag(Other, "water")]),
  then: [Extinguish(Self), ApplyEffect("scalded", 0.8, 30), Spawn("steam_cloud", 4, 1)],
  tags: ["element", "reaction"], source: Handwritten)                      // 依据：Powder Toy/Sandspiel 元素表与反应；SS14 `ReactionPrototype`（Reactants→Products→Effects）

// R-24 文化/恐惧传播：目睹神话生物/灾难者把恐惧写入邻居与口碑（消息扩散）
RuleDef(id: "r_rumor_fear_spread", on: Event("witnessed:mythic"), priority: 65, weight: 0.5,
  when: All([Tag("sapient"), Distance(Other, <= 8), Not(HasEffect("terrified_myth"))]),
  then: [ApplyEffect("terrified_myth", 1.0, 600), GiveBelief(Other, Self, 600),
         ForEach(Allies(6), GiveBelief(Other, Self, 300, confidence: 0.6))],
  tags: ["culture", "fear", "spread"], source: Handwritten)                // 依据：草案 05 §2.3 转告与置信度衰减；Neighborly 事件影响关系（-70/-90）与观察者传播（reports/28-cultivation-world-sim SUMMARY 精华 4）
```

**24 条规则覆盖**：捕食(01/02/03)、移动群聚(04)、防御(05)、恐惧(06/07)、战斗克制(08/09/10/17)、疾病传播(11/12/16/24)、驯化(13)、共生/寄生(14/15)、神话(07/18/19)、天气/地形(10/12/17/20/21)、领地(22)、元素反应(09/23)、文化传播(24)。全部为**闭合变体组合**，不含任意脚本。

### 3.5 “数万条”如何从 24 条变成 20,000–50,000 条

```text
顶层手写规则（含模板）：        ≈   800 – 1,200 条（20 章主体）
标签对展开（模板实例化）：      ≈ 6,000 – 12,000 条
  · 例：predation 模板 × (carnivore 标签 ~45 × prey 标签 ~110 × 2 变体) → 约 9,900 条
  · 例：fear 模板 × (prey 标签 ~120 × threat 标签 ~30) → 约 3,600 条
状态效果 × 抗性/免疫实例化：    ≈ 3,000 – 6,000 条（60 buff × 60 物种×抗性通道）
地形/天气修正（map cells ↔ tag）：≈ 2,000 – 5,000 条（26 生境 × 40 tag × 2 天气/季节覆盖）
元素反应（12 元素 × 12 × 条件）：≈ 1,000 – 2,000 条
疾病/寄生传播（30 病 × 易感物种）：≈ 700 – 1,500 条
掉落/采集/狩猎表：              ≈ 600 – 1,000 条
神话/技能/能力（80 ability × ~3 条件/效果）：≈ 500 – 1,200 条
变体/成长阶段补丁实例化：       ≈ 1,500 – 3,000 条
─────────────────────────────────────────────
合计（编译后可求值规则）：       ≈ 16,000 – 33,000 条（含子句展开后约 40,000–60,000）
```

`[设计估算]` 上述数字以“编译后每条规则 = 一个 `(trigger, subject_cond, effect)` 闭合条目”计；**不是手写量**。手写量控制在 1,000 条左右、由 20 章分 5 个文件维护（`rules/predation.ron`、`rules/combat.ron`、`rules/elements.ron`、`rules/social.ron`、`rules/myth.ron`）。**关键架构决定**：`Derived` 规则在编译期展开成扁平的 `CompiledRule` 数组，运行时不解析模板（否则每 tick 有字符串/枚举分发成本）；保留 `source` 以便 `rule_id` 回溯源模板。`[建议]`

### 3.6 规则装载、校验与确定性

- **静态校验**（加载期）：`id` 唯一；`on` 的 `Event("x")` 必须在事件注册表里；`when`/`then` 里引用的 `effect id`、`trait id`、`biome id`、`item id`、`loc key` 必须存在；`weight ∈ [0,4096]`、`priority ∈ [-1000,1000]`、`cooldown ∈ [0,65535]`；`Derived` 的模板必须存在；规则内禁止 `Not(Not(...))` 与恒真/恒假（`True`/`False` 只在测试模板里）。
- **确定性**：规则求值不依赖 `HashMap` 迭代顺序；所有随机用 `stream(seed, SystemId::Rule, subject, tick, salt)`（草案 02 §5.1）；效果提交走草案 05 的裁决四元组 `(tick, phase, priority, id)`。
- **热重载**：只影响新世界或显式“应用”操作（草案 02 §7）；世界记录 `data_hash`，不一致提示（草案 02 §7 末条）。
- **与 05 草案的关系**：草案 05 的 `Relations` 表 + `When` 枚举 + 8 个 `IntentKind` 是本文 DSL 的**真子集**（R-01/02/03 即可由它表达）；升级路径见 §8 CR-02/CR-07：把 `When` 扩展为通用 `Condition`，把 `(from,to,kind,when,range,weight)` 保留为 `ReactionTable` 的稀疏行，语义不变、数据向后兼容。

---

## 4. 交互矩阵设计

### 4.1 六类交互语义（关系种类表）

| 交互类 | 方向 | 语义/关键字段 | 数据载体 | 存储键 | 代表规则 |
|---|---|---|---|---|---|
| **捕食 / 被捕食** | 有向（A→B 吃；B 的反向由推导得出） | `Hunt`: `range`, `when(Hunger, PackAtLeast…)`, `weight`, `tier` | `ReactionTable` 稀疏行 + 由 `diet`/`prey_of` 自动推导 | `(src_tag, dst_tag, Hunt)` 与 `(species_A, species_B)` 两级 | R-01/02/03 |
| **共生 / 寄生** | 有向（受益方→宿主/寄主）；可对称化为 Commensal | `Symbiosis { benefit_a, benefit_b, break_cond }`；`Parasite { drain_rate, attach_slot, cure }` | `ReactionTable` 新 `kind`（草案 05 关系表目前只有 Fear/Hunt/Pack/Raid/FearIfArmed/Scavenge，**缺这两类**） | `(src_tag, dst_tag, Symbiosis/Parasite)` | R-14/15 |
| **恐惧 / 驯化** | 有向（A 怕 B；A 被 B 驯化） | `Fear { range, weight, when }`；`Domesticate { item, chance, age, becomes_tag }` | `ReactionTable` + `CreatureDef.tame` | 与上同 | R-06/07/13/22 |
| **传播（疾病/火/文化）** | 无源向，按“携带者 → 易感/可燃/可闻”扩散；有 `rate, radius, decay, immunity` | `SpreadDef { channel: Disease|Fire|Culture|Rumor, rate, radius, passive_decay, require, block_by }` + `StatusEffect.contagion` | `rules/spread.ron`；运行期用“活跃源集合”事件驱动 | 按 `channel × tag` 建向量表；火/疾病走网格活跃集 | R-11/12/16/18/24 |
| **战斗克制** | 有向（攻击方伤害类型 → 受击方抗性通道） | `damage_type`（20 种）× `armor`（8 通道）矩阵；`immune_flags`；克制倍率 | `CreatureDef.armor` + `damage_types.ron` + 规则 `ScaleDamage` | 每个 `CreatureDef` 内置一个 `[i16; 8]` 数组（热数据） | R-08/09/10/17 |
| **元素反应** | 对称（接触的两种元素/状态） | `Reaction { a_tag, b_tag, result: Effect[], requires: (temp, wet, …) }` | `data/element_reactions.ron` | `(elem_a, elem_b)` 规范序哈希表 + 编译为位图 | R-09/23 |

> 草案 05 §4.2 的对称性校验继续适用并扩展：`Hunt(A→B)` 必须 ⇔ `diet[A]` 含 `Prey(B)`；`Fear(A→B)` 不要求反向；`Pack` 双向；新增 `Symbiosis` 需双向条目；`Parasite` 单向；`Domesticate(A→B)` 要求 B 有 `tame` 字段。`[建议]`

### 4.2 稀疏存储：不要 N×N 稠密矩阵

300 个物种两两成对 = 44,850 个无序对；若每对每种关系存一条 16 字节记录则 ~4.5 MB（4 种关系 ~18 MB）——不算大但也不小，而且**绝大多数对为空**（不同栖息地的物种永不交互）。`[归纳]` 采用三层稀疏：

1. **物种级稀疏行**：`BTreeMap<(SpeciesId, SpeciesId), SmallVec<[RelRow; 2]>>`（与草案 05 §4.3 一致）；每行 `RelRow { kind: RelKind, range: u16, weight: Q12, when: CondId, rule: RuleId }`，约 12–16 字节。运行期只读，启动时冻结为排序 `Vec` 以便二分。
2. **标签级规则**：真正驱动“数万规则”的是 `(subject_tag, target_tag)` 索引，而非物种对。例：“所有 `carnivore` 追所有 `prey`（若在 9 格内）”。这类规则按三元组 `(on_type, a_tag, b_tag)` 进倒排。
3. **原型级预编译表**（SS14 式）：同一组件的实体组合共享一份处理器列表。本体系：同一 `(CreatureDef, 目标 tag 集合)` 共享候选规则列表，按 `def_id` 缓存（见 §4.4）。

**位集压缩** `[建议]`：把最热的 ≤ 64 个 `Tag` 映射为 `u64` 位；每个 `CreatureDef` 预计算 `tag_bits: u64`；每条规则预计算 `need_subject: u64`、`need_target: u64`。过滤一步 `(e.tag_bits & r.need_subject) == r.need_subject && (t.tag_bits & r.need_target) == r.need_target`，2–3 个 CPU 周期，无分支预测失败（组合循环前若 `r.need_subject == 0` 则短路为“全匹配”）。超过 64 个标签时退化到 128 位（`u128`）或二级索引；20 章需把热标签冻结为枚举并文档化（`[推断]` 约 40–60 个够用）。

### 4.3 推导与显式分离（避免“写 44,850 条关系”）

- **自动推导**（零手工）：`diet`/`prey_of` → `Hunt/Fear` 基线；`habitat` 交集 → 潜在交互候选（可用于图鉴“天敌”与“同域物种”）；`social.group` → `Pack` 双向；`myth_tier` → 默认 `Fear` 半径；`thermo` → 极端温度削减。
- **显式覆盖**：`relations` 字段只写“例外与加强”（例如 `dragon → sheep` 的 `Hunt` 带 `Altitude(0,60)`；`sheep → dragon` 的 `Fear` 只在 `Seen && Altitude(0,40)`）；与草案 05 §4.1 示例一致。
- **校验**：推导与显式必须一致（`Hunt(A→B)` 存在而 `diet[A]` 无 `Prey(B)` → `panic!`，草案 05 §4.2）；推导出的规则可被显式规则以同 `(a,b,kind)` 覆盖（显式优先，写进 `source: Handwritten`），用于调参与剧情特例。

### 4.4 查询索引与事件总线（支撑数万规则的高性能求值）

**四个索引 `[建议]`**：

| 索引 | 键 | 值 | 构建时机 | 查询 | 证据来源 |
|---|---|---|---|---|---|
| `ev_index` | `EventKind`（`damaged / sense / contact / enter / die / season_changed / state_enter…`，≤ 64） | `Vec<RuleId>`（按 priority 降序） | 启动/热重载 | 事件到来 → O(1) 取规则列表 | SS14 `EntityEventBus` 按“组件组合（archetype）”缓存有序处理器数组（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533,562`）；KeeperRL 同步事件总线（`07-keeperrl:reports/07-keeperrl/ESSENCE.md` 精华 11） |
| `tag_index` | `(side ∈ {Subject,Target}, Tag)` | `Vec<RuleId>` | 启动 | 预过滤/构建“规则所关心的标签全集”（每物种的 `watch_tags`） | 本文；CDDA `monster_flags.json` 的 flag 枚举思想 |
| `pair_cache` | `(def_id, target_tag_bits)` | `&'static [RuleId]`（或偏移+长度） | 懒加载，首次遇到时构建，之后只读 | 每实体缓存候选列表；同一物种共享 | SS14 原型分发表（同上）；CDDA `string_id` `_cid/_version` 零哈希查找（`18-cataclysm-dda:src/generic_factory.h:167-182`） |
| `spatial` | 均匀网格 `8×8` 桶（或 04 章的空间桶） | 实体/代理句柄 | 每 tick 增量维护 | `Nearest(tag, r)`、`AllIn(r)` 只扫覆盖桶，**禁止全量扫描** | 草案 04 §7.3 空间桶；Goblin Camp 每 tick 线性遍历堆积区是反例（`09-goblin-camp:reports/09-goblin-camp/SUMMARY.md` 避坑 3）；WorldBox 无二级索引的线性 `query_actors` 反例（`32-worldbox-mcp:reports/32-worldbox-mcp/REPORT.md:305`） |

**事件总线（事件驱动 vs 轮询）**：

```rust
// 伪代码：事件驱动的单条规则求值（每条规则一次 O(规则条件数)）
fn dispatch(ev: &Event, world: &World, out: &mut EffectQueue) {
    for &rid in ev_index.get(ev.kind) {            // 已按 priority 降序、rule_id 升序冻结
        let r = &rules[rid];
        if !r.need_subject.matches(ev.subject_tags()) { continue; }        // 1 次位与
        if let Some(t) = ev.target() {
            if !r.need_target.matches(t.tags()) { continue; }             // 1 次位与
        }
        if r.on_cooldown(ev.subject, ev.target, world.tick) { continue; } // 环形表 O(1)
        if !eval_cond(r.when, ev, world) { continue; }                    // 条件树短路
        if r.weight < 4096 && rng_roll(r.id, ev, world.tick) > r.weight { continue; }
        push_effects(r.then, ev, out);                                    // 只入队，不写世界
        set_cooldown(r.id, ev.subject, ev.target, r.cooldown);
    }
}
```

- **为什么事件驱动**：绝大多数规则只关心“某类事件发生时”；典型实体每 tick 只产生 0–2 个事件。以 1024² 世界 2,500 个 LOD2+ 实体计，事件数约 300–800/tick；每条事件平均命中候选规则 5–20 条 → 约 4k–16k 次规则求值/tick（§7 给出 ms 估算）。若改为每实体每 tick 扫全部规则（`2,500 × 20,000 = 5×10^7` 次），差 3–4 个数量级。
- **周期规则**：`on: Tick(every: N)` 不进 `ev_index`，按 rim-rs 的 `hash_offset(id)` 错峰：`(tick + hash_offset(subject_id)) % N == 0` 才触发（`06-rim-rs:crates/rimworld_sim/src/hash.rs:8-39`；同理 SS14 大气/爆炸/寻路的时间片状态机，`14-space-station-14:reports/14-space-station-14/SUMMARY.md` 精华 4）。这样把 O(N_entities) 摊到 N 个 tick 上。
- **状态进入/离开**：`on: StateEnter("low_fly")` 由 FSM 的状态切换时产生一次事件，不每 tick 轮询（草案 05 神话状态机的事件写 `Event::Myth`，天然衔接）。
- **防重入**：效果先写 `EffectQueue`，在串行的 commit 阶段按 `(priority DESC, rule_id ASC, subject_id ASC, target_id ASC)` 应用；同 tick 内一条规则对同一 `(subject, target)` 最多生效一次（`Once` 集合）。借鉴 SS14 的“事件处理器可在分发中安全增删组件”的教训：分布式求值不直接改结构（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs`）。
- **传播类（疾病/火/文化）**：不用每格扫描，用“活跃源集合”+ 每 tick 从集合抽样/扩散：疾病 = 感染个体（LOD2）或区域感染计数（LOD0）+ 接触事件；火 = 火的 `CellSet` 活跃集（Ashfolk `CellSet` 思路，`01-ashfolk:reports/01-ashfolk/SUMMARY.md` 精华 2；草案 04 §4.3 火蔓延）；文化/谣言 = 事件 + `GiveBelief` 一跳邻居（Neighborly 的 EventConsiderations 思路）`[建议]`。

### 4.5 传播模型（疾病 / 火 / 文化）的字段草案

```ron
SpreadDef(
  id: "plague_contact",
  channel: Disease,                     // Disease | Fire | Culture | Rumor
  carriers: [HasEffect("plagued")],     // 源条件
  susceptibles: [Tag("mammal"), Not(HasTag("immune_plague"))],
  process: Contact,                     // Contact | Air(radius) | Water | Soil | Event
  radius: 1, rate_per_tick: 0.0025,     // Q12 定点
  triggers: [Attack("bite"), Contact, Event("cough")],   // 仅在事件时掷骰，不每 tick
  resist_channel: "poison", resist_reduces: true,
  on_infect: [ApplyEffect("plagued", 1.0, 600), Log("rule", "disease.infect")],
  on_recover: [AddTrait("immune_plague")],
  max_infected: 400,                   // 预算上限，防“瘟疫团灭”失控
)
```

- **火**：`fuel`（群系/植被）、`wind`（草案 04 `wind_down/side/up` 三向概率 + Goblin Camp 用全局风向偏移）、`wet/rain` 熄灭、`heat_nb/dry_nb` 邻域——与草案 04 §4 完全一致，新规则只负责“点燃/熄灭”事件挂钩（`Ignite/Extinguish`）。
- **文化/恐惧**：不是物理扩散，而是 `Belief`/消息一跳转告（草案 05 §2.3 置信度 100/70/60×0.6、根事件 TTL 火 400 龙 200 海怪 200 入侵 600 谣言 1200），由 `Permissions-wise` 的 `GiveBelief` 效果写入；与 22 章“宏观历史”共用事件流。

### 4.6 与草案 05 的衔接和增量改动

| 草案 05 现状 | 本文的建议 | 兼容性 |
|---|---|---|
| `Relations([ (from, to, kind, when, range, weight) ])` 枚举 `Hunt/Fear/FearIfArmed/Pack/Raid/Scavenge` | 保留为 `ReactionTable` 风格；新增 `Symbiosis/Parasite/Domesticate/Rumor`；允许 `from`/`to` 用 `tag:` 前缀（如 `tag:carnivore`） | 现有 6 种 `kind` 与字段不变，`when` 枚举扩为 `Condition` 表达式；旧文件无需改 |
| `When` 9 个变体 + `Not/All/Any` | 升级为 §3.2 的 `Condition` 变体集合（至少补 `Dist/CanContact/HealthPct/Age/InBiome/InWater/Weather/Season/Biome/Exists/First`） | `When` 的 9 个变体作为子集保留，反序列化兼容 |
| `BTreeMap<(SpeciesId, SpeciesId), RelEntry>` | 保留（物种级稀疏行），另加 `tag_index`/`ev_index` 两级倒排 | 纯新增 |
| 6 个神话状态机写在正文 | 抽为 `StateTableDef` RON（`states: [{id, on: Trigger, when, next, altitude, effects}]`），正文只留 1 个示例 | 状态表执行语义（进入条件、副作用、`Event::Myth`）完全一致 |

---

## 5. 参考项目证据总表

> 每条设计决策标注来源与锚点；“采纳/不用”列说明我们是否照搬或只取思想。

| # | 设计决策 | 来自项目 | 证据锚点（`project_id:路径:行号`） | 采纳 / 边界 |
|---:|---|---|---|---|
| E-01 | `Def…End` 宏 + `inherit`/`append` 文本 DSL，配置与二进制存档共用 `serialize()` | KeeperRL | `07-keeperrl:data_free/game_config/creatures.txt:50-88`（`Def AdventurerEquipment` 与 `ADVENTURER_MAGE inherit "KEEPER_MAGE"` + `append`）；`07-keeperrl:pretty_archive.cpp:378-436` | 采纳 `inherit`/`append` 语义；不照搬 C++ 宏展开 O(n²) 与无热重载 |
| E-02 | 文本配置带 `KeyVerifier` 延迟键校验 + 目录叠加 mod + 启动期交叉引用检查 | KeeperRL | `07-keeperrl:content_factory.cpp:329-492`；`07-keeperrl:reports/07-keeperrl/SUMMARY.md` 精华 4 | 采纳“键校验 + 加载后交叉校验”；错误信息带 `file:line:column` |
| E-03 | 80+ `Effect` 变体 + `CreaturePredicate` 变体组合子（`Chain/Chance/Area/Filter/Summon/IncreaseAttr/Lasting`） | KeeperRL | `07-keeperrl:effect_type.h:435-543`；`07-keeperrl:creature_predicate.h:24-120` | 采纳为 `Effect`/`Condition` 闭合变体；警惕 `effect.cpp` 2,999 行 god file——执行器按 `EffectKind` 分派到小模块 |
| E-04 | Buff 的 `startEffect/tickEffect/endEffect` 三段 + `combatConsumable/canWishFor/color` 元数据 | KeeperRL | `07-keeperrl:data_free/game_config/buffs.txt:1-12` | 采纳为 `StatusEffectDef`（`on_apply/tick_effect/on_expire` + 元数据） |
| E-05 | 法术 `effect = Name Area 2 Filter Not Enemy Heal{FLESH}`（前缀组合子 + 参数） | KeeperRL | `07-keeperrl:data_free/game_config/spells.txt:28-34` | 采纳组合子顺序书写，等价于本文 `then` 列表的嵌套形式 |
| E-06 | 效用行为栈：每个行为打分 × 权重，降序支配剪枝 | KeeperRL | `07-keeperrl:monster_ai.cpp:1224-1262` | 采纳为 LOD2/LOD3 决策层（草案 05 §3.1 已有）；规则 DSL 只用于事件/交互，不替代效用选目标 |
| E-07 | 阵营触发器概率上界取 max + 低频抽样（无中央导演） | KeeperRL | `07-keeperrl:village_behaviour.cpp:169-256` | 采纳给 §4 的“传播/袭击事件”节奏阀门；不照搬硬编码数值 |
| E-08 | 生物定义含 `body.type = Humanoid LARGE`、`attr`、`permanentEffects`、`aiType`、`spells`、`inventory`、`hatedByEffect` | KeeperRL | `07-keeperrl:data_free/game_config/creatures.txt:5-48`（`KEEPER_MAGE`）、`:1294-1337`（`RED_DRAGON`）、`:316-350`（`UNICORN`） | 采纳字段分组（对应本文 §2.2 的 B/C/E/H/I 组）；`RED_DRAGON` 是 LOD3 字段表的直接参照 |
| E-09 | `abstract` + `copy-from` + `extend/delete/relative/proportional` 五类补丁指令 | CDDA | `18-cataclysm-dda:data/json/monsters/bird.json:3-18`；`18-cataclysm-dda:src/generic_factory.h:245-286,948-1019` | 采纳为定义头 `abstract` + `patch`；`relative/proportional` 对数值区间/伤害尤其好用 |
| E-10 | 单一数据工厂 `generic_factory<T>`：延迟继承解析、`string_id` `_cid/_version` 缓存、`finalize` 后只读 | CDDA | `18-cataclysm-dda:src/generic_factory.h:139-584,167-182,418-429` | 采纳“冻结只读 + 版本失效”思路；`finalize` 后 Mod 热更需整体重建索引 |
| E-11 | 未读字段审计（启动期报告写了但代码不读的字段） | CDDA | `18-cataclysm-dda:reports/18-cataclysm-dda/SUMMARY.md` 精华 3（`src/flexbuffer_json.cpp:249-285`） | 采纳进 `validate()`：`#[serde(deny_unknown_fields)]` + 可选“审计模式” |
| E-12 | `MONSTER` 字段族：`species/categories/flags/special_attacks/upgrades/reproduction/fear_triggers/anger_triggers/harvest/death_drops/armor/vision_day/vision_night/aggression/morale` | CDDA | `18-cataclysm-dda:data/json/monsters/mammal.json:2756`（`mon_wolf`）、`18-cataclysm-dda:data/json/monsters/mammal.json:1027`（`mon_deer`）；本条统计：1,213 个 `MONSTER` 条目、827 个 `copy-from`、551 个带 `special_attacks` | 采纳字段命名与语义（本文 §2.2 的 G/F/B 组多来自此）；不照搬 70+ 平铺字段，按组嵌套 |
| E-13 | 怪物目标行为用 JSON 描述 `behavior { id, strategy: "sequential", conditions:[{predicate, invert_result, argument}], goal }` | CDDA | `18-cataclysm-dda:data/json/monsters/monster_goals.json:1-40` | 采纳 `strategy + conditions + goal` 三件套为 `StateTable` 的候选项；但注意其只有 3 个目标（`SPLIT/ABSORB_ITEMS/EAT_CROP`），执行仍在 `monmove.cpp`——数据化只到“目标选择”一层 |
| E-14 | 状态效果 `effect_type`（`rating: bad`、`flags: ["CANNOT_MOVE"]`、`remove_message`） | CDDA | `18-cataclysm-dda:data/json/effects.json:1-460` | 采纳 `flags/rating/remove_message` 字段；叠层/传播另按本文 `StatusEffectDef` |
| E-15 | `effect_on_condition`：`condition {and/not/math/test_eoc}` + `effect [{if,then}, u_add_effect, u_add_morale, u_message]` | CDDA | `18-cataclysm-dda:data/json/effects_on_condition/addictions_eocs.json:41-90` | 采纳“条件可嵌套 + 效果可 if/else”的表达式写法；不照搬无 schema 的 `math` 字符串 |
| E-16 | `monster_attack` 独立定义（`cooldown/accuracy/range/move_cost/damage_max_instance/condition: test_eoc`） | CDDA | `18-cataclysm-dda:data/json/monster_special_attacks/feral_weapon_attacks.json:10-30` | 采纳 `AttackDef`/`AbilityDef` 独立表 + 冷却 + 条件引用 |
| E-17 | 刷新区权重表 `monstergroup { weight, cost_multiplier, starts: "28 days", ends: "28 days" }` | CDDA | `18-cataclysm-dda:data/json/monstergroups/mammal.json:1-30` | 采纳为 §7.4 群系分布表的 `weight/starts/ends` 字段（季节/时间窗） |
| E-18 | 尸体/掉落用 `item_group`（`prob` + `count` 区间 + 嵌套 `distribution`） | CDDA | `18-cataclysm-dda:data/json/monsterdrops/zombie.json:1-25` | 采纳为 `Drops.rare: [(ItemId, prob, count)]` |
| E-19 | 离屏代理 `horde_entity`（`destination/tracking_intensity/moves/type_id/可选 monster_data`） | CDDA | `18-cataclysm-dda:src/horde_entity.h:18-45` | 采纳为 LOD1 代理字段；注释自述“太多导致内存压力”→ 定长紧凑结构 |
| E-20 | 伤害类型表自带 `immune_flags`（如 `BASH_IMMUNE`）与 `mon_difficulty` | CDDA | `18-cataclysm-dda:data/json/damage_types.json:1-21` | 采纳 `DamageType { id, physical, immune_flags, mon_difficulty }` |
| E-21 | 活动物品按 `processing_speed` 分桶轮转（每回合每桶取 `ceil(size/speed)`） | CDDA | `18-cataclysm-dda:reports/18-cataclysm-dda/APPENDIX.md` 性能节（`src/active_item_cache.h:53-100`） | 采纳为“周期规则分桶”（`Tick(every: N)` 用 N 个桶）而非每 tick 扫全部 |
| E-22 | YAML 原型 `abstract/parent` 多继承 + 组件式实体 + 启动期 `YAMLLinter` 全量校验 | SS14 | `14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:144-157`；`14-space-station-14:Resources/Prototypes/Entities/Mobs/NPCs/carp.yml:1-90`；`14-space-station-14:reports/14-space-station-14/SUMMARY.md` 精华 5 | 采纳“父列表 + 组件化 + linter”；不照搬 YAML（改用 RON） |
| E-23 | 实体效果 `TryApplyEffect`：`MinScale` → `Probability` → `Conditions` → `ApplyEffect` 四段顺序 | SS14 | `14-space-station-14:Content.Shared/EntityEffects/SharedEntityEffectsSystem.cs:113-135`；`EntityEffect.cs:23-45` | 采纳四段顺序与 `MinScale` 缩放（与 `unitReactions` 缩放一致） |
| E-24 | 效果库是 39 个 `*EntityEffectSystem` 的闭合集合 + `EntityCondition` 条件系统 | SS14 | `14-space-station-14:Content.Shared/EntityEffects/Effects/`（39 个文件）；`Content.Shared/EntityConditions/Conditions/` | 采纳“Effect 枚举 + 每类一个执行函数”的工程组织；条件库独立可注册 |
| E-25 | 反应原型 `Reactants/Products/Effects/MaximumTemperature/ConserveEnergy/Catalyst/Quantized` + 双 FrozenDictionary 候选索引 + `MaxReactionIterations=20` | SS14 | `14-space-station-14:Content.Shared/Chemistry/Reaction/ReactionPrototype.cs:24-68`；`14-space-station-14:Resources/Prototypes/Recipes/Reactions/biological.yml:1-30`；`14-space-station-14:reports/14-space-station-14/DEEP_DIVE_content_subsystems.md:342-353` | 采纳“反应按反应物建倒排 + 一轮只执行优先级最高的一个反应 + 迭代上限”；元素反应表可直接套用 |
| E-26 | 试剂 `Metabolisms`（按代谢阶段索引的 `Effects` 数组 + `MetabolismRate` + `Metabolites`） | SS14 | `14-space-station-14:Content.Shared/Chemistry/Reagent/ReagentPrototype.cs:25,173-182` | 采纳为“中毒/药物/食物”在生物体内的代谢表（`StatusEffect` 的 `metabolism` 字段） |
| E-27 | 原型重命名用 `migration.yml` 旧 id → 新 id 映射（`null` 删除） | SS14 | `14-space-station-14:Resources/migration.yml:1-25` | 采纳为内容版本迁移（`CreatureId` 改名/删除表）；存档与 Mod 兼容的底线 |
| E-28 | 定性事件总线：按“组件 × 事件”注册、首次在原型上触发时缓存有序处理器数组 | SS14 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533,562` | 采纳为 `ev_index` + `pair_cache` 的思想来源；在 SoA 上用 `def_id × event` 查表 |
| E-29 | 哈希错峰周期任务：`hash_offset(id)`，`(ticks + offset) % interval == 0` | rim-rs | `06-rim-rs:crates/rimworld_sim/src/hash.rs:8-39` | 直接采纳为 `Tick(every: N)` 的触发条件与生物思考错峰 |
| E-30 | 视野/缩放 LOD：`ZoomRange::{Closest,Close,Middle,Far,Furthest}` 决定逻辑更新率（视野内 1–5 tick，视野外 15 tick） | rim-rs | `06-rim-rs:crates/rimworld_sim/src/camera.rs:30-42`；`06-rim-rs:reports/06-rim-rs/SUMMARY.md` 精华 2 | 采纳 5 档 → 本文 LOD 升降的“关注度”判据之一 |
| E-31 | XML 继承合并语义：`Name/ParentName/Abstract` 不继承；`Inherit="False"` 替换；`<li>` 追加；子元素按名递归合并 | rim-rs | `06-rim-rs:crates/rimworld_defs/src/inherit.rs:1-17,39-131` | 采纳为本文 §2.1 的合并语义第 1–2 条（用 RON `patch` 显式表达） |
| E-32 | `ThinkTree` 解释器（`Priority/Tagger/Subtree/SubtreesByTag/PrioritySorter/Conditional/ChancePerHour/JobGiver`）+ 按字符串 class 求值 | rim-rs | `06-rim-rs:crates/rimworld_sim/src/think.rs:222-575` | 不采用 ThinkTree 作为怪物主架构（LOD2 用 05 的效用+FSM）；采纳 `SubtreesByTag` 的“标签插入”思想用于规则模板 |
| E-33 | JSON 分类：`World/Races/*.json`（`EatsPlants/EatsMeat/NaturalEnemies/IsIntelligent/BecomeWhenEvil`）、`World/Classes/*.json`（`Weapons[DamageAmount/Range/DiseaseToSpread/Mode/RechargeRate]`、`Levels[BaseStats/XP]`）、`World/Biomes/*.json`（`Fauna[Name/SpawnProbability/MaxPopulation]`） | DwarfCorp | `08-dwarfcorp:DwarfCorpContent/World/Races/Herbivore.json:1-19`；`08-dwarfcorp:DwarfCorpContent/World/Races/Carnivore.json:1-16`；`08-dwarfcorp:DwarfCorpContent/World/Classes/Bat.json:1-58`；`08-dwarfcorp:DwarfCorpContent/World/Biomes/Boreal Forest.json:49-88` | 采纳 `Races`（食性/天敌/智慧）与 `Biomes.Fauna`（刷新概率/上限）为 §7.4 表结构；`Classes` 的武器级字段（含 `DiseaseToSpread`）并入 `AttackDef` |
| E-34 | 实体实例 JSON：`Race/Size/IsFlammable/SenseRange "20 5 20"/CanSleep/CanEat/Tags` | DwarfCorp | `08-dwarfcorp:DwarfCorpContent/Entities/Skeleton/skeleton.json:1-27` | 采纳 `SenseRange` 三轴（x/y/z）为视觉/听觉/嗅觉范围；“实体实例 = 物种定义 + 实例覆盖” |
| E-35 | 难度预算事件导演：`CurrentDifficulty/TargetDifficulty/DifficultyDecayPerHour=0.5/MaxForecast/MinSpacingHours/MaxSpacingHours` + 加权抽签 | DwarfCorp | `08-dwarfcorp:DwarfCorp/World/Events/Scheduler.cs:10-148` | 采纳给 §6.5 怪物刷新/入侵事件预算（与 22 章共享） |
| E-36 | `.dat` 文本定义 `npc_type`：`tags/AI/stats{speed,health,dodge,size,strength}/resistances{physical,magic,poison,bleeding}/attack{type,damage:"1d10+5",cooldown,statusEffects,effectChances}/spawnAsGroup/death/faction` | Goblin Camp | `09-goblin-camp:Library/gcamp_core/creatures.dat:1-130`（46 个 `npc_type`）；`:59-95`（troll） | 采纳骰子伤害串、`effectChances`、`spawnAsGroup`；4 个 AI 类（`HostileAnimal/HungryAnimal/PeacefulAnimal/PlayerNPC`）过于粗糙，不照搬 |
| E-37 | `faction_type` 目标机：`goals=["steal","steal","steal"] goalSpecifiers=["weapon","metal","food"]` + `activeTime` + `friends` + `aggressive/coward` | Goblin Camp | `09-goblin-camp:Library/gcamp_core/factions.dat:1-98`（`:44` Kobolds） | 采纳为 `FactionDef`（§2.2 G 组 `faction_goals`）；与 08 章阵营系统对接 |
| E-38 | 状态效果表 `cooldown/statChanges[]/resistanceChanges[]/damage/contagionChance/applicableResistance` | Goblin Camp | `09-goblin-camp:Source/Mechanism/StatusEffect.cpp:28-310`（`:35-36,64,270`） | 采纳 `contagionChance`/`applicableResistance` 两字段进 `StatusEffectDef`（疾病传播的原始证据） |
| E-39 | 火/烟受全局风向偏移（`GetWindDirection()` 8 向 + 随机偏移） | Goblin Camp | `09-goblin-camp:Source/Mechanism/Fire.cpp:84-88,120-124` | 采纳“风修正”为 `WeatherMod` 的一行，数值改用草案 04 `wind_down/side/up` |
| E-40 | 三要素内容定义 `ContentDefinition { definition_id, variants, extends, is_template, tags }` + 定义编译器（继承合并、`父ID.变体名`、标签并集） | Neighborly | `27-neighborly:src/neighborly/defs/base_types.py:35-47`；`27-neighborly:src/neighborly/defs/definition_compiler.py:26-118` | 直接采纳为定义头与变体命名约定 |
| E-41 | 特质 = 效果束 + 前置条件 + 冲突 + 遗传率：`effects[{type:"StatBuff"|"AddSocialRule"…, preconditions, probability}]`，`apply/remove` 可逆 | Neighborly | `27-neighborly:src/neighborly/plugins/data/traits.json`（51 条，如 `gullible`）；`effects/effects.py:27-249`；`preconditions/defaults.py:15-154` | 采纳为 `TraitDef` 与 §3.3 的 `AddTrait` 可逆语义；`conflicts_with` 进校验 |
| E-42 | 概率考虑式事件：`get_probability` 算术平均 + 零否决（`>0` 累加、`==0` 清零、`<0` 忽略），阈值 0.5 后加权抽签；外部 `EventConsiderations` 可追加 | Neighborly | `27-neighborly:src/neighborly/life_event.py:288-318`；`27-neighborly:src/neighborly/systems.py:782-835` | 采纳“零否决 + 均值 + 阈值”给 §4.6 文化/突发事件；**必须补冷却/互斥**（Neighborly 的已知缺陷：高频离婚/多角关系） |
| E-43 | 物种定义四年龄段 + 寿命：`adolescent_age/young_adult_age/adult_age/senior_age/lifespan/can_physically_age` | Neighborly | `27-neighborly:src/neighborly/defs/defaults.py:111-141`；`plugins/data/traits.json`（`human`） | 采纳为 `stages` 的分段（可映射到 4 段） |
| E-44 | `ANIMALS` 表：`abundance/bodyRadius/breeding{litterSize,perDay,season}/favoriteBiomes/edgeBiomes/fleeDistance/food/health/herdSizeRange/hitChance/huntingPartySize/isSmallGame/lifespanDays/maximumHerdSize/pastureRange/restingActivity/runSpeed/seeksHighGround/walkSpeed` | Ashfolk | `01-ashfolk:src/content/animals.ts:19-152` | 采纳全部字段语义（补进 §2.2 的 D/E/C 组）；`edgeBiomes` 可作变体维度 |
| E-45 | `FaunaSystem` 群心 steering（每 25–65 s 换目标）、`#breed`（春季、上限 `maximumHerdSize`）、`#disperse`（每天 0.8 概率拆 2 只另立群） | Ashfolk | `01-ashfolk:src/simulation/fauna/fauna.ts:154,536,799-824` | 采纳为 LOD1 群代理的行为模板（与本文 §1.2 的“群级 FSM”对应） |
| E-46 | 内容表用 `zod` 参数元数据（`label/description/default/min/max/step/unit`）驱动 UI | Ashfolk | `01-ashfolk:src/content/powers.ts:1-80` | 采纳“字段即 UI 元数据”，让 20 章图鉴/调参面板自动生成 |
| E-47 | 8 类觅食资源与 NPP：`fruit/seeds/shell/fish/game/fungi/wood`；`game = 0.125 × (primary_production + wood)`；`foraging_efficiency` 超载体折算 | SongsOfFOSS | `04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:65-155` | 采纳为 04 章承载量细化（可选升级项）；8 类资源对齐 `FoodSource` 枚举 |
| E-48 | 42 个群系按 `biomes_load_order` 第一匹配 | SongsOfFOSS | `04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-472` | 采纳“有序规则表第一匹配”思想；我们的 `biome.ron` 已用 `priority` 排序（草案 03 §4.10） |
| E-49 | 群系生长用 FlatQueue Dijkstra + 边际成本 + 预算（`maxExpansionCost = cells × 0.6 × growthRate`） | Fantasy Map Generator | `25-fantasy-map-generator:src/model/society/cultures-generator.ts:1870-1878`；`src/utils/flat-queue.ts:2` | 采纳为“文化/宗教/恐惧”传播的预算化扩散内核（给 22 章与 §4.5 文化传播） |
| E-50 | 化合物（15）+ 代谢过程（29，`Inputs/Outputs` 如 `respiration: oxygen 1 + glucose 0.1 → atp 70 + carbondioxide 1`）+ 6 膜（`PhysicalResistance/ToxinResistance`）+ 32 细胞器（`FeatureTags/Unlocks`） | Thrive | `23-thrive:simulation_parameters/microbe_stage/compounds.json`；`bio_processes.json`；`membranes.json`；`organelles.json` | 采纳“输入→输出”代谢表为 `MetabolismDef`（进食/消化/毒物），抗性矩阵取自 `membranes` |
| E-51 | Miche 生态位树 + 选择压力 + 能量份额：`newPop = energy / (静止 + 运动×活动度)` | Thrive | `23-thrive:src/auto-evo/Miche.cs:213-309`；`23-thrive:src/auto-evo/simulation/MichePopulation.cs:289-447` | 采纳为 LOD0 生态能量流（04 章承载量的升级路径）；不照搬硬编码 `AutoEvoGlobalCache` |
| E-52 | 每格每体型一个动物存量 `n∈0..1`（32 种动物只要 RON+PNG+文案）；`Tile.animal: [Option<Animal>;3]` | Gaia Maker | `02-gaia-maker:reports/02-gaia-maker/SUMMARY.md` 精华 5（`src/planet/animal.rs:44-260`） | 采纳为 LOD0 的“格级存量”形态（最简单成立版本）；升级到本文“区域统计 + 物种账本” |
| E-53 | `ActorAsset` 字段：`id/race/subspecies/asset_type/base_health/base_damage/base_speed/water_walking/kingdom_id_wild`；`spawnNewUnit(id, tile, spawnSound, miracle, spawnHeight, Subspecies sub, adult)`；~322 个 ActorAsset、339 GodPower | WorldBox（第三方反射） | `32-worldbox-mcp:docs/game-api-notes.md:192`；`32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Discovery/ListActorsCommand.cs:15-24`；`32-worldbox-mcp:reports/32-worldbox-mcp/REPORT.md:293-295` | 采纳 `race/subspecies/asset_type` 三分类与 `kingdom_id_wild`；确认 322 量级；注意其为第三方反编译笔记（置信度中） |
| E-54 | 活体 `CoreSystemManager` 用 `HashSet` + 无二级索引 → `query_actors` 全表扫描（默认 limit 500） | WorldBox（第三方反射） | `32-worldbox-mcp:reports/32-worldbox-mcp/REPORT.md:305,325` | **不照搬**：自研必须建按种族/王国/标签的二级索引（§4.4） |
| E-55 | 需求/情绪/记忆数据模型：`personality_needst.focus_level 0..400`、`emotion_type` 170 项、短期 8 + 长期 8 + 核心记忆、`unit_attribute` 2000 上限与衰减 | DF structures | `36-df-structures:df.personality.xml:1408-1413`；`36-df-structures:df.d_basics.xml:685`；`36-df-structures:df.creaturebody.xml:2-15` | 采纳 `focus_level/need_level` 双数表示，给 06/05 的需求系统；LOD0 物种不必有情绪 |
| E-56 | 需求/事件 XML 原型 + Lua 回调（`Need.xml`：`GrowthRate/RestoreNeedFurnitureType/Damage/CompleteOnFail/HighToLow/Action event=OnUpdate`；`GameEvents.xml`：`Repeats/Precondition/OnExecute`） | Project Porcupine | `10-project-porcupine:Assets/StreamingAssets/Data/Need.xml:1-26`；`GameEvents.xml:1-10`；`Stats.xml:1-8` | 采纳 `HighToLow/CompleteOnFail` 语义；不照搬 Lua 字符串函数名作为契约（加载期无法校验） |
| E-57 | 元素相变四阈值 + 概率门 + 元素表 + 脚本覆盖钩子；4 字节 Cell `{species, ra, rb, clock}` | Powder Toy / Sandspiel | `20-powder-toy:reports/20-powder-toy/SUMMARY.md` 精华 3；`21-sandspiel:reports/21-sandspiel/SUMMARY.md` 精华 1–3 | 采纳“概率门 + 邻域反应”给 §4 元素反应；不把生物逻辑写进元胞规则 |
| E-58 | `rtsim` 双模式 `Loaded/Simulated`、`(seed+tick)%10` 错峰、`par_iter_mut`、Action 组合子 `then/choose/repeat/stop_if` | Veloren | `16-veloren:reports/16-veloren/SUMMARY.md` 精华 2–4（`rtsim/src/rule/npc_ai/mod.rs:97,111-190`；`rtsim/src/ai/mod.rs:150`） | 采纳双模式与错峰；不采用其 Action 组合子树作怪物主架构（与 05 的效用+FSM 竞争，成本更高） |
| E-59 | 声明式动作注册表：`PARAMS / PARAM_OPTION_SOURCES / IS_MAJOR / COOLDOWN` + `@register_action` | 修仙世界模拟 | `28-cultivation-world-sim:reports/28-cultivation-world-sim/SUMMARY.md` 精华 1（`src/classes/action/action.py:47-283`） | 采纳“动作参数即元数据”为 `AbilityDef` 的 UI/候选生成来源 |
| E-60 | 内容哈希随地图/存档下发并按需补丁；内容 ID 改名靠内容头重映射 | Mindustry | `12-mindustry:reports/12-mindustry/SUMMARY.md` 可复用 1（`SaveIO.java:39-52`；`SaveVersion.java:64-88,627-676`） | 采纳 `content_hash` + `migration` 两件套（与 E-27 同） |

**逐项目“不要照抄”清单（写进 20 章避坑）**：
- **CDDA**：不要照抄“数据只驱动目标选择、执行写死 `plan/move`”的半数据化（`18-cataclysm-dda:reports/18-cataclysm-dda/APPENDIX.md` 未验证项 4）；不要把 70+ 字段平铺；不要用 `monstergroup` 逐条写死世界刷新。
- **KeeperRL**：不要把 268 个生物、76 个 buff 堆进单一文件（`creatures.txt` 5,659 行）；不要全局 `Random` 单例（确定性回放难）。
- **rim-rs**：不要用 Def 表下标当存档 ID（`06-rim-rs:reports/06-rim-rs/SUMMARY.md` 避坑 2）；不要线性预留表。
- **Goblin Camp**：不要全局单例/上帝类；AI 只有 4 个硬编码类；每 tick 线性遍历堆积区（反例）。
- **Neighborly**：不要不接线字段、不要纯概率阈值无冷却（`GetDivorced` 恒 ≥ 0.5 导致高频离婚，`27-neighborly:reports/27-neighborly/SUMMARY.md` 避坑 3）。
- **WorldBox（第三方观察）**：不要无二级索引全表扫描（`query_actors`）；`AssetLibrary<T>` 的模板/活体两层必须分开（`32-worldbox-mcp:reports/32-worldbox-mcp/REPORT.md:271`）。
- **Ashfolk**：不要每格强对象/每系统全图扫描；帧字段三处手工同步（`docs/plan.md:67-68`）。
- **SS14**：不要把 2,233 个 `[Dependency]` 当解耦；不要每 tick 全量遍历（`PowerNetSystem` TODO）。

---

## 6. 内容量与制作管线

### 6.1 数量目标与分解

| 指标 | 目标 | 来源/依据 |
|---|---:|---|
| 图鉴可见生物（含变体） | **300–600** | 322 WorldBox `ActorAsset`（`32-worldbox-mcp:reports/32-worldbox-mcp/REPORT.md:295`）；KeeperRL 268；CDDA 1,213 `MONSTER` |
| 可完整模拟（LOD2+）的物种 | **≥ 120** | §6.3 候选清单 148 个中扣除纯 LOD0/1 后约 120–130 |
| 顶层 `CreatureDef`（手写文件条目） | **≈ 150**（148 候选 + 模板/抽象） | 本清单 |
| 变体/亚种/成长阶段派生定义 | **≈ 200–350** | `variants` + `stages`（§7.4） |
| 手写规则（含模板） | **≈ 800–1,200 条** | §3.5 |
| 编译后可求值规则 | **20,000–50,000 条** | §3.5 估算 |
| 状态效果 Buff/Debuff | **60–90** | KeeperRL 76 buff；Goblin Camp 状态表 |
| 特质 Trait | **80–150** | Neighborly 51 traits（`plugins/data/traits.json`） |
| 本地化键 | ≈ 每物种 3 + 每规则 0.3 + 每 Buff 3 → **≈ 2,000–3,000 条 × 2 语言** | SS14 Fluent 1,250 文件；KeeperRL `english.txt` 2,278+ 行 |
| 动物图鉴/群系分布行 | 每个群系 5–15 物种 × 26 群系 ≈ **400–800 行** | 草案 03 生境表 26 条 |

### 6.2 生物清单模板（每个候选一行，按此填表）

```
| # | id | 名称 | 类目 | 一句话定位 | 生态位/食性 | 栖息地 | LOD | 稀有度 | 神话层级 | 主要关系 |
```

填写口径：`id` 用 snake_case 全局唯一；`一句话定位` ≤ 30 字、写“玩法角色”而非百科；`栖息地` 用 03 章群系 id；`稀有度` ∈ {common, uncommon, rare, epic, legendary, mythic}；`主要关系` 写 2–4 个（如 `Hunt→deer; Fear→wolf; Pack→wolf`）。

### 6.3 候选生物清单（148 个，含 14 个龙/海怪与 8 个神祇/半神）

> LOD 为默认档（`0` 统计 / `1` 群代理 / `2` 完整个体 / `3` 英雄级）；“定位”即图鉴一句话。

**A. 普通动物·食草与小型（28）**

| # | id | 名称 | 一句话定位 | LOD |
|---:|---|---|---|---|
| 1 | `deer` | 斑鹿 | 林地基础猎物，鹿群核心（草案 04 已有） | 0/1 |
| 2 | `hare` | 白兔 | 高产小型猎物，狼/狐/鹰的稳定口粮 | 0 |
| 3 | `sheep` | 绵羊 | 可驯化群居食草，早期文明的粮与毛 | 1 |
| 4 | `goat` | 野山羊 | 岩坡攀爬者，悬崖上的肉与毛 | 1 |
| 5 | `ibex` | 岩羊 | 高山猎物，雪豹/狼/鹏的目标 | 1 |
| 6 | `boar` | 野猪 | 杂食，受威胁会冲锋 | 2 |
| 7 | `bison` | 野牛 | 草原大群迁徙，会围成防御圈 | 1 |
| 8 | `reindeer` | 驯鹿 | 苔原季节性迁徙群 | 1 |
| 9 | `moose` | 驼鹿 | 湿地巨蹄，单挑可逼退狼 | 2 |
| 10 | `muskox` | 麝牛 | 冻原环形防御群 | 1 |
| 11 | `marmot` | 旱獭 | 高山打洞者，冬眠 | 0 |
| 12 | `vole` | 田鼠 | 草甸底层小兽，繁殖极快 | 0 |
| 13 | `jerboa` | 跳鼠 | 沙漠夜行，跳跃闪避 | 0 |
| 14 | `warthog` | 疣猪 | 稀树草原杂食，能反击 | 2 |
| 15 | `zebra` | 斑马 | 草原条纹群，易受狮群伏击 | 1 |
| 16 | `giraffe` | 长颈鹿 | 高大食叶，稀树草原/疏林 | 1 |
| 17 | `kangaroo` | 袋鼠 | 跳跃群，草原新大陆感 | 1 |
| 18 | `sloth` | 树懒 | 树冠慢速，树栖生态位 | 1 |
| 19 | `lemur` | 狐猴 | 雨林树冠群居，灵长近亲 | 1 |
| 20 | `capybara` | 水豚 | 湿地巨型啮齿，温顺 | 1 |
| 21 | `beaver` | 河狸 | 筑坝者，改写河流与湿地（生态工程师） | 2 |
| 22 | `rhino` | 犀牛 | 重甲草食，冲撞成线 | 2 |
| 23 | `camel` | 骆驼 | 沙漠商队坐骑，可驯化 | 1 |
| 24 | `alpaca` | 羊驼 | 可驯化毛用，群体温顺 | 1 |
| 25 | `penguin` | 企鹅 | 冰岸群居，滑雪式移动 | 1 |
| 26 | `ostrich` | 鸵鸟 | 草原跑鸟，踢击自卫 | 2 |
| 27 | `dodo` | 渡渡鸟 | 孤岛无防，易被猎绝（灭绝叙事标本） | 1 |
| 28 | `flamingo` | 火烈鸟 | 浅水滩群居，湿地指示种 | 1 |

**B. 捕食者（18）**

| # | id | 名称 | 一句话定位 | LOD |
|---:|---|---|---|---|
| 29 | `wolf` | 灰狼 | 群猎犬科模板（草案 04/05 已有） | 2 |
| 30 | `bear` | 棕熊 | 独居全能，冬眠与浆果 | 2 |
| 31 | `polar_bear` | 北极熊 | 冰原顶级，耐寒 | 2 |
| 32 | `lynx` | 猞猁 | 针叶林独行伏击 | 2 |
| 33 | `fox` | 赤狐 | 机会主义杂食，偷蛋 | 2 |
| 34 | `fennec` | 沙狐 | 沙漠小猎手，大耳散热 | 2 |
| 35 | `leopard` | 花豹 | 树栖捕食，拖猎物上树 | 2 |
| 36 | `tiger` | 虎 | 林地独行顶级 | 2 |
| 37 | `lion` | 狮 | 草原群居捕食（狮群分工） | 2 |
| 38 | `cheetah` | 猎豹 | 高速冲刺，短时爆发 | 2 |
| 39 | `hyena` | 鬣狗 | 群聚食腐，围抢猎物 | 2 |
| 40 | `honey_badger` | 蜜獾 | 高勇低血，几乎不畏任何东西 | 2 |
| 41 | `otter` | 水獭 | 水生/岸线猎手，群居 | 2 |
| 42 | `eagle` | 金雕 | 空中捕食者（兔/旱獭），草案 04 已有 | 2 |
| 43 | `falcon` | 游隼 | 俯冲高速猎鸟 | 2 |
| 44 | `owl` | 猫头鹰 | 夜行猎手，视线不依赖光 | 2 |
| 45 | `wildcat` | 野猫 | 小型伏击捕食，幼年动物威胁 | 2 |
| 46 | `scorpion` | 蝎子 | 毒尾小型捕食，夜行 | 2 |

**C. 群居/飞鸟/水生/洞穴（13）**

| # | id | 名称 | 一句话定位 | LOD |
|---:|---|---|---|---|
| 47 | `bee` | 蜜蜂 | 蜂群授粉与蜂蜜，受袭群攻 | 1 |
| 48 | `locust` | 蝗虫 | 蝗灾群，吞噬作物（灾害事件） | 1 |
| 49 | `ant` | 蚂蚁 | 蚁群，筑丘与搬运 | 1 |
| 50 | `spider` | 蜘蛛 | 洞穴/林间织网伏击（Goblin Camp 有 `soldier ant` 型群攻） | 2 |
| 51 | `bat` | 洞蝠 | 洞穴群居，回声定位 | 2 |
| 52 | `blindfish` | 盲鱼 | 洞穴水域基础生产者入口 | 0 |
| 53 | `salamander` | 洞螈 | 洞穴两栖顶级 | 2 |
| 54 | `piranha` | 食人鱼 | 河流群体撕咬（水中群攻） | 1 |
| 55 | `shark` | 灰鲨 | 海洋游弋捕食（草案 04 已有） | 2 |
| 56 | `crocodile` | 沼鳄 | 河岸伏击，拖入水中（草案 04 已有） | 2 |
| 57 | `octopus` | 章鱼 | 底栖高智猎手，喷墨遁走 | 2 |
| 58 | `moray` | 海鳝 | 礁缝伏击 | 2 |
| 59 | `seagull` | 海鸥 | 海岸食腐/抢食，群聚 | 1 |

**D. 幻想生物（20）**

| # | id | 名称 | 一句话定位 | LOD |
|---:|---|---|---|---|
| 60 | `unicorn` | 独角兽 | 纯洁象征，圣泉守护者（KeeperRL 有） | 2 |
| 61 | `griffin` | 狮鹫 | 鹰首狮身，山崖猎手 | 2 |
| 62 | `pegasus` | 飞马 | 云上群居，可驯化为坐骑 | 2 |
| 63 | `manticore` | 人面狮 | 毒尾/刺，废墟游荡 | 2 |
| 64 | `chimera` | 奇美拉 | 多首组合兽，喷火 | 2 |
| 65 | `hydra` | 九头蛇 | 断头再生，沼泽 | 3 |
| 66 | `medusa` | 蛇发女妖 | 凝视石化，遗迹守卫 | 2 |
| 67 | `harpy` | 鹰身女妖 | 风暴之女，抢食 | 2 |
| 68 | `treant` | 树精 | 森林守卫，伪装成树 | 2 |
| 69 | `dryad` | 树妖 | 林木共生，唤醒森林 | 2 |
| 70 | `fairy` | 仙子 | 花粉/祝福，小型光环 | 2 |
| 71 | `slime` | 史莱姆 | 腐蚀/分裂，洞窟清道夫 | 2 |
| 72 | `cyclops` | 独眼巨人 | 砸村取粮的巨怪（草案 05 已有） | 3 |
| 73 | `mushroomfolk` | 蘑菇人 | 菌丝网络，孢子共生 | 2 |
| 74 | `kitsune` | 九尾狐 | 幻术与魅惑，狐群之主 | 2 |
| 75 | `kappa` | 河童 | 水域精怪，怕干涸 | 2 |
| 76 | `yeti` | 雪人 | 雪山隐士，怕火 | 2 |
| 77 | `bandersnatch` | 荒原怪兽 | 凶狠疯兽，无视恐惧（Goblin Camp 有） | 2 |
| 78 | `jabberwock` | 贾巴沃克 | 传说怪鸟，吐息恐惧（Goblin Camp 有） | 2 |
| 79 | `will_o_wisp` | 鬼火 | 引路或引人入沼泽（Goblin Camp 有） | 2 |

**E. 亡灵（10）**

| # | id | 名称 | 一句话定位 | LOD |
|---:|---|---|---|---|
| 80 | `skeleton` | 骷髅兵 | 基础亡灵，受圣光/钝击克制 | 2 |
| 81 | `zombie` | 行尸 | 被咬传染的慢速群 | 2 |
| 82 | `ghoul` | 食尸鬼 | 高速撕咬，食腐 | 2 |
| 83 | `wraith` | 幽魂 | 无视物理，怕火把/圣光 | 2 |
| 84 | `banshee` | 怨灵 | 哀嚎恐惧，不物理攻击 | 2 |
| 85 | `vampire` | 吸血鬼 | 昼弱夜强，可转化他人 | 2 |
| 86 | `wight` | 尸妖 | 墓地守卫，带墓碑护甲 | 2 |
| 87 | `lich` | 巫妖 | 亡灵领主，召唤与诅咒 | 3 |
| 88 | `bone_dragon` | 骨龙 | 亡灵巨兽，可飞 | 3 |
| 89 | `skeleton_knight` | 骷髅骑士 | 重甲亡灵骑手 | 2 |

**F. 元素生物（10）**

| # | id | 名称 | 一句话定位 | LOD |
|---:|---|---|---|---|
| 90 | `fire_elemental` | 火元素 | 点燃/免疫火，遇水转化蒸汽 | 2 |
| 91 | `water_elemental` | 水元素 | 淹没/治疗，遇电导电 | 2 |
| 92 | `earth_elemental` | 土元素 | 高护甲慢速，重塑土地 | 2 |
| 93 | `air_elemental` | 气元素 | 高速闪避，风暴增益 | 2 |
| 94 | `ice_elemental` | 冰元素 | 冻结/减速，怕火 | 2 |
| 95 | `lightning_elemental` | 雷元素 | 链式伤害，雨/湿地强化 | 2 |
| 96 | `magma_elemental` | 熔岩元素 | 岩浆泼溅，火山生成 | 2 |
| 97 | `crystal_golem` | 水晶魔像 | 反射魔法，脆于钝击 | 2 |
| 98 | `djinn` | 风灵 | 可许愿的古老元素，合约 | 3 |
| 99 | `shadow_elemental` | 暗影元素 | 怕光，持续偷取 | 2 |

**G. 巨兽（8）**

| # | id | 名称 | 一句话定位 | LOD |
|---:|---|---|---|---|
| 100 | `mammoth` | 猛犸 | 苔原巨兽，可被驯化（Ashfolk `mammoth`） | 2 |
| 101 | `whale` | 巨鲸 | 深海巨兽，可被捕鲸 | 2 |
| 102 | `giant_turtle` | 巨龟 | 慢速高甲，驮岛（草案 04 `turtle` 升级版） | 2 |
| 103 | `cave_worm` | 洞穴巨蠕 | 隧道蠕动，撞墙破坏（Goblin Camp 有） | 2 |
| 104 | `giant_ape` | 巨猿 | 丛林巨兽，投掷 | 2 |
| 105 | `great_elk` | 巨鹿 | 森林王兽，角冲撞 | 2 |
| 106 | `megalodon` | 巨齿鲨 | 海洋霸主，咬断船 | 2 |
| 107 | `mumak` | 猛犸战兽 | 可驯化的战争巨兽（Goblin Camp 有） | 2 |

**H. 龙/海怪等神话生物（14）**

| # | id | 名称 | 一句话定位 | LOD |
|---:|---|---|---|---|
| 108 | `red_dragon` | 赤龙 | 火息/低飞恐惧（草案 05 恶龙） | 3 |
| 109 | `blue_dragon` | 蓝龙 | 雷息/水边巢穴 | 3 |
| 110 | `ice_dragon` | 冰龙 | 冰息/冻结，高山雪原 | 3 |
| 111 | `black_dragon` | 黑龙 | 酸息/腐化沼泽 | 3 |
| 112 | `wyvern` | 双足飞龙 | 毒尾，群居的次级龙 | 2/3 |
| 113 | `jiao` | 蛟龙 | 东方水龙，深潭潜伏（草案 05 已有） | 3 |
| 114 | `roc` | 鹏 | 高空抓羊，季节迁徙（草案 05 已有） | 3 |
| 115 | `kraken` | 海怪 | 深水翻船（草案 05 已有） | 3 |
| 116 | `leviathan` | 利维坦 | 吞噬船队的海兽（鲸歌/漩涡） | 3 |
| 117 | `sea_serpent` | 海蛇 | 缠绕船只，岛屿间游弋 | 3 |
| 118 | `phoenix` | 凤凰 | 浴火重生，火焰治疗 | 3 |
| 119 | `qilin` | 麒麟 | 祥瑞，治愈土地与丰产 | 3 |
| 120 | `naga` | 娜迦 | 河海交界的蛇形守卫（KeeperRL `BLACK_NAGA`） | 3 |
| 121 | `vulture` | 峰巅鹫 | 高山腐食巨鸟，搜巢（草案 05 已有） | 3 |

**I. 半神/神祇/神使（8）**

| # | id | 名称 | 一句话定位 | LOD |
|---:|---|---|---|---|
| 122 | `mountain_spirit` | 山神 | 山岳领域，庇佑/惩罚登者 | 3 |
| 123 | `river_god` | 河神 | 河流领域，防洪/泛滥 | 3 |
| 124 | `sea_god` | 海神 | 海洋领域，风暴与禁渔 | 3 |
| 125 | `solar_avatar` | 太阳神使 | 日光领域，灼烧亡灵 | 3 |
| 126 | `storm_avatar` | 雷神使 | 暴风领域，闪电裁决 | 3 |
| 127 | `forest_mother` | 森林之母 | 森林领域，复苏林木 | 3 |
| 128 | `plague_avatar` | 瘟疫使者 | 瘟疫领域，传播疾病 | 3 |
| 129 | `harvest_guardian` | 丰收守护 | 农业领域，丰产/歉收 | 3 |

**J. 恶魔（8）**

| # | id | 名称 | 一句话定位 | LOD |
|---:|---|---|---|---|
| 130 | `imp` | 小恶魔 | 低阶捣蛋，成群（Goblin Camp 有） | 2 |
| 131 | `hellhound` | 深渊魔犬 | 火免/追猎，群体 | 2 |
| 132 | `fiend` | 恶魔 | 中阶战士，契约交换 | 2 |
| 133 | `succubus` | 魅魔 | 魅惑/操控，不直接战斗 | 2 |
| 134 | `balrog` | 炎魔 | 高阶恶魔，火焰鞭 | 3 |
| 135 | `shadow_demon` | 暗影魔 | 潜伏/暗杀 | 2 |
| 136 | `demon_lord` | 恶魔领主 | 入侵统领，LOD3 状态机 | 3 |
| 137 | `cultist_summoner` | 邪教徒召唤师 | 人形召唤者，可被击杀以终止恶魔潮 | 2 |

**K. 智慧种族（11）**

| # | id | 名称 | 一句话定位 | LOD |
|---:|---|---|---|---|
| 138 | `elf` | 精灵 | 森林长寿，弓术/自然魔法 | 2 |
| 139 | `dark_elf` | 黑暗精灵 | 地下/夜行，契约与刺客 | 2 |
| 140 | `dwarf` | 矮人 | 山地矿工，重甲/锻造 | 2 |
| 141 | `orc` | 兽人 | 草原/山地，好战部落 | 2 |
| 142 | `goblin` | 哥布林 | 小型群居，偷窃/陷阱 | 2 |
| 143 | `halfling` | 半身人 | 田园小民，农业/宴饮 | 2 |
| 144 | `centaur` | 半人马 | 草原游牧，骑射 | 2 |
| 145 | `merfolk` | 鱼人 | 水下城邦，潮汐 | 2 |
| 146 | `lizardfolk` | 蜥蜴人 | 沼泽/荒漠，冷血 | 2 |
| 147 | `ratfolk` | 鼠人 | 下水道/废墟，疫病（KeeperRL `RAT_KING` 家族） | 2 |
| 148 | `giantborn` | 巨人族 | 山地/霜原，部落（巨魔/食人魔合并分支） | 2/3 |

> **配套**：模板定义 `template:canid_base`、`template:grazer_base`、`template:dragon_base`、`template:undead_base`、`template:elemental_base`、`template:sapient_base` 共 6 个 `abstract` 定义，承担跨类目共享字段（存放于 `assets/species/_templates.ron`）。

### 6.4 变体 / 稀有度 / 群系分布

**稀有度与权重**（对应 CDDA `monstergroup` 的 `weight` 与 `starts/ends`，`18-cataclysm-dda:data/json/monstergroups/mammal.json:1-30`；DwarfCorp `Fauna[SpawnProbability/MaxPopulation]`，`Boreal Forest.json:49-88`）：

| 稀有度 | 标签 | 基础权重 | 刷新/出现规则 | 典型例子 |
|---|---|---:|---|---|
| 普通 `common` | — | 100 | 每条 5–15 物种；无时间窗 | 鹿、兔、狼、羊 |
| 常见 `uncommon` | — | 30 | 特定群系，白昼/黄昏 | 野猪、狐、猞猁 |
| 少见 `rare` | `rare` | 8 | 特定群系 + 季节窗 | 棕熊、花豹、白虎（变体） |
| 稀有 `epic` | `elite` | 2 | 夜间/深山/洞穴；有刷新上限 | 狮、巨猿、独角兽、冰龙 |
| 传说 `legendary` | `boss` | 0.3 | 一次性/事件；全图 ≤ 1–3 | 赤龙、海怪、巫妖、恶魔领主 |
| 神话 `mythic` | `mythic` | 0（仅事件） | 神祇、半神、神使；由事件/神迹/投放出现 | 山神、海神、凤凰 |

**群系分布示例表（节选 12 群系；完整 26 群系在 20 章展开）**：

| 群系（03 章 id） | 代表物种（按稀有度） | 刷新的关键约束 |
|---|---|---|
| `pine` 针叶林 | wolf、elk、boar、reindeer、lynx、bear（rare） | 冬季降雪、食物链狼≥2 |
| `forest` 阔叶林 | deer、boar、fox、owl、treant（rare）、dryad（rare） | 火险高；树精需树龄 |
| `rainforest` 雨林 | lemur、sloth、tiger、giant_ape、chimera（epic） | 疾病传播 ×1.5；高植被 |
| `meadow` 草甸 | hare、sheep、wolf、eagle、bee、fairy（rare） | 默认开局群系 |
| `savanna` 稀树草原 | zebra、giraffe、lion、cheetah、hyena、vulture | 旱季迁徙；火蔓延快 |
| `desert` 沙漠 | fennec、jerboa、camel、scorpion、naga（epic） | 白天高温惩罚；夜行增 |
| `tundra` 苔原 | reindeer、muskox、polar_bear、mammoth、white wolf（变体） | 冬季食物减半、耐寒需求 |
| `alpine` 高山 | ibex、marmot、eagle、griffin、roc、yeti | 高差 ≥ 60；翼生物刷新 |
| `mountain` 山地 | dwarf、giantborn、griffin、red_dragon（legendary） | 洞穴入口；矿脉 |
| `swamp` 沼泽 | crocodile、hydra、kappa、slime、will_o_wisp | 移动 ×0.6；疾病 ×1.5 |
| `deep_sea` 深海 | whale、kraken、leviathan、giant_turtle、merfolk | 需 depth ≥ 20；船只事件 |
| `volcano` 火山 | fire_elemental、magma_elemental、red_dragon、black_dragon | 全图最高峰；火免模板 |

**变体表（`variants` 示例，可在 20 章统一列出）**：白化/冬季毛色（`wolf_grey.white`、`hare.white`，`weight 0.02`，只换 `recolor` 调色板槽）；精英个体（`wolf_grey.dire`，`hp×1.9`、`body Large`、`tags:[elite]`）；群系亚种（`reindeer.tundra` 略大、耐寒 +10）；成长阶段（`pup→adult`，`scale 0.45→1.0`，`DisableReproduce` 直到成年）。变体不新建 `CreatureDef` 文件，只在父定义 `variants` 里写 `patch`；总派生实例控制在 200–350 个。

### 6.5 平衡参数区间（按类目档位，供 20 章填写与 lint）

| 类目 | `hp` | 单次伤害 | 速度（格/tick） | `sight_cells` | `lifespan_days` | `hunger_rate` | 备注 |
|---|---|---|---|---|---|---|---|
| 小型猎物 | 4–25 | 1–5 | 走 0.8–1.6 / 跑 1.8–3.0 | 5–9 | 300–1200 | 0.02–0.04 | `reproduce.litter` 2–4，密度上限 20–40 |
| 中型食草 | 40–120 | 3–12 | 走 1.0–1.5 / 跑 2.2–3.2 | 6–10 | 1500–4500 | 0.02–0.03 | 群规模 3–12 |
| 捕食者 | 35–140 | 8–30 | 走 1.3–1.6 / 跑 3.0–4.0 | 8–13 | 2500–5500 | 0.025–0.04 | 群规模 2–8；`Hunt` 进入阈值 0.30–0.45 |
| 幻想生物 | 60–300 | 10–40 | 1.0–4.0 | 8–14 | 3000–10000 | 0.01–0.03 | 多数免疫 1–2 通道 |
| 亡灵 | 20–220 | 6–35 | 走 0.8–1.4 / 冲刺 2.5–3.5 | 7–12 | 0 | 0（腐食/吸食） | `holy:-20`、`poison:100`、`fire:-10` |
| 元素生物 | 80–400 | 15–50 | 1.0–3.5 | 8–14 | 0（召唤） | 0 | 一通道 `100`、对偶通道 `-20` |
| 巨兽 | 900–5000 | 40–120 | 走 0.8–1.5 / 冲锋 2.0 | 10–16 | 4000–12000 | 0.01–0.02 | 全图 1–12 只；`body_class` huge/colossal |
| 神话生物（tier3） | 2000–8000 | 60–200 | 飞 2.5–4.0 | 14–24 | 0（不繁殖） | 投放 0.45 | 状态机 8–15 个状态；`myth.immune` ≥ 2 |
| 半神/神祇（tier4） | 5000–20000 | 100–400 | — | 全局 | 0 | 0 | 不参与常规伤害结算；`phase` 1–3 |
| 恶魔 | 30–400 | 8–60 | 1.0–3.5 | 8–16 | 0 | 0.01–0.03 | 事件召唤，`max_active` 预算 |
| 智慧种族 | 50–160 | 5–25（+装备） | 走 1.1–1.5 | 9–12 | 3000–6000 | 同 06 人类 | 走 06 `Person`；人口另计 |

**数值 lint 建议**：`DPS = dmg_avg / cooldown` 落在类目带宽内（普通 ≤ 3.0、神话 ≤ 20）；`hp / dmg_avg` 比值（击杀所需击数）普通 3–10、神话 15–40；`体速 = run_speed / size_m` 上限 4.0；`litter / gestation` 决定增长率，与 `capacity.per_cell` 联动检查“是否 50 年内必然灭绝/爆炸”`[建议]`。

### 6.6 内容校验与自动化测试（三层门禁）

| 层 | 检查项 | 实现要点 | 来源/先例 |
|---|---|---|---|
| **L1 Schema** | RON 可解析；必填字段存在；枚举值合法；`deny_unknown_fields`；字段类型/范围 | 纯 `serde` + `wb_data::validate`；错误带 `file:line:col` | KeeperRL `PrettyArchive` 行/列（`pretty_archive.cpp:130-290`）；SS14 `YAMLLinter`（`Content.YAMLLinter/Program.cs:81`）；Thrive 双测试栈（`doc/testing.md:12-21`） |
| **L1 内容规则** | `id` 唯一；`extends` 无环且父存在；`patch` 目标字段存在；`variants.name` 唯一；`stages.age` 单调覆盖 `[0,1]` | 加载期 `panic!` + 输出所有错误（不是遇第一个就停）`[建议]` | CDDA `generic_factory` 延迟继承 + `finalize` 校验（`generic_factory.h:245-286,418-429`） |
| **L2 引用完整性** | `diet.Prey`、`prey_of`、`habitat`（`biome.ron`）、`drops`（`item.ron`）、`tame.item`、`loc` 键（zh+en）、`state_table`、`ability id`、`buff id`、`trait id` 全部可达 | `RefSet` 表逐项检查；报告“谁引用了不存在的谁” | KeeperRL `KeyVerifier` + 交叉引用检查（`content_factory.cpp:329-492`）；SS14 静态 ID 引用检查 |
| **L2 关系一致性** | `Hunt(A→B)` ⇔ `diet[A]` 含 `Prey(B)`；`Pack` 双向；`Symbiosis` 双向；`Domesticate` 要求 `tame`；`Fear` 无需反向；营养级无环且 ≤ 6 | 图算法 DFS 找环；`trophic` 与图计算一致 | 草案 05 §4.2、草案 04 §10.4 |
| **L2 规则健康** | 规则 id 唯一；`on.Event` 已注册；`when`/`then` 引用的 id 存在；无恒真/恒假（`True/False`）；`weight/priority/cooldown` 范围；每条 `Handwritten` 规则至少被 1 个测试引用（覆盖门禁） | 规则覆盖报告；`dead_rule` 检测（条件组合不可满足的静态近似）| Neighborly“字段未接线”教训（`27-neighborly:reports/27-neighborly/SUMMARY.md`）；CDDA 未读字段审计（`flexbuffer_json.cpp:249-285`） |
| **L2 数值 Lint** | 6.5 的区间；DPS/击杀击数/体速；`litter/gestation` 爆炸检测；本地化键缺失；变体权重和 ≤ 1 | 输出 warning 表，CI 阻断 error 级 | Ashfolk zod 参数范围（`01-ashfolk:src/content/powers.ts:1-80`）；KeeperRL 数值区间检查 |
| **L3 三组测试** | 每条 `Hunt/Fear/Myth` 关键关系附 3 组：**触发 / 阻止 / 迟到失败**（草案 05 §8.3 模板） | YAML/JSON 测试夹具：给定种子、初始布局、tick、断言事件；CI 回归 | 草案 05 §8.3；KeeperRL `check_serial` 只比字段名不够的反例 |
| **L3 模拟 smoke test** | `wb_headless --eco-run --seed 135 --size 512 --ticks 10000 --no-towns`：账本 `balance_ok`、桶溢出 = 0、`closing == census`、P99 tick 时间、无 `panic` | 每年输出列（草案 04 §11.2）；失败即 `panic!` | 草案 04 §11；Thrive 游戏内 benchmark（`MicrobeBenchmark.cs:19-44`）；SS14 310 个集成测试文件（`reports/14-space-station-14/SUMMARY.md`） |
| **L3 规则覆盖** | 每个规则 id 至少在脚本沙盒里触发一次；未触发规则列白名单（`runtime_only`） | 沙盒地图：每个群系一个“动物园 + 元素场”；统计 `rule_hits[id]` | SS14 集成测试；Neighborly `inspection` 自查 |
| **L3 回归/确定** | 同种子 1 vs 8 线程存档哈希相同；golden replay 哈希；`data_hash` 变化时旧档提示 | 草案 02 §5.6、§7；`cargo run -p wb_headless -- replay --compare-threads 1,8` | 草案 02 §8；mind-rs/SS14 回放思路 |
| **L3 内容回归** | 旧档在新增/改名/删除生物后仍可读：`migration.ron` 映射；新增物种不得改变旧种子生态平衡（快照对比） | `content_hash` + `migration` + 旧档金样 | SS14 `migration.yml`（`Resources/migration.yml:1-25`）；Mindustry `SaveVersion` 内容头（`12-mindustry` 报告） |

### 6.7 制作管线与“新增一个生物的最小改动路径”

```text
① 立项：填 §6.2 模板一行（id/名称/定位/类目/群系/LOD）+ 设计卡（05 §8.1）
② 选模板：extends 一个已有的 template:*（无合适则新建 abstract）
③ 填 RON：CreatureDef 字段（§2.2），只写与父模板不同的字段；变体写在 variants
④ 规则：复用 Derived 模板；仅新行为才写 Handwritten 规则（≤ 5 条）
⑤ 本地化：zh-CN/en 各 3 条（名称/复数/图鉴描述）+ 可能 1–2 条 buff 文本
⑥ 美术：精灵表 + 调色板槽（变体只换色）；LOD0/1 只需剪影/群像图元
⑦ 跑门禁：`cargo run -p wb_data -- validate` → `--lint` → `--smoke creature:<id>`
   → 三组测试 → `eco-run` 5000 tick 看该物种是否活过/没爆炸
⑧ 入库：提交 RON + 测试夹具 + 图鉴截图；CI 全绿
```

**“新增一个生物”的预期改动面**（对应 rim-rs 架构自测 Q3 的思想，`06-rim-rs:reports/06-rim-rs/SUMMARY.md`）：
- 必需：1 个 `.ron` 文件（40–120 行）+ 1 个本地化条目 + 可选 1 个精灵；0 行 Rust 代码（若用既有 `Effect`/`Condition` 变体）。
- 若需新效果/新条件：`wb_data` 枚举加 1 个变体 + `wb_sim` 执行器加 1 个 match 分支 + 至少 1 个单元测试。
- 若需新状态机：1 个 `StateTableDef`（20–60 行）+ 1 组三组测试。
- 目标：常见物种（复用模板 + 既有规则）**≤ 0.5 人日**；神话生物（状态表 + 3–5 条规则 + 测试）**≤ 2 人日**。`[设计估算]`

---

## 7. 性能预算：N 种生物 × M 条规则的求值成本估算与优化

### 7.1 场景与成本模型

**场景假设**（与草案 02/13 的量级一致）：1024×1024 世界、10 tick/s（每 tick 100 ms）；同时存在 2,500 个 LOD2+ 实体（含人类）、80–200 个 LOD1 群代理、1024 个区域统计（LOD0）；编译后可求值规则 `M = 30,000`（谓词子句展开 `K ≈ 2.5`/规则）。

**成本公式**：

```
Cost_rule(per tick) ≈ E × C_e × K × c_eval        // 事件驱动部分
                   + (N / P) × C_p × K × c_eval   // 周期 Tick 规则（哈希错峰）
                   + Q × C_s × c_query            // 空间查询（Nearest/AllIn）
                   + R_active × C_r × c_eval      // 火/疾病/文化活跃源
```

其中 `E` = 每 tick 事件数，`C_e` = 每事件候选规则数（经 `ev_index` + 位集过滤后），`K` = 平均条件原子数，`c_eval` ≈ 8–20 ns（一次条件原子含一次定点比较 + 1–2 次缓存命中）；`N` = LOD2+ 实体数，`P` = 周期规则的错峰间隔，`C_p` = 每主体候选周期规则数，`Q` = 空间查询数，`C_s` = 每查询候选数，`R_active` = 活跃传播源数。

### 7.2 估算表（`[设计估算]`，未实测，仅供预算分配）

| 部分 | 参数代入 | 每 tick 求值次数 | 估算耗时 | 备注 |
|---|---|---:|---:|---|
| **朴素做法（禁止）**：每实体扫应用标签的规则 | 2,500 × 300 × 2.5 | 1.9×10⁶ | **15–35 ms** | 占 tick 15–35%，且随 N、M 线性爆炸；不可接受 |
| ① 事件驱动 | E=500（0.2/实体）× C_e=12 × K=2.5 | 15,000 | **0.15–0.30 ms** | `ev_index` + 1–2 次位与过滤；绝大多数实体每 tick 无事件 |
| ② 周期 Tick 规则（`P=8` 错峰） | 312 × C_p=16 × 2.5 | 12,500 | **0.12–0.25 ms** | rim-rs `hash_offset` 错峰；`Tick(every:N)` 按 N 分桶 |
| ③ 空间查询 | Q=2,500 × C_s=6 | 15,000 | **0.05–0.12 ms** | 8×8 空间桶；只扫覆盖桶，禁止全图 |
| ④ 传播活跃源（火/病/文化） | R_active=200 × C_r=3 × 2.5 | 1,500 | **0.01–0.03 ms** | Ashfolk `CellSet` 活跃集思想 |
| ⑤ LOD0 区域统计 | ~20,000 行/400 tick ≈ 50 行/tick | 50 | < 0.01 ms | 每季更新；稀疏（仅出现物种） |
| **规则求值合计（优化后）** | — | ≈ 44,000 | **≈ 0.35–0.7 ms** | **目标：P99 ≤ 1.5 ms/tick**；占 100 ms 预算 < 2% |
| （对照）05 草案效用 AI 预算 | 2,500 × (1/2) × 10 动作 × 4 需求 | 50,000 | 0.5–1.0 ms | 草案 05 §3 既有权衡；与规则求值独立 |
| （对照）寻路（09 章） | 每 tick 新计划 ≤ 40 | — | 1–4 ms | 规则求值不触发寻路，只发 `Intent`（并行/异步规划） |

**内存估算** `[设计估算]`：
- 倒排索引：`ev_index`（≤ 64 事件 × 平均 300 规则）≈ 20k `u32` = 80 KB；`tag_index` ≈ 200 标签 × 平均 150 规则 ≈ 30k `u32` = 120 KB。
- `pair_cache`：300 物种 × ≈ 40 目标标签组合 = 12,000 项 × 8 B ≈ 96 KB（预编译一次）。
- 物种级稀疏关系行：≈ 3,000 行 × 16 B ≈ 48 KB（草案 05 的 `BTreeMap` 运行期可转为排序 `Vec` 省去节点开销）。
- `StatusEffect` 实例：每个 LOD2 实体平均 1.2 个效果 ≈ 3,000 × 8 B（`u16 effect_id + u16 ticks + u8 stacks + u8 flags`）= 24 KB；冷却环 `Vec<(u32, u16)>` 按 2,500 × 4 ≈ 40 KB。
- 合计规则运行期附加内存 **< 0.5 MB**，可忽略。

### 7.3 性能优化七件套（每项给“反例 → 做法 → 证据”）

1. **分频 + 哈希错峰**：周期规则按 `N` 分 N 个桶（CDDA `active_item_cache` 按 `processing_speed` 分桶，`18-cataclysm-dda:src/active_item_cache.h:53-100`）；每个体用 `(tick + hash_offset(id)) % N == 0` 决定何时思考（rim-rs `06-rim-rs:crates/rimworld_sim/src/hash.rs:8-39`）。反例：Goblin Camp 每 tick 线性遍历全部堆积区（`reports/09-goblin-camp/SUMMARY.md` 避坑 3）。
2. **空间索引**：统一均匀网格（8×8 或 16×16 桶）+ `current_tile._units` 双向邻接（WorldBox `32-worldbox-mcp:reports/32-worldbox-mcp/REPORT.md:305` 的 `WorldTile._units` 做法）；`Nearest/AllIn` 只扫覆盖桶。反例：WorldBox `query_actors` 全表线性扫描（默认 `limit 500`）——万级规模必须补二级索引。
3. **事件驱动**：只对“发生了的事件”求值；周期规则只留低频；状态机 `on: StateEnter/Leave` 由切换点发一次事件；参考 SS14 按原型缓存处理器数组（`EntityEventBus.Directed.cs:533,562`）与 KeeperRL `GameEvent` 总线。
4. **LOD**：`LOD0` 纯统计把 2,000–6,000 个食草动物压成每区域每物种 1 个计数；`LOD1` 群代理把 800–4,000 个体压成 60–180 个代理；`LOD3` 只给 1–24 个英雄；参考 CDDA `horde_entity`、Veloren `Loaded/Simulated`、Gaia Maker 每格存量、Neighborly 月步进。
5. **标签过滤（位集）**：`u64` 标签位 + 规则 `need_subject/need_target` 掩码，1 次 `&` + `==` 完成绝大部分过滤；`pair_cache` 让同物种共享候选列表（`Vec<RuleId>`）而非每次重新查表。
6. **缓存与冻结**：加载期 `finalize` 后索引只读（CDDA `generic_factory.finalize` 增量版本号，`generic_factory.h:418-429`）；运行期无 `HashMap` 迭代（用 `Vec`/`BTreeMap`/排序数组）；静态条件（如 `Tag(...)`、`InBiome(...)` 在状态未变时）结果记忆化到实体上，状态变更置脏；`Condition` 编译成紧凑 `CompiledCond` 节点数组（无字符串、无枚举到字符串比较）。
7. **预算与时间片**：给规则求值设每帧预算（例如 1 ms），超出即保存游标下 tick 续跑（SS14 大气 `Revalidate→…` 跨帧状态机 + `3ms` 预算，`14-space-station-14:reports/14-space-station-14/SUMMARY.md` 精华 2）；**热点不伪优化**：单次求值不做堆分配（`then` 效果写 `SmallVec<[Effect;4]>`）。

**并行**：与草案 02/05 一致——感知/规划（含规则条件求值）是可并行的只读阶段，输出 `Intent`/`EffectQueue`；`commit` 串行应用并裁决。规则求值只读 `world` 只读快照，天然可 `rayon` 分块；但**同一实体同一 tick 的规则必须按 priority 顺序**，并行时按 `subject_id` 分区，分区内顺序求值，分区之间合并 `EffectQueue` 时按 `(priority, rule_id, subject_id, target_id)` 稳定归并。

### 7.4 反例与规模边界

- **反例**：rim-rs `try_issue_job` 每次全量过滤物品、`can_reach` 对每候选 A*（`06-rim-rs:reports/06-rim-rs/SUMMARY.md` 避坑 1）→ 我们规则求值只做 O(1) 哈希/数组访问。
- **反例**：CDDA `horde_entity` 数量多到注释自述内存压力（`18-cataclysm-dda:src/horde_entity.h:16-45`）→ LOD1 代理必须定长、无 `unique_ptr`。
- **反例**：SS14 `PowerNetSystem` 留下“别每 tick 查询所有电力组件”的 TODO（`14-space-station-14:reports/14-space-station-14/SUMMARY.md` 避坑 1）。
- **规模边界 `[推断]`**：单线程规则求值在 2,500 LOD2+、M=30,000 时 < 1 ms；到 10,000 LOD2+ 或 M=100,000 时用 2–4 核分区并行 + 更激进的位集；如果 LOD2+ 超过 20,000，应把“普通食草动物”整体降为 LOD0/1，而非继续加规则引擎性能。给 benchmark 命令：`wb_headless --bench --size 1024 --creatures 4000 --rules`（写进 13/14 章）。

---

## 8. 对蓝图 03/04/05 章的修改建议清单（CR-01…CR-22）与开放问题

### 8.1 修改建议清单

| 编号 | 目标章节/位置 | 现状（v0 草案） | 建议修改 | 依据 | 优先级 |
|---|---|---|---|---|---:|
| **CR-01** | 05 §3.5 | 只给结论“效用选目标 + 小 FSM + 并发状态机”；无规模边界与被否方案 | 扩为选型矩阵：LOD2 用效用 + FSM；LOD3 用显式状态表；LOD1 用群级 FSM + 哈希错峰；LOD0 用 Logistic/能量流。补 ThinkTree/HTN/GOAP 的“何时不适用” | rim-rs `think.rs:222-575`；SS14 HTN `4ms/128 NPC`；Neighborly 月步进；CDDA `horde_entity` | P0 |
| **CR-02** | 05 §4.1 | `Relations([(from,to,kind,when,range,weight)])` 只支持 6 种 `kind`，`from/to` 只能是物种 | 升级为 `ReactionTable`：`from/to` 支持 `species:` 与 `tag:` 前缀；新增 `Symbiosis/Parasite/Domesticate/Rumor`；加 `priority/cooldown/source/rule_id` 字段；保留旧字段语义向后兼容 | 本文 §4.1/§4.6；KeeperRL `village_behaviour.cpp:169-256`；Goblin Camp `factions.dat:1-98` | P0 |
| **CR-03** | 05 §8.1 | 设计卡是纯文本模板（13 行 bullet） | 改为正式 `CreatureDef` RON schema（§2.2 的 12 组字段）+ `extends/patch/tags/variants/stages`；设计卡保留为“人类可读视图” | KeeperRL `creatures.txt:5-48`；CDDA `copy-from/extend`；Neighborly `definition_compiler.py:26-118` | P0 |
| **CR-04** | 05 §6 | 6 个神话状态表写死在正文（dragon/kraken/cyclops/vulture/jiao/roc） | 抽成 `StateTableDef` RON（`states[{id,on,when,next,altitude,effects}]`），正文只留 1 个示例；按 §6.3 扩到 12–16 个神话生物（冰/蓝/黑/骨龙、利维坦、海蛇、凤凰、麒麟、娜迦、九头蛇） | 本文 §1.3；KeeperRL `spells.txt` 数据化；基线审查 GAP-05 | P0 |
| **CR-05** | 05 §2/§3/§4 全章 | 仍有 `f32`（`hunger/weight/confidence/...`）进入裁决；与 02 §5 的定点铁律冲突（基线 C-02） | 统一改为 Q12 `i32` 定点；阈值/迟滞/权重全部整数；只保留 float 用于渲染插值 | 草案 02 §5；基线审查 C-02 | P0 |
| **CR-06** | 05 §2.2 | 感知字段散落在正文表（`sight_cells/night_sight` 等） | 全部进 `Perception` schema（含 `smell/stealth/eye_height/senses_layers`）；与 §2.2 F 组对齐；校验 `sight_cells ≥ 1` | 本文 §2.2；CDDA `vision_day/vision_night`；KeeperRL 字段风格 | P1 |
| **CR-07** | 05 §4.1 `When` 枚举 | 只有 9 个变体 + `Not/All/Any`（`Seen/Heard/Hunger/Energy/Altitude/Depth/PackAtLeast/Armed/Season/CarrionNear/Night/Day/Wounded`） | 升级为 §3.2 通用 `Condition`（加 `Dist/CanSense/CanContact/HealthPct/Age/InBiome/InWater/Weather/Biome/Resist/HasEffect/Exists/First/Count/Chance/Math`）；旧 9 个保留为语法糖 | 本文 §3.2；CDDA `effect_on_condition`；KeeperRL `CreaturePredicate`；SS14 `EntityCondition` | P0 |
| **CR-08** | 05 §6.1 | 神话生物规则：“不繁殖”；伤口 ≥3 `Rest`、≥6 死亡；无免疫/阶段/光环字段 | `MythDef` 增加 `immune/phases/aura/summon/altitude/rest_sites/state_table`；伤口阈值进数据（`wound_rest/wound_death`）；神话生物 `hunger_start=0.45` 保持 | KeeperRL `RED_DRAGON`（`creatures.txt:1294-1337`）；草案 05 §6.1 | P1 |
| **CR-09** | 05 §7 动作→动画映射 | 11 行动作映射表写死在正文；未覆盖“数百物种”的 LOD0/1 表现 | 动画映射改为 `AnimMap` 数据（action → anim key）；LOD0 只画统计点/群像，LOD1 画一个小图元 + 数量角标；补“变体只换调色板” | 草案 10 的 16×24 上限（GAP-14）；Ashfolk 调色板色槽；DF tiletype variant（`df.d_basics.xml:6146-6155`） | P1 |
| **CR-10** | 05（新增 §1.5 或 §2.0） | 无 LOD 章节；`Fauna` 一律按完整个体循环 | 新增“LOD 0–3 定义 + 升降规则 + 合并闸门（守恒）+ 每类数量预算”（§1.2/§1.3）；明确 `LOD0→1→2` 由关注窗口与相机档位触发 | 本文 §1.2；CDDA `horde_entity`；Veloren rtsim；rim-rs `camera.rs:30-42`；Gaia Maker 每格存量 | P0 |
| **CR-11** | 05（新增 §4.4 或指向 20 章） | 关系表没有规则 DSL 的接入点，也不提“数万规则” | 写明 05 只负责 `ReactionTable` 稀疏行与 `When→Condition` 的子集；通用规则 DSL/索引/批量展开归 20 章；05 引用 20 章的 `RuleDef` | 本文 §3/§4；基线审查 GAP-02/04 | P0 |
| **CR-12** | 03 §4.10 / 04 §9 | 生境判定表 26 条写正文；物种 `habitat` 用字符串列表，但未要求强引用 `biome.ron` | 把 26 条生境规则全部落 `biomes.ron`（已有 `priority`），物种 `habitat` 只允许引用 `biome.ron` 的 id；启动校验“未知群系 → panic”；同步“23 vs 26”计数（C-21） | 草案 03 §4.10；SongsOfFOSS `biomes_load_order`（`biomes-loader.lua:429`）；KeeperRL `content_factory` 校验 | P0 |
| **CR-13** | 03 §4.12 / 04 §9 | 资源分布（林木/矿脉/渔场/草籽）与物种清单彼此独立 | 增加 `biome_fauna.ron`（群系 → 物种权重表），字段仿 CDDA `monstergroup`（`weight/cost_multiplier/starts/ends`）与 DwarfCorp `Biomes.Fauna`（`SpawnProbability/MaxPopulation`）；03 的资源分布可作为刷新权重因子 | `18-cataclysm-dda:data/json/monstergroups/mammal.json:1-30`；`08-dwarfcorp:DwarfCorpContent/World/Biomes/Boreal Forest.json:49-88` | P0 |
| **CR-14** | 04 §9 物种清单 | 只有 40 个物种静态表（“≥30 种”），无模板/生成/校验管线 | 改为“§6.3 的 148 候选清单 + 6 个 `template:*` + 自动生成 `species.ron`”；正文只保留代表物种；物种总数目标上调至 300–600（图鉴可见） | 基线审查 GAP-02/04；本文 §6.1/§6.3 | P0 |
| **CR-15** | 04 §7.1 营养级 | `diet` 只有 `Prey/Plant/...`，假设消费者单一营养级、无环 | 支持杂食（多来源加权）、寄生/共生边；营养级按“最长路径 + 浮动权重”算，环检测保留；`Parasite` 边不计入营养级但计入传播 | 本文 §4.1；SongsOfFOSS 8 类觅食资源（`diet-breadth-model.lua:116-152`）；Thrive 代谢 `Inputs/Outputs` | P1 |
| **CR-16** | 04 §6 账本 | 账本只有物种计数与营养流，无可解释来源 | `Event` 与账本记录增加 `rule_id`/`cause` 字段（“这条死亡是被 R-11 疾病、R-16 亡灵转化还是 R-01 捕猎造成”）；图鉴/个人史可回放“理由” | 本文 §3.1；KeeperRL `Event::Myth` 记 `reason`（草案 05 §6.1 已有）；SHARED_CONTEXT 的“每个生物都有自己的理由” | P0 |
| **CR-17** | 04 §7.2 承载量 | `carrying_capacity = Σ habitat_score × per_cell`，单因子 | 可选升级：引入 SongsOfFOSS 式 NPP（`fruit/seeds/shell/fish/game/fungi` 八类）+ `foraging_efficiency` 超载折算；或 Thrive 式“叶节点能量按适应度份额分配 → `pop = energy/成本`” | `04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:65-155`；`23-thrive:src/auto-evo/simulation/MichePopulation.cs:289-447` | P1 |
| **CR-18** | 04 火/传播 | 04 §4 火蔓延是自回火模型；疾病/文化未涉及 | 抽出通用 `SpreadDef`（`channel/radius/rate/require/block_by/max_infected`）；火用 04 现有参数 + Goblin Camp 风向；疾病用 `StatusEffect.contagion`；文化用事件 + 一跳转告（草案 05 §2.3） | 本文 §4.5；`09-goblin-camp:Source/Mechanism/Fire.cpp:84-88`；`09-goblin-camp:Source/Mechanism/StatusEffect.cpp:28-310`；FMG FlatQueue 预算扩散 | P1 |
| **CR-19** | 04 §8.2 扩散与迁徙 | 迁徙/离开空猎场是硬编码规则 | 改为 `RuleDef(on: Event("season_changed"), …)` / `Tick` 数据规则（§3.4 R-21）；`rhythm` 参数进 `CreatureDef.migration` | 草案 04 §8.2；本文 R-21；Ashfolk `FaunaSystem.#disperse` | P1 |
| **CR-20** | 05/04 全文 | 无“内容版本/迁移/内容哈希”约定 | 在 02 §7（`data_hash`）基础上补：`content_hash`、`migration.ron`（旧 id→新 id，`null` 删除）、Mod 覆盖顺序、热重载仅新世界生效 | SS14 `Resources/migration.yml:1-25`；Mindustry `SaveVersion`（12-mindustry）；CDDA `finalize` | P1 |
| **CR-21** | 05 §8.3 / 14 章 | 三组测试模板存在但无自动化门禁与规则覆盖 | 把 §6.6 的 L1/L2/L3 门禁写进 14 章：schema → 引用 → 三组测试 → `eco-run` smoke → 规则覆盖 → 阈值回归；每条 `Handwritten` 规则必须有夹具 | 本文 §6.6；SS14 `Content.YAMLLinter`；Thrive benchmark；KeeperRL `KeyVerifier` | P0 |
| **CR-22** | 02 §7 / 04 §10.3 / 05 术语 | 02 示例名 `Species(...)`、04 也写 `species.ron`，05 写 `Fauna`/`SpeciesDef`，命名不统一 | 统一术语：内容定义叫 `CreatureDef`（文件 `assets/species/*.ron`），运行期 SoA 叫 `Fauna`（05 §1.2 不变）；`Species` 只作生态学术语；在术语表登记 | 草案 02 §7、04 §10.3、05 §1.2；基线审查 C-05/C-07 | P0 |

### 8.2 开放问题（OQ-01…OQ-12）

1. **OQ-01 智慧种族的归属**：精灵/矮人/兽人走 06 的 `Person` 系统，还是为它们新建独立 `CreatureDef` + 简化 AI？`[建议]` 用“`CreatureDef` 定义种族共享属性 + 复用 06 个体系统”；需要主进程裁决 06 章与 20 章边界。
2. **OQ-02 “规则条数”口径**：按顶层 `RuleDef` 计（约 800–1,200）还是按编译展开后的可求值条目计（约 2–5 万）？对外宣传与验收指标需统一口径。
3. **OQ-03 DSL 是否需要脚本逃生舱**：KeeperRL/SS14/CDDA 都没有通用脚本 VM；Porcupine 用 Lua/Mono 但加载期无法校验字符串函数名。`[建议]` 20 章主线只允许闭合变体 DSL；Mod 想写脚本走“Lua 沙盒（仅事件回调）+ 限权”。
4. **OQ-04 热重载**：进行中的世界是否允许替换规则表？CDDA `finalize` 后只读、KeeperRL 无热重载、SS14 YAML Linter 是启动期。`[建议]` 仅新世界生效，旧世界记录 `data_hash`。
5. **OQ-05 规则优先级来源**：作者手写 `priority` 还是编译器按 specificity（标签越具体越优先）自动推导？`[建议]` 显式 priority 为主，另加“更具体的 tag 规则优先 +1 档”作为默认。
6. **OQ-06 LOD 阈值与守恒**：LOD1→2 物化/合并的粒度（每次 1 群？1 批？）与账本误差允许值？需 04 章账本与 13 章预算共同定。
7. **OQ-07 Auto-Evo 是否进入主线**：Thrive 的 Miche 生态位树 + 变异是强力的长期演化，但与“手工设计的 148 物种图鉴”冲突；`[建议]` P2 作为可选模式（“演化世界”开关），默认关闭以保图鉴稳定。
8. **OQ-08 疾病模型粒度**：个体级 `StatusEffect`（LOD2）与群体级 SIR 统计（LOD0）如何桥接？最先做“个体级 + 区域计数”的双层。
9. **OQ-09 元素反应规模**：是“12 元素 × 12 元素”稀疏表还是“元素 × 状态”通用反应（如 `wet`+`lightning`）？`[建议]` 后者为主，前者只对 `fire/water/ice/lightning` 四种做特例。
10. **OQ-10 本地化语言集**：先 zh-CN + en 两种（§2.6），还是更多？每条 Local Key 的缺省回退策略（回退到 en 还是显示 key）。
11. **OQ-11 内容工作量估算**：148 物种 × 0.5–2 人日 + 1,000 规则 × 0.2 人日 + 校验器 2–3 人周 ≈ 25–40 人周（`[设计估算]`）；是否接受，还是进一步靠程序生成（如 CDDA 式 `copy-from` 变体批量生成）压到 15 人周？
12. **OQ-12 与 21/22 章的接口**：天气/灾害（21 章）产生 `Weather`/`Hazard` 事件为 `WeatherMod` 供货；宏观历史（22 章）消费 `Event::Myth`/`Event::Rule`；需定义 `Event` 的对外 schema（字段、版本、TTL）。

---

## 9. 证据锚点索引（按项目，≥40 条）

> 格式：`project_id:路径:行号`（相对 `repos/<id>/`；`reports/` 下的锚点以 `reports/` 开头）；“内容”为本文引用该锚点的要点。所有路径已在 2026-12-17 用只读命令核验存在。

### 9.1 生物定义与内容数据

| # | 锚点 | 内容 |
|---:|---|---|
| A-01 | `07-keeperrl:data_free/game_config/creatures.txt:5-48` | `KEEPER_MAGE` 完整字段（`attr/body/permanentEffects/aiType/spells/inventory`）；268 个顶层定义、111 处 `inherit` |
| A-02 | `07-keeperrl:data_free/game_config/creatures.txt:50-88` | `Def AdventurerEquipment(...)…End` 宏 + `ADVENTURER_MAGE inherit "KEEPER_MAGE"` + `append` |
| A-03 | `07-keeperrl:data_free/game_config/creatures.txt:316-350` | `UNICORN`：`body.type=FourLegged LARGE`、`companions{count:5,summonFreq:0.03}`、`spells="advanced healing"` |
| A-04 | `07-keeperrl:data_free/game_config/creatures.txt:1294-1337` | `RED_DRAGON`：`FIRE_IMMUNITY/STEED/REGENERATION`、`spells: fire breath`、`drops: RedDragonScales`、`hatedByEffect=HATE_DRAGONS` |
| A-05 | `07-keeperrl:data_free/game_config/buffs.txt:1-12` | `SUPER_BONUS`：`startEffect/endEffect/tickEffect`、`combatConsumable/canWishFor/color`（76 条 buff） |
| A-06 | `07-keeperrl:data_free/game_config/buffs.txt:27-37` | `Def ATTR_BUFF(...)` 宏化 Buff 定义 |
| A-07 | `07-keeperrl:data_free/game_config/spells.txt:28-34` | `group healing`：`effect = Name ... Area 2 Filter Not Enemy Heal { FLESH }` 组合子 |
| A-08 | `07-keeperrl:effect_type.h:435-543` | `EFFECT_TYPES_LIST`（`X(Escape,0)…`）80+ 效果变体 |
| A-09 | `07-keeperrl:creature_predicate.h:24-120` | `SIMPLE_PREDICATE(Rider/Hidden/Indoors/Night/Spellcaster/Humanoid/…)` 谓词变体 |
| A-10 | `07-keeperrl:pretty_archive.cpp:378-436` | `inherit`/`append` 文本 DSL 解析 |
| A-11 | `07-keeperrl:content_factory.cpp:329-492` | `readData` + `KeyVerifier` 键校验 + 加载/交叉引用检查 |
| A-12 | `18-cataclysm-dda:data/json/monsters/bird.json:3-18` | `abstract: mon_bird_flying_base` + `copy-from` + `delete.flags` + `extend.move_skills` |
| A-13 | `18-cataclysm-dda:data/json/monsters/mammal.json:1027` | `mon_deer`（`hp:65`、`fear_triggers`、`reproduction`、`baby_flags`） |
| A-14 | `18-cataclysm-dda:data/json/monsters/mammal.json:2756` | `mon_wolf`（`morale:20`、`reproduction baby_count:6/baby_timer:365`、`anger_triggers`、`armor`、`zombify_into`） |
| A-15 | `18-cataclysm-dda:data/json/monsters/monster_goals.json:1-40` | `behavior { strategy:"sequential", conditions:[{predicate, invert_result, argument}], goal }` |
| A-16 | `18-cataclysm-dda:data/json/monsters/monster_flags.json:1-60` | `monster_flag` 枚举（`SEES/HEARS/WARM/HAS_MIND/BASHES…`） |
| A-17 | `18-cataclysm-dda:data/json/monsters/fungus_zombie.json` | `mon_zombie_dusted`：`upgrades{age_grow,into}`、`proportional`、`relative`、`extend` |
| A-18 | `18-cataclysm-dda:data/json/monstergroups/mammal.json:1-30` | `monstergroup`：`monsters[{monster,weight,cost_multiplier,starts,ends}]` |
| A-19 | `18-cataclysm-dda:data/json/monsterdrops/zombie.json:1-25` | `item_group`（`prob`、`count` 区间、嵌套 `distribution`）死亡掉落 |
| A-20 | `18-cataclysm-dda:data/json/effects.json:1-60` | `effect_type` 状态效果（`rating:"bad"`、`flags:["CANNOT_MOVE"]`、`remove_message`） |
| A-21 | `18-cataclysm-dda:data/json/monster_special_attacks/feral_weapon_attacks.json:10-30` | `monster_attack`（`cooldown/accuracy/range/damage_max_instance/condition: test_eoc`） |
| A-22 | `18-cataclysm-dda:src/generic_factory.h:139-584` | 数据工厂（继承/延迟解析/校验/`string_id` 版本缓存，`:167-182`、`:245-286`、`:948-1019`） |
| A-23 | `18-cataclysm-dda:data/json/damage_types.json:1-21` | `damage_type`（`physical`、`immune_flags.character:["BASH_IMMUNE"]`） |
| A-24 | `14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:144-157` | `Parents`、`Abstract`、`Components`（原型继承） |
| A-25 | `14-space-station-14:Resources/Prototypes/Entities/Mobs/NPCs/carp.yml:1-90` | `BaseMobCarp`：`parent` 数组、`HTN rootTask`、`MobThresholds`、`ToolRefinable`、`MeleeWeapon` 伤害类型 |
| A-26 | `14-space-station-14:Resources/Prototypes/Entities/Mobs/base.yml:1-60` | `BaseControllable/BaseMob` 抽象父原型 |
| A-27 | `14-space-station-14:Content.Shared/EntityEffects/EntityEffect.cs:23-45` | `Conditions`、`MinScale`、`Probability = 1.0f` |
| A-28 | `14-space-station-14:Content.Shared/EntityEffects/SharedEntityEffectsSystem.cs:113-135` | `TryApplyEffect`：`MinScale → Probability → TryConditions → ApplyEffect` |
| A-29 | `14-space-station-14:Content.Shared/Chemistry/Reaction/ReactionPrototype.cs:24-68` | `Reactants/Products/MaximumTemperature/Effects` |
| A-30 | `14-space-station-14:Content.Shared/Chemistry/Reagent/ReagentPrototype.cs:25,173-182` | `Metabolisms`、`ReactiveEffects`、`PlantMetabolisms` |
| A-31 | `14-space-station-14:Resources/migration.yml:1-25` | 旧原型 id → 新 id 映射（`null` 删除） |
| A-32 | `06-rim-rs:crates/rimworld_defs/src/inherit.rs:39-131` | `merge_into`：`Inherit="False"` 替换、`<li>` 追加、按名递归合并、`Name/ParentName/Abstract` 不继承 |
| A-33 | `06-rim-rs:crates/rimworld_sim/src/hash.rs:8-39` | `hash_combine_int`、`hash_offset(id)`、`is_tick_interval` |
| A-34 | `06-rim-rs:crates/rimworld_sim/src/camera.rs:30-42` | `ZoomRange::{Closest,Close,Middle,Far,Furthest}` |
| A-35 | `06-rim-rs:crates/rimworld_sim/src/think.rs:222-575` | ThinkTree 解释器（`PrioritySorter`、`SubtreesByTag` 等） |
| A-36 | `08-dwarfcorp:DwarfCorpContent/World/Races/Herbivore.json:1-19` | 种族：`EatsPlants/CreatureTypes/NaturalEnemies/IsIntelligent/IsNative` |
| A-37 | `08-dwarfcorp:DwarfCorpContent/World/Races/Carnivore.json:1-16` | `EatsMeat/EatsPlants/BecomeWhenEvil` |
| A-38 | `08-dwarfcorp:DwarfCorpContent/World/Classes/Bat.json:1-58` | 生物类：`Weapons[DamageAmount/Range/Mode/RechargeRate/DiseaseToSpread:"Rabies"]`、`Levels[BaseStats/XP]` |
| A-39 | `08-dwarfcorp:DwarfCorpContent/World/Biomes/Boreal Forest.json:49-88` | 群系 `Fauna[{Name,SpawnProbability,MaxPopulation}]` + `Vegetation` + `Temp/Rain` |
| A-40 | `08-dwarfcorp:DwarfCorpContent/Entities/Skeleton/skeleton.json:1-27` | 实体：`Race/Size/IsFlammable/SenseRange:"20 5 20"/CanSleep/CanEat/Tags` |
| A-41 | `08-dwarfcorp:DwarfCorp/World/Events/Scheduler.cs:10-148` | 难度预算事件导演（`CurrentDifficulty/TargetDifficulty/DecayPerHour=0.5/MinSpacingHours/MaxSpacingHours`） |
| A-42 | `09-goblin-camp:Library/gcamp_core/creatures.dat:1-130` | 46 个 `npc_type`；`tags/AI/stats{speed,health,dodge,size}/resistances{physical,magic,poison,bleeding}/attack{damage:"1d10+5",cooldown,statusEffects,effectChances}/spawnAsGroup/death/faction`（`troll` 在 `:59-95`） |
| A-43 | `09-goblin-camp:Library/gcamp_core/factions.dat:1-98` | `faction_type`：`goals=["steal","steal","steal"]`、`goalSpecifiers`、`activeTime`、`friends`、`aggressive/coward`（`Kobolds` 在 `:44`） |
| A-44 | `09-goblin-camp:Library/gcamp_core/spells.dat:22-30` | `spell_type "fireball"` 数据化法术 |
| A-45 | `09-goblin-camp:Library/gcamp_core/names.dat:1-16` | 按种族的前/中/后音节与 `rules = "$s$30m$e_$50p, ..."` 命名生成 |
| A-46 | `09-goblin-camp:Source/Mechanism/StatusEffect.cpp:28-310` | 状态效果 `cooldown/statChanges/resistanceChanges/damage/contagionChance(:35,64,270)/applicableResistance` |
| A-47 | `09-goblin-camp:Source/Mechanism/Fire.cpp:84-88` | 火蔓延方向由 `Map::GetWindDirection()` 8 向偏移 |
| A-48 | `27-neighborly:src/neighborly/defs/base_types.py:35-47` | `ContentDefinition{definition_id, variants, extends, is_template, tags}` |
| A-49 | `27-neighborly:src/neighborly/defs/definition_compiler.py:26-118` | `compile_definitions` / `_process_definition`：继承合并、`父ID.变体名`、标签并集 |
| A-50 | `27-neighborly:src/neighborly/defs/defaults.py:111-141` | `DefaultSpeciesDef`：四年龄段 + `lifespan` + `can_physically_age` |
| A-51 | `27-neighborly:src/neighborly/effects/effects.py:27-249` | 四效果：`StatBuff / IncreaseSkill / AddLocationPreference / AddSocialRule`，`apply/remove` 可逆 |
| A-52 | `27-neighborly:src/neighborly/preconditions/defaults.py:15-154` | 六前置条件：`HasTrait/TargetHasTrait/SkillRequirement/AtLeastLifeStage/TargetIsSex/TargetLifeStageLT` |
| A-53 | `27-neighborly:src/neighborly/plugins/data/traits.json` | 51 条特质（`effects+preconditions+probability+conflicts_with+inheritance_chance_*`）+ `human` 物种 |
| A-54 | `27-neighborly:src/neighborly/life_event.py:288-318` | `get_probability`：算术平均 + 零否决 |
| A-55 | `27-neighborly:src/neighborly/systems.py:782-835` | `LifeEventSystem`：阈值 0.5 后加权抽签（`EVENT_PROBABILITY_THRESHOLD` 在 `:795`） |
| A-56 | `23-thrive:simulation_parameters/microbe_stage/bio_processes.json` | 29 个代谢过程 `{Inputs, Outputs, IsMetabolismProcess}`（如 `respiration`: oxygen 1 + glucose 0.1 → atp 70 + carbondioxide 1） |
| A-57 | `23-thrive:simulation_parameters/microbe_stage/compounds.json` | 15 个化合物（`IsCloud/CanBeInitialCompound/Colour`） |
| A-58 | `23-thrive:simulation_parameters/microbe_stage/membranes.json` | 6 种膜：`PhysicalResistance/ToxinResistance/MovementFactor/OsmoregulationFactor` |
| A-59 | `23-thrive:simulation_parameters/microbe_stage/organelles.json` | 32 个细胞器（`Processes/FeatureTags/Density/UnlockConditions/AvailableUpgrades`） |
| A-60 | `23-thrive:src/auto-evo/Miche.cs:213-309` | `InsertSpecies` 生态位插入/剪枝 |
| A-61 | `23-thrive:src/auto-evo/simulation/MichePopulation.cs:289-447` | 叶节点能量按适应度份额 → 种群 |
| A-62 | `01-ashfolk:src/content/animals.ts:19-152` | `AnimalDefinition` 18 字段 × 5 物种 `ANIMALS` 表 |
| A-63 | `01-ashfolk:src/simulation/fauna/fauna.ts:154,536,799-824` | `FaunaSystem`、`#steerHerd`、`#breed`（`maximumHerdSize`）、`#disperse` |
| A-64 | `01-ashfolk:src/simulation/fauna/beast-instincts.ts:245` | `BeastInstincts` 群猎 |
| A-65 | `01-ashfolk:src/content/powers.ts:1-80` | zod 参数元数据（`label/description/default/min/max/step/unit`）驱动 UI |
| A-66 | `04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:65-155` | `foraging_efficiency`(:65)、`total_production`(:79)、`net_foraging_production`(:116) 八类觅食资源 |
| A-67 | `04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-472` | `biomes_load_order` 42 群系第一匹配 |
| A-68 | `25-fantasy-map-generator:src/model/society/cultures-generator.ts:1870-1878` | `FlatQueue` + `maxExpansionCost = cells × 0.6 × growthRate` |
| A-69 | `32-worldbox-mcp:docs/game-api-notes.md:192` | `spawnNewUnit(id, tile, spawnSound, miracle, spawnHeight, Subspecies, giveOwnerlessItems, adult)`；`ActorAsset.kingdom_id_wild` |
| A-70 | `32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Discovery/ListActorsCommand.cs:15-24` | `ActorAsset` 反射字段：`id/race/subspecies/asset_type/base_health/base_damage/base_speed/water_walking` |
| A-71 | `32-worldbox-mcp:reports/32-worldbox-mcp/REPORT.md:295,305` | ~322 ActorAsset / 339 GodPower；无二级索引线性 `query_actors`（反例） |
| A-72 | `36-df-structures:df.personality.xml:1408-1413` | `personality_needst{focus_level 0..400, need_level}` |
| A-73 | `36-df-structures:df.creaturebody.xml:2-15` | `unit_attribute{value, max_value 2000, improve_counter, rust…}` |
| A-74 | `36-df-structures:df.d_basics.xml:685` | `emotion_type` 枚举（170 项） |
| A-75 | `10-project-porcupine:Assets/StreamingAssets/Data/Need.xml:1-26` | 需求 XML：`GrowthRate/RestoreNeedFurnitureType/Damage/CompleteOnFail/HighToLow/Action event=OnUpdate` |
| A-76 | `10-project-porcupine:Assets/StreamingAssets/Data/GameEvents.xml:1-10` | `GameEvent{Repeats, Precondition FunctionName, OnExecute FunctionName}` |
| A-77 | `28-cultivation-world-sim:reports/28-cultivation-world-sim/SUMMARY.md` | 动作注册表 `PARAMS/PARAM_OPTION_SOURCES/IS_MAJOR/COOLDOWN`（`src/classes/action/action.py:47-283`） |
| A-78 | `16-veloren:reports/16-veloren/SUMMARY.md` | `rtsim` `Loaded/Simulated` 双模式、`(seed+tick)%10` 错峰、Action 组合子 |
| A-79 | `02-gaia-maker:reports/02-gaia-maker/SUMMARY.md` | 每格每体型 `Animal` 存量 `n∈0..1`、32 种动物只加 RON+PNG+文案 |
| A-80 | `20-powder-toy:reports/20-powder-toy/SUMMARY.md` / `21-sandspiel:reports/21-sandspiel/SUMMARY.md` | 元素表 + 四阈值相变 + 概率门；4 字节 `Cell{species,ra,rb,clock}` |
| A-81 | `12-mindustry:reports/12-mindustry/SUMMARY.md` | 存档内容头重映射 `SaveVersion`（`SaveVersion.java:64-88,627-676`） |
| A-82 | `14-space-station-14:reports/14-space-station-14/DEEP_DIVE_content_subsystems.md:342-353` | 反应缓存双 `FrozenDictionary`、`MaxReactionIterations=20` |
| A-83 | `14-space-station-14:reports/14-space-station-14/SUMMARY.md` | 2,218 个原型 `.yml`、1,250 个 `.ftl`、11,537 个实体原型（YAML 35.2 万行） |

### 9.2 关键数字（可复算，2026-12-17 只读脚本）

| 数字 | 值 | 来源 |
|---|---:|---|
| KeeperRL `creatures.txt` 顶层定义 / `inherit` / buffs / spells / enemies | 268 / 111 / 76 / 117 / 128 | `repos/07-keeperrl/data_free/game_config/` |
| CDDA `data/json/monsters/*.json` `MONSTER` 条目 / `copy-from` / `special_attacks` / `species` / `upgrades` | 1,213 / 827 / 551 / 445 / 540 | 只读 Python 统计 `repos/18-cataclysm-dda/data/json/monsters/` |
| Goblin Camp `creatures.dat` `npc_type`（`HostileAnimal 26 / HungryAnimal 6 / PeacefulAnimal 12 / PlayerNPC 2`） | 46 | `repos/09-goblin-camp/Library/gcamp_core/creatures.dat` |
| DwarfCorp `World/Classes` / `World/Biomes` / `World/Races` JSON | 33 / 13 / 10 | `repos/08-dwarfcorp/DwarfCorpContent/World/` |
| Thrive compounds / bio_processes / membranes / organelles / biomes | 15 / 29 / 6 / 32 / 14 | `repos/23-thrive/simulation_parameters/microbe_stage/` |
| Ashfolk `ANIMALS` 物种数 | 5 | `repos/01-ashfolk/src/content/animals.ts` |
| Neighborly `traits.json` 特质数 | 51 | `repos/27-neighborly/src/neighborly/plugins/data/traits.json` |
| SS14 `Resources/Prototypes/**/*.yml` / `Resources/Locale/**/*.ftl` | 2,218 / 1,250 | `repos/14-space-station-14/Resources/` |
| SongsOfFOSS `Biome:new` 数 / `biomes_load_order` | 42 | `repos/04-songs-of-foss/sote/game/raws/biomes-loader.lua:429` |
| WorldBox 0.51.x `ActorAsset` / `GodPower`（第三方反射） | ~322 / ~339 | `32-worldbox-mcp:reports/32-worldbox-mcp/REPORT.md:295` |

---

## 10. 置信度、覆盖缺口与未验证项

**置信度**
- **高**：KeeperRL / CDDA / SS14 / rim-rs / Goblin Camp / DwarfCorp / Thrive / Neighborly / Ashfolk / SongsOfFOSS 的数据文件结构与字段（均直接读 `repos/` 核验，统计数字可复算）。
- **中**：WorldBox 内部对象模型（`32-worldbox-mcp` 为第三方反编译笔记，非官方源码，见其 README/`docs/game-api-notes.md` 自述）；`DwarfCorp/WorldManager` 等运行期行为（来自其 `SUMMARY.md` 与报告，未运行）。
- **低/未验证**：本文 §3.5/§6.1/§7.2/§6.7 的规模与性能数字为 `[设计估算]`，未在真实 `wb_sim` 上 profiling；`LOD 0–3` 阈值、`tag_bits` 64 个热标签的选型、`pair_cache` 命中率均为 `[推断]`。

**覆盖缺口**
1. 未系统调研商业游戏（RimWorld 本体 XML、WorldBox 源码）——仅通过 rim-rs（复刻 RimWorld Defs 语义）、worldbox-mcp（反射视野）间接取证；RimWorld 的 `Comp`/`Hediff`/`ThingDef` 完整字段体系未展开，后续可补。
2. 未精读 Goblin Camp 的 NPC 状态机主循环（`Source/Entity/NPC.cpp` 3,635 行，`NPC::Think()` 约 1,000 行）——只取数据层，行为层结论来自其 SUMMARY/ESSENCE。
3. 未展开 `data/json/monsters/*.json` 之外的 CDDA 怪物数据（如 `monstergroup` 的 28 个文件全量、`monster_weakpoints` 等）；未对 1,213 条全部做语义核验。
4. 生态演化（Thrive Auto-Evo / Miche / 选择压力）只读其数据与 `MichePopulation` 主函数，未做参数敏感性实验。
5. 文化/宗教传播只取 FMG 的 FlatQueue 扩张与 Neighborly 的事件/关系，尚无“生物 × 文化”的专门规则样本；留给 22 章。
6. 未验证 RON 在 5 万条规则规模下的编译/加载时间（预计 < 1 s，需实测）。
7. 未讨论联机/回放下规则求值的确定性细节（跨平台浮点禁用后，定点与排序是关键；留给 12/23 章）。
8. 美术/动画只给方向（变体换色、LOD0/1 统计图元），像素规格留给 10/25 章。

**建议的下一步验证（P0）**
- 在 `wb_data` 原型里实现 `CreatureDef` + `extends/patch/variants` 的最小 schema 与 `validate()`，用 §6.3 的 10 个物种 + §3.4 的 10 条规则跑通编译；
- 跑 `wb_headless --bench` 测 §7.2 的估算 vs 实测（目标误差 < 2×）；
- 与主进程确认 §8.2 的 OQ-01（智慧种族归属）、OQ-02（规则条数口径）、OQ-04（热重载）三项后再冻结 20 章大纲。

---

## 11. 读完必须能回答（自测 10 问）

1. 为什么分类学不直接用单一枚举？`tags` / `niche` / `myth_tier` / `LOD` 各自驱动了什么（预算、决策模型、状态机、架空规则）？
2. LOD 0/1/2/3 的表示、更新频率与典型数量预算分别是什么？`LOD1→2` 物化时如何保证与 04 章账本守恒（`closing == live`）？
3. `CreatureDef` 定义头里 `extends / patch / variants / tags` 的合并语义（标量覆盖、列表替换除非 `append/delete`、`父ID.变体名`、父标签并集）是什么？与 KeeperRL `inherit/append`、CDDA `copy-from/extend`、rim-rs `Inherit="False"` 的对应关系？
4. 为什么主格式选 RON 而不是 YAML/JSON？TOML/JSON 各自在管线里扮演什么角色？
5. 规则 DSL 的 `on / when / then` 三原子各解决什么问题？举一个“事件驱动”和“周期 Tick 规则”的例子，并说明后者如何用哈希错峰摊平成本。
6. “数万条规则”里手写量是多少？`Derived` 规则如何从标签对模板展开、又如何在 `rule_id` 里保留可解释的来源？
7. 交互矩阵的六类关系分别存在哪（`ReactionTable` 稀疏行 / `StatusEffect.contagion` / `armor` 通道 / `element_reactions`）？`Symbiosis/Parasite` 为什么是草案 05 关系表里缺失的？
8. 事件总线 + 标签倒排 + `pair_cache` + 空间桶四件套分别把什么复杂度从 O(N×M) 降到了什么？
9. 三层内容门禁（L1 schema / L2 引用与 lint / L3 三组测试 + `eco-run` smoke + 规则覆盖）各自抓什么缺陷？各给一个来自参考项目的教训（KeeperRL/Neighborly/CDDA 各一）。
10. §8.1 的 CR 清单中，哪 5 条是“不改就无法支撑数百生物 × 数万规则”的 P0（提示：CR-01/02/03/04/10/11/13/14/16/21/22 中挑）？选一条说明改法对其下游章节（09/13/14/22）的连带影响。

---

*—— 文档结束。本文仅写入 `synthesis/blueprint/research-content-creature-rules.md` 与配套 `-SUMMARY.md`，未改动蓝图正文与其他任何文件。*


