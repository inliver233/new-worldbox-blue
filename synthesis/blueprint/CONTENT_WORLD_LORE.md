# 《新世界盒》内容世界观设计文档（CONTENT_WORLD_LORE）——默认世界设定 / 文明 / 宗教 / 历法 / 命名 / 编年史模板

> **版本**：v1.0（2026-12-17）。**用途**：蓝图第 21 章（天气灾害与神话神力）、第 22 章（宏观历史与涌现叙事）、第 20 章（内容数据大全）与第 25 章（美术管线）的内容侧种子；内容生产（种族/宗教/神祇/命名/编年史文本/神力图标）直接取用本文件与 `synthesis/blueprint/data/lore.sample.ron`。
> **上游口径（只读）**：`synthesis/CONFLICT_ADJUDICATION.md`（A-01…A-03、C-01…C-04、D-01…D-10，尤其 D-05 经济 / D-07 生态 / D-02 确定性 / DR-05 常量）；`synthesis/TERMINOLOGY_GLOSSARY.md`（统一用词 T01–T158）；`synthesis/blueprint/SHARED_CONTEXT.md`；`research-humans-labor-civ-economy.md`（§4.5 文化/宗教/语言/命名、§4.8 编年史）；`research-weather-disaster-powers.md`（§4 神力、§5 神话）；`research-content-creature-rules.md`（§1 六轴、§6.3 候选清单 K 类）；`research-worldgen-climate-gridphysics.md`（§3.5 群系、§5.2–5.3 参数）；`volumes/02`、`volumes/04`；`ART_CONTENT_PIPELINE_PLAN.md`（五轴复用、Mythic 规格）；`reports/25-fantasy-map-generator/DEEP_DIVE_politics_culture_names*.md`（命名两步法）。
> **证据与标注**：凡引用上游事实均带 `[依据: 路径:行号]` 或 `[裁决: XX]`；本文件**新设计**的专名、数值、文本模板一律标 `[设计初值]`（可调参数，落地前须过内容 lint 与平衡表）；推断标 `[推断]`。禁止把 `[设计初值]` 写成实测。
> **三条硬原则**：① **不引入魔法黑箱**——一切超凡现象都经既有规则通道（`PowerOp` / `Modifier` / 神话生物状态机 / `Relic`）发生并可解释、可回放；② **不改已裁决常量与字段**——不新增每格字节、不新增与 400/100/40 tick 冲突的调度周期、不引入浮点裁决；③ **每条设定必须可落地**——每条种族/宗教/神祇/节日/传说/故事模式都给出数据 id、规则落点、事件/Fact 键、美术复用轴与本地化文本键，不留纯散文。

---

## 0. 总则：文档定位、口径与使用方式

### 0.1 一句话结论

默认世界「**初火界**」是一个**没有法力条、没有黑箱魔法**的沙盒：超凡只以「**神祇（Deity）— 信仰（Faith）— 神恩（Favor）— 神力（PowerOp）**」四件事存在；文明由 12 个可玩/可出现的智慧种族（文化原型）× 7 个时代 × 26 个群系 × 11 个信仰 × 14 位神祇驱动；历史由 `EventRecord → ChronicleEntry → StoryThread` 三层数据沉淀，命名由 `Meaning → NameBase` 两步纯函数生成。所有内容写入 `wb_data` 的 RON 原型库（`lore.ron / races.ron / faiths.ron / deities.ron / eras.ron / calendar.ron / name_bases.ron / story_patterns.ron / chronicles.ron / dooms.ron / origin_myths.ron`），启动期 `validate()` 校验，模拟代码中不得出现 `if faith == "…"` 式分支。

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
- **与他族关系**：矮人 +1（铁器贸易）、精灵 +1（林缘共处）、逐水民 0（边贸）、沙商民 0、海民 0、半人马 0、兽人 −1、哥布林 −1、巨民 −1、龙裔 −1、蜥蜴人 −1。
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
- **与他族关系**：鼠民 +1（衍生）、兽人 0、沉眠者秘教 0；对其余 −1（被歧视/互掠）。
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

### 3.12 `dragonkin` 龙裔（半神后裔；`species.ron` 扩展 id `dragonkin`）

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

<!-- LORE-PART-3 -->

