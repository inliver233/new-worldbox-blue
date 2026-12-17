# 《新世界盒》内容世界观设计文档（CONTENT_WORLD_LORE）——默认世界设定 / 文明 / 宗教 / 历法 / 命名 / 编年史模板

> **版本**：v1.0（2026-12-17）。**用途**：蓝图第 21 章（天气灾害与神话神力）、第 22 章（宏观历史与涌现叙事）、第 20 章（内容数据大全）与第 25 章（美术管线）的内容侧种子；内容生产（种族/宗教/神祇/命名/编年史文本/神力图标）直接取用本文件与 `synthesis/blueprint/data/lore.sample.ron`。
> **上游口径（只读）**：`synthesis/CONFLICT_ADJUDICATION.md`（A-01…A-03、C-01…C-04、D-01…D-10，尤其 D-05 经济 / D-07 生态 / D-02 确定性 / DR-05 常量）；`synthesis/TERMINOLOGY_GLOSSARY.md`（统一用词 T01–T158）；`synthesis/blueprint/SHARED_CONTEXT.md`；`research-humans-labor-civ-economy.md`（§4.5 文化/宗教/语言/命名、§4.8 编年史）；`research-weather-disaster-powers.md`（§4 神力、§5 神话）；`research-content-creature-rules.md`（§1 六轴、§6.3 候选清单 K 类）；`research-worldgen-climate-gridphysics.md`（§3.5 群系、§5.2–5.3 参数）；`volumes/02`、`volumes/04`；`ART_CONTENT_PIPELINE_PLAN.md`（五轴复用、Mythic 规格）；`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names*.md`（命名两步法）。
> **证据与标注**：凡引用上游事实均带 `[依据: 路径:行号]` 或 `[裁决: XX]`；本文件**新设计**的专名、数值、文本模板一律标 `[设计初值]`（可调参数，落地前须过内容 lint 与平衡表）；推断标 `[推断]`。禁止把 `[设计初值]` 写成实测。
> **三条硬原则**：① **不引入魔法黑箱**——一切超凡现象都经既有规则通道（`PowerOp` / `Modifier` / 神话生物状态机 / `Relic`）发生并可解释、可回放；② **不改已裁决常量与字段**——不新增每格字节、不新增与 400/100/40 tick 冲突的调度周期、不引入浮点裁决；③ **每条设定必须可落地**——每条种族/宗教/神祇/节日/传说/故事模式都给出数据 id、规则落点、事件/Fact 键、美术复用轴与本地化文本键，不留纯散文。

---

## 0. 总则：文档定位、口径与使用方式

### 0.1 一句话结论

默认世界「**初火界**」是一个**没有法力条、没有黑箱魔法**的沙盒：超凡只以「**神祇（Deity）— 信仰（Faith）— 神恩（Favor）— 神力（PowerOp）**」四件事存在；文明由 12 个可玩/可出现的智慧种族（文化原型）× 7 个时代 × 26 个群系 × 12 个信仰 × 14 位神祇驱动；历史由 `EventRecord → ChronicleEntry → StoryThread` 三层数据沉淀，命名由 `Meaning → NameBase` 两步纯函数生成。所有内容写入 `wb_data` 的 RON 原型库（`lore.ron / races.ron / faiths.ron / deities.ron / eras.ron / calendar.ron / name_bases.ron / story_patterns.ron / chronicles.ron / dooms.ron / origin_myths.ron`），启动期 `validate()` 校验，模拟代码中不得出现 `if faith == "…"` 式分支。

### 0.2 与已裁决口径的一致性清单（本文不得越过）

| # | 议题 | 已裁决 / 权威口径 | 本文落实方式 | 锚点 |
|---|---|---|---|---|
| 1 | 时间常量 | `1 格 = 4 m`、`10 tick/s = 1×`、`400 tick = 1 年`、`DAY_TICKS = 240` | 历法以 400 tick/年、100 tick/季为权威；`月 = 40 tick` 与 `刻 = 10 tick` 仅作显示层派生；`日 = 240 tick` 是昼夜相位周期，**不是**历法日（§5.1 详述） | `CONFLICT_ADJUDICATION.md:45`（DR-05）；`volumes/04-…md:45` |
| 2 | 周期注册表 | 40（经济周期/0.1 年）、100（季）、120（政治）、400（年）、4000（十年） | 节日/仪式只挂 100/400 tick；账期月复用 40 tick 经济周期；不新增任何调度周期 | `research-humans-labor-civ-economy.md:63-80` |
| 3 | 每格热层 | 16 B `TerrainBase`，`biome u8` 单标签，`state` 为火/冰唯一权威 | 群系是 `biome: u8` 单标签（26 条规则），**不为种族/文化/信仰增加每格字段**；覆盖层（文化/信仰/种族分布）只做 `Overlay` 只读派生 | `CONFLICT_ADJUDICATION.md:8,59`（A-01/D-01） |
| 4 | 群系判定 | 显式 `priority` 降序 + 命中即 `break` + 唯一 `fallback`；「后者覆盖」是 `04-songs-of-foss` 的事实，自研改显式优先级；陆地兜底语义对应 `rocky-wasteland` | §1.2 给出 26 条规则（16 陆地 + 10 水体/冰）的 id/中文名/特征/落点；`rocky-wasteland` 由 `badlands` 或新增 `wasteland` 的 priority 表达 | `CONFLICT_ADJUDICATION.md:65`（D-07）；`volumes/02-…md:500,515`；`research-worldgen-climate-gridphysics.md:405-420` |
| 5 | 生态 | 三层生态；默认不跑 Auto-Evo；随机 `hash(worldSeed, 用途, 代, 区域, 物种)` | 种族/群系承载量与食性引用 `SpeciesDef` 与 `pft_mix` 派生；不新增生态字段；神话生物不繁殖、不计承载量 | `CONFLICT_ADJUDICATION.md:65`（D-07）；`research-content-creature-rules.md:1039-1040` |
| 6 | 经济 | T0 库存池 → T1 市场（16 商品 `GoodMap`）→ T2 商队/Coin → T3 税—国库—稳定度；不做一般均衡 | 各种族「特产」一律落在 16 商品集合内（`Grain, Flour, Bread, Meat, Fish, Hide, Wood, Plank, Stone, Ore, Ingot, Tool, Weapon, Cloth, Coin, Luxury`）；节日只改需求权重/满意度，不改价格公式 | `CONFLICT_ADJUDICATION.md:63`（D-05）；`volumes/04-…md:553` |
| 7 | 确定性 | L1 同构建同平台同种子逐字节一致；`f32` 不进裁决；随机全部 `stream(seed, SystemId, …)` | 命名用 `SystemId::NAMING`；节日/天谴用 `FAITH/DOOM`；故事筛选纯函数无随机（仅模板变体用 `SIFT` 流） | `CONFLICT_ADJUDICATION.md:60`（D-02）；`volumes/04-…md:432-441` |
| 8 | 个体 AI | 可见个体效用/权重 + 纯数据 Job；离屏注册式人生事件（带冷却/互斥/索引）；HTN 仅关键个体 | 各种族职业/兵种只引用 `JobKind` 与 `LifeEventDef`，不新增 AI 范式；文化价值（8 维）只进考虑项权重与兼容度 | `CONFLICT_ADJUDICATION.md:52`（C-01） |
| 9 | 超凡通道 | 神力= `CommandKind::Power(PowerOp)`，`resolve`（纯）与 `apply`（唯一写入）同源；信仰的奇迹/天谴也走同一通道 | §1.3、§4、§7 全部按此建模；无第二套「法术系统」 | `research-weather-disaster-powers.md:776-824,1095-1130` |
| 10 | 美术复用 | 五轴 `{template, palette_series, parts, scale, anims}`；9 体型模板；智慧种族复用 `biped_m` + 部件/ramp | §3 每个种族给出五轴取值；不新建全身帧模板 | `ART_CONTENT_PIPELINE_PLAN.md:223-233` |
| 11 | 术语 | 群系 / 神力（GodPower）/ 编年史（Chronicle）/ 故事筛选（StorySifting，自建）/ 观察者投影 / 生境 | 全文使用统一用词；`生境` 仅指 `biome` 26 个 id 的统称，与「群系」同义，首次出现写「群系（生境）」 | `TERMINOLOGY_GLOSSARY.md` T25/T113/T102/T103/T134/T139 |
| 12 | 尺度和换算 | 瓦片级扩散 `p = v(m/s) / 40` | 任何神话生物/灾害移动与节庆「巡游」只引用既有换算；文本中不写「每 tick 一格」 | `CONFLICT_ADJUDICATION.md:22`（A-03） |

### 0.3 设定落点五元组（每条内容的最小交付）

内容生产每新增一条设定（一个种族、一位神祇、一条节日、一个故事模式），必须同时给出五件事，缺一不得入库：

1. **Rule（规则）**：引用或参数化的现有规则字段（`RaceDef` / `FaithDef` / `FestivalDef` … 的 RON 字段与取值）；
2. **Data（数据 id）**：全局唯一的 snake_case id 与所属原型文件，以及外键（引用哪些 `BiomeId` / `PowerId` / `EventKind` / `NameBaseId`）；
3. **Event（事件/Fact）**：会写入 `Fact` / `ChronicleEntry` 的 kind 与 `text_key + args`；
4. **Art（美术）**：五轴取值或图标 id（`icon_…`），是否复用既有 ramp/模板；
5. **Text（本地化）**：中文本地化键（`lore.<类>.<id>.name` / `.desc` / `.motto` 等），中文为源语言，英文本轮不强制。

### 0.4 读者最短路径

- **21 章作者**：§0.2 → §1.3（超凡体系）→ §4（宗教/神祇/神话生物/末日）→ §7（41 项神力叙事表）→ §8（Schema）。
- **22 章作者**：§5（历法/节日/编年史模板/12 条故事筛选）→ §4.3（传播与分裂事件）→ §8（`StoryPatternDef` / `ChronicleTemplateDef`）。
- **20 章作者**：§1.2（群系表）→ §3（12 种族）→ §4.4（神话生物）→ §8（`RaceDef/DeityDef/FaithDef` 字段表）→ `data/lore.sample.ron`。
- **25 章 / 内容美术**：§3 每族「美术方向」列 → §7 图标列 → §2.4 时代外观差异。

---

## 1. 世界设定总纲：默认世界「初火界」

### 1.1 世界名、设定公理与三条叙事承诺

- **默认世界名**：`初火界`（`world_name: "初火界"`，`pack_id: "core_default"`）[设计初值]。玩家可改世界名；改名只换显示名（`NameRef` 渲染），不改任何规则。
- **三条设定公理**（写作与内容审核的总闸）：
  1. **自然可解释公理**：世界的底层是网格、气候、生态、个体与经济（02/03/04/06/07/08 章）。不存在「因为它是魔法所以成立」的规则；所谓神迹，是神祇权能以 `PowerOp` 形式对自然律的**加速、定向或局部改写**，且一定留下可查询的 `Fact` 与因果链。
  2. **权能有限公理**：任何超自然效果都有边界、冷却、上限、代价（`cooldown_ticks` / `charges` / `faith_cost` / `max_active_per_kind` / `species.myth.max_active`），且能用另一条规则通道反制（如 `heal` 解瘟疫、`blessing.cures` 解诅咒、`consecrate` 改圣地归属）[依据: `research-weather-disaster-powers.md:826-903,1150-1175`]。
  3. **个体可溯公理**：历史的最小单位是具名个体（`PersonId`）；编年史、故事筛选、人物面板都能回溯到具体事件与真实 `PersonId`，不用「某地若干人」代替有名有姓的人（抽象乡民只参与聚落级聚合与抽样事件）[依据: `volumes/04-…md:143-150`]。
- **世界观母题（用于文本与美术的统一基调）**：「**火会熄，但会有人再点起来**」。四个反复出现的意象——**火种**（文明/希望/灶火）、**沉睡者**（被遗忘的深层力量）、**潮汐**（周期与无常）、**龙蜕**（旧权的更替）——分别对应四条内容主线：文明演化、古老神祇、季节/海民、王朝更迭。

### 1.2 地理骨架、气候带与群系命名表（与 02 章一致）

#### (a) 地理命名骨架 [设计初值]

世界由 17 步固定子种子管线生成（`volumes/02-…md:268-269` 步骤 11–12 为生境判定与过渡混合）。地名语料按**地貌要素 × 命名模板**生成，元素表如下（`toponym_concepts`，可被 §6 的 `NameBase` 引用）：

| 地貌要素 | 概念 id（Concepts） | 生成示例（中文，炉民语） |
|---|---|---|
| 大陆/大区 | `continent, realm_land, highland, lowland, borderland` | 中州、西陆、高地、下原 |
| 海/洋 | `sea, ocean, strait, bay, gulf, atoll, reef` | 东溟、静海、白潮海峡、月湾 |
| 山脉/峰 | `mountain, range, peak, ridge, pass, crag` | 铁脊山、望云峰、断陇、风口隘 |
| 河/湖/泉 | `river, stream, lake, spring, marsh, falls` | 长河、青溪、镜湖、沸泉、泥泽 |
| 森林/草原/荒漠 | `forest, wood, glade, grass, steppe, desert, waste` | 古橡林、鹿鸣原、大戈、流沙碛 |
| 岛/礁/火山 | `island, isle, volcano, caldera` | 孤屿、赤焰火山、环焰口 |
| 人属地标 | `harbor, ford, crossing, market, keep, mine, shrine, ruin` | 三岔渡、盐市、石堡、深井矿、旧祭台 |

命名与 `Meaning` 两步法（§6）绑定：每个地名 = `Meaning{pattern, tokens[2], salt}` × 所在文化 `NameBase` 渲染，纯函数可复现，重名走盐值重抽（§6.4）。

#### (b) 气候带（派生展示，不入模拟）[设计初值]

气候是「轻物理 + 数据表」：纬向基温 + 海拔递减（`lapse_c_per_m = 0.35`）+ 单一 `sweep_line` 雨影 + 距海/距河湿度（`research-worldgen-climate-gridphysics.md:330-380`）。本作默认**不做** EBM / 逐格风场 / 温室闭环（D-08）。气候带仅作 UI 展示与命名选词：

| 气候带 id | 温度（`temp` ℃） | 湿度（`moist` 0–255） | 典型群系（落 §c 表） | 命名倾向 |
|---|---|---|---|---|
| `polar` 极地寒带 | < −10 | 任意 | tundra、ice、alpine | 霜、雪、白、永冻 |
| `boreal` 寒温带 | −10 … 4 | 中–高 | pine、tundra、mountain | 松、灰、冷、长冬 |
| `temperate` 温带 | 4 … 14 | 低–高 | meadow、grassland、forest、grove、swamp | 青、丰、和、长 |
| `subtropical` 亚热带 | 14 … 22 | 低–高 | savanna、forest、rainforest、desert | 暖、金、桂、南 |
| `tropical` 热带 | > 22 | 高 / 低 | rainforest、savanna、desert、reef、shallow_sea | 炎、翠、潮、赤道 |
| `alpine_belt` 高山垂直带 | 随 `elev` 递减（海拔项） | 中 | alpine、mountain、plateau | 高、云端、隘、脊 |
| `arid_belt` 干旱带（副热带下沉） | 高 | < 60 | desert、badlands | 沙、盐、旱、无雨 |

#### (c) 26 条群系（生境）规则命名表——与 02 章一致 **[[D-07 / 26 条 = 16 陆地 + 10 水体/冰]]**

`assets/biomes.ron` 的规则集 v1 固定 26 条规则 id（`volumes/02-…md:515`；`research-worldgen-climate-gridphysics.md:405-420`）：**16 陆地 + 10 水体/冰**；`estuary` 归 `shallow_sea` 并保留 `BRACKISH` 标记；`rocky-wasteland` 作为陆地兜底语义（映射至 `badlands` 或新增 `wasteland` id，加载期校验存在）。下表「文明/玩法落点」为内容侧设计初值，不新增列、不新增字段。

**陆地自然群系（16）**

| # | BiomeId | 中文名 | 关键特征（判定要点） | 生态/资源 | 文明与玩法落点 | 物种/种族偏好 |
|---:|---|---|---|---|---|---|
| 1 | `meadow` 草甸 | 最肥沃的湿润草地：`moist` 高、`temp` 温带、`elev` 低 | 高 `veg`、高 NPP、`seed_bank 1.0`；蜂/兔/鹿 | 农耕第一优先（Grain）；聚落选址最高分 `food_hinterland` | 炉民核心、半身人（衍生） |
| 2 | `grassland` 草原 | 温带半干旱，草为主、树少 | 中高 NPP、可放牧；野牛/斑马/鸵鸟 | 放牧/开垦前线；游牧与农耕冲突高发 | 逐水民、半人马、兽人 |
| 3 | `savanna` 稀树草原 | 干湿季分明：草 + 稀疏乔木 | 草食大群核心；旱季 `moist` 跌 | 逐水迁徙路线、猎场 | 逐水民、半人马、兽人 |
| 4 | `grove` 疏林 | 林缘/稀树，树冠中等 | 采集/林牧交错，燃料足 | 早期营地与部落首选之一（木+食兼顾） | 炉民边缘、哥布林、兽人边地 |
| 5 | `forest` 阔叶林 | 温带湿润密林，`tree` 高 | 木材、猎物、野果；低火险 | 木/Plank 产地；林民家园；伐木与护林冲突 | 精灵、炉民（边缘）、逐水民（冬） |
| 6 | `pine` 针叶林 | 冷温带常绿林，`seed_bank 0.60` | 木材硬、猎物：鹿/猞猁/狼 | 寒带木料与毛皮；不随季节换冠 | 矮人（山脚）、精灵（北境） |
| 7 | `rainforest` 雨林 | 高温高湿、`veg` 极高 | 最高 NPP、木材、药用/香料（Luxury）；通行慢、疾病风险 | 稀少而富；难以大规模农耕 | 精灵（南境）、蜥蜴人、哥布林 |
| 8 | `swamp` 沼泽 | 低洼高湿、泥水交错 | 泥炭、芦苇、鱼；蚊虫 → 疫病通道 | 通行慢、建城难；祭祀/隐居圣地 | 蜥蜴人、哥布林、沉眠者秘教 |
| 9 | `beach` 海滩 | 海陆过渡沙地、`elev` 低 | 渔、盐、贝；椰/龟 | 港口与航线起点；海民/沙商落脚 | 海民、沙商民、炉民（渔村） |
| 10 | `tundra` 苔原 | 严寒、短生长季、冻土 | 低 NPP；驯鹿/麝牛/苔藓 | 季节性营地、霜誓 | 逐水民（夏）、巨民 |
| 11 | `alpine` 高山带 | 高海拔草甸/裸岩，`temp` 低 | 岩羊/鹫/雪豹；Drug 类矿（Ore/Stone） | 牧场/矿点/圣地；不可农耕 | 巨民、矮人（矿口）、龙裔（巢） |
| 12 | `mountain` 山地 | 中高海拔、坡度大、通行代价高 | 矿脉富集（Ore/Stone）；山羊/熊 | 采矿与防御要塞；天然疆界 | 矮人核心、巨民、龙裔 |
| 13 | `plateau` 高原 | 高海拔平坦台地 | 牧业/旱作；风大 | 易守难攻的王国摇篮；商道成本高 | 矮人、逐水民、龙裔 |
| 14 | `desert` 沙漠 | 极干（`moist` 低）、温差大、`seed_bank 0.50` | 盐、矿、绿洲；骆驼/沙狐/蝎 | 绿洲商路；无水不可农耕；`water_trip` 惩罚 | 沙商民、龙裔（火山荒漠） |
| 15 | `badlands` 恶地 | 干旱贫瘠、侵蚀沟壑；`degrade_to` 链末端附近 | 少量矿/石；鬣狗/秃鹫 | 强盗/流亡者/哥布林；边境缓冲；**陆地兜底**（rocky-wasteland 语义） | 哥布林、兽人、龙裔 |
| 16 | `volcano` 火山 | 火山口/熔岩/火山灰土 | 矿脉 + 地热 + 火山灰沃土（`ground_mod=1` 两季后转肥）[依据: `research-weather-disaster-powers.md:567`] | 高风险高回报；龙裔圣地；火山神力 `Refused` 规则 | 龙裔核心、矮人（黑铁）、沉眠者秘教 |

**水体 / 冰（10）**

| # | BiomeId | 中文名 | 关键特征 | 生态/资源 | 文明与玩法落点 |
|---:|---|---|---|---|---|
| 17 | `deep_sea` 深海 | 水深 > 20 dm、离岸远 | 巨鲸/巨齿鲨/海怪；不可涉水 | 航运深海段（海怪风险）；不可建港 |
| 18 | `shallow_sea` 浅海 | 0–20 dm；含 `estuary`（`BRACKISH`） | 渔场核心、高 NPP；珊瑚/贝 | 港口、渔村、海上贸易、海民家园 |
| 19 | `reef` 珊瑚礁 | 暖浅海 + 高 `veg` 结构 | 渔获多样；珍珠（Luxury） | 暗礁伤船（航线风险）；采珠 |
| 20 | `lake` 湖 | 陆内静水 | 淡水渔场、取水 | 聚落必争水源；内河航运节点 |
| 21 | `pond` 池塘 | 小型静水 | 小型渔获、饮水点 | 村庄级水源；可被填埋改地 |
| 22 | `falls` 瀑布 | 河格 + 高差 | 景观、不可通航 | 水力（蒸汽时代）；圣地/传说点 |
| 23 | `river` 河 | `flow_dir` 等级高 | 渔、灌溉、运输；洪水风险 | 聚落命脉、商路、疆界；河神信仰 |
| 24 | `stream` 溪 | `flow_dir` 等级低 | 取水、小磨坊 | 早期营地水源；可涉渡 |
| 25 | `ice` 冰面 | `state.ice != 0` 或 `SNOW` + 低温（`ice` 单列） | 冰钓/海豹/企鹅；冬季可通行水面 | 冬季越河突袭/迁徙；破冰风险 |
| 26 | `estuary` 河口 | 归 `shallow_sea` 的规则，保留 `BRACKISH` 标记 | 咸淡水渔场、三角洲沃土 | 大港与河海贸易枢纽（最富聚落候选） |

> **退化链（`degrade_to` 无环）**[依据: 草案 `04-气候与生态.md:533`]：雨林 → 疏林 → 草甸 → 草原 → 荒漠（末端指向自身）；针叶林 → 疏林；湿地类保持不变。火/旱/蝗/核爆只经 `disturb(cell, cause)` 写 `state[7:4]` 阶段码与暖层 `recover`，不新增字段。
> **内容约束**：任何种族/建筑/资源/节日/传说引用的群系 id 必须是上表 26 个之一，`validate()` 外键校验；不允许在文本里自造「xxx 群系」。
> **过渡与视觉**：26 群系 × 16 dual-grid 角块 = 416 帧 + 水/岸/崖 blob 141 + 高频过渡 24 = **581 帧**（25 章预算式）[依据: `ART_CONTENT_PIPELINE_PLAN.md:332`]。新增群系意味着重建该表，v1 冻结为 26。

### 1.3 超凡体系：神祇—信仰—神恩—神力（可解释、非魔法黑箱）

#### (a) 四层模型

```text
【神祇层 Deity】  id, name, domains, temperament(-100..100), favored_powers[], hated_powers[],
                  blessing_pool[], curse_pool[], avatar_species?, origin
        │ 抽象权能（数据，不入模拟裁决）
【信仰层 Faith】   id, name, kind{Folk|Organized|Cult|Heresy}, parent, deity, culture,
                  shrine(建筑id), ritual(...), conversion(...), decline(...),
                  miracle_threshold[], neglect_curse[], expansion{Global|State|Culture},
                  doctrine_tags[], holy_sites[], founded, locked
        │ Favor: i16 (-100..=100，存 FaithState，入存档段 21 与 world_hash)
【神恩层 Favor】   神迹目睹 +2..+10 / 祭祀 +favor_gain / 忽视 −decay；达阈值 → 自动“免费 PowerOp”
        │ origin = Faith{faith}，seed = stream(seed, FAITH, faith_id, season_tick, 0)
【现象层】        PowerOp（神力命令，唯一通道）+ Hazard + WeatherCell + Modifier(祝福/诅咒)
                  + Myth 生物 + Relic/Ruins + DoomRun
```

[依据: `research-weather-disaster-powers.md:1046-1130,1176-1200`；`volumes/04-…md:388-417`]

#### (b) 超凡的「非黑箱」五条规则

1. **唯一写入通道**：神迹、天谴、末日、玩家神力全部是 `CommandKind::Power(PowerOp)` → `PowerSystem::resolve(&World, &op, tick)`（纯函数，预览与执行同源）→ `apply`（唯一写入）。`resolve` 只读世界，返回立刻项（`TerrainEdit` 批 / `Hazard` 模板 / `WeatherCell` 模板 / 实体动作）；失败返回 `Receipt::Refused(reason)`，不静默失败 [依据: `research-weather-disaster-powers.md:776-824`]。
2. **神恩是数值，不是剧情开关**：`FaithState.favor: BTreeMap<FaithId, i16>`；变化来源固定为五类：神迹目睹（按 `favored_powers`/`hated_powers` 判正负）、灾难降临（按 `temperament`：暴戾神敬畏 +、仁慈神 −）、季祭（`+favor_gain`）、忽视（连续 `no_shrine_seasons` 季无圣地 → 每季 `−favor_decay_per_season`）、改信/异端事件。季末（100 tick）按 `favor` 与 `miracle_threshold`（如 `(60,"rain"),(85,"heal_city")`）自动发出一次免费 `PowerOp` 并 `favor −= 阈值/2`；`neglect_curse`（如 `(40,"drought",400),(70,"lightning",1)`）同理发出惩罚 [依据: `research-weather-disaster-powers.md:1095-1130`]。
3. **「魔法」降级为四种数据载体**：本作**没有**独立法力值、法术书、施法者在热路径的特殊分支。奇幻能力只以 ①`PowerOp`（玩家/信仰/末日/组合）；②`Modifier`（祝福/诅咒，读点乘法/加法，不写回实体字段，独立表按 `source` 撤销）；③ 神话生物 RON 状态表（`StateMachineDef`，LOD3 永不降级）；④ `Relic` 被动/诅咒（`blessings.ron` 引用）存在。宗教仪式「祈雨」= 季末 `ritual` 结算 → `favor` 累积 → 达阈值后自动 `PowerOp("rain")`，全程可回放、可预览（面板显示「下季可能天谴」）、可被玩家用神力对抗 [依据: `research-weather-disaster-powers.md:1150-1175`]。
4. **代码零专名**：模拟代码不得出现 `if faith == "storm_cult"` / `if race == "dwarf"`；所有差异由 RON 数据的字段/标签/权重驱动（`favored_powers`、`doctrine_tags`、`Culture.prefs`），由 `wb_data::validate()` 启动期校验外键（`faith.deity`、`shrine`、`favored_powers`、`parent` 无环、`Heresy` 必有 `parent`、`blessing.cures` 对称）[依据: `research-weather-disaster-powers.md:1075-1094,1231-1250`]。
5. **可解释、可反制、可归档**：每条神力成功写入 `Fact::PowerUsed{seq, power, at, affected}`；神迹目睹写 `Fact::MiracleWitnessed`；天谴写 `Fact::CurseSent`；末日阶段写 `Fact::DoomStage`。对应编年史条目（`chron.miracle` / `chron.curse` / `chron.doom_stage`）。反制手段包括：`heal`（解瘟疫/治病）、`bless`（`cures` 列表解诅咒）、`consecrate`（改圣地归属）、`inspire`（补知识）、`relic_grant`、以及信徒改宗/拆圣地使 `favor` 归零。

#### (c) 与规则层/数据文件的接口总表

| 数据文件（`wb_data`） | 关键结构 | 系统 / 阶段 | 随机流 `SystemId` | 写入 | 读取方 |
|---|---|---|---|---|---|
| `deities.ron` | `Deity{id,name,domains,temperament,favored_powers,hated_powers,blessing_pool,curse_pool,avatar_species,origin}` | 启动校验；`wb_sim::faith` | 无（静态） | 只读 | `faith`、`power::resolve`、面板、25 章图标 |
| `faiths.ron` | `Faith{kind,parent,deity,shrine,conversion,decline,ritual,miracle_threshold,neglect_curse,expansion,doctrine_tags}` | `cycles`(季/年) + 事件 | `FAITH` | 改信写 `Person.faith` + `Fact::Converted` | 08 外交/稳定度、22 编年史、`power` |
| `blessings.ron` | `Blessing{id,kind:Bless|Curse,scope,duration_ticks,max_stack,modifiers,spread,cures}` | 读点查询；季传播 | `FAITH` | `Modifiers` 表 + `Fact::ModifierEnded` | 06 属性生效、05 战斗、08 生产 |
| `dooms.ron` | `Doom{id,name,requires,stages[Stage{after_ticks,ops}],end_after_last,chronicle}` | `wb_sim::doom` 每 40 tick | `DOOM` | `DoomRun` + `ScheduledOp` + `Fact::DoomStage` | 22 编年史、21 面板、26 测试 |
| `myth`（`species.ron` 的 `myth_tier 3–4`） | `CreatureDef` + `StateMachineDef` | 05 状态机（LOD3） | `Myth` 派生 | `Fact::MythSummoned` 等 | 05/20/25 |
| `origin_myths.ron` | `OriginMyth{id,title,summary,applies_to,fact_core,unlock}` | 仅文本/图鉴/开局 | 无 | 只读 | 图鉴、开场、22 编年史引子 |
| `calendar.ron` | `Calendar{id,epoch_name,seasons[4],festivals[]}` | 仅显示 + 节日 `cycles`(100/400) | `FAITH`/`CULTURE` | `Fact::FestivalHeld` | UI、`mood`/`Thought` |
| `story_patterns.ron` | `StoryPattern{...}` | 阶段 8 后增量 sifting（季） | 无（模板变体 `SIFT`） | `StoryThread`（派生，不入 `world_hash`） | 22 章面板 |
| `chronicles.ron` | `ChronicleTemplate{key,tier,args_schema,text_zh}` | 事件提交阶段 8 | 无 | `ChronicleEntry`（append-only） | 22 面板、LLM 只读 |

### 1.4 尺度、节奏与时间口径（内容侧速查）

| 量 | 值 | 来源 | 内容侧用法 |
|---|---|---|---|
| 空间 | 1 格 = 4 m；1024² 默认世界 | DR-05 / A-01 | 神力半径、迁徙距离、领地直径（例：聚落间距 ≥ 24 格 = 96 m）[依据: `research-humans-labor-civ-economy.md:585`] |
| 逻辑刻 | 10 tick/s（1×）；固定 dt | T02/T03 | 「刻」= 10 tick（季的 1/10），仅文本细分 |
| 年 | 400 tick | DR-05 | 编年史年份 = `tick / 400`；科技结算、税收、继承、年度编年史 |
| 季 | 100 tick（春 0/夏 100/秋 200/冬 300 起） | `volumes/04-…md:45`；`research-worldgen-climate-gridphysics.md:843` | 季节温度/降水修正、婚姻/生育、文化扩散、信仰季祭与自动奇迹 |
| 经济周期 / 账期月 | 40 tick（0.1 年；10 月 = 1 年） | 卷 04 §1.4；本文口径（§5.1） | 口粮/补货/价格/市场出清；节日市场加成只在此周期读权重 |
| 十年 | 4000 tick | 卷 04 §1.4 | 编年史裁剪、家系巡检、存档体检 |
| 昼夜相位 `DAY_TICKS` | 240 tick（= 24 s @1×） | DR-05 | 仅驱动物候/光照/夜行相位 `tick % 240`；**不是**历法日 |

### 1.5 默认世界的开局状态（`WorldGenSpec.lore`）

- **纪元**：`初火纪`（`cal_hearth` 为通用历，见 §5.2）；开局显示 `初火纪 1 年 · 春`。
- **初始文明**：默认 `worldgen.lore.start_era = stone_age`；散居营地由 04 的 `spawn-tribes` 等价规则在 `meadow/grassland/grove/forest-edge/beach` 的合法格按种子散布（每 1–3 个营地一个种族原型，按群系权重采样；`start_races` 默认 `human_hearth, human_nomad, dwarf, elf, orc, goblin, merfolk`，其余 5 族按群系可达性出现或由玩家投放）[设计初值]。
- **信仰初始**：每个文化默认生成 1 个 `Folk` 宗教（`favor = 0`，无圣地）；`Organized` 需「圣地 + 信徒 ≥ 12 + 神迹 ≥ 1」[依据: `research-weather-disaster-powers.md:1095-1101`]。
- **可选「往事五百年」**：开局可跑一次离线预演（M3 层，卷 04 §4.9；默认关，`prewarm_years = 0`），生成初始文化/信仰/国家/价格与若干条 `ChronicleEntry`（标 `source: Genesis`）。是否启用属世界规则，须写入 `data_hash` 开关语义。
- **无神论/无信仰选项**：`Person.faith = None` 合法（世俗派）；`world_rule.no_deities = true` 时 `deities.ron` 不加载、`faith` 系统休眠、`PowerOp` 仍可用（玩家即唯一神）。

---

## 2. 时代与演化阶段（`eras.ron`）

### 2.1 时代定义表（EraId 0–6；`E5/E6` 为可选时代，默认世界规则关闭）

设计原则：时代是**政权级**（`Realm.era`）而非全球强制；世界时代（`world.era`）= 各政权按人口加权的众数，只影响全局 UI 徽记、音乐/天气主题与「时代事件」可用性。时代推进只写 `Fact::EraAdvanced`（永久编年史）与 `Realm.era`，不改成员表、不凭空生成人口或物（铁律 2）。科技仍走草案 08 的 `tech.ron` DAG + Kahn 无环校验；时代只是 DAG 的里程碑门槛与内容分组 [依据: `research-humans-labor-civ-economy.md:571`（D-08-11 建议增 `Era`）；草案 `08-文明经济与政权.md:135-150`]。

| EraId | id | 中文名 | 一句话定义 | 代表科技（`tech.ron` 示例 id） | 主要聚落/政体形态 | 世界规则开关 |
|---:|---|---|---|---|---|---|
| 0 | `stone_age` | 石器时代 | 火、采集、狩猎与临时营地；无固定粮仓 | `fire_keeping` 守火、`stone_tools` 石器、`foraging` 采集 | 营地 Camp / 游群 Band | 固定 |
| 1 | `tribe_age` | 部落时代 | 定居长屋/帐篷、酋长与祭火；余粮与分工出现 | `settled_farming` 定居农耕、`pottery` 陶器、`herding` 畜牧 | 村落 Hamlet/Village；`Band → Chiefdom` | 固定 |
| 2 | `bronze_age` | 青铜时代 | 冶炼、城墙、祭祀建制化；工坊与分工等级 | `bronze_tools` 青铜工具、`smelting` 冶炼、`masonry` 砌筑、`walled_town` 城墙 | Village/Town；`Chiefdom → Kingdom` 常见 | 固定 |
| 3 | `classical_age` | 古典时代（铁器） | 铁器、文字、法典、学馆与常备军；帝国可能 | `iron_tools` 铁器、`writing` 文字、`code_of_law` 法典、`academy` 学馆、`coinage` 铸币 | Town/City；`Kingdom / Empire / League` | 固定 |
| 4 | `medieval_age` | 中世纪 | 封建契约、骑士/重甲、大庙或教堂、行会与纹章 | `feudalism` 封建、`heavy_cavalry` 重骑、`guilds` 行会、`cathedral` 大庙、`printing` 印刷 | City；`Kingdom / Empire / Theocracy` | 固定（默认终局时代） |
| 5 | `steam_age` | 蒸汽时代（可选） | 煤铁、蒸汽机、铁路与工厂；城市人口爆发 | `steam_engine` 蒸汽机、`railway` 铁路、`steel` 钢、`factory` 工厂 | City 连片；`Empire / League / Republic` | `world_rule.era_steam`，默认 **false** |
| 6 | `mythic_age` | 灵能·神话复兴（可选） | 神迹常态化、圣地扩建、神使巡游、古物复兴 | `consecrated_lands` 圣地、`avatar_path` 神使道、`relic_craft` 古器重铸 | 神权王国 Theocracy；`state_faith` 绑定 | `world_rule.era_mythic`，默认 **false**（需同时 `no_deities=false`） |

### 2.2 进入条件（政权级，年度 400 tick 检查；全部为整数阈值，`[设计初值]`）

判定单元 = `Realm`（无国之聚落按 `Settlement` 级判定）；条件写进 `eras.ron` 的 `enter_reqs`，`wb_data::validate()` 校验字段类型；判定函数为 `wb_sim::civ::check_era(realm, world) -> Eras { ready, missing }`（`missing` 供面板「距下一时代还差什么」可解释显示，遵守 T155 解释文本来自数值管线）。

| 目标时代 | 人口（聚落或政权合计） | 科技（已学 `tech` 数） | 资源/设施 | 信仰/组织 | 其它 |
|---|---|---|---|---|---|
| `tribe_age` | 单聚落 ≥ 12 名册成员（≥3 户） | ≥ 2 | 火种建筑 1 + 存粮 ≥ 1 个经济周期（40 tick） | `shrine`（祭火/图腾）≥ 1 或聚落多数信仰 `Folk` | 聚落定居 ≥ 400 tick（1 年） |
| `bronze_age` | ≥ 60 | ≥ 6 | 工坊 L1 + 持续 `Ore` 供给（自产或贸易路线到达） | 有圣地且 `favor ≥ 10`，或 `Faith.kind ≥ Organized` | 至少 1 座 `housing` 升级（长屋/石屋）；聚落等级 ≥ Village |
| `classical_age` | ≥ 150 | ≥ 12 | `academy`（学馆）+ 都城（Capital）+ 聚落数 ≥ 2 | 国教 `Organized` 且信徒 ≥ 30% | 政体 `Kingdom` 或 `Republic/League`；`writing` 已学 |
| `medieval_age` | ≥ 300 | ≥ 20 | 城墙 + 大庙/大祭坛；`Weapon` 稳定产出 | `state_faith` 已设且 `favor ≥ 20` | `Realm.rank ≥ Kingdom`；至少 1 个附庸/骑士团或等价 `heavy_cavalry` |
| `steam_age`（可选） | ≥ 800（或都城 ≥ City） | ≥ 30 | `Ore + Ingot` 累计 ≥ 400 且工坊 L3；大学/学馆 L2 | `favor ≥ 30` 或世俗化（`piety ≤ 0` 亦可） | `ingenuity` 发现已解锁（见 §2.5 发现机制）；`world_rule.era_steam` |
| `mythic_age`（可选） | ≥ 400 | ≥ 20 | 圣地 ≥ 1 + 持有 `Relic` ≥ 1 | `favor ≥ 60`；信仰多样性 ≥ 2 且至少 1 次 `Fact::MiracleWitnessed` | `world_rule.era_mythic`；`no_deities=false`；`Era ≥ classical_age` |

> **回落与并存**：已进入的时代不因人口下降而回退（只写不撤）；亡国归档时把 `era` 写入 `RealmArchive`。不同政权可处于不同时代（例：草原 `Chiefdom` 仍是 `tribe_age` 而同图王国已 `medieval_age`）；外交 `CasusBelli` 可含 `TechGap`（可选）。
> **发现（Discovery）机制**：科技 DAG 之外设 `discoveries: BitSet`（每政权 `TechState`），由事件解锁（如「目睹火山」→ `pyromancy` 祭火、「被雷击后有信徒存活」→ `lightning_omen`、「商路带来异域作物」→ `crop_exchange`）；知识为整数 0..1000，贸易/征服扩散按 08 §4 的通道判定 [依据: `research-humans-labor-civ-economy.md:571`]。

### 2.3 时代事件表（`era_events.ron`；每个时代 2–4 条，`tier = Permanent` 或 `Important`）

| 时代 | 事件 id | 触发 | 效果（全部走既有系统） | `text_key` | 编年史级 |
|---|---|---|---|---|---|
| 石器 | `first_fire` | 首个火堆/灶火建筑落成 | 聚落 `fire_known = true`；解锁 `fire_keeping`；族群 `culture` 增 `hearth` 标签 | `chron.era.first_fire` | Important |
| 石器 | `first_burial` | 聚落首次有成员自然死亡并建墓 | 该聚落信奉的 `Folk` 宗教 `favor +3`；解锁 `origin_hearthfire` 图鉴条目 | `chron.era.first_burial` | Minor |
| 部落 | `tribe_formed` | 满足 `tribe_age` 条件 | 聚落升级 Village；写 `Fact::EraAdvanced`；可立酋长（`Realm.rank = Chiefdom`） | `chron.era.tribe_formed` | Permanent |
| 部落 | `first_harvest` | 首次 `Grain` 入仓 ≥ 40 | 解锁 `settled_farming`；市场首次有 `Grain` 供给 | `chron.era.first_harvest` | Important |
| 部落 | `first_raid` | 首次部落间袭击死亡 | 两聚落 `opinion −20`；解锁「血仇」故事模式前置 | `chron.era.first_raid` | Important |
| 青铜 | `first_bronze_pour` | 首次 `Ingot` 产出（`smelt_bronze` 工单完成） | 解锁 `bronze_tools`；`work_mult` 提升；可造青铜兵种 | `chron.era.first_bronze` | Permanent |
| 青铜 | `first_wall` | 首座城墙完工 | 聚落 `defense` 提升；解锁围城规则引用 | `chron.era.first_wall` | Important |
| 青铜 | `shrine_raised` | 首个 `Organized` 宗教圣地落成 | `Faith.kind` 晋升；`favor +5` | `chron.era.shrine_raised` | Important |
| 古典 | `law_proclaimed` | 首次 `code_of_law` 完成 | 稳定度目标 +5；解锁 `CasusBelli::Rebellion` 的合法处置 | `chron.era.law` | Permanent |
| 古典 | `academy_founded` | 首座学馆完工 | 科技学习速率 +（表值）；可产生 `Scholar` 职业 | `chron.era.academy` | Important |
| 古典 | `first_coin` | 首次 `Coin` 作为商品进入市场 | 解锁 T2 贸易/工资 | `chron.era.coin` | Important |
| 中世纪 | `crown_anointed` | 政权在圣地加冕（`state_faith` 设立 + `favor ≥ 20`） | 稳定度 +5；`Leader` 获 `Anointed` 特质；可发 `HolyWar` | `chron.era.crown` | Permanent |
| 中世纪 | `guild_charter` | 首个行会建筑完工 | `Tool/Weapon/Cloth` 产出效率提升；市场 `Luxury` 需求上升 | `chron.era.guild` | Important |
| 中世纪 | `holy_war_called` | 以 `HolyWar` 为理由宣战 | 信徒士气/稳定度变化；敌对信仰 `opinion −30` | `chron.era.holy_war` | Important |
| 蒸汽（可选） | `first_engine` | 首台蒸汽机建成 | 运输容量/`Ingot` 需求倍增；解锁铁路 | `chron.era.engine` | Permanent |
| 蒸汽（可选） | `first_rail` | 首条铁路连通两聚落 | 两城市场价差收窄；`Coin`/`Luxury` 扩散 | `chron.era.rail` | Important |
| 灵能（可选） | `miracle_renewal` | 进入 `mythic_age` | 圣地 `favor +10`；解锁神使巡游事件 | `chron.era.renewal` | Permanent |
| 灵能（可选） | `avatar_walks` | 神使召唤成功并停留 ≥ 400 tick | 区域 `favor` 漂移；写 `Fact::MythSummoned` | `chron.era.avatar` | Important |

### 2.4 时代外观差异（与 25 章美术/五轴/T0–T3 衔接，全部复用既有模板与 ramp）

| 维度 | 石器 | 部落 | 青铜 | 古典 | 中世纪 | 蒸汽（可选） | 灵能（可选） |
|---|---|---|---|---|---|---|---|
| 民居/建筑外形 | 岩棚/兽皮帐（1 档，16–24 px 高） | 长屋/圆帐/图腾柱（新增 `tent_32×56`、`totem`、`longhouse`） | 夯土/石基木屋 + 祭坛（`altar`） | 石砌瓦顶 + 学馆柱廊 + 广场 | 石堡/大庙/尖顶/城墙（复用 `keep`、`cathedral`） | 砖砌厂房/烟囱/轨道（`factory`、`rail`） | 浮石/灵光柱/扩建圣地（叠加 fx 光环，不重画主体） |
| 单位装备（`parts` 槽 `weapon`/`carry`） | 石斧、木矛、火把 | 骨矛、投石索、皮盾 | 青铜剑/斧、皮甲 | 铁剑、长矛、圆盾、旗帜 | 重剑、塔盾、骑枪、纹章罩袍 | 火枪、工兵锤（可选） | 灵光纹、神使冠（叠加层） |
| 兵种（`roles`） | 猎手 | 部落战士、投矛手 | 青铜步兵、弓手 | 军团兵、骑兵 | 骑士、重甲步兵、弩手 | 线列步兵、火炮（可选） | 圣殿卫士、神使（神话生物） |
| 聚落装饰层 | 营火、晾肉架 | 图腾、兽骨门 | 青铜鼎/炉、旗杆 | 石碑、柱廊、水渠 | 雕像、灯柱、城墙垛口 | 路灯、烟囱、招牌 | 圣地光环、浮石（fx） |
| UI 时代徽记/色 | 灰褐 + 炭黑 | 赭石 + 骨白 | 铜绿 + 土黄 | 石灰 + 朱红 | 石青 + 金 | 铁灰 + 橙 | 靛紫 + 金白 |
| 调色板（`palette.ron` ramp） | 复用 `earth` / `stone` / `wood` | 复用 `hide` / `bone` / `ochre` | 新增 `bronze` ramp | 新增 `iron` / `crimson` | 复用 `iron`/`gold` + `steel` | 新增 `steam`/`soot` | 新增 `aether`（发光用 emissive，不参与夜色乘法，遵守 25 章夜间可读规则） |
| 新增资产估算 `[设计初值]` | 0（复用 M1 基础） | 建筑 6 + 装饰 8 | 建筑 5 + 单位件 6 + fx 2 | 建筑 6 + 单位件 8 + fx 2 | 建筑 8 + 单位件 10 + fx 3 | 建筑 8 + 单位件 8 + fx 6 | 建筑 2 + 神使 4 + fx 6 |

> **美术复用原则**：时代不新建全身模板（沿用 9 体型模板）；新增只发生在 `parts`（武器/头饰/披风）、建筑（按 25 章 §1.2 尺寸公式 `占地深×16 + ceil(檐高×10)`）与 `fx`；所有新图标走 `icon_registry.ron` 并过 `ART-T06/ART-T18` 三向覆盖测试 [依据: `ART_CONTENT_PIPELINE_PLAN.md:71,532,544`]。

### 2.5 文明演化叙事：八条「起源传说」变体（`origin_myths.ron`）

起源传说不是规则，**是图鉴/开局/编年史引子/LLM 只读上下文用的数据条目**；每条必须绑定一个「事实内核」（真实存在的游戏事件或数据 id），让传说可被玩家的行为验证/推翻（可解释原则）。[设计初值]

| id | 名称 | 适用种族/信仰 | 叙事摘要（图鉴 ≤80 字） | 事实内核（`Fact`/数据锚） | 解锁条件 |
|---|---|---|---|---|---|
| `origin_hearthfire` | 火种说 | 炉民、逐水民、沙商民；炉火先祖教 | 先民在长夜中拾得第一簇不灭之火，围着它有了家、有了名字，也有了看火的人。 | `first_fire` 事件；`fire_keeping` 科技；火堆建筑 | 建成首个火堆或目睹 `PowerOp::Fire` 后幸存 |
| `origin_mountain_forge` | 山心锻炉说 | 矮人；炉心火教 | 山心有一炉永不冷，先民凿石取火种，以身为砧，立誓不背约。 | 首座 `forge` 建筑 + 首个 `Ingot` + 「守誓」pref | 建成锻炉并产出 `Ingot` |
| `origin_forest_dream` | 林眠说 | 精灵；林息自然教 | 森林做了一个很长的梦，梦里醒来的人都长了长耳，记得每一棵树的年岁。 | `forest` 群系 + `forest_mother` 信仰 + 不伐圣地树 | 在 `forest/rainforest` 建立首个圣地 |
| `origin_sea_cradle` | 潮汐摇篮说 | 海民；渊海教、潮月教 | 潮水退去时留下摇篮，篮里是鱼与盐；潮水回来时，把他们带向了岸。 | `beach` + `shallow_sea` 聚落 + `Fish` ≥ 40 | 在海岸建聚落并累计渔获 |
| `origin_sky_bone` | 天骨·龙蜕说 | 龙裔、巨民；龙脉圣教 | 古龙蜕骨成山，血滴成火；拾骨者得翼，守骨者得国。 | `volcano/mountain` + `dragon_ancestor` 信仰 + `Relic` 龙蜕 | 在 `volcano/alpine` 建圣地，或得到龙蜕遗物 |
| `origin_first_blood` | 初血·裂土说 | 兽人、哥布林；雷祀/裂舌图腾 | 大地被第一滴血劈开，裂缝里走出不跪的人；谁最强，谁的名字就刻在战鼓上。 | `first_raid` 事件 + `tribe_age` + 「尚武」pref | 发生首次袭击并取胜 |
| `origin_starfall` | 陨星说 | 虚渊教、部分龙裔与学者 | 星落之处没有神，只有一个问号；捡起它的人开始问「为什么」。 | `PowerOp::Meteor` 或自然陨石撞击坑 + `discovery: curiosity` | 目睹陨石/流星雨 |
| `origin_deep_sleeper` | 沉眠者之梦 | 沉眠者秘教；部分矮人、蜥蜴人 | 世界是一场梦，做梦的人还在山底睡着；山震不是怒，是翻身。 | `quake` 事件 + 深层矿/洞穴 + `the_sleeper` 信仰 | 经历地震并发现深层矿脉 |

> **变体使用规则**：每个文化在开局时按 `applies_to` 权重抽 1 条主传说 + 1 条次传说（`Culture.origin_myth: [Option<OriginMythId>; 2]`，加入 `CultureDef` 扩展字段）；图鉴展示；22 章编年史开局引子引用；LLM 只读（24 章）。**不得**由传说反推规则（如「天骨说」不赋予种族任何数值加成，龙裔的差异由 `RaceDef` 字段决定）。

### 2.6 由个体到文明：演化链（内容侧对 06/08 的锚定）

```text
营地 Camp（Era0，≤12 人，无固定建筑）
  → 村落 Hamlet/Village（Era1；Household → Settlement；`settlement.members: BTreeSet<PersonId>`）
  → 城镇 Town（Era2–3；市场 T1 形成；`colony_score` 拓荒建新镇：母城 ≥96 人、余粮 1 年、科技 ≥2、≥3 户迁出，间距 ≥24 格；禁止凭空刷城）
  → 城市 City（Era3–4；学馆/大庙/城墙）
  → 政权 Realm（建国六条件：交流、共同工程、余粮 3 周期、支持者 ≥12、治理能力、时运抽签 1/4 且存在 ≥400 tick）
      rank：Band 部落 → Chiefdom 酋邦 → Kingdom 王国 → Empire 帝国（或 League 城邦联盟）
      government：Monarchy / Elective / Council / Theocracy / Tribal（由文化 prefs 与信仰加权派生）
  → 王朝 Dynasty（`Dynasty{founder, rulers, prestige, legitimacy}`；继承法 Primogeniture/Seniority/Elective/Designation）
  → 文明圈（文化 + 语言 + 信仰 + 共同起源传说的集合；不设实体对象，只作 Overlay 与叙事概念）
```

[依据: `research-humans-labor-civ-economy.md:575-717`；`volumes/04-…md:143-208,261-320`]

---

## 3. 种族与文明（`races.ron`：12 个可玩/可出现原型）

> **与 20 章物种表映射（R2 `fix-r2-d`）**：`RaceId` 与 `species.ron` 的 `SpeciesId` 解耦；12 种族的 `SpeciesId` 归属、3 个人类文化（`human_hearth/nomad/dune` → `human` 06 `CultureId`）、`dark_elf/halfling/ratfolk` variant 口径、`minotaur` 无国家种族、`dragonkin` 扩展物种（不入 201）逐行见 **20 §6.5「种族 ↔ 物种映射表」**；本节与 20 §6.2/§6.5 互引。

### 3.0 共用枚举（所有种族引用，不自造）

- **文化价值 8 维**（`Culture.prefs: [i16; 8]`，Q8，−100…+100；只进考虑项权重/兼容度，不进裁决）[设计初值]：
  `collectivism`（集体 ↔ 个人）、`martial`（尚武 ↔ 崇文）、`openness`（开放 ↔ 排外）、`piety`（虔信 ↔ 世俗）、`tradition`（守旧 ↔ 革新）、`industry`（勤业 ↔ 闲逸）、`hierarchy`（尊卑 ↔ 平等）、`wanderlust`（迁徙 ↔ 安土）。
- **禁忌标签** `taboo_tags`（`TagId`；违反时写 `Fact::TabooBroken`，`loyalty −`、`opinion −`、宗教 `favor −`）：`taboo_kinslaying` 弑亲、`taboo_oathbreak` 背誓、`taboo_arson` 焚林/毁灶、`taboo_water_waste` 污井/毁窖、`taboo_cannibalism` 食同族、`taboo_cowardice` 怯战、`taboo_grave_rob` 盗墓、`taboo_sea_poison` 毒海、`taboo_egg_abandon` 弃卵、`taboo_enslave_kin` 役使同族、`taboo_godslay` 渎神、`taboo_kin_betray` 叛族。
- **关系刻度**（双向 `opinion` i16；初始值取本表，之后由 `OpinionDelta` 日志演化）：`+2 亲族`、`+1 友善`、`0 中立`、`−1 提防`、`−2 世仇`。
- **社会结构词表**：`Band`（游群/部落）、`Chiefdom`（酋邦）、`Kingdom`（王国）、`Empire`（帝国）、`League`（城邦联盟）、`Hold`（山堡，矮人语王国别名）、`TideCourt`（潮庭，海民王国别名）、`Brood`（群巢，哥布林酋邦别名）。
- **美术五轴取值域**（25 章）：`template ∈ {biped_s, biped_m, quadruped_s, quadruped_m, avian, serpent, aquatic, swarm, giant}`；`scale ∈ {0.6, 0.75, 1.0, 1.25, 1.5}`；`palette_series` 取 `palette.ron` 的 8–12 个 ramp；`parts` 槽位 `head/horn/ear/crest/wing/tail/shell/saddle/crown/back/weapon/carry`。**智慧种族一律复用 `biped_m`（或注明变体模板）+ 部件/ramp，不新建整套全身帧** [依据: `ART_CONTENT_PIPELINE_PLAN.md:223-233`]。
- **16 商品名**（特产只能取此集合）：`Grain, Flour, Bread, Meat, Fish, Hide, Wood, Plank, Stone, Ore, Ingot, Tool, Weapon, Cloth, Coin, Luxury` [依据: `volumes/04-…md:553`]。
- **命名套件**：§6 的 `nb_*`；每族的 `name_base`、人名/地名/国名/神名模板见 §6 与各族条目。

### 3.1 `human_hearth` 炉民（人类·农耕；默认主角文化）

- **起源**：`origin_hearthfire` 火种说；设定「围着灶火定居下来的那支人」。
- **群系偏好**：`meadow > grassland > grove > forest(边缘) > beach`；避开 `desert/alpine`（除非贸易）。
- **美术方向**：`template: biped_m`；`palette_series: ramp_human_warm`（肤 3 阶 × 发 3 阶 × 衣 4 色：麻/赭/靛/绛）；`parts: [hair, straw_hat, carry_sack, tool_hoe, weapon_spear, crown_laurel]`；`scale: 1.0`；`anims: 标准人形（idle 6 / walk 8 / work / fight / hurt / dead，e/n/s + w 翻转）`；标志件：围裙/头巾/背篓；时代件按 §2.4 替换（青铜剑→铁剑→罩袍）。→ 复用 `biped_m` 全部帧 + 10 类部件，约 0 新模板。
- **社会结构**：`Band → Chiefdom → Kingdom → Empire`；父系·长子继承（`Primogeniture`）为主，商业城邦转 `Elective`；聚落以 `Longhouse 长屋` 为家户单位。
- **职业**：`Farmer 农夫`、`Miller 磨坊工`、`Carpenter 木匠`、`Weaver 织工`、`Potter 陶匠`、`Militia 民兵`、`Priest 祭司`。
- **特色建筑**：`longhouse 长屋`（住 2 户）、`granary 谷仓`（存 `Grain/Flour/Bread`）、`hearth_shrine 灶祠`（Folk/先祖教圣地）。
- **兵种**：`militia 民兵`（短矛+皮盾，低费）、`spearman 长矛兵`、`archer 猎弓手`（时代升级→重步兵/骑士）。
- **特产**：`Grain`、`Bread`、`Cloth`、`Pottery`（以 `Luxury` 记）；副产 `Wood`。
- **文化价值与禁忌**：`collectivism +60, tradition +40, piety +30, industry +30, martial +10, openness 0, hierarchy 0, wanderlust −40`；禁忌 `taboo_kinslaying`、`taboo_arson`（毁灶/烧粮）、`taboo_oathbreak`。
- **与他族关系**：矮人 +1（铁器贸易）、精灵 +1（林缘共处）、逐水民 0（边贸）、沙商民 0、海民 0、半人马 0、兽人 −2、哥布林 −1、巨民 −1、龙裔 −1、蜥蜴人 −1。
- **命名**：`nb_hearth_zh`；人名 `[姓]+[字辈]+[名]`（如 林承安、陈守拙）；地名 `[概念]+[通名]`（青溪渡、鹿鸣原、石堡）；国名 `大+[族根]` 或 `[都名]+国/朝`（大晏、青溪朝）；神名 `[属性]+[亲称]`（灶母、稷母）。神名模板与 §4 神祇一致。

### 3.2 `human_nomad` 逐水民（人类·游牧）

- **起源**：`origin_hearthfire` 次变体「逐水」；设定「把火种装进皮囊、追着草走的人」。
- **群系偏好**：`savanna, grassland, plateau, tundra(夏季)`；随季节 `flow` 与 `moist` 迁徙（哈希错峰，不每 tick 重算）。
- **美术方向**：`biped_m`；`ramp_human_tan`（风沙肤/毛皮衣）；`parts: [fur_hat, fur_mantle, carry_saddle, weapon_bow]`；`scale: 1.0`；坐骑复用 `quadruped_m`（马/驼）换色 ramp。标志件：皮帽、腰带、箭囊。
- **社会结构**：`Band → Chiefdom → League`（部盟/汗庭）；可选`Khanate` 视作 `Kingdom` 变体；继承 `Elective`（库里台）或兄终弟及（`Seniority`）；营地可移动（帐篷建筑 32×56，可打包为 `carry` 物资）。
- **职业**：`Herder 牧人`、`Rider 骑手`、`Tanner 鞣皮`、`Trader 行商`、`Shaman 萨满`。
- **特色建筑**：`yurt 圆帐`、`corral 牧栏`、`totem 图腾柱`（萨满/雷祀圣地，可选）、`market_stall 马市`（季节集市，临时）。
- **兵种**：`horse_archer 骑射手`、`lancer 轻骑`；围城弱（`siege = weak` 数据字段）。
- **特产**：`Meat`、`Hide`、`Cloth`（毛毡）、`Luxury`（皮毛/马匹）。
- **文化价值与禁忌**：`wanderlust +80, martial +50, collectivism +40, openness +20, hierarchy +10, tradition 0, piety 0, industry −10`；禁忌 `taboo_oathbreak`、`taboo_water_waste`（污染水源）、`taboo_enslave_kin`。
- **与他族关系**：半人马 +1、炉民 0、沙商民 +1（商道）、兽人 0（时战时和）、矮人 0、精灵 0、海民 −1（畏水）、哥布林 −1。
- **命名**：`nb_nomad_zh`；人名 2 音节（孛儿帖、阿速台）；氏族 `[兽/色/河]+部`（苍狼部、赤水部）；地名 `[形]+[草/原/戈/滩]`（长草滩、风戈）；国名 `[族根]+汗庭/部盟`。

### 3.3 `human_dune` 沙商民（人类·沙漠商邦）

- **起源**：`origin_hearthfire` 次变体「沙海」；设定「以水井与契约立城的人」。
- **群系偏好**：`desert, badlands`（绿洲/`beach` 河谷）；只沿水源与商路定居。
- **美术方向**：`biped_m`；`ramp_human_dune`（沙黄/靛蓝缠头）；`parts: [turban, veil, carry_crate, weapon_scimitar, coin_pouch]`；`scale: 1.0`；骆驼/商队复用 `quadruped_m`（`parts: saddle_pack`）。标志件：缠头、面纱、货物箱。
- **社会结构**：`League`（商邦联盟）与 `Council`（商团议会）；家族即商号；继承 `Elective`/`Designation`；聚落等级高但疆域小。
- **职业**：`Caravaner 驼商`、`Cisterner 水窖匠`、`Guard 护卫`、`Scribe 账房`、`Broker 掮客`。
- **特色建筑**：`caravanserai 商栈`（补给+住宿）、`cistern 水窖`（旱季保命）、`mint 月塔/铸坊`（Coin/Luxury）。
- **兵种**：`caravan_guard 商队护卫`（弯刀+轻甲）、`crossbowman 弩手`（守城）。
- **特产**：`Luxury`（香料/宝石/玻璃）、`Coin`、`Tool`；中转 `Salt`（以 `Luxury`/`Grain` 记）。
- **文化价值与禁忌**：`openness +70, industry +50, collectivism −20, piety 0, tradition −10, martial 0, hierarchy +10, wanderlust +30`；禁忌 `taboo_oathbreak`（毁约）、`taboo_water_waste`（偷水/毁窖）、`taboo_kinslaying`。
- **与他族关系**：全体 0 或 +1（商贸），与炉民 0、海民 +1、逐水民 +1；对兽人 −1、哥布林 −1（劫商）。
- **命名**：`nb_dune_zh`；人名 `[吉/哈/萨/阿/穆/伊]+[木/德/里/卜/辛]`（萨里木、哈德卜）；商号 `[地根]+[号/行/记]`；地名 `[沙/泉/月/晶/盐/驼]+[城/绿洲/栈/关]`；国名 `[城名]+商邦/联盟`。

### 3.4 `dwarf` 矮人（山民·岩裔；`species.ron` id `dwarf`）

- **起源**：`origin_mountain_forge` 山心锻炉说。
- **群系偏好**：`mountain, alpine, plateau, badlands`（山脚/矿口；`pine` 取木）；不喜 `swamp/desert`。
- **美术方向**：`template: biped_s`（矮壮；以 `scale: 0.75` 表达）；`palette_series: ramp_dwarf_iron`（石灰/铁黑/铜须 3 色）；`parts: [beard_braided, horned_helm, hammer, backpack, lantern]`；`anims: 复用 biped_s 帧（步幅按 stride_m ×0.7 缩短，遵守距离驱动步态）`；标志件：编须环、矿灯、矮镐。
- **社会结构**：`Chiefdom → Kingdom（Hold 山堡）→ Empire（深庭）`；氏族 `Clan` + 长者议会，王称「铸造者王」；继承 `Elective`（氏族长推举）；首都是山堡（`deep_hall`）。
- **职业**：`Miner 矿工`、`Smelter 冶炼工`、`Forgewright 锻匠`、`Runekeeper 铭文师`、`Shieldbearer 盾卫`。
- **特色建筑**：`forge 锻炉`（Ore→Ingot/Tool/Weapon）、`minehead 矿口`（Ore/Stone）、`deep_hall 祖堂`（圣地 + 集会议事）。
- **兵种**：`axe_guard 重甲斧卫`（高甲低速）、`crossbow_dwarf 矮弩手`、`shield_wall 盾墙`（可叠）。
- **特产**：`Ore`、`Ingot`、`Tool`、`Weapon`、`Stone`。
- **文化价值与禁忌**：`tradition +70, industry +70, collectivism +40, hierarchy +30, martial +20, piety +10, openness −20, wanderlust −50`；禁忌 `taboo_oathbreak`（背誓为最大罪）、`taboo_grave_rob`（盗祖堂）、`taboo_arson`（毁炉）。
- **与他族关系**：炉民 +1、精灵 0、逐水民 0、沙商民 +1（矿贸）、海民 0、兽人 −1、哥布林 −1、巨民 −1（山道争锋）、龙裔 −1（火山矿脉之争）、半人马 −1、蜥蜴人 0。
- **命名**：`nb_dwarf_norse`；人名 `[硬辅音+元音+尾]`（Durin, Khazad, Grimbor）；家名 `[父名]+son/dottir` 或 `[地根]+-forge/-deep`；地名 `[词根]+delve/gate/hall/forge`（Ironforge、Deepgate）；国名 `[词根]+Hold/Underkingdom`（Khazad-hold）；神名 `炉心·焠岳`（火山/锻造域）。

### 3.5 `elf` 精灵（林民·叶裔；`species.ron` id `elf`）

- **起源**：`origin_forest_dream` 林眠说。
- **群系偏好**：`forest, grove, rainforest, pine`（不喜 `badlands/volcano`；可涉 `meadow` 林缘）。
- **美术方向**：`biped_m`；`palette_series: ramp_elf_moss`（苔绿/月银/浅金）；`parts: [long_ear, circlet_vine, cloak_leaf, bow_long, quiver]`；`scale: 1.25`（修长）；`anims: 复用 biped_m（步幅 ×1.15，飞行道具无）`；标志件：长耳、藤冠、叶披。
- **社会结构**：`Band → Chiefdom → Kingdom（林庭 Weald）`；长者议会 `Council of Elders` + 林主/女王；继承 `Elective`（长者推举）或母系（`Matrilineal` 视文化）；聚落 `tree_dwelling` 不破坏 `tree` 值。
- **职业**：`Ranger 巡林者`、`Herbalist 采药人`、`Bowyer 制弓`、`Lorekeeper 记岁者`、`Warden 林卫`。
- **特色建筑**：`tree_dwelling 树屋`、`grove_shrine 林祠`（林息教圣地，不砍周围树）、`herb_garden 药园`（产 `Luxury` 草药）。
- **兵种**：`ranger 弓手`（林中隐蔽加成）、`forest_warden 林卫`（长矛）、`beast_caller 唤兽者`（可选，召唤 `wolf/deer` 群）。
- **特产**：`Wood`、`Luxury`（草药/织物）、`Bread`（林果饼/蜂蜜，少量）、`Cloth`。
- **文化价值与禁忌**：`collectivism +40, piety +40, tradition +50, openness −30, martial 0, industry −20, wanderlust −10, hierarchy −10`；禁忌 `taboo_arson`（焚林，最重）、`taboo_grave_rob`（伐祖树）、`taboo_kinslaying`。
- **与他族关系**：炉民 +1（林缘契约）、半人马 +1、逐水民 0、海民 0、沙商民 0、矮人 0、哥布林 −1、兽人 −2（伐林与掠夺）、巨民 −1、龙裔 −1（烈焰焚林）、蜥蜴人 0。
- **命名**：`nb_elf_syl`；人名 `[流音音节×2]+[柔尾 -iel/-ion/-wen]`（Aelthae、Silwen、Lorien）；地名 `[词根]+wood/glen/mere/hollow`（Silvenmere、Aelglen）；国名 `[词根]+Weald/Reach`；神名 `林母·栖萝`。

### 3.6 `orc` 兽人（裂舌部；`species.ron` id `orc`）

- **起源**：`origin_first_blood` 初血·裂土说。
- **群系偏好**：`grassland, savanna, mountain, badlands, grove(边)`；不事农耕（以牧猎+掠夺+粗耕）。
- **美术方向**：`biped_m`；`palette_series: ramp_orc_ash`（灰绿皮/骨白/血红战纹）；`parts: [tusks, war_paint, topknot, cleaver, banner_tusk]`；`scale: 1.25`；`anims: 复用 biped_m（更外放，攻击动画可共享帧序）`；标志件：獠牙、战纹、骨旗。
- **社会结构**：`Band → Chiefdom → Kingdom（战庭）`；强者为酋（挑战制 `TrialOfStrength`，由 `LifeEvent` 触发），萨满为第二权力；继承 `Elective`（挑战胜者）；聚落 `war_camp`。
- **职业**：`Warrior 战士`、`Hunter 猎手`、`Beastmaster 驯兽师`、`Bonecarver 刻骨匠`、`Warshaman 战萨满`。
- **特色建筑**：`war_drum_tower 战鼓台`（集兵/士气）、`beast_pen 兽栏`（驯狼/座狼）、`burning_forge 粗熔炉`（Weapon 低质）。
- **兵种**：`berserker 狂战士`（低甲高伤）、`wolf_rider 狼骑`、`axe_thrower 飞斧手`。
- **特产**：`Meat`、`Hide`、`Weapon`（粗制）。
- **文化价值与禁忌**：`martial +90, collectivism −10, hierarchy +50, openness −10, tradition −20, piety +10, industry −20, wanderlust +20`；禁忌 `taboo_cowardice`（怯战）、`taboo_enslave_kin`（役使同族战俘为奴）、`taboo_oathbreak`（弱约束）。
- **与他族关系**：巨民 +1、半人马 0、哥布林 0（可雇佣）、逐水民 0、沙商民 −1、炉民 −2、精灵 −2、矮人 −1、海民 −1、龙裔 0（敬强）、蜥蜴人 0。
- **命名**：`nb_wild_tongue`；人名 短促 1–2 音节（Gor, Krag, Urzug, Snag）；氏族 `[词根]+-maw/-fang/-tusk/-claw`（Kragmaw、Urktusk）；地名 `[词根]+-pit/-crag/-mire`；国名 `[族根]+Horde/战庭`；神名 `霆父`/`裂舌祖灵`。

### 3.7 `goblin` 哥布林（穴居小民；`species.ron` id `goblin`）

- **起源**：`origin_first_blood` 次变体「灰坑」；设定「在废弃矿坑与乱石间活下来的小个子」。
- **群系偏好**：`badlands, grove, mountain(低坡), swamp`；跟废墟/矿口走。
- **美术方向**：`template: biped_s` + `scale: 0.75`；`palette_series: ramp_goblin_olive`（橄榄绿/土褐/锈红）；`parts: [long_nose, big_ear, sack, dagger, goggles]`；`anims: 复用 biped_s（步频快，stride ×0.6）`；标志件：大耳、麻袋、护目镜。
- **社会结构**：`Band → Chiefdom（Brood 群巢）`；头目 + 萨满/拾荒长老；继承 `Elective`（最狡猾者上位，暗杀常见）；聚落 `warren` 可建在废矿/废墟。
- **职业**：`Scavenger 拾荒者`、`Tinker 巧匠`、`Trapper 陷阱师`、`Slinger 投石手`、`Runner 传令`。
- **特色建筑**：`trap_works 陷阱坊`、`scrap_pit 废料堆`（Tool/Ore 回收）、`totem_pole 图腾柱`（萨满圣地）。
- **兵种**：`slinger 投石手`、`stalker 潜行者`（夜行/偷袭）、`trapper 陷阱兵`（放置减速陷阱）。
- **特产**：`Tool`、`Ore`（拾荒回收）、`Weapon`（粗劣）。
- **文化价值与禁忌**：`collectivism +30, openness +30, tradition −30, martial +30, piety 0, industry +20, hierarchy −20, wanderlust +40`；禁忌少（仅 `taboo_cannibalism`）；对「偷窃」无禁忌（`no_taboo_theft` 标签）。
- **与他族关系**：鼠民 +1（衍生）、兽人 0、蜥蜴人 0、沉眠者秘教 0；对其余 −1（被歧视/互掠）。
- **命名**：`nb_wild_tongue` 变体（短音+叠音：Snik, Nik, Grib, Yaz）；氏族 `[词根]+-warren/-pit/-snag`；地名 `-pit/-warren/-mire`；国名 `[族根]+Warren/Swarm`。

### 3.8 `merfolk` 海民（鱼人/潮裔；`species.ron` id `merfolk`）

- **起源**：`origin_sea_cradle` 潮汐摇篮说。
- **群系偏好**：`shallow_sea, reef, beach`（可涉 `lake/river/estuary`）；不居 `deep_sea`（只航行/捕猎）。
- **美术方向**：`template: biped_m` + 水生部件（或复用 `aquatic` 下身分段，二者取一，25 章建议「`biped_m` + 部件/ramp」）；`palette_series: ramp_sea_teal`（青绿/珠白/珊瑚橙）；`parts: [fin_ear, gill_marks, webbed_hand, trident, pearl_net]`；`scale: 1.0`；标志件：鳍耳、鳃纹、三叉戟。水中 `anim` 切换为游姿（复用 `aquatic` 帧）。
- **社会结构**：`Band → Chiefdom → Kingdom（TideCourt 潮庭）`；母系潮主 + 祭司（潮月教/渊海教）；继承 `Matrilineal` 或 `Seniority`；聚落建于 `beach/shallow_sea`（`reef_hall` 珊瑚庐，半水下）。
- **职业**：`Fisher 渔夫`、`PearlDiver 采珠人`、`Navigator 领航`、`Tidepriest 潮祭司`、`Weaver 织网`。
- **特色建筑**：`reef_hall 珊瑚庐`、`tide_shrine 潮祠`（潮月/渊海圣地，潮汐节日）、`weir 渔堰`（Fish 产出）。
- **兵种**：`tide_spear 潮矛手`（涉水加成）、`dolphin_rider 豚骑`（海战/侦察）、`harpooner 鱼叉手`。
- **特产**：`Fish`、`Luxury`（珍珠/珊瑚）、`Cloth`（海藻纤维）。
- **文化价值与禁忌**：`collectivism +50, piety +50, openness +20, tradition +30, martial 0, hierarchy +10, industry +20, wanderlust 0`；禁忌 `taboo_sea_poison`（毒海/污渔场）、`taboo_water_waste`、`taboo_kinslaying`。
- **与他族关系**：炉民 0（渔市）、沙商民 +1、精灵 0、逐水民 −1（水陆之争）、矮人 0、兽人 −1、哥布林 −1、蜥蜴人 0、龙裔 0。
- **命名**：`nb_sea_poly`；人名 开音节 2–3 段（Kaloa, Moana, Nalua, Keahi）；地名 `[词根]+-reef/-tide/-haven/-atoll`（Moatide、Kaloa-reef）；国名 `[词根]+Tides/Conclave`（Loa-Tides）；神名 `渊君·沧溟`、`汐母·望舒`。

### 3.9 `lizardfolk` 蜥蜴人（鳞民·沼裔；`species.ron` id `lizardfolk`）

- **起源**：`origin_deep_sleeper` 次变体「泥生」或 `origin_sea_cradle` 次变体（二选一，按群系：沼泽取前者）。
- **群系偏好**：`swamp, rainforest, desert`（三大分支：泥鳞/林鳞/沙鳞，用 `variant` 换 ramp）；冷血：低温格 `habitat_score` 低（`temp_fit` 偏暖）。
- **美术方向**：`template: biped_m` + 尾（与 25 章「复用 biped_m」一致）；`palette_series: ramp_lizard_clay`（泥褐/苔绿/沙金）；`parts: [crest, tail, scale_pattern, spear_bone, sun_disc]`；`scale: 1.0`；标志件：头冠、鳞纹、骨矛。
- **社会结构**：`Band → Chiefdom`（血族 Brood，太阳祭司 + 族母）；继承 `Matrilineal`（族母传女）或 `Seniority`；聚落 `mud_dais` 泥台。
- **职业**：`Mudfarmer 泥耕`、`Hunter 猎手`、`Sunpriest 日祭司`、`Poisoner 调毒`、`Hatchery_keeper 守卵人`。
- **特色建筑**：`sun_dais 日台`（曦阳教圣地；决定季节观）、`hatchery 孵化池`（人口增长加速）、`reed_walk 苇道`（沼泽通行）。
- **兵种**：`poison_spear 毒矛手`、`giant_lizard_rider 巨蜥骑`、`blowgunner 吹箭手`。
- **特产**：`Fish`、`Meat`、`Luxury`（香料/毒药）、`Hide`。
- **文化价值与禁忌**：`tradition +60, piety +40, collectivism +30, hierarchy +20, martial +20, openness −20, tradition-innov −40, wanderlust −20`（革新维 −40）；禁忌 `taboo_egg_abandon`（弃卵）、`taboo_kin_betray`、`taboo_cowardice`。
- **与他族关系**：海民 0、精灵 0、兽人 0、哥布林 0、炉民 −1（畏沼泽）、沙商民 0（香料贸易）、龙裔 +1（暖脉相惜）。
- **命名**：`nb_lizard_swamp`（第 10 套，§6.3）；人名 叠辅音+长元音（Ssesh, Tzak, Xil'ka）；地名 `-mire/-fen/-dune`；国名 `[族根]+Brood/Sun-Court`。

### 3.10 `centaur` 半人马（逐风者；`species.ron` id `centaur`）

- **起源**：`origin_hearthfire` 次变体「逐风」或 `origin_first_blood` 次变体（按命名套件归 `nb_nomad_zh` 同源）。
- **群系偏好**：`savanna, grassland, pine(林缘)`；与逐水民共享草场（竞争/通婚/共牧）。
- **美术方向**：`template: quadruped_m` + 人形上身部件（25 章明确「半人马四足躯干」用模板+部件表达）；`palette_series: ramp_centaur_dun`；`parts: [human_torso, horn_bow, quiver, banner_tail]`；`scale: 1.25`；`anims: 复用 quadruped_m 步态 + 上身 idle/fight`。
- **社会结构**：`Band → Chiefdom → League`（部盟）；氏族议事 + 竞技选首领（`TrialOfSpeed`）；继承 `Elective`；营地 `wind_camp` 可迁移（wanderlust 高）。
- **职业**：`Runner 信使`、`HorseArcher 骑射手`、`Herder 牧者`、`Starreader 观星者`。
- **特色建筑**：`round_tent 圆帐`、`race_course 竞风场`（节日与选拔）、`sky_shrine 观星台`（潮月/星象圣地）。
- **兵种**：`centaur_archer 半人马弓骑`（移动射击）、`lancer 冲阵枪骑`。
- **特产**：`Meat`、`Hide`、`Cloth`。
- **文化价值与禁忌**：`wanderlust +80, martial +40, openness +30, collectivism +20, hierarchy −10, tradition 0, piety +10, industry −20`；禁忌 `taboo_enslave_kin`（以套索/围栏束缚同族为奇耻）、`taboo_cowardice`。
- **与他族关系**：逐水民 +1、精灵 +1、兽人 0、炉民 0、矮人 −1、海民 0、龙裔 0、哥布林 −1。
- **命名**：`nb_nomad_zh`（同源方言）；人名 `[双音节]+[风/蹄/星缀]`（阿岚、赤蹄、星原）；地名 `[形]+[风/草/坡]`；国名 `[族根]+风盟/部盟`。

### 3.11 `giantborn` 巨民（山岳/霜原后裔；`species.ron` id `giantborn`）

- **起源**：`origin_sky_bone` 次变体「霜骨」；设定「古龙蜕骨时落下的霜雪里站起来的人」。
- **群系偏好**：`alpine, tundra, mountain`（寒冷高地）；`desert` 少量分支（沙巨）。
- **美术方向**：`template: giant` + `scale: 1.5`；`palette_series: ramp_giant_frost`（霜蓝/石灰/兽毛褐）；`parts: [horns, fur_mantle, stone_club, bone_totem]`；`anims: 复用 giant 模板帧`；标志件：牛角盔、毛披、石棒（主体 ≤64×48，超限拆分段，遵守 25 章）。
- **社会结构**：`Band → Chiefdom`（霜父/族长）；继承 `Seniority` 或 `Primogeniture`；人口稀少（全体 ≤ 每图 400 具名，表值 `global_cap`）[设计初值]。
- **职业**：`Stonecarver 石匠`、`Hunter 猎手`、`Mammoth_keeper 驯猛犸`、`Frost_singer 霜歌者`。
- **特色建筑**：`stone_ring 石环`（圣地/历法观测）、`bone_tent 兽骨帐`、`mammoth_pen 猛犸栏`。
- **兵种**：`giant_slinger 投石巨汉`、`mammoth_rider 猛犸战兽`（稀有，每军 ≤1）。
- **特产**：`Meat`、`Hide`、`Stone`、`Luxury`（象牙/骨雕）。
- **文化价值与禁忌**：`tradition +60, martial +40, collectivism +40, hierarchy +40, piety +20, openness −30, industry −10, wanderlust −30`；禁忌 `taboo_oathbreak`、`taboo_cannibalism`、`taboo_kinslaying`。
- **与他族关系**：兽人 +1、矮人 −1、炉民 −1（边地摩擦）、精灵 −1、龙裔 0、海民 0、逐水民 0。
- **命名**：`nb_giant_frost`（第 11 套，可并入 `nb_dwarf_norse` 的硬辅音变体）；人名 3 音节（Borgrim, Hrafn, Skaldi）；地名 `-fell/-tarn/-cairn`；国名 `[族根]+Clanhold/Frost-Reach`。

### 3.12 `dragonkin` 龙裔（半神后裔；`species.ron` 扩展 id `dragonkin`；20 §6.5 已登记，不入 201；与 06 `Person` 边界见 D-20-09；LORE 12 种族 ↔ 20 物种映射见 20 §6.5 映射表）

- **起源**：`origin_sky_bone` 天骨·龙蜕说；设定「拾龙蜕、饮龙血而得的半神血脉」——本作唯一的「半神后裔」可玩文化原型（单列，不在 148 候选 K 类之内，作为 20 章「扩展 12–20 种」的一部分，需在候选清单登记）[设计初值]。
- **群系偏好**：`volcano, mountain, alpine, badlands`；少量居 `plateau`。
- **美术方向**：`biped_m` + `scale: 1.25`；`palette_series: ramp_dragon_ember`（鳞红/炭黑/熔金）；`parts: [horns, scale_patch, wing_cloak, tail, glaive]`；`anims: 复用 biped_m`（「龙翼」为 `back` 部件披风，非飞行帧；真飞行只给神话生物 `dragon`）；标志件：角、鳞斑、翼披、长戟。
- **社会结构**：`Kingdom`（血庭/龙庭）起步，`government: Theocracy` 或 `Monarchy`；血统 `Bloodline` 阶序 + `disputed` 合法性（继承危机高发，`legitimacy` 初始 −10）；人口上限低（每图 ≤ 500 具名）[设计初值]；可为 `Faith` 的 `state_faith` 绑定（龙脉圣教）。
- **职业**：`Emberpriest 焰祭司`、`Scale_guard 鳞卫`、`Mineseeker 熔脉寻矿`、`Skywatcher 观龙者`。
- **特色建筑**：`dragon_shrine 龙祠`（龙脉教圣地）、`ember_vault 火窟`（矿+锻）、`roost_tower 栖龙塔`（神话生物 `dragon` 栖息契约点）。
- **兵种**：`dragon_guard 龙卫`（重甲长戟）、`fire_thrower 火油兵`、`wyvern_rider 双足飞龙骑`（稀有）。
- **特产**：`Weapon`、`Ingot`、`Luxury`（龙鳞/火山琉璃）。
- **文化价值与禁忌**：`hierarchy +80, martial +60, piety +50, tradition +40, collectivism +20, openness −40, industry +10, wanderlust −20`；禁忌 `taboo_godslay`（弑龙/渎祖为死罪）、`taboo_oathbreak`、`taboo_kinslaying`。
- **与他族关系**：蜥蜴人 +1、兽人 0、巨民 0、海民 0、炉民 −1、精灵 −1、矮人 −1、哥布林 −1、半人马 0、逐水民 0。
- **命名**：`nb_dragon_high`；人名 `[词根]+[-ax/-ion/-eth/-or]`（Vorax, Kaelion, Thareth, Ixor）；地名 `[词根]+-spire/-caldera/-crag/-vault`（Ashenspire、Vorcaldera）；国名 `[族根]+Dominion/Flame`（Vorax-Dominion）；神名 `祖龙·九曜`；半神/神使名 `太阳神使` 等由神祇条目派生。

### 3.13 种族关系矩阵（初始 `opinion` 对角线为 0；对称；`+2/+1/0/-1/-2`）

| | 炉民 | 逐水 | 沙商 | 矮人 | 精灵 | 兽人 | 哥布林 | 海民 | 蜥蜴人 | 半人马 | 巨民 | 龙裔 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **炉民** | — | 0 | 0 | +1 | +1 | −2 | −1 | 0 | −1 | 0 | −1 | −1 |
| **逐水民** | 0 | — | +1 | 0 | 0 | 0 | −1 | −1 | 0 | +1 | 0 | 0 |
| **沙商民** | 0 | +1 | — | +1 | 0 | −1 | −1 | +1 | 0 | 0 | 0 | 0 |
| **矮人** | +1 | 0 | +1 | — | 0 | −1 | −1 | 0 | 0 | −1 | −1 | −1 |
| **精灵** | +1 | 0 | 0 | 0 | — | −2 | −1 | 0 | 0 | +1 | −1 | −1 |
| **兽人** | −2 | 0 | −1 | −1 | −2 | — | 0 | −1 | 0 | 0 | +1 | 0 |
| **哥布林** | −1 | −1 | −1 | −1 | −1 | 0 | — | −1 | 0 | −1 | −1 | −1 |
| **海民** | 0 | −1 | +1 | 0 | 0 | −1 | −1 | — | 0 | 0 | 0 | 0 |
| **蜥蜴人** | −1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | — | 0 | 0 | +1 |
| **半人马** | 0 | +1 | 0 | −1 | +1 | 0 | −1 | 0 | 0 | — | 0 | 0 |
| **巨民** | −1 | 0 | 0 | −1 | −1 | +1 | −1 | 0 | 0 | 0 | — | 0 |
| **龙裔** | −1 | 0 | 0 | −1 | −1 | 0 | −1 | 0 | +1 | 0 | 0 | — |

> 关系值只作**初始 `opinion`**，之后由 `OpinionDelta` 日志演化（`opinion = 初值 + Σ delta`，可解释断言）；不可写成静态常数表参与裁决。数据放 `races.ron` 的 `relations: [(RaceId, i8)]`，`validate()` 检查对称与对角为 0。
> **扩展种族（不在 12 原型内，按需启用）**：`dark_elf` 夜裔（精灵 `variant`，地下/夜行，`ramp_elf_night`）、`halfling` 半身人（炉民 `variant`，`scale 0.75`，田园）、`ratfolk` 鼠民（哥布林 `variant`，废墟/疫病）、`kobold` 狗头人（蜥蜴人/兽人混合边民）。四者复用既有模板与 `NameBase`，不新增 §3 条目。

---

## 4. 宗教与神话（`faiths.ron` / `deities.ron` / `blessings.ron` / `dooms.ron`）

### 4.1 十二个信仰体系（`faiths.ron`；≥8 达标）

设计口径：`Faith.kind ∈ {Folk, Organized, Cult, Heresy}` 是**状态**而非固定身份（FSM 见 §4.3）；下表「类型」列写典型路径。`shrine` 必须是 07 章建筑表 id；`deity` 必须存在于 §4.2 的 14 位神祇；`conversion/decline/ritual` 字段默认值取自研究稿样例（`research-weather-disaster-powers.md:1060-1078`），每教可覆盖。`holy_sites` 为 `Cell` 列表，由 `PowerOp::Consecrate` 或建筑落成写入。

| # | FaithId | 名称 | 典型路径 | 主神 | 主要种族/文化 | 教义要点（`doctrine_tags` + 3 条 `tenets`） | 圣地/仪式 | 传播特征 | 敌对/张力 |
|---:|---|---|---|---|---|---|---|---|---|
| 1 | `hearth_ancestors` | 炉火先祖教 | `Folk → Organized` | `hearth_mother` 灶母 | 炉民、逐水民、沙商民 | `ancestor, hearth, hospitality`；敬祖、守灶火不灭、待客以食 | `hearth_shrine` 灶祠；每季 1 次「续火祭」（`favor+3`） | 随家族/迁居传播；`contact 14‰`、`trade 5‰` | 虚渊教（斥为无祖之辈）；与龙脉教争「谁的血脉更古」 |
| 2 | `solar_order` | 曦阳正教 | `Folk → Organized → Cult` | `solar_father` 曜父 | 炉民城邦、蜥蜴人（日台派）、沙商（部分） | `law, light, purity`；日升而作、法条刻碑、净火驱秽 | `sun_altar` 日坛/日台；夏至「日轮祭」（`favor+4`） | 沿商路与征服传播；`miracle 40‰`、`trade 6‰`；跨文化成本 ×2 | 沉眠者秘教、虚渊教（「长夜之敌」）；与雷祀争「天罚之权」 |
| 3 | `moon_tide` | 潮月教 | `Folk → Organized` | `moon_mother` 汐母 | 海民、渔村、半人马观星者 | `tide, dream, patience`；观潮知时、月圆行祭、梦为神谕 | `tide_shrine` 潮祠/观星台；每月相（40 tick 账期月）一次「观潮」 | 沿海岸与渔市传播；`contact 12‰`、神迹 35‰ | 与「潮月—渊海」共祀（民间兼信），海上争端激化时分裂 |
| 4 | `storm_cult` | 雷祀 | `Folk → Organized` | `tempest` 霆父 | 逐水民、兽人、山地牧民 | `storm, courage, omen`；雷为天父之鞭，勇者不避雷 | `totem` 图腾柱/雷坛；夏季「雷鼓节」（`favor+4`） | 随部盟与劫掠传播；`miracle 45‰`（雷击目睹）；跨界传播无惩罚（战团带教） | 曜父（争夺天象解释）；虚渊教 |
| 5 | `forge_flame` | 炉心火教 | `Folk → Organized` | `forge_lord` 炉心 | 矮人、部分龙裔、哥布林（拾炉派） | `forge, oath, craft`；一诺千钧、炉火不绝、器成祭炉 | `forge` 锻炉/祖堂；秋季「铸炉节」（`favor+4`） | 随工匠迁徙与矿贸传播；`contact 10‰`、`trade 6‰` | 与龙裔（火山矿脉）摩擦；对虚渊教「熔其炉」的教义式敌视 |
| 6 | `forest_breath` | 林息自然教 | `Folk → Organized` | `mother_forest` 林母 | 精灵、林缘炉民、部分半人马 | `nature, balance, cycle`；取一木种三木、圣树不可伐 | `grove_shrine` 林祠；春季「林醒日」（`favor+4`） | 随林缘聚落与朝圣传播；`contact 10‰`；对高能耗工业时代 `favor` 漂移 − | 炉心火教（伐木 vs 护林）；虚渊教；对龙裔「焚林之焰」为敌对教义 |
| 7 | `abyss_sea` | 渊海教 | `Folk → Organized → Cult` | `abyss_lord` 渊君 | 海民、岛民、港口水手（跨族） | `sea, offering, fear`；入海先祭、不渔幼、风暴献牲 | `tide_shrine` 潮祠（临海）；春、冬「潮生祭/潮归祭」 | 随航线传播（水路成本低）；`contact 12‰`、`trade 4‰` | 与潮月教「同海不同神」；对虚渊教「引海怪」敌视 |
| 8 | `dragon_covenant` | 龙脉圣教 | `Folk → Organized`（神权） | `dragon_ancestor` 祖龙 | 龙裔、巨民（从属）、少量兽人（敬强） | `bloodline, sovereignty, trial`；血脉即天命、强者受命、龙蜕为圣物 | `dragon_shrine` 龙祠；秋季「龙焰祭」；每代一次「承蜕礼」 | 不主动传教（`conversion ×0.5`），靠征服与联姻扩散 | 与精灵、矮人、炉民长期边境摩擦；极度仇视「弑龙者」（`CasusBelli::Godslay` 可选） |
| 9 | `grain_mother` | 丰穰母教 | `Folk → Organized` | `grain_mother` 稷母 | 炉民农耕核心区、半身人 | `harvest, fertility, sharing`；谷不落地、饥年开仓、祭以初穗 | `granary` 谷仓旁的「稷坛」；开犁节/收获祭 | 随农耕扩散最快（`contact 16‰`，同文化加成）；异文化成本 ×2 | 疫使（歉收/瘟疫）；虚渊教（蝗与荒） |
| 10 | `mountain_oath` | 山契教 | `Folk → Organized` | `mountain_father` 磐翁 | 矮人（部分氏族）、巨民、山民 | `oath, stone, endurance`；立石为誓、违誓山崩、庇护登者 | `stone_ring` 石环/山顶石堆；立誓与「登顶祭」 | 随 clan 与商道传播；`contact 10‰` | 与河伯教（山洪 vs 筑坝）；虚渊教 |
| 11 | `sleepers_whisper` | 沉眠者秘教 | `Cult`（常为 `Heresy`） | `the_sleeper` 沉眠者 | 哥布林（拾荒萨满）、部分蜥蜴人、矿工与失眠者 | `sleep, silence, deep`；梦即真、勿唤其醒、震为翻身 | 无公开圣地（`shrine: deep_pit` 深坑/废矿）；冬季「沉眠安息」 | 地下/废墟小圈层传播；`contact 6‰`；一旦公开即被正教推为 `Heresy` | 曜父正教（「逐夜者」）；山契教（斥其窃山） |
| 12 | `void_chaos` | 虚渊教 | `Heresy / Cult` | `void_devourer` 虚噬 | 亡国遗民、失意学者、邪教徒 | `void, question, end`；万物无义、星落为问、终末即归 | 无圣地（`shrine: rift_stone` 裂隙石）；冬至「虚渊之夜」（多被禁） | 只在**危机后**传播：瘟疫/大灾/亡国聚落 `contact ×3`；`miracle 20‰` | 与**所有**正教敌对；触发 `CasusBelli::HolyWar` 与「净化」议案 |

> **合法性与惩罚**：`parent == None && kind == Folk` 合法；`kind == Heresy` 必须有 `parent`；`Cult` 允许 `parent`；`void_chaos` 与 `sleepers_whisper` 在多数政权下被标 `banned=true`（可由政策 `Policy::Tolerance` 解除），被禁信仰聚落改信/传教被禁，被发现写 `Fact::HeresyEmbraced` [依据: `research-weather-disaster-powers.md:1075-1094`；`volumes/04-…md:409-417`]。

### 4.2 十四位神祇（`deities.ron`；≥12 达标）

字段：`id, name, domains, temperament(−100..+100), symbol, favored_powers[], hated_powers[], blessing_pool[], curse_pool[], avatar_species?, origin, tenets_summary`。`favored_powers/hated_powers` 只可填 §7 的 41 项（含可选 E 组中 `bless/curse/consecrate` 三项），`validate()` 校验存在性；`blessing_pool/curse_pool` 引用 `blessings.ron` 且 kind 必须匹配。`temperament` 决定「灾难降临时 `favor` 增或减」（暴戾 −：敬畏 +；仁慈 +：受灾 −）[依据: `research-weather-disaster-powers.md:1095-1112`]。

| # | DeityId | 名号 | 领域 `domains` | 气质 | 象征 | 亲善神力（`favored_powers`） | 厌恶神力（`hated_powers`） | 祝福池 / 诅咒池 | 信徒行为（可观察） | 敌对 | 神使/化身 `avatar_species` |
|---:|---|---|---|---:|---|---|---|---|---|---|---|
| 1 | `hearth_mother` | 灶母·薪媪 | Hearth, Ancestors, Home | +60 | 陶灯与余烬 | `abundance, heal, inspire, spawn_person` | `quake, fire, plague` | `hearth_blessing` / `hearth_gone` | 每季续火祭、守灶不灭、祖灵夜团聚 | `void_devourer`、`the_sleeper` | — |
| 2 | `solar_father` | 曜父·曦昀 | Sun, Light, Law | +40 | 金轮十二芒 | `heatwave, heal, inspire, lightning`（正午） | `fog, coldwave, plague` | `sun_clear, sun_burn` / `sun_scorch, long_night` | 日轮祭、正午祈法、刻法典碑 | `the_sleeper`、`void_devourer`、`plague_bringer` | `solar_avatar` 太阳神使 |
| 3 | `moon_mother` | 汐母·望舒 | Moon, Tide, Dreams | +20 | 银贝与月潮 | `rain, fog, heal, abundance` | `drought, fire` | `tide_luck, dream_sleep` / `moon_madness` | 观潮、月圆夜祭、梦兆记录 | `void_devourer` | — |
| 4 | `tempest` | 霆父 | Storm, Sea | −20 | 叉状雷与乌云 | `lightning, lightning_storm, rain, tsunami, tornado` | `drought, fire` | `storm_mark, sailors_luck` / `drowned_harvest, black_sky` | 雷鼓节、出海祈风、避雷木 | `void_devourer`、`the_sleeper` | `storm_avatar` 雷神使 |
| 5 | `forge_lord` | 炉心·焠岳 | Forge, Fire, Stone | 0 | 铁砧与炉心 | `volcano, fire, raise, inspire` | `flood, quake, coldwave` | `forge_temper` / `slag_curse` | 开炉前祭、铸炉节、器成祭炉 | `void_devourer` | — |
| 6 | `mother_forest` | 林母·栖萝 | Forest, Growth, Beasts | +50 | 叶环与鹿角 | `forest, abundance, heal, spawn_herd` | `fire, drought, locust` | `leaf_grace` / `thornwrack` | 林醒日、种树还愿、不伐圣木 | `void_devourer` | `forest_mother` 森林之母 |
| 7 | `abyss_lord` | 渊君·沧溟 | Sea, Depths, Fishermen | −30 | 三叉与鲸骨 | `rain, tsunami, abundance, lightning` | `drought, volcano, plague` | `deep_lungs, sailors_luck` / `drowned_harvest` | 入海先祭、不渔幼、潮生/潮归祭 | `void_devourer` | `sea_god` 海神 |
| 8 | `dragon_ancestor` | 祖龙·九曜 | Dragons, Sky, Sovereignty | 0 | 九曜龙鳞与龙蜕 | `lightning, heatwave, inspire, summon_myth` | `coldwave, flood, harm`（伤龙裔） | `dragon_blood` / `scale_rot` | 龙焰祭、承蜕礼、供奉龙蜕 | `void_devourer` | —（圣兽：`red_dragon` 等） |
| 9 | `grain_mother` | 稷母·穰姬 | Agrarian, Harvest | +50 | 麦穗与陶瓮 | `rain, abundance, heal, spawn_herd` | `locust, drought, plague` | `fruitful_year` / `blight_curse` | 开犁节、收获祭、饥年开仓 | `plague_bringer`、`void_devourer` | `harvest_guardian` 丰收守护 |
| 10 | `mountain_father` | 山神·磐翁 | Mountain, Oath, Endurance | +10 | 石堆与山印 | `raise, quake, inspire` | `lower, flood` | `stone_oath` / `landslide_curse` | 立石为誓、登顶祭、护路 | `void_devourer` | `mountain_spirit` 山神 |
| 11 | `river_lord` | 河伯·澜伯 | River, Floods, Crossings | +10 | 水纹与渡船 | `rain, flood, heal` | `drought, volcano, fire` | `clear_water` / `burst_bank` | 开河祭、渡口施茶、不污上游 | `void_devourer` | `river_god` 河神 |
| 12 | `plague_bringer` | 疫使·瘴君 | Plague, Decay | −60 | 灰幡与枯骨 | `plague, locust, fog` | `heal, abundance, consecrate` | （无常规祝福）`miasma_mark` / `pestilence, blight_curse` | 避疫祭、病者隔离、献牲 | `solar_father`、`grain_mother`、`moon_mother` | `plague_avatar` 瘟疫使者 |
| 13 | `the_sleeper` | 沉眠者·无梦之眠 | Sleep, Deep Earth, Forgotten | −40 | 闭目石像与倒置山 | `quake, volcano, coldwave, fog` | `inspire, heal, abundance, raise` | `dreamless` / `nightmare_quake, stone_sleep` | 沉眠安息、守秘、勿扰深矿 | 全体生者（尤 `solar_father`） | —（巨像 `colossus`） |
| 14 | `void_devourer` | 虚噬·无相 | Void, Chaos, End | −100 | 无面之环与缺口 | `meteor, meteor_shower, doom_start, plague` | `heal, abundance, consecrate, bless` | （无）`void_sight` / `void_touch, long_night` | 虚渊之夜（秘仪）、毁圣地、收留亡国者 | **所有神祇** | —（恶魔领主 `demon_lord`） |

> **神使/化身说明**：`avatar_species` 指向 20 章 148 候选 I 类的 8 个 `myth_tier 4` 生物 id（`mountain_spirit, river_god, sea_god, solar_avatar, storm_avatar, forest_mother, plague_avatar, harvest_guardian`）[依据: `research-content-creature-rules.md:1001-1008`]；化身**不是**独立神祇，而是神祇的 LOD3 显形（同一 `deity_id` 绑定，`myth_tier 4`，全图 ≤6，用 `PowerOp::SummonMyth` 同族逻辑召唤，冷却 400 tick，无信仰加成时需圣地）[设计初值]。**首版范围**（对齐 Q-ART-03 建议）：首版启用 6 个神话生物（赤龙 `red_dragon`、海怪 `kraken`、鹏 `roc`、独眼巨人 `cyclops`、凤凰 `phoenix`、树精 `treant`）+ 4 个神使（`solar_avatar, storm_avatar, forest_mother, plague_avatar`），其余 M4 解锁。

### 4.3 宗教传播、分裂与生命周期规则（可运行）

#### (a) 生命周期 FSM（默认阈值取自 `research-weather-disaster-powers.md:1101-1125`）

```text
Folk（草根，parent=None）
  ├─(有圣地 + 信徒 ≥ 12 + 神迹 ≥ 1)──▶ Organized（建制，parent=None 或保留 origin）
  │      ├─(favor ≥ 60 且与文化同化)──▶ Cult（秘教；扩张受限但 favor 增长快）
  │      ├─(母教分裂：教义冲突 + 边界聚落 + heretic_permille 判定)──▶ Heresy（异端，parent=母教）
  │      └─(信徒=0 或 圣地全毁 且 连续 2 年无圣地)──▶ Extinct
  └─(无信徒 2 年 / 圣地全毁)──▶ Extinct
任何信仰：连续 no_shrine_seasons（默认 6 季）无圣地/无仪式 → 每季 favor −6 → 进入 neglect_curse 阈值
```

#### (b) 五条传播通道（**只在既有事件上判定**，不每 tick 逐人跑；随机键取双方较小 ID，一次接触只耗一个随机数）[依据: `volumes/04-…md:388-417`；`research-weather-disaster-powers.md:1120-1130`]

| 通道 | 触发事件 | 默认概率（千分比） | 修饰 | 写入 |
|---|---|---|---|---|
| 接触 `contact` | 同工单/同住房/同设施在场（每季每组抽 ≤64 对） | `contact_permille: 12`（炉火先祖 14、丰穰母教 16） | `favor` 高时 ×`(1 + favor/200)`；有圣地 ×1.5；跨文化改信成本 ×2、异端改信成本 ×4 | `Person.faith`、`Fact::Converted`、`faith_share` 缓存 |
| 神迹目睹 `miracle` | `Fact::MiracleWitnessed`（神力半径内且 `witness_radius` ≤24 格） | `miracle_permille: 35`（雷祀 45） | 亲善神力 ×1.0、厌恶神力 ×0（甚至 −favor）；`favor +2..+10` | `Fact::MiracleWitnessed`、`favor` |
| 贸易 `trade` | 商队交付回执落地 | `trade_permille: 4` | 同文化 ×1.5；跨文化 ×0.5 | `Fact::SkillLearned` 同挂点 |
| 成员携带（无随机） | 迁居 / 婚配 / 拓荒 / 联姻 | 100% 携带自身 `faith` | 无 | 随 Migration/婚配事件 |
| 使节/朝圣 | 外交 `Envoy` 议案、`Pilgrimage` 人生事件 | 按议案预算 | 圣地所在地信仰 + | `Fact::Pilgrimage` |

#### (c) 分裂（Schism / Heresy）四种可触发事件（均写 `Fact::SchismOccurred` 或 `Fact::FaithFounded`，`tier = Permanent`）

1. **先知事件**：具名角色（`piety ≥ 阈值` + `charisma` 特质）在母教 `favor ≤ 20` 或刚经历大灾后触发 `LifeEvent::Prophesy` → 生成新信仰 `Heresy`：`parent = 母教`、`deity` 沿用或指向同域另一神（由 `schism_table` 数据指定）、`origin = Settlement`、`center = Cell`；若母教 `Organized`，分裂概率 `heretic_permille: 2` 每季在边界聚落判定一次 [依据: `research-weather-disaster-powers.md:1069-1071`；`DEEP_DIVE_politics_culture_names` 摘要 5]。
2. **国教冲突**：政权 `state_faith` 与聚落多数信仰不同时，少数派聚落 `contact ×0.5`（受压制）且 `heresy_seed +1`；连续 4 季 → 可生成 `Heresy` 或改信（由政策 `Tolerance/Persecution` 影响）。
3. **跨文化改信成本**：异文化传教成本 ×2（对应 FMG 异文化 +100 成本的思想，本作落到概率乘子而非 Dijkstra）；异端跨教成本 ×4。
4. **圣地失落与迁移**：`center` 格被征服/毁灭（`CityFallen`）后：若 `favor ≥ 40` 且另一聚落信徒 ≥ 12 → 圣地迁移（新 `center`，写 `Fact::HolySiteMoved`）；否则 `favor −20` 并进入 `neglect` 计数。

#### (d) 宗教对既有系统的接口（不新增系统）

- **外交/战争**：`CasusBelli::HolyWar`（宣战硬过滤第 ⑤ 条证据链之一，须附 `evidence: FaithId`）；同信仰 `opinion +10` 初值、异端 `−20`；`state_faith` 相同 → 联姻/结盟更易。
- **稳定度**：`stability.target = 50 + 财政 + 战争 + 饥荒 + 继承 + (国教信徒占比 − 50%)×0.2 − 异端占比×0.3 + 圣地加成`（整数权重，`0.8/0.2` 惯性，`volumes/04-…md:261-320`）。
- **经济**：节日写 `Market` 需求权重（`Luxury`/`Bread`/`Coin` 临时 ×1.2–1.5，仅 40 tick 周期读一次）；祭祀消耗走 `custody::transfer` 真实物资（`Grain`/`Luxury` → 祭坛），**禁止直接改数字**。
- **个体**：`Person.faith` 进婚配偏好、迁居意愿、忠诚、`LifeEvent` 考虑项；`piety` 特质/仪式 `Thought` 进心情。
- **面板与覆盖层**：`Overlay` 增「信仰分布（多数信仰色）」与「圣地/朝圣路线」只读层，16–40 tick 或按需刷新，不入 `world_hash` 的派生区。

### 4.4 神话生物与传说（`myth_tier 3–4`；不繁殖、不计承载量、数量只由投放/事件改变）

来源与规格：20 章 148 候选中 H 类（14 个龙/海怪等）、I 类（8 个神祇/神使）、G 类巨兽、D 类幻想生物 [依据: `research-content-creature-rules.md:982-1008`]；美术规格见 25 章 §3.4（主体 ≤64×48、神祇可 64×64、分段 `hit_body`、`atlas_fx` 独立）。「首版」列对齐 Q-ART-03 的 6 神话 + 4 神使建议 [设计初值]。

| id | 名称 | 层级 | 传说（1–2 句，图鉴/编年史引子） | 栖地/召唤准入 | 关联神祇/信仰 | 特殊机制（数据） | 首版 |
|---|---:|---|---|---|---|---|---|
| `red_dragon` | 赤龙 | 3 | 火山口沉睡的赤鳞古龙，醒时赤云压城；龙蜕是龙裔立国之本。 | 悬崖/火山/废墟；`summon_myth` 需 `volcano/mountain` | 祖龙 / 龙脉圣教 | 火息、低飞恐惧；每图 ≤1；不繁殖 | ✅ |
| `blue_dragon` | 蓝龙 | 3 | 逐雷而居的蓝龙，巢在水边；雷雨夜最易见其影。 | 河湖/雷暴区 | 祖龙/霆父（民间） | 雷息；雨/湿强化 | M4 |
| `ice_dragon` | 冰龙 | 3 | 雪线之上的白龙，吐息成霜；山民称其「长冬之眼」。 | `alpine/tundra` | 祖龙 / 山契教 | 冰息冻结；怕火 | M4 |
| `black_dragon` | 黑龙 | 3 | 腐沼深处的黑龙，酸息蚀铁；传说其血养出了第一批毒蜥。 | `swamp` | 祖龙 / 沉眠者（杂糅） | 酸息、腐化 | M4 |
| `phoenix` | 凤凰 | 3 | 浴火而不灭，焚身成灰、灰中再见雏羽；其巢只在圣地旁。 | 火山/圣地；信仰加成 | 曜父、林母（共尊） | 浴火重生（一次）、火焰治疗 | ✅ |
| `qilin` | 麒麟 | 3 | 祥瑞之兽，踏地则土苏、百谷丰；乱世不出，治世方见。 | 草甸/草原；丰穰母教圣地 | 稷母 | 祥瑞光环、土地复苏粒子 | M4 |
| `kraken` | 海怪 | 3 | 深海巨腕，能把整船拖入水下；渔村以「不渔幼」换其不兴风浪。 | `deep_sea`（`depth ≥ 20`） | 渊君/霆父 | 缠船/拍击/漩涡；海啸时提前下潜 | ✅ |
| `leviathan` | 利维坦 | 3 | 吞船队的鲸形巨兽，其歌能引潮；渊海教视之为渊君座骑。 | 深海 | 渊君 | 鲸歌（声波环）、吞噬 | M4 |
| `sea_serpent` | 海蛇 | 3 | 列岛间游弋的长蛇，缠船而不食人，只等人弃船。 | 浅海/群岛 | 渊君 | 缠绕船体、S 形游动 | M4 |
| `jiao` | 蛟龙 | 3 | 深潭之蛟，行云布雨，过龙门则化龙；河伯教尊为水吏。 | 深潭/大河（`depth ≥ 4` 连通水） | 河伯 | 行云布雨（局部降雨） | M4 |
| `roc` | 鹏 | 3 | 翼若垂云，掠羊而走；高山的牧人用大鼓与巨石驱之。 | 高原/高山巢 | 霆父（猛禽） | 俯冲抓取、高空阴影 | ✅ |
| `vulture` | 峰巅鹫 | 3 | 雪山腐食巨鸟，只在将死之人上空盘旋；被视为「收骨者」。 | `alpine` 巢 | 山神/疫使（民间） | 搜巢；腐食不染病 | M4 |
| `cyclops` | 独眼巨人 | 3 | 山野独目的巨怪，砸村取粮；牧民用火把与陷阱驱赶。 | 荒野/山地 | 沉眠者（民间） | 砸村取粮；怕火/烟 | ✅ |
| `hydra` | 九头蛇 | 3 | 沼泽里的多头蛇，断一头生二头；唯火可绝其再生。 | `swamp` | 林母（反面）/沉眠者 | 断头再生（火克制） | M4 |
| `treant` | 树精 | 2/3 | 古树林的守卫，平时就是一棵树；伐其林者会被整片森林记住。 | `forest/rainforest` | 林母 | 伪装成树、唤醒森林 | ✅ |
| `colossus` | 巨像 | 3（扩展） | 远古文明的石像守卫，废墟里唯一还站着的东西；地震能把它唤醒。 | 废墟/遗迹；`ruin_relic` | 沉眠者 / 古文明（无主） | 高甲慢速、地震唤醒；`hit_body` 分段；新增 id（148 候选外扩展）[设计初值] | M4 |
| `mountain_spirit` | 山神 | 4 | 山神的显形：磐石成身、云雾为息，庇佑登者、惩罚毁约者。 | 圣地/高山；`summon_myth` | 山神（avatar） | Dormant/Manifest/Wrath/Bless；全图 ≤6 | M4 |
| `river_god` | 河神 | 4 | 河伯显形，掌一段河的丰枯；投祭则平，污河则怒。 | 大河边圣地 | 河伯（avatar） | 局部涨落/净水 | M4 |
| `sea_god` | 海神 | 4 | 渊君显形于风暴之夜，渔人不敢直视其面。 | 海上/海岸圣地 | 渊君（avatar） | 风暴/禁渔 | M4 |
| `solar_avatar` | 太阳神使 | 4 | 曜父的使者，白昼巡行，灼烧亡灵、照见谎言。 | 圣地；圣地加成 | 曜父（avatar） | 日光灼亡灵 | ✅ |
| `storm_avatar` | 雷神使 | 4 | 霆父的使者，踏云执矛，一怒则雷电裁决。 | 圣地/雷暴 | 霆父（avatar） | 闪电裁决 | ✅ |
| `forest_mother` | 森林之母 | 4 | 林母的显形，行过之处枯木回春、幼兽随行。 | 森林圣地 | 林母（avatar） | 复苏林木 | ✅ |
| `plague_avatar` | 瘟疫使者 | 4 | 疫使的化身，所过之处病气弥漫；唯洁净、 Isolation 与圣火可拒。 | 疫区/圣地 | 疫使（avatar） | 传播疾病 | ✅ |
| `harvest_guardian` | 丰收守护 | 4 | 稷母的守护者，麦熟时立于田头；其所立之处一岁两熟。 | 农田圣地 | 稷母（avatar） | 丰产/歉收 | M4 |

> **通用约束**（写入 20 章与 21 章，本文不另设）：① 召唤走 `PowerOp::SummonMyth`（按 `species.ron.myth.max_active` 限数：龙 1、海怪 1、独眼巨人 2、鹏 1、蛟龙 2、鹫 2；召唤后 200 tick 冷却；`Leave` 后 400 tick 才可再召）[依据: `research-weather-disaster-powers.md:1131-1148`]；② 神话生物不繁殖、不计承载量，数量只由投放与剧情事件改变；③ 遭遇 `Hazard` 用 `Cue::Hazard`（不用 `Cue::Weather`）[依据: `research-weather-disaster-powers.md:1416`]；④ 全部有专属 `icon_species_<id>` 32×32 图标与 5 个必备动画 tag（神祇可省 walk/dead，但须 `manifest/wrath/bless`）[依据: `ART_CONTENT_PIPELINE_PLAN.md:273`]；⑤ 传说文本为只读数据，**不反推机制**。

### 4.5 末世 / 灾变预言事件模板（`dooms.ron`，≥5 条）

结构对齐研究稿：`Doom{ id, name, requires: [谓词], auto: false（默认由世界规则开启自然触发）, stages: [Stage{after_ticks, ops:[PowerOpSpec]}], end_after_last: true, chronicle, counterplay }`；同一世界同时至多 1 个 `DoomRun`；`DoomRun{ doom, stage, next_tick, cancelled }` 入存档与 `world_hash`；**末日进行中 `Undo` 到启动前被 `Refused(NotAllowedInState)`**；所有阶段效果仍走 `PowerOp` 同一通道（可预览、可回放、可被神力对抗）[依据: `research-weather-disaster-powers.md:1176-1200`]。`ops` 中的 `at` 由 `stream(seed, DOOM, doom_id, stage_index, 0)` 解析为具体坐标（`Global | RandomLand | LargestSettlement | Capital | RandomSea | NearestShrine`）。**海平面**首版不实现，改用 `tsunami + flood` 多次组合近似（研究稿 Q2/Q7 建议）。

| id | 名称（预言） | 触发条件 `requires` `[设计初值]` | 阶段（`after_ticks`, `ops`） | 结束与编年史 | 预警（提前 1 阶段写 `Fact::DoomOmen`） | 可对抗手段（反制钩子） |
|---|---|---|---|---|---|---|
| `ragnarok` | 诸神黄昏 | `YearAtLeast(40)`、`FaithCountAtMost(2)`、`DisasterCountAtLeast(6, 12000)`；`auto` 默认关 | 0: `coldwave` 900（Global）；600: `volcano` 900（RandomLand）；600: `meteor_shower` 800（LargestSettlement）；1200: `tsunami`×2 + `flood`（沿海） | `end_after_last`；`chron.doom_ragnarok`（Permanent） | 阶段 0 前 400 tick：「黑云压境」`chronicle tier=Important` | 提高信仰多样性/`favor` 至 ≥60 稳定；`Relic` 龙蜕；击杀神使；`doom` 不可撤销 |
| `drowning_tide` | 沉海之潮 | 海民聚落 ≥3 且 `abyss_sea.favor ≤ −40`，或玩家 `doom_start` | 0: `rain` 900（RandomSea，ttl 长）；600: `tsunami` 800（RandomSea）；600: `tsunami` 700 + `flood`；600: `summon_myth(kraken/leviathan)` | `chron.doom_tide` | 「潮线三日不退」 | 潮月教/渊海教 `ritual` 抬 `favor`；`consecrate` 海岸圣地；`heal` 瘟疫 |
| `the_long_night` | 长夜 | `solar_order` 衰亡（信徒 < 10%）且 `the_sleeper.favor ≥ 60`，或 `doom_start` | 0: `fog` 900（Global，ttl 长）；1200: `coldwave` 800；1200: `fog` + `plague`（温和）；1200: 亡灵潮（`undead` 事件预算） | `chron.doom_longnight` | 「日轮失辉」：所有农田产出 −，`solar_father.favor −40` | `consecrate` 圣地 + 日轮祭重建 `favor`；`abundance`；`heal`；`meteor` 不可（玩家需**不打**火） |
| `sleeper_awakens` | 沉眠者苏醒 | `YearAtLeast(50)` 且 深层矿开采 ≥ N 且 `sleepers_whisper` 信徒 ≥ 30，`auto` 默认关 | 0: `quake` 800（Capital）；600: `volcano` 800（RandomLand）；600: `quake` 700 + 唤醒 `colossus`（遗迹）；1200: `coldwave` 700 | `chron.doom_sleeper` | 「山在翻身」连续震感 | `mountain_oath` 立石誓；`consecrate` 山岳圣地；`bless` 石肤；将 `sleepers_whisper` 标 `banned` |
| `void_breach` | 虚渊裂隙 | `void_chaos` 信徒 ≥ 50 且 亡国数 ≥ 2，或 `doom_start` | 0: `meteor_shower` 700（LargestSettlement）；600: `plague`（强毒株）；600: `void_curse`（`bless` 反用：`cursed` Modifier 区域）+ `fog`；1200: `summon_myth(demon_lord/black_dragon)` | `chron.doom_void` | 「星落为问」：夜空异象 | `heal` + `consecrate` 净化裂隙石；所有正教联合 `HolyWar`；`abundance` 稳民生 |

> **自然触发默认关闭**：`world_rule.natural_dooms = false`（研究稿建议 `auto = false`），由玩家或世界规则开启；`doom_start` 由玩家神力主动开启。预言文本（`doom.omen_text_zh`）在 `Doom` 启动前 1 阶段写入编年史与面板「预兆」栏，给玩家反应窗口；预言不是必然（满足 `counterplay` 时可由世界规则判定「预言落空」：`DoomRun.cancelled = true`，写 `Fact::DoomAverted`，`tier = Permanent`）[设计初值]。

---

## 5. 历法与编年史（`calendar.ron` / `chronicles.ron` / `story_patterns.ron`）

### 5.1 历法口径：三套时间单位的冲突与统一

**冲突**：题设同时给了「400 tick = 1 年」「240 tick = 1 日（`DAY_TICKS`）」「月 = 40 tick」「10 刻/季」；卷 04 §1.1 写「400 tick = 1 年；季 = 100 tick；日 = 240 tick」[依据: `volumes/04-…md:45`]，但 400 不能被 240 整除、100 也不能被 40 整除，四者不构成嵌套历法。**裁决依据**：以 DR-05 的常量（`400 tick = 1 年`、`DAY_TICKS = 240`、`1 格 = 4 m`、`10 tick/s`）与卷 04 §1.1 的「年/季以 400/100 为准」为**权威** [依据: `CONFLICT_ADJUDICATION.md:45`；`volumes/04-…md:45`]；其余单位降为**显示层/账期层派生**，不新增调度周期、不参与模拟裁决。统一口径如下（`[设计初值·口径]`，写入 22 章与 UI 规范）：

| 单位 | tick 换算 | 权威性 | 派生公式 | 用途（谁读它） | 不做什么 |
|---|---|---|---|---|---|
| 逻辑刻 `tick` | 1 tick = 0.1 s（1×） | 权威（唯一时钟） | — | 所有系统 | — |
| **年** | **400 tick** | **权威（DR-05）** | `year = tick / 400 + 1`（初火纪 1 年起） | 税收/国库年报、继承/成年、科技结算、编年史年份、时代检查 | 不做「日」级事件 |
| **季** | **100 tick** | **权威（卷 04 §1.1）** | `season = (tick % 400) / 100`（0 春 / 1 夏 / 2 秋 / 3 冬） | 气候温度/降水修正、NPP、婚配/生育、文化扩散、信仰季祭与自动奇迹/天谴、节庆主锚 | **不得**用「月」驱动季节效果 |
| **刻**（季内细分，显示用） | **10 tick** | 显示层派生 | `ke = (tick % 100) / 10`（0–9，第 1–10 刻） | 节日时点、编年史时间戳的细分文本（「秋·第 7 刻」）、面板时间轴 | 不新增周期注册；不挂独立系统 |
| **月**（账期月，`period_month`） | **40 tick** | 派生（复用既有 40 tick 经济周期） | `month = (tick % 400) / 40 + 1`（1–10 月，每年 10 个账期月） | 市场/账本/税单/月报的显示分组（与 `tick % 40 == 0` 经济周期同相）；潮月教「观潮」节律 | **不得**当作历法月画进月历；不与季嵌套 |
| **日** `DAY_TICKS = 240` | 240 tick = 24 s（1×） | **仅昼夜相位**（DR-05 常量） | `day_phase = (tick % 240) / 240 ∈ [0,1)`，0.25 日出 / 0.75 日落 | 光照、夜行/昼行生物、昼夜心情、日相覆盖层 | **不是历法日**；不用于编年史日期、不用于「一年多少天」、不参与年度/季节换算 |

**派生显示口径**（`calendar.ron` 的 `display` 字段）：
- 标准时间戳文本：`{epoch_name} {year} 年 · {season_name} · 第 {ke+1} 刻`（例：`初火纪 12 年 · 秋 · 第 7 刻`）；账本/税单可另显示 `（{month} 月）`；**永不显示「日」**。
- 对齐事实（必须写进 22 章注释，避免实现者误以为错）：`季(100)` 与 `月(40)` 的最小公倍数是 200 tick，故每 2 季（半年）= 5 个账期月严格对齐；季的切换点在 tick 0/100/200/300，账期月切换点在 tick 0/40/80/120/…；二者不嵌套是**有意设计**（季服务气候/生态，月服务经济账期），`validate()` 在 `calendar.ron` 加载期断言 `year == 400 && season_len == 100 && month_len == 40 && day_cycle == 240`，任何人改常量必须走 DR-05 重裁。
- 若未来需要真正的「历法日」，必须整体改 `DAY_TICKS` 或新增 `CALENDAR_DAY_TICKS` 并重裁 DR-05；**本文不支持**在内容层私改。

### 5.2 纪元、多历法并存与节日（`calendar.ron`）

#### (a) 纪元与历法

每个文化有一份 `CalendarDef`（仅显示层，`tick` 永远是权威）：

| CalendarId | 属 | 纪元名 `epoch_name` | 四季名（按 `season 0..3`） | 年名/纪年法 | 备注 |
|---|---|---|---|---|---|
| `cal_hearth` | 炉民（通用历，默认） | 初火纪 | 春耕 / 夏长 / 秋收 / 冬藏 | 初火纪 N 年 | 世界默认 UI 历；多族混居自动采用 |
| `cal_tide` | 海民 | 潮生纪 | 涨潮 / 满潮 / 退潮 / 静潮 | 潮生纪 N 年 | 与 `cal_hearth` 同年长，仅名称不同 |
| `cal_forge` | 矮人 | 开炉纪 | 解冻 / 熔炼 / 淬火 / 封炉 | 开炉纪 N 年 | 山堡纪年 |
| `cal_leaf` | 精灵 | 叶萌纪 | 萌 / 荣 / 落 / 眠 | 叶萌纪 N 年 | 记岁者口传 |
| `cal_dragon` | 龙裔 | 龙蜕纪 | 蜕 / 翔 / 焰 / 眠 | 龙蜕纪 N 年 + 龙王在位年 | 新王登基不改纪元 |
| `cal_wild` | 兽人/哥布林/逐水民 | 初血纪 / 逐水纪 | 逐 / 斗 / 猎 / 藏 | 初血纪 N 年 | 以大战/大迁徙起算 |
| `cal_void` | 虚渊教（秘） | 无纪 | 问 / 疑 / 缺 / 终 | 不纪年 | 仅文本彩蛋 |

> 纪年法三种并存：**纪元历**（世界/通用）、**王历**（`Reign year`：某王在位第 N 年，由 `Dynasty.rulers` 派生）、**祭历**（某圣地建成年数）。编年史头部固定用 `cal_hearth` 的 `year`（`tick / 400 + 1`）；正文可引用本文化历名。政权改名/被征服不改 `tick`、不改已写编年史。

#### (b) 节日（`festivals.ron`，16 个；每年 400 tick 重复；`at = season*100 + ke*10`）

节日由 `wb_sim::faith` 在 `cycles` 阶段（每 100 tick 的季相位）检查；效果全部走既有接口：信仰 `favor +2..+5`、`Thought`（心情）、市场短期需求权重（仅 40 tick 周期读一次）、`LifeEvent` 朝圣/集市候选、可写 `ChronicleEntry`（Minor）；**不直接改库存/价格数字**。`[设计初值]`

| 季 | 节日 id | 名称 | 时点(`season*100+ke*10`) | 主信仰/文化 | 效果（`favor` / 市场权重 / 心情 / 事件） |
|---|---|---|---|---|---|
| 春 | `fest_emberkindle` | 火种迎新 | 0（春·第 1 刻） | 炉火先祖教 / 炉民 | `favor +3`；`hearth_blessing` 概率；新成员 `Thought: Kindled`；聚落首年 `first_fire` 纪念 |
| 春 | `fest_plow_opening` | 开犁节 | 10 | 丰穰母教 / 炉民 | `favor +4`；`Market` 需求 `Bread/Coin` ×1.2；`Grain` 播种工单生成 +；`LifeEvent: 开犁宴` |
| 春 | `fest_greening` | 林醒日 | 20 | 林息自然教 / 精灵 | `favor +4`；`forest` 格 `veg` 再生 ×1.2（仅该季）；`LifeEvent: 植树还愿` |
| 春 | `fest_tide_birth` | 潮生祭 | 30 | 渊海教、潮月教 / 海民 | `favor +4`（渊海 +5）；`Fish` 供给 +；海上 `Harbor` 事件概率 + |
| 夏 | `fest_sunwheel` | 日轮祭 | 120（夏·第 3 刻） | 曦阳正教 | `favor +5`；`sun_burn` 祝福概率；亡灵事件 −；`Luxury` 需求 ×1.2 |
| 夏 | `fest_thunderdrum` | 雷鼓节 | 110 | 雷祀 / 逐水民、兽人 | `favor +4`；战士 `Thought: 战意`；`first_raid` 类事件概率 +；`Weapon` 需求 ×1.2 |
| 夏 | `fest_first_ear` | 初穗祭 | 180 | 丰穰母教 | `favor +3`；`fruitful_year` 概率；饥荒 `Watch → None` 概率 + |
| 夏 | `fest_tide_full` | 满潮祭 | 150 | 渊海教、潮月教 | `favor +3`；`sailors_luck` 概率；远航/商队 `TradeRoute` 发车意愿 + |
| 秋 | `fest_harvest_home` | 收获祭 | 260（秋·第 7 刻） | 丰穰母教 / 炉民 | `favor +5`；`Grain/Bread` 入仓 +；`LifeEvent: 收获宴`；市场 `Luxury` ×1.3 |
| 秋 | `fest_forge_feast` | 铸炉节 | 240 | 炉心火教 / 矮人 | `favor +4`；`forge_temper` 概率；`Tool/Weapon` 产出效率 +（本季）；`Ingot` 需求 ×1.2 |
| 秋 | `fest_ancestor_night` | 祖灵夜 | 290 | 炉火先祖教 | `favor +3`；家族 `Thought: 敬祖`；墓/灶祠 `LifeEvent: 祭祖` |
| 秋 | `fest_dragonflame` | 龙焰祭 | 220 | 龙脉圣教 / 龙裔 | `favor +4`；`dragon_blood` 概率；龙裔 `legitimacy +2`；`Luxury` 需求 ×1.5 |
| 冬 | `fest_longnight` | 长夜宴 | 390（冬·第 10 刻） | 通用（所有文化） | 全员 `Thought: 守夜/团聚`（心情 +）；`Bread/Luxury/Coin` 需求 ×1.2；若冬 `coldwave` 则 `favor −2`（苦难） |
| 冬 | `fest_sleepers_rest` | 沉眠安息 | 300 | 沉眠者秘教 | `favor +3`；矿工/失眠者 `Thought: 安眠`；地震 `quake` 概率 −（本年冬季） |
| 冬 | `fest_tide_return` | 潮归祭 | 350 | 渊海教、潮月教 | `favor +4`；渔获 `Fish` 储备 +；`tide_luck` 概率 |
| 冬 | `fest_frost_oath` | 霜誓 | 320 | 山契教 / 巨民、逐水民 | `favor +3`；`stone_oath` 概率；立誓/婚盟 `LifeEvent` 候选；`Hide/Meat` 需求 ×1.2 |
| 冬 | `fest_voidnight` | 虚渊之夜（秘，常被禁） | 360 | 虚渊教 | 若被禁：`TabooBroken` 风险；未被禁：`favor +6`、`void_touch` 概率、区域 `fear` `Thought`；写 `Fact::VoidRite`（Important） |

> 每年 16 个节日中，通用节日 `长夜宴` 全体生效；其余节日只在「聚落多数信仰匹配」或「国教匹配」时生效（避免一图 16 个节日全触发）。节日表 `validate()` 检查 `at` 落在对应季的 0–99 内、id 唯一、`faith` 存在。

### 5.3 编年史条目模板（`ChronicleEntry` + `chronicles.ron`）

#### (a) 数据结构（字段名以卷 04 §5.5 为准，本文不另造）[依据: `volumes/04-…md:956-973`；`research-humans-labor-civ-economy.md:793-819`]

```rust
pub struct ChronicleEntry {
    pub id: ChronicleId, pub tick: u32, pub year: i32,
    pub kind: ChronKind, pub tier: Tier,            // Permanent | Important | Minor
    pub realm: Option<RealmId>, pub place: Option<Cell>,
    pub settlement: Option<SettlementId>,
    pub actors: SmallVec<(PersonId, ActorRole), 4>,
    pub event_seq: u32, pub parent_id: Option<ChronicleId>,   // 因果链
    pub text_key: StrId, pub args: SmallVec<u32, 4>,          // 模板化文本：只存 key+args，不存句子
    pub auto: bool,                                           // 自动生成 vs 玩家/事件书写（auto=false 永不裁剪）
    // 本文新增（内容侧，须在 22 章登记）：
    pub calendar: CalendarId,                                 // 显示用历法（默认 cal_hearth）
    pub faith: Option<FaithId>, pub deity: Option<DeityId>,   // 宗教类条目的外键（只读引用）
    pub era: u8,                                              // 事件发生时的世界时代（显示用）
}
```

#### (b) 分级与写入规则（与卷 04 一致）

- **写入时机**：只由事件提交阶段（阶段 8）追加，append-only；`importance ≥ 40` 或 `kind ∈ PERMANENT_KINDS` 才写编年史；`auto=false` 永不裁剪。
- **PERMANENT_KINDS（起步 14 类）**：`RealmFounded` 开国、`LeaderChanged` 换君、`DynastyChanged` 改朝、`MandateGranted` 受命、`RealmFell` 王国覆灭、`WorldEvent` 世界级、`NewSpecies` 新物种出现、`PlagueStart/PlagueEnd` 大瘟疫起止、`GreatDisaster` 大灾、`FaithFounded` 宗教创立、`Schism` 异端/分裂、`DoomStart/DoomEnd/DoomAverted` 末日起止、`EraAdvanced` 时代跃迁、`DragonSlain` 弑龙。
- **Important（起步 14 类）**：`WarDeclared`、`PeaceSigned`、`Battle`、`CityFallen`、`Vassalized`、`Independence`、`PolicyEnacted`、`TitleGranted`、`CapitalMoved`、`FamineStart/End`、`TechDiscovered`、`Miracle`、`Curse`、`RelicFound`、`HeroFell`、`FestivalGreat`、`TabooBroken`（重罪）。
- **Minor**：`Appointment` 任官、`CourtDebate` 朝议、`FestivalHeld` 节庆、普通 `Rite`、普通 `SkillLearned` 等（默认不写，只有 `importance ≥ 40` 的抽样写）。
- **十年裁剪 `compact_chronicle`（每 4000 tick，低峰/分帧，目标 <2 ms）**：Permanent/Important 全留；Minor 按年龄分桶：`age ≤ 100 年` 全留；`100 < age ≤ 250` 每 5 年桶留最晚一条；`age > 250` 每 20 年桶留最晚一条；软上限 **600 条/政权、2000 条全局**，超限只删最旧 Minor；亡国把该政权史册移入 `RealmArchive.chronicle`（保留最后史册）；全量 `events` 仍在账本、不参与裁剪 [依据: `volumes/04-…md:956-973`；`research-humans-labor-civ-economy.md:804-812`]。
- **因果链（`parent_id`）**：`GreatFamine ← HarvestFailed ← Drought`；`CityFallen ← Battle ← WarDeclared`；`Heresy ← SchismOccurred ← ProphetEvent`；`PlagueEnd ← PlagueStart ← TradeCaravanArrived`；`DoomStage ← DoomStart`。面板可展开因果树；故事筛选（§5.4）可直接读 `parent_id` 做因果约束。

#### (c) 编年史文本模板（`chronicles.ron`：`key, tier, args_schema, text_zh`；≥16 条示例；`{arg}` 为 `args` 槽）

| text_key | 级 | `args` 槽（类型） | 中文模板（`[设计初值]`） |
|---|---|---|---|
| `chron.realm_founded` | Permanent | founder:Person, realm:NameRef, place:Place, rank:Rank, year, season | `{year} 年 {season}，{founder} 于 {place} 立 {realm}，是为 {rank}。` |
| `chron.leader_changed` | Permanent | old:Person, new:Person, realm | `{realm} 主 {old} 薨，{new} 继位。` |
| `chron.dynasty_changed` | Permanent | old_house:NameRef, new_house:NameRef, realm | `{new_house} 代 {old_house} 而有 {realm}。` |
| `chron.realm_fell` | Permanent | realm, conqueror:NameRef, year | `{year} 年，{realm} 亡于 {conqueror}，宗庙为墟。` |
| `chron.faith_founded` | Permanent | prophet:Person, faith:NameRef, deity:NameRef, place | `{prophet} 于 {place} 立 {faith}，奉 {deity}。` |
| `chron.schism` | Permanent | faith:NameRef, parent:NameRef, place, year | `{year} 年，{faith} 自 {parent} 裂出，两教遂成仇雠。` |
| `chron.era_advanced` | Permanent | realm, era:NameRef, year | `{year} 年，{realm} 入 {era} 之世。` |
| `chron.dragon_slain` | Permanent | hero:Person, dragon:NameRef, place, year | `{year} 年，{hero} 弑 {dragon} 于 {place}，血流三日。` |
| `chron.doom_started` | Permanent | doom:NameRef, year | `{year} 年，天倾之兆：{doom} 始。` |
| `chron.doom_ended` | Permanent | doom:NameRef, survivors:u32, dead:u32 | `{doom} 终，存者 {survivors}，亡者 {dead}。` |
| `chron.doom_averted` | Permanent | doom:NameRef, year | `{year} 年，{doom} 之兆现而复隐，世人谓之「天佑」。` |
| `chron.war_declared` | Important | a:NameRef, b:NameRef, casus:CasusBelli | `{a} 以 {casus} 伐 {b}。` |
| `chron.battle` | Important | place, winner:NameRef, loser:NameRef, dead:u32 | `{place} 之战，{winner} 破 {loser}，折兵 {dead}。` |
| `chron.city_fallen` | Important | city:NameRef, attacker:NameRef, realm:NameRef | `{city} 陷于 {attacker}，{realm} 失其城。` |
| `chron.peacesigned` | Important | a:NameRef, b:NameRef, terms:NameRef | `{a} 与 {b} 盟于 {terms}，兵戈暂息。` |
| `chron.plague_started` | Permanent | place, year | `{year} 年，{place} 大疫起。` |
| `chron.plague_ended` | Permanent | place, dead:u32, years:u32 | `{place} 之疫历 {years} 年而止，亡者 {dead}。` |
| `chron.disaster` | Important | hazard:NameRef, place, affected:u32 | `{hazard} 降于 {place}，受灾 {affected}。` |
| `chron.famine` | Important | place, years:u32 | `{place} 连岁饥馑，历 {years} 年。` |
| `chron.tech` | Important | realm, tech:NameRef | `{realm} 得 {tech}。` |
| `chron.miracle` | Important | deity:NameRef, power:NameRef, place, faithful:u32 | `{deity} 显 {power} 于 {place}，信者 {faithful} 人。` |
| `chron.curse` | Important | deity:NameRef, power:NameRef, place | `{deity} 降 {power} 于 {place}，人皆股栗。` |
| `chron.relic_found` | Important | relic:NameRef, finder:Person, place | `{finder} 于 {place} 得 {relic}。` |
| `chron.hero_fell` | Important | hero:Person, place, age:u32 | `{hero} 陨于 {place}，年 {age}。` |
| `chron.festival` | Minor | name:NameRef, place, year | `{year} 年，{place} 行 {name}。` |
| `chron.era.first_fire` | Important | place | `{place} 燃起第一堆长明之火。` |
| `chron.taboo` | Important | who:Person, taboo:NameRef | `{who} 犯 {taboo}，族人共弃之。` |

> **模板纪律**：`text_zh` 只含 `{arg}` 占位与标点，不含可变的数值计算或逻辑；`args_schema` 声明每个槽的类型以支持本地化与 LLM 摘要（24 章只读 `text_key + args + event_seq`）；新模板必须在 `chronicles.ron` 注册并通过 `validate()`（key 唯一、arg 名与模板占位一致、tier 合法、kind 在 `ChronKind` 枚举内）。**禁止**把可读句子写进规则表或代码。

### 5.4 故事筛选（Story Sifting，自建模块；`story_patterns.ron`）——12 条模式

**定位**（与 22 章一致）：自有材料中 **Story Sifting 零实现**（`27-neighborly` 无模式/过滤/评分；`28` 的 `StoryEventService` 是概率扩写，不是事后筛选）[依据: `TERMINOLOGY_GLOSSARY.md` T103；`volumes/04-…md:1017-1025`]。本作自建：**模式 DSL（角色绑定/时间窗/事件序列/因果 `parent_seq`/聚合 `count≥n`）+ 重要性评分 `salience`（Q12 整数）+ 模板/LLM 只读事件 id**。sifting 只读 `EventLedger`，产出 `StoryThread`（派生表，可重建，不入 `world_hash`，但入档以稳定面板；`cursor` 入档续跑）；**无随机**（仅模板变体选择用 `stream(seed, SIFT, thread_id)`）。在线每季（100 tick）对 `seq > cursor` 增量匹配，预算 ≤0.01–0.05 ms/tick 均摊；新规则回填/全量重算只在面板或 `wb_headless` 离线跑 [依据: `volumes/04-…md:1017-1095`]。

**评分与阈值（Q12 定点；沿用卷 04 §6.3）**：

```text
salience = 0.35*mean(type_weight) + 0.20*centrality(subject) + 0.15*(波及人数归一)
         + 0.10*rarity(rule) + 0.10*(time_span_years/100) + 0.10*permanent_bonus
准入：salience >= 0.60（2458）或进入 top 20/年；同一 (subject, rule) 5 年（2000 tick）内去重；
      跨规则事件集合重叠 >= 80% 视为同一故事；salience 存 u16 Q12。
```

**十二条模式**（前 4 条为重点验收；`E(kind, bind/where, repeat?, optional?)` 为匹配原语；`window_ticks = 年 × 400`）：

| # | `id` | 中文名 | 时间窗 / 冷却 | 匹配序列（绑定变量） | salience 基准（Q12） | `text_key` | 故事卡示例（模板输出） |
|---:|---|---|---|---|---:|---|---|
| 1 | `rise_from_nothing` | 无名者崛起 | 48000（120 年）/ 8000 | `E(StartJob {subject:A, workplace:F})` → `E(JobPromotion {subject:A, workplace:F}, repeat ≥1)` → `E(PromoteOwner {subject:A, workplace:F})` → `E(Retire {subject:A}, optional)` | 2867（0.70）+ 类型 819 + 稀有 410 | `story.rise_from_nothing` | 「{A} 自 {F} 一介学徒起，历 {n} 次升迁，终领 {F}，{year} 年致仕。」 |
| 2 | `the_kinslayer` | 弑亲者 | 16000（40 年）/ 20000 | `E(KinSlain {killer:A, victim:B})` → `E(Usurped {subject:A, realm:R} \| InheritThrone {subject:A, realm:R})` → `E(Exiled {who:A} \| Death {deceased:A}, optional)` | 3686（0.90）+ 类型 1229 + 稀有 614 | `story.the_kinslayer` | 「{A} 手刃其 {kin:B}，遂据 {R}；{year} 年，{fate}。」 |
| 3 | `dynasty_turnover` | 王朝更迭 | 40000（100 年）/ 8000 | `E(DynastyFounded {house:H, realm:R})` → `E(DynastyChanged {house:H, realm:R})` → `E(RealmFell {realm:R, house:H}, optional)`；`aggregate: CountDistinct(≥2, of: ruler)` | 3277（0.80）+ 类型 1229 + 永久 409 | `story.dynasty_turnover` | 「{H} 氏立 {R}，传 {n} 主，至 {year} 年而祚终。」 |
| 4 | `hero_slays_dragon` | 英雄弑龙 | 8000（20 年）/ 20000 | `E(DragonSlain {hero:A, dragon:D, place:P})` → `E(HeroFeast {subject:A} \| HeroFell {hero:A}, optional)` | 3686（0.90）+ 类型 2048 + 稀有 819 | `story.hero_slays_dragon` | 「{year} 年，{A} 于 {P} 弑 {D}，{aftermath}。」 |
| 5 | `plague_year` | 瘟疫之年 | 8000（20 年）/ 12000 | `E(PlagueStarted {place:P, year:Y})` → `E(PlagueEnded {place:P, dead:≥5})`；`window` 内可含多次 `E(Death {place:P}, repeat≥1)` | 3072（0.75）+ 类型 1024 + 波及 410 | `story.plague_year` | 「{Y} 年，{P} 大疫，历 {years} 年，亡者 {dead}，十室九空。」 |
| 6 | `house_fall` | 世家兴衰 | 24000（60 年）/ 8000 | `E(DynastyFounded {house:H, founder:B})` → `E(RealmFell {house:H})` → `E(DynastyChanged {house:H})`；`aggregate: CountDistinct(≥3, of: role:B)` | 3277（0.80）+ 类型 1229 + 稀有 819 + 永久 409 | `story.house_fall` | 「{H} 氏起于 {B}，{n} 世而衰，{year} 年失其国。」 |
| 7 | `exodus` | 亡国遗民 | 20000（50 年）/ 8000 | `E(RealmFell {realm:R})` → `E(Migrate {subject:A, reason:Exodus})`（`repeat ≥1`）→ `E(SettlementFounded {realm:R2}, optional)` | 2867（0.70）+ 类型 1024 + 波及 410 | `story.exodus` | 「{R} 亡，遗民 {n} 户随 {A} 西迁，{year} 年立 {R2}。」 |
| 8 | `prophet_rises` | 先知立教 | 20000（50 年）/ 12000 | `E(Prophesy {subject:A, place:P})` → `E(FaithFounded {prophet:A, faith:F, deity:D})` → `E(MiracleWitnessed {faith:F}, repeat≥1, optional)` → `E(HolyWarDeclared {faith:F}, optional)` | 3072（0.75）+ 类型 1229 + 稀有 614 | `story.prophet_rises` | 「{A} 于 {P} 言见 {D}，遂立 {F}，{year} 年信徒 {n} 人。」 |
| 9 | `doom_foretold` | 末日预言 | 12000（30 年）/ 40000 | `E(DoomOmen {doom:M})` → `E(DoomStarted {doom:M})` → `E(DoomEnded {doom:M, survivors:S} \| DoomAverted {doom:M})` | 3686（0.90）+ 类型 2048 + 永久 409 | `story.doom_foretold` | 「{M} 之兆先现于 {year} 年，{n} 年后果至；存者 {S}。」 |
| 10 | `impossible_survivor` | 大难不死 | 4000（10 年）/ 4000 | `E(DisasterStruck {place:P, victim:A})` → `E(Death {place:P}, repeat≥1)` → `E(DisasterSurvived {subject:A})` → `E(HeroDeed {subject:A}, optional)` | 2458（0.60）+ 类型 1024 + 稀有 614 | `story.impossible_survivor` | 「{hazard} 降于 {P}，同地死者 {dead}，唯 {A} 生还。」 |
| 11 | `blood_feud` | 血仇 | 16000（40 年）/ 8000 | `E(Wound {victim:A, attacker:B})` → `E(Death {deceased:A, caused_by_actor:B}, repeat≥1)` → `E(WarDeclared {casus_belli_target:B})` | 2458（0.60）+ 类型 1229 + 稀有 614 | `story.blood_feud` | 「{B} 伤 {A} 而杀之；{year} 年，{A} 之族以此为名伐 {B}。」 |
| 12 | `forbidden_love` | 禁忌之恋 | 16000（40 年）/ 8000 | `E(Marriage {a:A, b:B, where: faith(A) != faith(B) \| culture(A) != culture(B)})` → `E(Converted {who:A \| B})` → `E(Exiled {who:A \| B}, optional)` | 2458（0.60）+ 类型 819 + 稀有 819 | `story.forbidden_love` | 「{A} 与 {B} 越教通婚，{one} 为之改宗，{year} 年或见逐于乡。」 |

> **验收夹具**：每条模式给「正例 / 反例 / 边界」三组事件序列（正例：上表序列；反例：缺关键事件或超过 `window_ticks`；边界：恰好 `cooldown_ticks` 去重、`repeat` 计数、因果 `parent_seq` 跨链）。输出 `cited_event_ids ⊆ thread.events`，模板零成本可跑（无 LLM 时完整可读）。额外候选（P2 再扩 30–50 条）：`betrayal`、`hero_fall`、`city_falls`、`miracle_witnessed`、`the_long_winter`、`relic_quest`。

---

## 6. 命名生成器（`name_bases.ron` + `SystemId::NAMING`）

### 6.1 两步法：`Meaning → NameBase`（FMG 壳，纯函数、可解释、可级联改名）

[依据: `volumes/04-…md:418-441`；`research-humans-labor-civ-economy.md:711-716`；`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_SUMMARY.md` 发现 7–8]

```text
Meaning { pattern: PatternId, tokens: [ConceptId; 2], salt: u8(0..=2), gloss: String, owner: Option<PersonId>, after: Option<StringId> }
NameBase { id, extends: Option<NameBaseId>, length_min: u8, length_max: u8,
           syllables: SyllableSet, lexicon: Map<ConceptId, Vec<(String, u16 /*weight*/)>>,
           patterns: Vec<(PatternId, u16 /*weight*/)>, join_rules: Vec<JoinRule>, sound_rules: Vec<SoundRule>,
           kinds: [KindTemplate; 5] /* person / place / realm / deity / creature */,
           fallback: FallbackId, numbered_suffix: Vec<String> }
name_object(kind, object_id, base_id, ctx):
  for salt in 0..=2:                                  # ① 换盐重抽
      m = Meaning(pattern = pick_pattern(base, rng(0+salt)),
                  tokens  = pick_concepts(kind, ctx, rng(100+salt)), salt = salt)
      s = compose(m, base)                            # ② 渲染：base|pattern|tokens|salt → 纯函数
      if len(s) in [base.length_min, base.length_max] and not taken(kind, s): return (s, m)
  for tries in 0..12 (地名 48):                        # ③ 换义重抽
      m = pick_other_meaning(kind, object_id, 1000+tries, base); s = compose(m, base)
      if acceptable(s) and not taken(kind, s): return (s, m)
  return (numbered(base.fallback(kind), object_id) + base.numbered_suffix[...], last_meaning)  # ④ 约 12% 允许“X II/二号”
```

- **随机流**：`stream(seed, SystemId::NAMING, kind_id * 2^20 + object_id, salt)`（**不消耗全局 PRNG、不扰动模拟流**；反例：FMG 全局替换 `Math.random = Alea(seed)`、zhulu 用全局随机）[依据: `volumes/04-…md:436-441`]。
- **参数（起步只取前 5 项）**：pattern 权重 `modifier_generic 40 / owner_generic 35 / generic_of 10 / compound 8 / feature 3 / relative 5 / proper 0`；`CAPITAL_ROOT 0.2`（国名 20% 取首都词根）；`NEIGHBOR_SHARE 40`（40% 借用邻国/邻文化词根制造边界感）；`MIN_NAME 3`；`TRIES 12`、`LAND_TRIES 48`；`NUMBERED 0.12`；`UNSAID 16`。
- **七种 pattern 语义**：`modifier_generic`（修饰词+通名，如「青溪渡」）、`owner_generic`（人名+所有格+通名，如「陈氏仓」）、`generic_of`（通名+之+专名，如「林中之眼」）、`compound`（双词根复合，如「铁脊」）、`feature`（地貌特征直述，如「三岔口」）、`relative`（方位，如「北岭」）、`proper`（外来专名音译）。
- **概念表 `ConceptId`（起步 40 个）**：`water, river, spring, lake, sea, tide, wave, rain, snow, ice, stone, iron, gold, salt, earth, sand, mountain, peak, pass, forest, wood, tree, flower, grass, wheat, wine, fire, ember, sun, moon, star, sky, wind, cloud, thunder, dragon, eagle, wolf, deer, fish, kith, home, keep, ford, bridge, gate, road, old, new, high, low, fair, dark, king, god`（≤64，可扩充；每 `NameBase` 必须覆盖至少 24 个概念，`validate()` 检查 `kinds` 模板引用的概念都存在于 lexicon）。
- **`gloss`（可读释义）**：由 `pattern + tokens` 按 `gloss_zh` 模板生成（如「青溪渡」gloss = 「青色的溪流渡口」），存 `Meaning.gloss`，用于 UI tooltip、图鉴与「级联改名」时保留旧义。
- **级联改名**：被征服聚落可按征服者 `NameBase` 重拼（保留 `Meaning.owner/after` 原义，历史事件记旧名）；改名只换渲染、不扰动其他随机流；爵位/头衔后缀不进存档名（权威名 + 显示层铭牌）。

### 6.2 避重与去重（三级 + 稳定）

| 级别 | 手段 | 上限 | 结果 |
|---|---|---|---|
| 1 | 换盐重抽（`salt 0→1→2`） | 3 次 | 大多数重名在此解决 |
| 2 | 换义重抽（换 pattern/tokens，`tries = 1000..`） | 12 次（地名 48） | 仍重名则进入 3 |
| 3 | 编号后缀（`NUMBERED 0.12`） | 后缀表：`II / III / 二号 / 新 / 下`（按语种） | 允许重名模式出现但必须稳定（同 `object_id` 同结果） |
| 作用域 | `taken` 集合按 `(kind, culture_id)` 维护（地名允许跨文化同名；同一文化内人名/地名/国名/神名/生物名各查各表） | — | 重名不崩、可复现 |

> `taken` 集合是**本局派生状态**（由已生成名字回填，入档以便读档后续名一致），不是内容数据；离线预生成/基准测试可用 `HashSet` 重建。

### 6.3 十二套语言风格（`NameBase`；≥6 达标）

每套给：**音节表（采样用）**、**五种对象模板（人名/地名/国名/神名/生物名）**、**示例输出**。所有套件共享 `patterns` 权重与 `taken` 规则；下表 `示例` 列均为 `[设计初值]` 的可读样本。

| # | NameBaseId | 名称/语言 | 音节表（onset / nucleus / coda，或整音节） | 人名模板 | 地名模板 | 国名模板 | 神名模板 | 生物名模板 | 示例输出 |
|---:|---|---|---|---|---|---|---|---|---|
| 1 | `nb_hearth_zh` | 炉民·中原雅言（中文） | 声母 23（b p m f d t n l g k h j q x zh ch sh r z c s y w）+ 韵母 18（a o e i u ai ei ao ou an en ang eng ing ong ia ian）；单姓表 30、字辈 10（文德永承宗世守家国安） | `[姓]+[字辈]+[名]` | `[概念词]+[通名：原/坡/湾/集/仓/堡/庄/渡/口/岭]` | `大+[族根]` 或 `[都名]+国/朝` | `[域/属性]+[亲称：母/父/君/伯/翁/姬]` | `[形/色]+[兽/鸟/鱼]+(王/精/灵)` | 林承安、陈守拙；青溪渡、鹿鸣原、石堡；大晏、青溪朝；灶母、稷母；赤鬃狼、青羽鹭 |
| 2 | `nb_nomad_zh` | 逐水民·草原语（中文音译） | 整音节 16：孛 儿 帖 木 赤 台 忽 脱 阿 不 花 也 速 别 巴 日；尾缀：台/儿/帖/真 | `[音节 2–3]`（可加尾缀） | `[形]+[草/原/戈/滩/泉]` | `[族根]+汗庭/部盟/帐国` | `[天象]+[父/母/神]`（腾格里式） | `[毛色/兽]+[名]` | 孛儿帖、阿速台、忽台；长草滩、风戈、星泉；苍狼部盟；腾格尔（天父）；银鬃马、苍狼 |
| 3 | `nb_dune_zh` | 沙商民·绿洲商贸语（中文音译） | 前缀 6：吉 哈 萨 阿 穆 伊；后缀 5：木 德 里 卜 辛；商号字：隆 昌 源 兴 泰 和 | `[前缀]+[后缀]` | `[沙/泉/月/晶/盐/驼/星/风]+[城/绿洲/栈/关/井]` | `[城名]+商邦/联盟/汗国` | `[天象/属性]+[尊称]` | `[珍兽]+[名]` | 萨里木、哈德卜、伊卜辛；月泉城、盐栈关、晶沙绿洲；月泉商邦；日冕之主；沙驼、晶蜥 |
| 4 | `nb_dwarf_norse` | 矮人·岩语（北欧/日耳曼风） | onset 14：B D G K T M H Th Br Gr Dr Thr Kh R；nucleus a o u i ai au；coda r k d m n ur un | `[on + nu + coda]`（2 音节）；家名 `[父名]+son/dottir` 或 `[地根]+-forge/-deep` | `[词根]+delve/gate/hall/forge/heim` | `[词根]+Hold/Underkingdom/Khazad` | `[属性/炉火]+[神]+·+[汉名]` | `[硬音节]+-boar/-ram/-worm` | Durin、Grimbor、Khazad；Ironforge、Deepgate、Khazad-hold；Durin-hold；炉心·焠岳；铁鬃野猪 |
| 5 | `nb_elf_syl` | 精灵·叶语（流音长元音） | 整音节 16：Ael Thae Lor Sil Ven Eri Nen Gal Ith Lú Mae Rí Faen Cala Elen Ithil；尾缀 -iel/-ion/-wen/-las | `[音节]+[尾缀]`（常 2 音节 + 尾） | `[词根]+wood/glen/mere/hollow/weald` | `[词根]+Weald/Reach/Glade-Court` | `[自然]+[母/父/主]`（汉译） | `[叶/光]+[兽]+-kin` | Aelthae、Silwen、Lorien；Silvenmere、Aelglen、Elenhollow；Silven-Weald；林母·栖萝；月鹿 |
| 6 | `nb_sea_poly` | 海民·潮语（波利尼西亚风） | 开音节 14：Ka Loa Moa Nalu Huna Kea Mako Tala Wai Roa Nui Ahi Lani Koa | `[音节 2–3]`（元音结尾） | `[词根]+-reef/-tide/-haven/-atoll/-moana` | `[词根]+Tides/Conclave` | `[海/潮]+[君/母]`（汉译） | `[鱼/兽]+-nui/-iki` | Kaloa、Moana、Nalua、Keahi；Moatide、Kaloa-reef、Lani-haven；Loa-Tides；渊君·沧溟；巨潮鲸（Kohola-nui） |
| 7 | `nb_dragon_high` | 龙裔·高龙语（喉音长尾） | 词根 14：Vor Kael Zar Ix Thar Nyx Vex Ash Mor Dra Syl Ur Or Ith；尾 -ax/-ion/-eth/-or/-ys | `[词根]+[尾]` | `[词根]+spire/caldera/crag/vault/roost` | `[族根]+Dominion/Flame/Pyre` | `九曜/祖龙 + 汉名` | `[色/焰]+dragon/-wyrm` | Vorax、Kaelion、Thareth、Ixor；Ashenspire、Vorcaldera、Ithcrag；Vorax-Dominion；祖龙·九曜；赤焰龙 |
| 8 | `nb_wild_tongue` | 兽人/哥布林·裂舌语（爆破短词） | 词根 14：Gor Bak Nik Snik Krag Mog Urk Zug Thrak Snag Grib Yaz Dur Hak；氏族后缀 -maw/-fang/-tusk/-claw/-warren/-snag | 1–2 音节（短促） | `[词根]+-pit/-crag/-mire/-warren` | `[族根]+Horde/Warren/战庭` | `[天象]+祖灵/父`（汉译） | `[兽]+[词根]` | Gor、Krag、Urzug、Snik；Kragmaw、Urktusk；Yaz-warren；Krag Horde；霆父；裂牙狼 |
| 9 | `nb_void_whisper` | 虚渊/沉眠者·低语（喉擦音+倒置） | 词根 10：Xul Vor Nyth Ith Qor Zhal Umbra Vael Syr Kha；后缀 -ul/-oth/- nexus | `[词根]+[倒置词根]`（如 Xul-Nyth，义「无梦之问」） | `[词根]+-rift/-hollow/-abyss/-silence` | `[词根]+Whisper/Cult/无纪` | `[无面/沉眠]+[尊名]` | `[虚空]+[兽]+-null` | Xul'Nyth、Vorthul、Zhal-Ith；Nyth-rift、Qor-hollow；Void-Whisper；虚噬·无相；沉眠者·无梦之眠；空蚀兽 |
| 10 | `nb_lizard_swamp` | 蜥蜴人·鳞语（叠辅音+长元音） | 辅音簇 10：Ss Tzk Xil Kaa Mox Zaa Ruk Ith Qesh Vru；元音 a e i o u 长音 aa ee ii | `[辅音簇]+[元音]+(尾辅)` | `[词根]+-mire/-fen/-dune/-reed` | `[族根]+Brood/Sun-Court` | `[日/泥]+[族母/日神]` | `[鳞/沼]+[兽]` | Ssesh、Tzak、Xil'ka、Moxaa；Ssesh-mire、Kaafen；Tzak-Brood；日母·灼鳞；泥甲巨蜥 |
| 11 | `nb_giant_frost` | 巨民·霜语（矮人语变体，可 `extends: nb_dwarf_norse`） | onset 12：B H S K Gr Hr Sk Th Br Fr Vr Tr；nucleus a o u e；coda lf rn ir ur | `[on+nu+coda]`（3 音节） | `[词根]+-fell/-tarn/-cairn/-reach` | `[族根]+Clanhold/Frost-Reach` | `[霜/山]+[父/母]` | `[霜兽]+[名]` | Borgrim、Hrafn、Skaldi；Frostfell、Hrafntarn、Skaldcairn；Skaldi-Clanhold；霜父；雪鬃犸 |
| 12 | `nb_common_lat` | 通用语·学院拉丁（跨文化/学者/翻译） | 音节 16：Ae Bo Ca Di El Fa Gor Hu In Ju Ka Lu Mor Na Or Pa | `[名]+[家姓 -us/-ia/-or]` | `[词根]+-um/-ia/-portus/-vallis` | `[词根]+-ia/Republic/Imperium` | `Deus + [域]`（仅学术） | `[类]+-us/-ix` | Aurelius、Casia、Fortuna；Valoria、Portus、Lumina；Solaria；Deus Solis；Draco Ruber |

> **种族 → NameBase 分配**：炉民→`nb_hearth_zh`；逐水民、半人马→`nb_nomad_zh`；沙商民→`nb_dune_zh`；矮人→`nb_dwarf_norse`；精灵→`nb_elf_syl`；海民→`nb_sea_poly`；龙裔→`nb_dragon_high`；兽人、哥布林→`nb_wild_tongue`；虚渊教/沉眠者（教派名/禁名）→`nb_void_whisper`；蜥蜴人→`nb_lizard_swamp`；巨民→`nb_giant_frost`；多文化帝国/学者通用语→`nb_common_lat`。每 `RaceDef.name_base` 与 `CultureDef.name_base` 各持一个 `NameBaseId`（文化可覆盖种族的默认）。
> **数据落地**：`name_bases.ron` 每套含 `syllables{onsets[], nuclei[], codas[], whole[]}`、`kinds`（person/place/realm/deity/creature 五模板的 token 槽与连接规则）、`lexicon`（40 概念子集，带权重）、`sound_rules`（例：r→l、a→ae、词尾辅音弱化；**只在 `compose` 时应用被选中的规则**）。`validate()` 检查：`extends` 无环、模板引用的概念在 lexicon 中、`kinds` 五类齐全、`length_min ≥ 3`。

---

## 7. 神明 / 神力叙事表（与 41 项 PowerOp 一一对应）

### 7.1 口径：41 项 = A 组 6 + B 组 10 + C 组 13 + D 组 12

计数口径对齐 25 章神力图标表「约 51 项、其中必装 41 项」[依据: `ART_CONTENT_PIPELINE_PLAN.md:393`] 与研究稿 §4.2 的 A–E 清单 [依据: `research-weather-disaster-powers.md:826-903`]：**必装 41 项 = A 地形画笔 6 + B 天气与水气 10 + C 灾变 13（不含可选 `nuclear` 与组合糖 `combo`）+ D 生物/文明 12**；E 组（信仰/神话/时间 10+ 项）与 `nuclear`、`combo` 不计入 41，列于 §7.3 作 21 章扩展。每项的 `cooldown_ticks` 为研究稿 `[设计]` 默认值；「亲善/厌恶」列取 §4.2 神祇表反查（`favored_powers/hated_powers` 必须与本节互为子集，`validate()` 双向校验）；「神迹/灾异模板」的 `text_key` 由 `Fact::PowerUsed / MiracleWitnessed / CurseSent` 触发写编年史（`tier = Important`，仅当 `affected > 0`）；「代价」列：默认 **0**（保持 WorldBox 式无成本自由），可选的 `charges`（次数）与 `faith_cost`（消耗某信仰 `favor`）由 `world_rule.power_cost_mode ∈ {free, favor, charges}` 开启，默认 `free`，开启时属于 `data_hash` 开关语义 [依据: `research-weather-disaster-powers.md:903-926`]。

- **神恩变化（目睹判定）**：`PowerSystem::resolve` 查询 `radius` 内信徒所属信仰：若 `power ∈ deity.favored_powers` → `favor +2..+10`（按 `strength/1000` 插值），写 `Fact::MiracleWitnessed`；若 `power ∈ deity.hated_powers` → `favor −同值`，写 `Fact::CurseSent`；无信徒则无变化（神力仍成功）。
- **「代价/反噬」叙事**：不做隐藏惩罚；所有反噬都通过既有系统显形——`favor` 下降 → `neglect_curse` 阈值 → 自动天谴 `PowerOp`（同通道，面板可见「下季可能天谴」）；`charges` 耗尽 → `Receipt::Refused(NoCharges)`；`faith_cost` 不足 → `Refused(FaithTooLow)`；冷却按 `tick` 计、入 `PowerState.last_used` 与 `world_hash`，不因暂停/读档走掉。

### 7.2 必装 41 项叙事表

**A. 地形画笔（6 项；经 `WorldMap::edit`；撤销 = 回滚到命令前快照）**

| # | id | 中文 | 冷却 | 亲善神祇 | 厌恶神祇 | 神迹/灾异模板（`text_key`） | 代价 / 反噬（叙事） |
|---:|---|---|---:|---|---|---|---|
| 1 | `raise` | 抬升 | 0（拖动） | `forge_lord, mountain_father` | `the_sleeper` | `miracle.raise`：「{deity} 隆起山丘于 {place}」 | 无；触发 `rehydro` 分帧；恰在圣地/河道上则改道并写 `Fact::TerrainEdited` |
| 2 | `lower` | 下沉 | 0 | `abyss_lord, tempest` | `mountain_father, forge_lord` | `curse.lower`：「{deity} 陷地成渊于 {place}」 | 无；不得低于 `sea_level_dm − 255`；旱湖底沙→土 |
| 3 | `flatten` | 平整 | 0 | `grain_mother, hearth_mother` | — | `miracle.flatten`：「{deity} 平地为田于 {place}」 | 无；向落笔点插值并衰减 |
| 4 | `smooth` | 平滑 | 0 | `river_lord, grain_mother` | — | `miracle.smooth`：「{deity} 抚平丘壑于 {place}」 | 无；8 邻平均 ×cosine 衰减 |
| 5 | `paint_ground` | 铺地 | 0 | `grain_mother, mother_forest, forge_lord` | — | `miracle.paint_ground`：「{deity} 易土为 {material} 于 {place}」 | 无；8 种材质；写 `biome/state.snow/ground_mod` |
| 6 | `forest` | 育林 | 0 | `mother_forest, grain_mother` | `void_devourer` | `miracle.forest`：「{deity} 令 {place} 再生林木」 | 无；受 `TREE_SPACING` 约束；走 `released` 账本（非 `births`） |

**B. 天气与水气（10 项；生成/修改 `WeatherCell` 或改 `WeatherState.manual`；只改 `moist`/雪位，不改 `shadow`/基温）**

| # | id | 中文 | 冷却 | 亲善神祇 | 厌恶神祇 | 神迹/灾异模板（`text_key`） | 代价 / 反噬（叙事） |
|---:|---|---|---:|---|---|---|---|
| 7 | `rain` | 降雨 | 8 | `tempest, moon_mother, abyss_lord, grain_mother, river_lord` | — | `miracle.rain`：「{deity} 降甘霖于 {place}」 | 每 40 tick `moist += 18×w`；火被浇灭；旱区民心 `Thought: 甘霖` |
| 8 | `snow` | 降雪 | 8 | `mountain_father, moon_mother` | `solar_father` | `miracle.snow`：「{deity} 降瑞雪于 {place}」 | 水格跳过；雪位上升；`coldwave` 联动 |
| 9 | `fog` | 起雾 | 20 | `moon_mother, the_sleeper, plague_bringer` | `solar_father` | `miracle.fog`：「{deity} 布雾于 {place}」 | `sight_mult 0.45`；瘟疫传播 +（若 `fog` + `plague`） |
| 10 | `lightning` | 落雷 | 4 | `tempest, solar_father, dragon_ancestor` | `mother_forest` | `miracle.lightning`：「{deity} 以雷击 {place}」 | 点燃概率；`discovery: pyromancy`（半径 75 格内聚落习得 `fire` 知识）；伤个体/建筑 |
| 11 | `lightning_storm` | 雷暴 | 40 | `tempest` | `mother_forest` | `miracle.lightning_storm`：「{deity} 降雷暴于 {place}」 | 连续落雷（间隔 4.2 tick 环形）；可引发野火 |
| 12 | `heatwave` | 热浪 | 40 | `solar_father, dragon_ancestor` | `moon_mother` | `miracle.heatwave` / `curse.heatwave`：「{deity} 降热浪于 {place}」 | `moist` 下降；火险 +；仁慈神目睹 −favor |
| 13 | `coldwave` | 寒潮 | 40 | `the_sleeper, moon_mother` | `solar_father, forge_lord, dragon_ancestor` | `miracle.coldwave` / `curse.coldwave` | 作物减产；河面结冰；`favor` 按气质判定 |
| 14 | `drought` | 干旱 | 80 | —（`plague_bringer` 非亲善） | `tempest, moon_mother, abyss_lord, grain_mother, river_lord` | `curse.drought`：「{deity} 收云止雨于 {place}」 | 生成 `Hazard(Drought)`；`fire_mult 2.2`；饥荒链 `short` |
| 15 | `sandstorm` | 沙暴 | 40 | — | `moon_mother` | `curse.sandstorm`：「{deity} 起沙暴于 {place}」 | 能见度 0.35；`moist −10/40t`；火险 ×1.2 |
| 16 | `set_weather` | 改天 | 0 | —（全局） | — | `miracle.set_weather`：「天色忽变，四境为 {weather}」 | 写 `WeatherState.manual`；不产生目睹 `favor`；`automatic` 恢复抽签 |

**C. 灾变（13 项；生成 `Hazard` / 触发环境事件；撤销 = 回到命令前快照并清掉衍生 `Hazard/ScheduledOp`）**

| # | id | 中文 | 冷却 | 亲善神祇 | 厌恶神祇 | 神迹/灾异模板（`text_key`） | 代价 / 反噬（叙事） |
|---:|---|---|---:|---|---|---|---|
| 17 | `fire` | 引火 | 0（拖动） | `forge_lord, solar_father` | `mother_forest, grain_mother, moon_mother` | `miracle.fire` / `curse.fire`：「{deity} 纵火于 {place}」 | 区内 `ignite`；`fire_known` 聚落习得控火；烧圣林 → `favor` 剧降 |
| 18 | `quake` | 地震 | 60 | `the_sleeper, mountain_father` | `hearth_mother, forge_lord` | `curse.quake`：「{deity} 震地于 {place}」 | 倒树/毁墙/伤人；余震 ≤3 次（10/30/60 s 后）；可唤醒 `colossus` |
| 19 | `volcano` | 火山 | 120 | `forge_lord, the_sleeper` | `abyss_lord, mother_forest` | `curse.volcano`：「{deity} 开火山于 {place}」 | 需旱地且不拥挤；落灰两季后转沃土；`Refused` 非旱地/重叠 |
| 20 | `tsunami` | 海啸 | 120 | `tempest, abyss_lord` | `moon_mother` | `curse.tsunami`：「{deity} 掀海啸于 {place}」 | 选海域/海岸；波前 BFS + 上岸洪水 |
| 21 | `flood` | 洪水 | 40 | `river_lord` | `mountain_father, forge_lord, dragon_ancestor` | `miracle.flood` / `curse.flood`：「{deity} 溢河于 {place}」 | `depth 1–32 dm`、`ttl 40–400`；可覆盖已有洪水取 max |
| 22 | `meteor` | 陨石 | 60 | `void_devourer` | 所有正教（`solar_father, grain_mother, hearth_mother…`） | `curse.meteor`：「星坠于 {place}，是为天问」 | 撞击坑 + 火 + `discovery: curiosity`；解锁 `origin_starfall` |
| 23 | `meteor_shower` | 流星雨 | 120 | `void_devourer` | 所有正教 | `curse.meteor_shower`：「流星如雨，夜如昼」 | 每 55 tick 一枚小弹坑；末日阶段引用 |
| 24 | `tornado` | 龙卷 | 60 | `tempest` | — | `curse.tornado`：「{deity} 卷风于 {place}」 | 需岛上；`lifetime 50–600 tick`、`radius 11–35` 格；掀屋拔树 |
| 25 | `tornado_swarm` | 龙卷群 | 120 | `tempest` | — | `curse.tornado_swarm`：「群龙卷并起于 {place}」 | 1–5 个漏斗；上限 `MAX_HAZARDS` |
| 26 | `hurricane` | 飓风 | 200 | `tempest, abyss_lord` | — | `curse.hurricane`：「{deity} 起飓风于 {place}」 | 选海面；组合灾害（风+雨+风暴潮） |
| 27 | `plague` | 瘟疫 | 200 | `plague_bringer, void_devourer` | `solar_father, grain_mother, hearth_mother, abyss_lord, moon_mother` | `curse.plague`：「{deity} 降疫于 {place}」 | `strain` 默认 `lethality 0.5, infectivity 0.4`；走贸易回执/难民传播；`heal` 可治 |
| 28 | `locust` | 蝗灾 | 120 | `plague_bringer, void_devourer` | `grain_mother, mother_forest` | `curse.locust`：「{deity} 遣蝗于 {place}」 | 吃 `veg`（−40/4t）、毁作物；`ttl 600–1200`；鸟群可克 |
| 29 | `avalanche` | 雪崩 | 80 | `mountain_father, the_sleeper` | — | `curse.avalanche`：「{deity} 崩雪于 {place}」 | 需雪山格；连锁自地震；滑坡共用规则 |

**D. 生物 / 文明投放与干预（12 项；全部走 `custody::transfer`/账本/`buildings` 既有校验，不绕过守恒）**

| # | id | 中文 | 冷却 | 亲善神祇 | 厌恶神祇 | 神迹/灾异模板（`text_key`） | 代价 / 反噬（叙事） |
|---:|---|---|---:|---|---|---|---|
| 30 | `spawn_person` | 降生 | 0 | `hearth_mother, grain_mother` | — | `miracle.spawn_person`：「{deity} 遣 {n} 人至于 {place}」 | 计入 04 账本 `released`；初始 `hunger=0.25`；无信仰者默认无 faith |
| 31 | `spawn_tribe` | 立部 | 0 | `hearth_mother` | — | `miracle.spawn_tribe`：「{deity} 立 {n} 人一部于 {place}」 | 需平坦旱地且离火；否则 `Refused`；新部族携带其文化/信仰/NameBase |
| 32 | `spawn_herd` | 放牧群 | 0 | `mother_forest, grain_mother` | — | `miracle.spawn_herd`：「{deity} 聚 {species} 群于 {place}」 | `herdSize 2–12`；地形检查按物种 |
| 33 | `spawn_tree` | 植树 | 0 | `mother_forest` | — | `miracle.spawn_tree`：「{deity} 植 {species} 于 {place}」 | 9 树种；`TREE_SPACING`；`released` 账本 |
| 34 | `spawn_building` | 立建筑 | 0 | `forge_lord, hearth_mother` | — | `miracle.spawn_building`：「{deity} 赐 {building} 于 {place}」 | 走 07 章放置校验；**不绕过 `custody` 材料**（材料从 `released` 外部池出） |
| 35 | `summon_myth` | 召神话生物 | 200（同类） | `dragon_ancestor, tempest, abyss_lord, mother_forest, solar_father, grain_mother, mountain_father, river_lord, plague_bringer` | — | `miracle.summon_myth`：「{deity} 遣 {myth} 现于 {place}」 | 按 `species.myth.max_active` 限数；`hunger=0.45`；`Leave` 后 400 tick 才可再召；有对应圣地冷却 ×0.5 |
| 36 | `inspire` | 启智 | 60 | `solar_father, hearth_mother, dragon_ancestor, forge_lord, mountain_father` | `the_sleeper, void_devourer` | `miracle.inspire`：「{deity} 启 {settlement} 之智」 | `knowledge += upcoming.cost × strength`；写 `Fact::Inspired` |
| 37 | `abundance` | 丰饶 | 40 | `grain_mother, mother_forest, hearth_mother, moon_mother, abyss_lord` | `plague_bringer, the_sleeper, void_devourer` | `miracle.abundance`：「{deity} 赐丰饶于 {place}」 | 灌木结果、聚落 `Grain/berries += 15×s`、`favor +8`；可作饥荒救济退出条件 |
| 38 | `heal` | 治愈 | 40 | `hearth_mother, solar_father, moon_mother, grain_mother, mother_forest, river_lord` | `plague_bringer, the_sleeper, void_devourer` | `miracle.heal`：「{deity} 施愈于 {place}」 | `health=1, hunger≤0.2, warmth=1`；对瘟疫聚落 = 治愈（结束 `Hazard::Plague`）；解 `curse` 见 `cures` |
| 39 | `harm` | 伤害 | 0 | — | `dragon_ancestor`（伤龙裔） | `curse.harm`：「{deity} 降罚于 {place}」 | 扣血（`DeathCause::Accident`）；对龙裔/神裔伤害写 `Fact::GodslayAttempt` |
| 40 | `fund` | 资助 | 0 | `grain_mother, hearth_mother` | — | `miracle.fund`：「{deity} 赐资于 {target}」 | 向库存/国库注入（记 `released` 外部注入，不破坏守恒账本） |
| 41 | `mediate` | 调停 | 120 | `solar_father, hearth_mother, mountain_father` | — | `miracle.mediate`：「{deity} 调停 {a} 与 {b} 之争」 | 临时降 `grievance`/停战 N tick；写 `Fact::Mediated`；不作永久条约 |

### 7.3 E 组：信仰 / 神话 / 时间（扩展 10 项，不计入 41；与 21 章 §4 一致）

| id | 中文 | 冷却 | 说明与叙事模板（`text_key`） | 代价/约束 |
|---|---|---:|---|---|
| `bless` | 祝福 | 40 | 给目标/范围加 `Blessing{kind: Bless}`；`miracle.bless`：「{deity} 赐福于 {target}」 | Modifier 独立表、按 `source` 撤销；`max_stack` |
| `curse` | 诅咒 | 40 | 加 `Blessing{kind: Curse}`；`curse.curse`：「{deity} 降诅于 {target}」 | `cures` 可解；持续 `duration_ticks` |
| `consecrate` | 祝圣 | 100 | 生成/升级圣地，改该聚落 `favor` 与传教权重；`miracle.consecrate` | 改 `Faith.holy_sites`；异教圣地 → `HolyWar` 证据 |
| `relic_grant` | 赐神器 | 0 | 发放 `RelicInstance`；`miracle.relic_grant` | 走 `custody` 持有；`curse_if_unfaithful` 生效 |
| `ruin_relic` | 毁神器 | 0 | 使遗迹/神器 `Rubble`/`Consumed`；`curse.ruin_relic` | 释放/销毁入 `Fact::RelicLost` |
| `doom_start` | 启末日 | 0 | 启动 `DoomRun`；`chron.doom_started` | **不可撤销**；同时至多 1 个；`Refused(NotAllowedInState)` |
| `pause`/`step`/`speed` | 时控 | 0 | 控制面，不进世界哈希与回放随机 | 与 12 章 `CommandKind::{Pause, Step, Speed}` 一致 |
| `undo` | 撤销 | 0 | `undo(n)` 回滚命令前快照（末日进行中除外） | `n ≤ 64`；`History` 页上限 4096 |
| `combo` | 组合 | 0 | `combos.ron` 的糖（如 `wrath = quake→tsunami→storm`、`plague_war = plague+locust`）；不新增模拟语义 | 依序调度多个 `PowerOp`，各自冷却独立 |
| `nuclear` | 核爆（彩蛋） | 300 | 复用陨石 + 焦土 + 长期 `ground_mod=2`；`curse.nuclear` | `powers.ron` 标 `enabled=false`，默认不启用 |

### 7.4 神恩 → 自动奇迹 / 天谴（与 `faiths.ron` 阈值字段对应示例）

| 信仰（示例） | `miracle_threshold`（favor ≥ → power） | `neglect_curse`（favor < → power, ttl） | 说明 |
|---|---|---|---|
| `storm_cult` 雷祀 | `(60,"rain"), (85,"heal_city")` | `(70,"lightning",1), (40,"drought",400)` | 季末结算；发出后 `favor −= 阈值/2`；同一季不重复 [依据: `research-weather-disaster-powers.md:1060-1078`] |
| `hearth_ancestors` 炉火先祖教 | `(55,"abundance"), (80,"heal")` | `(45,"coldwave",400), (25,"fire",1)` | 忽视灶火 → 寒夜与失火 |
| `solar_order` 曦阳正教 | `(60,"heatwave"), (85,"heal")` | `(40,"fog",1200), (25,"plague",1)` | 日落无祭 → 长雾与疫 |
| `forest_breath` 林息自然教 | `(60,"forest"), (85,"abundance")` | `(45,"drought",1200), (25,"locust",600)` | 伐圣林 → 旱与蝗 |
| `forge_flame` 炉心火教 | `(60,"inspire"), (85,"volcano")` | `(45,"coldwave",400), (25,"quake",1)` | 封炉 → 寒与塌 |
| `void_chaos` 虚渊教 | （无祝福；`favor ≥ 90` 仅触发 `meteor`） | —（无天谴，只有末日） | 以 `doom` 为终局 |

> 触发判定的随机流：`stream(seed, SystemId::FAITH, faith_id, season_tick, 0)`（同季同信仰只耗一个随机数，决定坐标与强度）；`origin = Faith{faith}`；面板可预览「下季可能天谴/神迹」。

---

## 8. 结构化数据与 Schema（`data/lore.sample.ron`）

### 8.1 `lore.sample.ron` 组织（单文件、总览式样例；正式内容按节拆分 RON）

`LorePack` 顶层包含以下列表（条目数 ≥ 120，远超「≥30 条」要求）：`calendar(1)`、`eras(7)`、`races(12)`、`faiths(12)`、`deities(14)`、`blessings(12)`、`origin_myths(6)`、`festivals(8)`、`myth_creatures(8)`、`dooms(5)`、`story_patterns(10)`、`chronicle_templates(8)`、`name_bases(8)`、`power_narratives(12)`、`lore_constants(1)`。**每条都带 `id`，所有引用用 `id` 字符串**（加载期映射为索引；存档中持久化为 `Id`，迁移链见 12 章）。样例文件路径：`synthesis/blueprint/data/lore.sample.ron`。

**RON 顶层骨架**：

```ron
LorePack(
    schema_version: 1,
    pack_id: "core_default",
    world_name: "初火界",
    lore_constants: lore_constants(),
    calendar: calendar(),
    eras: [ /* Era × 7 */ ],
    races: [ /* RaceDef × 12 */ ],
    faiths: [ /* FaithDef × 11 */ ],
    deities: [ /* DeityDef × 14 */ ],
    blessings: [ /* BlessingDef × 10 */ ],
    origin_myths: [ /* OriginMyth × 6 */ ],
    festivals: [ /* FestivalDef × 8 */ ],
    myth_creatures: [ /* MythDef × 8 */ ],
    dooms: [ /* DoomDef × 5 */ ],
    story_patterns: [ /* StoryPatternDef × 10 */ ],
    chronicle_templates: [ /* ChronTemplate × 8 */ ],
    name_bases: [ /* NameBaseDef × 8 */ ],
    power_narratives: [ /* PowerNarrativeDef × 12 */ ],
)
```

### 8.2 Schema 字段表（每个原型给字段/类型/语义/约束；`validate()` 见 §8.3）

**`EraDef`（`eras.ron`）**

| 字段 | 类型 | 语义 | 约束 |
|---|---|---|---|
| `id` | `EraId`（字符串 id） | `stone_age` … `mythic_age` | 唯一；0..6 顺序由 `index` 字段给出 |
| `index` | `u8` | 时代序号 0–6 | 唯一、连续 |
| `name_zh` | `String` | 中文名 | 非空 |
| `requires` | `EraReq` | `{pop_min, tech_min, buildings[], goods_lifetime: [(GoodId,u32)], faith_favor_min, faith_kind_min, realm_rank_min, era_min, rule_flag: Option<StrId>}` | 全部整数；`rule_flag` 只能引用 `world_rules` 里的开关 |
| `tech_showcase` | `[TechId]` | 代表科技（UI 展示 + 解锁校验） | 均存在 `tech.ron` |
| `world_rule` | `Option<StrId>` | 可选时代开关（`era_steam` / `era_mythic`） | 默认 `None`；非空时须在 `world_rules` 注册 |
| `events` | `[EventKindId]` | 该时代可触发的时代事件 | 均存在 `era_events.ron` |
| `look` | `EraLook` | `{icon, ui_color, deco_set, ramp_add[], buildings_add[], parts_add[]}` | 图标/资产 id 须过 25 章注册表校验 |

**`RaceDef`（`races.ron`）**

| 字段 | 类型 | 语义 | 约束 |
|---|---|---|---|
| `id` | `RaceId` | `human_hearth` … `dragonkin` | 唯一；snake_case |
| `name_zh` / `name_en` | `String` | 名称 | 非空 |
| `kind` | `enum { Human, Dwarf, Elf, Orc, Goblin, Merfolk, Lizardfolk, Centaur, Giantborn, Dragonkin, Variant }` | 仅作默认档案/图鉴分类，**不用于代码分支** | — |
| `origin_myth` | `[OriginMythId; 2]` | 主/次起源传说 | 均存在 `origin_myths` |
| `biome_pref` | `[(BiomeId, u8)]` | 群系偏好权重（0–255） | `BiomeId` ∈ 26 群系；至少 1 个 |
| `culture` | `CultureDef` | `{prefs: [i16; 8], taboos: [TagId], values_note}` | `prefs` 每项 −100..100；`taboos` ∈ 禁忌标签表 |
| `art` | `RaceArt` | `{template, palette_series, parts[(slot,id)], scale, anims, hit_body}` | 五轴必填；`validate()` 查 `palette.ron`/`species_art.ron` |
| `society` | `SocietyDef` | `{ranks_flow: [Rank], default_rank, default_gov, succession: [InheritanceRule], pop_cap}` | `Rank ∈ {Band, Chiefdom, Kingdom, Empire, League}` |
| `jobs` | `[JobKind]` | 特色职业 | 均存在 `jobs.ron` |
| `buildings` | `[BuildingKind]` | 特色建筑（3–4 个） | 均存在 `buildings.ron`；首个可为 `shrine` 对应 |
| `units` | `[UnitKind]` | 特色兵种（1–3） | 均存在 `units.ron` |
| `goods` | `[{GoodId, role: enum {Primary, Secondary, Trade}}]` | 特产（须为 16 商品） | `GoodId ∈ GOOD_SET(16)` |
| `relations` | `[(RaceId, i8)]` | 初始 `opinion`（−2..+2） | 对称、对角 0、无重复、0 省略可 |
| `name_base` | `NameBaseId` | 默认命名套件 | 存在 `name_bases.ron` |
| `myth_tier_max` | `u8` | 该族可出现的最高 `myth_tier`（领袖 3；龙裔 4） | 0..4 |

**`FaithDef`（`faiths.ron`）**

| 字段 | 类型 | 语义 | 约束 |
|---|---|---|---|
| `id` | `FaithId` | `hearth_ancestors` … `void_chaos` | 唯一 |
| `name_zh` | `String` | 名称 | 非空 |
| `kind` | `enum { Folk, Organized, Cult, Heresy }` | 初始类型（典型路径起点） | `Heresy` 必有 `parent`；`Folk` 不得有 `parent` |
| `parent` | `Option<FaithId>` | 母教 | 无环 |
| `deity` | `DeityId` | 主神 | 存在 `deities.ron` |
| `culture` | `Option<CultureId>` | 主文化 | 存在 `cultures`（可空=跨文化） |
| `shrine` | `BuildingKind` | 圣地建筑 | 存在 `buildings.ron` |
| `conversion` | `{contact_permille, miracle_permille, trade_permille, witness_radius}` | 传播（千分比/格） | 0..1000；`witness_radius` 4..64 格 |
| `decline` | `{no_shrine_seasons, favor_decay_per_season, heretic_permille}` | 衰落与异端 | 整数；`heretic_permille` ≤ 100 |
| `ritual` | `{period_seasons, at: enum{Shrine, Any}, needs: Option<GoodId>, favor_gain, piety_gain}` | 季祭 | `period_seasons` ∈ {1,2,4}；`favor_gain` 1..10 |
| `miracle_threshold` | `[(u8, PowerId)]` | `favor ≥ 阈值 → 自动 PowerOp` | 阈值升序 ≤ 100；`PowerId` ∈ 41+E |
| `neglect_curse` | `[(u8, PowerId, u32 /*ttl*/)]` | 忽视天谴 | 阈值降序；`PowerId` 存在且非控制类 |
| `expansion` | `enum { Global, State, Culture }` | 传教可达范围 | FMG 三值 |
| `doctrine_tags` | `[TagId]` | 教义标签（供外交/议案读取） | 均在标签表 |
| `banned` | `bool` | 是否常被禁 | 默认 false（`void_chaos`/`sleepers_whisper` true） |
| `icon` / `color` | `StrId` / `String` | 图标与地图色 | 图标存在 `icon_registry` |

**`DeityDef`（`deities.ron`）**

| 字段 | 类型 | 语义 | 约束 |
|---|---|---|---|
| `id` | `DeityId` | `hearth_mother` … `void_devourer` | 唯一 |
| `name_zh` / `epithet` | `String` | 名号/尊称 | 非空 |
| `domains` | `[Domain]` | 领域（枚举：Hearth, Sun, Moon, Storm, Sea, Forge, Forest, Dragon, Harvest, Mountain, River, Plague, Sleep, Void, Law, Dreams, Depths, Beasts, Oath, Ancestors…） | 2–3 个 |
| `temperament` | `i16` | −100 暴戾 .. +100 仁慈 | clamp |
| `symbol` | `String` | 象征（文本） | — |
| `favored_powers` / `hated_powers` | `[PowerId]` | 亲善/厌恶神力 | 均 ∈ PowerId 全集；与 41 项表双向一致 |
| `blessing_pool` / `curse_pool` | `[BlessingId]` | 祝福/诅咒池 | kind 必须匹配（Bless/Curse） |
| `avatar_species` | `Option<SpeciesId>` | 神使/化身（`myth_tier 4`） | 存在 `species.ron` 且 `myth_tier == 4` |
| `origin` | `StrId` | 起源（sky / deep / sea / hearth / void / mire…） | 枚举 |
| `icon` | `StrId` | 图标 | 存在 `icon_registry`（神祇专用 `icon_deity_<id>`） |

**`BlessingDef`（`blessings.ron`）**

| 字段 | 类型 | 语义 | 约束 |
|---|---|---|---|
| `id` / `name_zh` | `StrId`/`String` | 唯一 | — |
| `kind` | `enum { Bless, Curse }` | 祝福/诅咒 | — |
| `scope` | `enum { Person, Household, Settlement, Cell, Realm }` | 作用域 | — |
| `duration_ticks` | `u32` | 持续 | 0 = 永久（慎用，须 `cures` 或事件解除） |
| `max_stack` | `u8` | 最大叠层 | 1..8 |
| `modifiers` | `[ModifierOp]` | `FireResist(300) / SightMult(1150) / SailSpeed(1100) / DiseaseResist / GrowthMult / FertilityMult / DefenseMult / LuckPermille / BirthPermille / LearningPermille` | 整数千分比；乘法在读取点生效、不写回字段 |
| `spread` | `Option<SpreadDef>` | `Contact{permille,hops} \| Ground{radius,permille} \| Water{speed}` | `hops ≤ 4`；随机键取 `min(src,dst)` |
| `cures` | `[BlessingId]` | 可解除的诅咒 | 必须存在且 `kind == Curse`；反向对称校验 |
| `icon` | `StrId` | 图标 | — |

**`FestivalDef`（`festivals.ron`）**：`{id, name_zh, season: u8(0..3), ke: u8(0..9), faith: Option<FaithId>, culture: Option<CultureId>, favor: i8, thought: Option<ThoughtId>, market_demand: [(GoodId, u16 /*permille*/)], life_event: Option<LifeEventId>, chronicle_tier: Tier}`；约束：`season*100 + ke*10 < 400`；`faith` 存在；`market_demand` 只引用 16 商品。

**`OriginMythDef`（`origin_myths.ron`）**：`{id, title, deity: Option<DeityId>, races: [RaceId], summary_zh (≤80 字), fact_core: StrId, unlock: UnlockCond}`；`fact_core` 必须引用已登记事件/科技/神力 id；只读文本。

**`MythDef`（`myth_creatures.ron`，扩展 `species.ron` 的 `myth` 段）**：`{id, name_zh, myth_tier: u8(2..4), legend_zh (≤80 字), habitat: [BiomeId], summon_req: [StrId], deity: Option<DeityId>, state_table: StateMachineId, max_active: u8, cooldown_ticks: u32, first_wave: bool, icon}`；约束：`myth_tier 3–4` 必须 `max_active ≥ 1`、有 `state_table`、`cooldown ≥ 200`；不繁殖（无 `reproduce` 字段）。

**`DoomDef`（`dooms.ron`）**：`{id, name_zh, requires: [Predicate], auto: bool, stages: [Stage{after_ticks: u32, ops: [PowerOpSpec]}], end_after_last: bool, chronicle: StrId, omen_text_zh: String, counterplay: [TagId]}`；约束：`ops` 中的 power 存在且**不是** `undo/pause/step/speed/doom_start`（防递归）；`stages` 非空；`after_ticks` 之和 ≤ 12000（30 年）。

**`StoryPatternDef`（`story_patterns.ron`）**：`{id, name_zh, window_ticks: u32, cooldown_ticks: u32, match: [MatchClause], aggregate: Option<Aggregate>, salience: Salience{base_q12: u16, type_bonus_q12: u16, rarity_q12: u16, permanent_bonus_q12: Option<u16>}, text_key, variants: u8}`；`MatchClause = Event{kind, bind: [(var, role)], where: Option<Expr>, repeat: Option<Range>, optional: bool}`；约束：`window_ticks > 0`；绑定变量首现必为 `bind`；`kind` ∈ `EventKind` 枚举；`salience` 各项 Q12 ≤ 4096。

**`ChronicleTemplateDef`（`chronicles.ron`）**：`{key: StrId, tier: Tier, kind: ChronKind, args: [(name, ArgType)], text_zh: String, text_en: Option<String>}`；约束：`key` 唯一、占位与 `args` 一一对应、`kind` ∈ `ChronKind`、不含数字字面量（数字一律占位）。

**`NameBaseDef`（`name_bases.ron`）**：`{id, name_zh, extends: Option<NameBaseId>, length_min: u8, length_max: u8, syllables: {onsets: [Str], nuclei: [Str], codas: [Str], whole: [Str]}, lexicon: [(ConceptId, [(Str, u16)])], patterns: [(PatternId, u16)], join_rules: [JoinRule], sound_rules: [SoundRule], kinds: {person, place, realm, deity, creature: KindTemplate}, fallback: StrId, numbered_suffix: [Str]}`；约束：`extends` 无环；`kinds` 五类齐全；模板引用的 `ConceptId` 均在 `lexicon`（≥24 个）；`length_min ≥ 3`。

**`PowerNarrativeDef`（并入 `powers.ron` 的叙事段）**：`{power: PowerId, group: enum{A,B,C,D,E}, name_zh, cooldown_ticks, icon, miracle_key: Option<StrId>, curse_key: Option<StrId>, favor_on_witness: (i8, i8), recharge: Option<{max: u8, ticks: u32}>, faith_cost: Option<FaithCost>, undoable: bool, enabled: bool}`；约束：`group D` 的 `undoable=false` 者需说明；`enabled=false` 的（如 `nuclear`）不进 41 必装计数。

**灾厄/历法常量**：`lore_constants` 记录本文口径：`{year_ticks: 400, season_ticks: 100, month_ticks: 40, ke_ticks: 10, day_ticks: 240, cell_m: 4, tick_hz: 10, p_scale_divisor: 40}`，与 DR-05、A-03 一致，`validate()` 断言与 `wb_core` 常量相等（防止内容层私改）。

### 8.3 `validate()` 内容校验（LORE-V01 … LORE-V14；启动期失败即 `DataError`，报 `file:line:col + path + did_you_mean`）

| 编号 | 规则 |
|---|---|
| LORE-V01 | 所有 id 全局唯一（`RaceId/FaithId/DeityId/EraId/...` 各命名空间内），snake_case；`extends` 无环 |
| LORE-V02 | 外键存在：`race.biome_pref ⊆ 26 biomes`、`race.name_base ∈ name_bases`、`race.goods ⊆ 16 goods`、`race.buildings/jobs/units ∈ 对应表` |
| LORE-V03 | `faith.deity ∈ deities`；`faith.shrine ∈ buildings`；`faith.miracle_threshold/neglect_curse` 的 `PowerId ∈ powers` 且非控制类；阈值升序/降序且 ≤100 |
| LORE-V04 | `faith.parent` 无环；`Heresy ⇒ parent.is_some()`；`Folk ⇒ parent.is_none()` |
| LORE-V05 | `deity.favored_powers ∪ deity.hated_powers ⊆ PowerId`；与 §7 叙事表双向一致（每个 power 至少被 1 个 deity 亲善或厌恶，或显式标 `neutral: true`）；`favored ∩ hated = ∅` |
| LORE-V06 | `blessing.cures` 引用的 curse 存在且 `kind == Curse`；反向对称检查（curse 被至少 1 个 bless 解除）；`spread.hops ≤ 4` |
| LORE-V07 | `doom.stages[].ops` 的 power 存在且**不是** `undo/pause/step/speed/doom_start`；至少 1 个阶段；`after_ticks` 之和 ≤ 12000 |
| LORE-V08 | `story_pattern.kind ∈ EventKind`；绑定变量首现必 `bind`；`window_ticks > 0`；`salience ≤ 4096`；同一 `(rule, subject)` 冷却 > 0 |
| LORE-V09 | `chronicle.key` 唯一；`{arg}` 占位与 `args` 名完全一致；`tier` 合法；`kind ∈ ChronKind` |
| LORE-V10 | `name_base.kinds` 五类齐全；模板引用的 `ConceptId` ⊆ `lexicon`；`lexicon.len() ≥ 24`；`length_min ≥ 3`；`length_min ≤ length_max` |
| LORE-V11 | `festival`: `season ∈ 0..3`、`ke ∈ 0..9`；`market_demand.good ∈ 16 goods`；`faith` 存在；至少 1 个通用节日（`faith=None && culture=None` 仅 `fest_longnight`） |
| LORE-V12 | `race.relations` 对称、对角为 0、值域 −2..+2；`dragonkin/giantborn` 等 `pop_cap` 不得为 0 |
| LORE-V13 | `origin_myth.fact_core` 引用已登记的事件/科技/神力 id；`myth.legend_zh ≤ 80 字`；`myth_tier 3–4 ⇒ max_active ≥ 1 ∧ cooldown ≥ 200` |
| LORE-V14 | `lore_constants` 与 `wb_core` 常量相等（`400/100/40/10/240/4/10/40`）；任何不一致启动即报错并提示走 DR-05 重裁 |

### 8.4 新增/修改内容的最小改动路径（给 20 章「≤3 文件、无代码改动」验收）

| 想加什么 | 改哪些数据（≤3 文件） | 需要代码吗 | 需要美术吗 |
|---|---|---|---|
| 一位神祇 | `deities.ron`（+ 其 `favored/hated` 引用已有 `powers`）+ 可选 `blessings.ron` | 否 | `icon_deity_<id>` 1 个 32×32 |
| 一个信仰 | `faiths.ron` + 引用已有 `deity/shrine/building/name_base` | 否 | `icon_faith_<id>` 1 个 |
| 一个种族（变体） | `races.ron`（复用 148 候选 `species.ron` 的 `CreatureDef`（`extends`）+ `name_bases.ron`） | 否 | 复用模板 + 部件/ramp（T2 级） |
| 一个节日 | `festivals.ron` + `chronicles.ron`（如新增 Minor 模板） | 否 | 无（复用既有 fx） |
| 一个故事模式 | `story_patterns.ron`（+ `chronicles.ron` 文本） | 否（sifting 读 DSL） | 无 |
| 一个神话生物 | `species.ron`（`extends: dragon_base`/`undead_base`/… + `myth` 段）+ `myth_creatures.ron` + `icon_registry` | 否 | 25 章 T0/T1 规格（独立图标 + 分段） |
| 一个末日 | `dooms.ron`（引用已有 `PowerOp`） | 否 | 复用灾害 fx |
| 一套命名 | `name_bases.ron` | 否 | 无 |

---

## 9. 落地映射、验收与开放问题

### 9.1 章节 / 数据文件 / 测试 映射

| 本文节 | 主要章节 | 数据文件（`wb_data`） | 验收（登记到 26 章用例集） |
|---|---|---|---|
| §0 总则 | 21/22/20 章 §0 | — | 文档 lint：每条设定五元组齐全 |
| §1.2 群系表 | 02/20 章 | `biomes.ron` | `T-WG-07`（26 条、每群系可达）；LORE-V02 |
| §1.3 超凡体系 | 21 章 §1/§5、08 章 §4 | `deities/faiths/blessings/dooms.ron` | T-MY-01…13（研究稿 §5.8）；LORE-V03…V07 |
| §2 时代 | 08 章 §3、22 章 | `eras.ron`、`era_events.ron`、`tech.ron` | 新时代：条件边界/不凭空生成/`EraAdvanced` 仅写一次；40 年长跑脚本 |
| §3 种族 | 20 章 §6/§7、25 章 §3 | `races.ron`、`name_bases.ron` | 12 种族卡齐全；关系矩阵对称；`art` 五轴过 `ART-T06/T18` |
| §4 宗教/神祇 | 21 章 §5、08 章 §4 | `faiths/deities/blessings.ron` | 信仰 FSM 转换、分裂、天谴、改信传播（T-MY-01…13） |
| §4.4 神话生物 | 20 章 §6、05 章 §6 | `species.ron`（`myth` 段） | 召唤准入/上限/冷却/不繁殖；`Cue::Hazard` |
| §4.5 末日 | 21 章 §5.7 | `dooms.ron` | T-MY-11/12：阶段产出、不可撤销、`world_hash` 重放一致 |
| §5 历法/编年史/故事筛选 | 22 章 §1–§6 | `calendar.ron`、`festivals.ron`、`chronicles.ron`、`story_patterns.ron` | 模板零成本可读、`cited ⊆ events`、压缩后查询等价、12 条模式正/反/边界夹具 |
| §6 命名 | 22 章 / 08 章 §2.8 / 25 章 | `name_bases.ron` | 同种子同名、三级避重、改名不扰动模拟流 |
| §7 神力叙事 | 21 章 §4 | `powers.ron` | 41 项完整（冷却/粒度/撤销）、`resolve` 预览=执行、`favor` 目睹判定 |
| §8 Schema/RON | 20/21/22 章 | `lore.sample.ron` | `validate()` 全过；LORE-V01…V14 |

### 9.2 内容验收清单（本文新增，MUST）

1. `lore.sample.ron` 可被 RON 解析，`validate()` 零错误；条目数 ≥ 30（实际 122）。
2. §3 的 12 个种族均有 `template/palette_series/parts/scale/anims` 五轴字段且模板 ∈ 9 类；无新全身模板。
3. §4.1 信仰 ≥ 8（12）、§4.2 神祇 ≥ 12（14）、§4.4 神话生物 ≥ 6（列出 24，首版 6+4）、§4.5 末日 ≥ 3（5）、§5.4 故事模式 ≥ 10（12）、§6 命名套件 ≥ 6（12）、§7 神力 = 41（+E 组 10）。
4. 所有文本为「模板 key + args」，无硬编码句子进入模拟表；所有概率为千分比整数，所有 `salience` 为 Q12 整数。
5. 时间：`lore_constants` 与 DR-05 一致；`calendar.ron` 断言 400/100/40/10/240。
6. 未新增每格字节、未新增周期（40/100/120/400/4000 之外）、未引入浮点裁决、未把 LLM 写入事实层。

### 9.3 开放问题（`[待裁决]`，建议写入 INBOX）

| 编号 | 议题 | 本文默认 | 需谁裁决 |
|---|---|---|---|
| O-LORE-01 | 「月=40 tick」是否接受为**账期月**（与 100 tick 季不嵌套，仅显示/经济分组） | 接受（§5.1） | 主进程 / 22 章 / UI 规范 |
| O-LORE-02 | 「日（`DAY_TICKS=240`）」仅作昼夜相位、不进历法日期 | 接受；若未来要历法日须改 DR-05 | 主进程 |
| O-LORE-03 | 蒸汽/灵能两个可选时代是否进首版 | 默认关，仅数据开关 | 主进程 / 16 章 |
| O-LORE-04 | `dragonkin`（第 12 种族）与 `colossus`（巨像）为 148 候选外扩展 id | **已关闭（R2 `fix-r2-d`）**：20 §6.5「扩展 id 登记」已登记 `dragonkin`（K 类扩展物种）与 `colossus`（H 类扩展神话，地震唤醒），并增「种族 ↔ 物种映射表」与 LORE §3 互引；均不入 201 正式清单 | 20 章 owner |
| O-LORE-05 | Q-ART-03 首版 6 神话 + 4 神使的具体 6+4 名单（§4.4 已给建议） | 赤龙/海怪/鹏/独眼巨人/凤凰/树精 + 太阳/雷/森林之母/瘟疫使者 | 主进程 / 25 章 |
| O-LORE-06 | `faith_cost` 与 `charges` 默认开关（`power_cost_mode`） | 默认 `free` | 主进程 / 21 章 |

---

## 附录 A：证据锚点索引（本文件引用）

| # | 锚点 | 用于本文 | 说明 |
|---:|---|---|---|
| 1 | `synthesis/CONFLICT_ADJUDICATION.md:8,22,45,52,59-65` | §0.2、§1.4、§5.1 | A-01/A-03、DR-05、C-01、D-01/D-02/D-05/D-07 |
| 2 | `synthesis/volumes/04-macro-civilization-economy-ecology-narrative.md:45,143-208,261-320,388-441,553,956-1095` | §0.2、§3、§4.3、§5.3–5.4、§6 | 年/季/日口径、Realm/Settlement/Religion/Culture、命名两步法、编年史与 sifting |
| 3 | `synthesis/blueprint/research-humans-labor-civ-economy.md:63-80,571,575-717,793-819` | §2、§3、§4.5、§5.3 | 周期注册表、文化/宗教/语言/命名、编年史、D-08-11 |
| 4 | `synthesis/blueprint/research-weather-disaster-powers.md:149-160,428-440,776-903,1046-1200` | §1.3、§4、§7 | 13 天气、HazardKind、PowerOp、41 项神力、神祇/信仰 Schema、Favor、末日 |
| 5 | `synthesis/blueprint/research-worldgen-climate-gridphysics.md:405-420,841-874` | §1.2 | 26 条群系规则、气候/生态参数 |
| 6 | `synthesis/volumes/02-world-grid-physics-climate.md:500-540` | §1.2 | D-07 群系显式 priority 口径、26 条规则集、退化链 |
| 7 | `synthesis/blueprint/research-content-creature-rules.md:24-90,832-1045` | §1.3、§3、§4.4 | 六轴、LOD、148 候选（K 类 11 智慧种族、H/I 类神话与神使） |
| 8 | `synthesis/blueprint/ART_CONTENT_PIPELINE_PLAN.md:71-88,223-280,332,389-403,532-544` | §1.2、§2.4、§3、§4.4、§7 | 五轴复用、Mythic 规格、581 帧、41 项神力图标、ART-T06/T18 |
| 9 | `synthesis/TERMINOLOGY_GLOSSARY.md` T02/T25/T102/T103/T113/T116/T134/T139/T147/T155 | 全文 | 统一用词 |
| 10 | `reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names_SUMMARY.md` 发现 4–9 | §5.1、§6 | 命名两步法、盐值重抽/编号、宗教类型与异端 |
| 11 | `从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:135-150`；`04-气候与生态.md:533` | §2.1、§1.2 | `tech.ron` 结构、`degrade_to` 链 |
| 12 | `synthesis/blueprint/research-humans-labor-civ-economy.md:585`（聚落间距 ≥24 格） | §1.4、§2.6 | `colony_score` 门槛 |

## 附录 B：修订与待办

- v1.0（2026-12-17）：首版；建立默认世界「初火界」总纲、26 群系内容表、超凡四层模型、7 时代、12 种族、12 信仰、14 神祇、24 神话生物条目、5 末日、历法口径、27 编年史模板、12 故事模式、12 命名套件、41 项神力叙事表、Schema 与 RON 样例。
- 待办：① **已关闭（R2 `fix-r2-d`）**：20 §6.5 已登记 `dragonkin`/`colossus` 扩展 id 与「种族 ↔ 物种映射表」（LORE 12 种族 ↔ 20 K 类 12 物种 + `human` 文化 + 扩展）；② 25 章确认首版 6+4 神话名单与图标分配；③ 22 章确认 `ChronicleEntry` 新增 4 字段（`calendar/faith/deity/era`）与 `DoomOmen` 事件 kind；④ 主进程裁决 O-LORE-01/O-LORE-02 后同步 `calendar.ron` 与 UI 规范；⑤ 内容生产阶段按 §8.4 最小改动路径扩写各 `*.ron` 正式表（目标：12 种族 × 3 变体、14 神祇 × 祝福/诅咒池全量、≥ 40 故事模式）。




