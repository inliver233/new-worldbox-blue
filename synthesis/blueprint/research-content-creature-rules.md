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
| 6 | 元素生物 | `elemental` + `fire/water/earth/air/ice/lightning` 标签，tier 2 | 2 | 元素领主 3 | 0–40（事件/召唤） | 短命、由环境或法术召唤；遇克制元素坍缩/蒸发（§4 元素反应）；参考 Goblin Camp `fire elemental/raw golem/fired golem`（`creatures.dat:1008,1036,1115`）。 |
| 7 | 巨兽 | `body_class huge/colossal`，tier 2 | 2 | 可（ specie 唯一则 3） | 1–12 | 猛犸/巨鲸/巨龟/巨猿/巨鹰/利维坦；高血量、低密度；参考 Goblin Camp `mumak/mastodon/Baluchitherium`（`creatures.dat:1103-1160`）。 |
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
| **B. 基础属性** | `hp` | `u32` | 由 `body_class` 档 | 生命值 | CDDA `hp`（`mammal.json` `mon_deer hp=65`）；KeeperRL `attr DEFENSE` |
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
| **F. 感知** | `sight_cells` / `hearing_cells` / `night_sight` / `smell` / `stealth` | `u16` / `Q12` | 6 / 5 / 0.6 / 0 / 0 | 对应草案 05 §2.1–2.3 | 草案 05 §2；KeeperRL 无 vision 字段但 `permanentEffects` 可加；CDDA `vision_day/vision_night`（`mammal.json` `mon_deer`） |
| | `eye_height` | `Q12`（=size×0.8） | 自动 | 视线遮挡判定（草案 05 §2.1） | 草案 05 §2.1 |
| | `senses_layers` | `bitflags`（Ground/Water/Bed/Air/Cave/Sky） | 按层 | 层兼容 | 草案 05 §2.4 |
| **G. 社会/阵营** | `faction` | `FactionId` | `wild` | 初始阵营/野生归属 | `32-worldbox-mcp:docs/game-api-notes.md:192`（`kingdom_id_wild`）；Goblin Camp `faction="Trolls"` |
| | `temperament` | `{aggression: i8, morale: i8, courage: Q12}` | 0 | 触发攻击/逃跑的基线 | CDDA `aggression` / `morale`（`mammal.json` `mon_deer aggression:-99 morale:-5`） |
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

