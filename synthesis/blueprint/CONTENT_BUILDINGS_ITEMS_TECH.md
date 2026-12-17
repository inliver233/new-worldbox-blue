# 《新世界盒》内容数据设计：建筑 / 物品 / 配方 / 科技 / 职业（CONTENT_BUILDINGS_ITEMS_TECH）

> **版本**：v1.0（2026-12-17）。**用途**：蓝图第 07 章（劳动建造与物流）、第 08 章（文明经济与政权）、第 13 章（数据驱动/性能预算）、第 20 章（内容数据大全）的内容侧种子与内容生产直接取用；配套结构化样例 `synthesis/blueprint/data/items_buildings_tech.sample.ron`。
> **上游口径（只读）**：`synthesis/CONFLICT_ADJUDICATION.md`（A-01…A-03、C-01…C-04、D-01…D-10、I-01 B、I-03 B）；`synthesis/blueprint/SHARED_CONTEXT.md`；`synthesis/TERMINOLOGY_GLOSSARY.md`；`research-humans-labor-civ-economy.md`（§3 劳动/建造/配方、§4.7 市场、§8.1 参数）；`research-content-creature-rules.md`（§2 Schema 风格、§6 内容管线）；`research-weather-disaster-powers.md`（§4 神力、§5 信仰）；`CONTENT_WORLD_LORE.md`（7 时代、12 种族、11 信仰、命名）；`themes/09-economy-trade-production.md`（P9/P10）；`themes/15-combat-health-items-building.md`（P6/P7/参数表）；草案 `07-劳动建造与物流.md`（§5.6–§6.3、§10）、`08-文明经济与政权.md`（§3 科技 DAG）。
> **标注约定**：引用上游事实带 `[依据: 路径:行号]` 或 `[裁决: XX]`；本文件新设计的 id、数值、配方一律标 `[设计初值]`（可调参数，落地前须过内容 lint 与平衡表）；推断标 `[推断]`。**禁止把 `[设计初值]` 写成实测。**
> **四条硬原则**：① 不新增每格字段、不新增与 400/100/40 tick 冲突的调度周期、不引入浮点裁决；② 16 商品 `Good` 集合（`Grain, Flour, Bread, Meat, Fish, Hide, Wood, Plank, Stone, Ore, Ingot, Tool, Weapon, Cloth, Coin, Luxury`）是市场与特产的唯一集合，本文件所有可交易物品都必须映射到其中之一或显式标 `ext`（扩展商品，仅 T1 以后可选启用）；③ 内容即数据：模拟代码不得出现按具体 id 分支的写法，一切差异由 RON 字段、标签、权重驱动；④ 每条内容给出「Rule / Data / Event / Art / Text」五元组（§0.4），不留纯散文。

---

## 0. 总则

### 0.1 一句话结论

《新世界盒》的内容底座是 **5 张相互外键约束的 RON 原型表**——`items.ron`（物品，双轨：Bulk 资源账本 + Entity 实体物品）、`buildings.ron`（建筑/蓝图）、`recipes.ron`（配方）、`tech.ron` + `eras.ron`（科技 DAG 与 7 时代）、`jobs.ron`（职业/工作模板）——它们共同挂接在已裁决的 `Job` 状态机（C-01）、`Market/GoodMap`（D-05）、`BlueprintDef` 三档建造（07 §5.7）与 `CreatureDef.drops`（20 章）之上；首批交付 **271 物品（含 27 战利品）、105 建筑、87 配方、55 项科技、52 个职业**，全部可由 `wb_data::validate()` 静态校验、由确定性整数公式驱动。

### 0.2 与已裁决口径的一致性清单（本文不得越过）

| # | 议题 | 已裁决 / 权威口径 | 本文落实方式 | 锚点 |
|---|---|---|---|---|
| 1 | 时间常量 | `1 格 = 4 m`、`10 tick/s = 1×`、`400 tick = 1 年`、`DAY_TICKS = 240` | 工时 `work_ticks`、腐坏 `spoil_ticks`、维护周期、科技结算全部用 tick 整数；不新增日/月调度 | `CONFLICT_ADJUDICATION.md:45`（DR-05） |
| 2 | 周期注册表 | 40（经济/价格/补货）、100（季）、120（政治）、400（年/科技结算/时代检查）、4000（十年） | 配方维护、腐败结算挂 40 tick；农耕/季节条件挂 100 tick；时代进入条件挂 400 tick | `CONTENT_WORLD_LORE.md:20` |
| 3 | 每格热层 | 16 B `TerrainBase`，`state` 为火/冰唯一权威 | 物品/建筑/科技不新增任何每格字段；建筑占地用 `BlueprintDef.footprint` 与占格预留 | `CONFLICT_ADJUDICATION.md:59`（D-01） |
| 4 | 群系 | 26 条（16 陆地 + 10 水体/冰），`rocky-wasteland` 为陆地兜底 | 物品 `source`、建筑 `biome_req`、种植 `conditions.biome` 只允许引用 26 个群系 id | `CONFLICT_ADJUDICATION.md:65`（D-07）；`CONTENT_WORLD_LORE.md:95-133` |
| 5 | 生态 | 三层生态；默认不跑 Auto-Evo；随机 `hash(worldSeed, 用途, 代, 区域, 物种)` | 狩猎/屠宰产出引用 `CreatureDef.drops`；稀有掉落与战利品 1:1 映射 | `CONFLICT_ADJUDICATION.md:65`（D-07） |
| 6 | 经济 | T0 库存池 + 配方 + 最低库存派单 → T1 `Market`（16 商品 `GoodMap`，Q12 定点）→ T2 `Coin`/商队 → T3 税—国库—稳定度 | 物品 `good: Option<Good>` 映射 16 商品；价格 Q12（4096 = 1.00 粮）；扩展商品标 `ext` | `CONFLICT_ADJUDICATION.md:63`（D-05）；`themes/09-…md:289-325` |
| 7 | 确定性 | L1 同构建同平台同种子逐字节一致；`f32` 不进裁决；随机走 `stream(seed, sys, …)` | 所有数值整数/Q12/Q16；副产物概率用千分比 + 派生流 `Sys::CRAFT`；无浮点公式 | `CONFLICT_ADJUDICATION.md:60`（D-02） |
| 8 | 个体 AI | 可见个体 = 效用/权重 + 纯数据 `Job`（阶段枚举）+ 按 `JobKind` 分桶 driver；HTN 仅关键个体 | 职业 = `JobDef` 数据模板；`JobKind` 粗粒度 24 桶；细分工种由 `skill` 区分 | `CONFLICT_ADJUDICATION.md:52`（C-01） |
| 9 | 超凡通道 | 神力 = `CommandKind::Power(PowerOp)`；无第二套法术系统 | 神器/图腾/圣典只给 `Modifier`、`Favor`、`PowerOp` 参数与解锁引用，不造法术 | `CONTENT_WORLD_LORE.md:160-166` |
| 10 | 物品双轨 | `ItemTrack::{Bulk, Entity}`：资源账本 vs 实体物品；容器 ≤2 层 | 每件物品必填 `track`；Entity 物品单件一 `ItemId`，带 `quality/durability` | 草案 `07-…md:167-176`；专题 15 §P6 |
| 11 | 三档建造 | B0 抽象建造 / B1 简化工地 / B2 四阶段工地；档位由逻辑状态决定不由相机决定 | 所有建筑共用 `BlueprintDef`，表内给四阶段造价与 `work_ticks`，三档共用 | 草案 `07-…md:649-658`；C-03 |
| 12 | 科技/时代 | 政权级 `Realm.era`；科技 DAG + Kahn 无环校验；E0–E6（E5/E6 可选） | 7 时代（5 固定 + 2 可选）共 55 项科技；时代只是 DAG 的里程碑门槛 | `CONTENT_WORLD_LORE.md:206-233` |
| 13 | 命名/本地化 | 稳定 snake_case id；中文为源语言；`Meaning → NameBase` 两步法 | 物品/建筑/科技/职业 id 全局唯一；`loc.<类>.<id>.name/.desc`；科技名可按文化前后缀变体 | `CONTENT_WORLD_LORE.md:807-870` |
| 14 | 脚本边界 | I-01 B（数据 DSL + Mod overlay）；I-03 B 分阶段（RON + 校验 + overlay） | 不依赖脚本；新增条目只改 RON 数据 + `validate()` | `CONFLICT_ADJUDICATION.md:72,80` |

### 0.3 单位、定点与换算（内容侧速查）

| 量 | 单位 / 取值 | 说明 |
|---|---|---|
| 价格 | `price_q12: u32`，`4096 = 1.00 粮`（1 单位 `Grain` 的 T0 基准价） | 粮本位起步；T2 后 `Coin` 面值 1.00 粮，可直接以粮计价；显示层再换算 |
| 重量 / 载重 | `weight_cw: u16`，单位「分载」（centi-weight），100 分载 = 1 标准人份载重 | 成人空手载重上限 255 分载（沿用 07 草案「人手 255」）；`Cart` 提升到 1024 |
| 工时 | `work_ticks: u32`，单位 tick（10 tick = 1 秒） | 配方 `work_ticks` 为单次产出所需「1 名合格工人 × tick」；施工 `work_ticks` 为总工步，按在场工人并行扣减 |
| 腐坏 | `spoil_ticks: Option<u32>` | 自产出/收获时刻起计，按 40 tick 周期结算；冰窖 ×2、盐渍/烟熏 ×3、干燥气候 ×1.5（全部整数乘除） |
| 速率 / 概率 | 千分比 `permille: u16`（0–1000） | 副产物概率、效率乘子、科技 `work_mult` 均为千分比整数 |
| 营养 | 1 营养单位 ≈ 成人每日所需 1/6（成人 5–6 单位/年） | 沿用 `research-humans-…md:1097`「口粮成人 5–6 单位/年」；1 年 = 400 tick，即 1 营养单位 ≈ 70 tick 饱腹 |
| 品质 | `quality: u8`（0–10） | 由工匠技能与材料决定；`Entity` 物品携带，影响售价（`×(1000+quality×40)/1000`）与装备属性 |

### 0.4 内容落点五元组与命名规范

每条新增内容（物品/建筑/配方/科技/职业）必须同时给出五件事，缺一不得入库（与 `CONTENT_WORLD_LORE.md:35-41` 同构）：

1. **Rule（规则）**：引用或参数化的现有字段（`ItemDef` / `BuildingDef` / `RecipeDef` / `TechDef` / `JobDef`），不新造模拟分支；
2. **Data（数据 id）**：全局唯一 snake_case id + 所属原型文件 + 外键（引用的 `Good` / `BiomeId` / `TechId` / `JobId` / `CreatureId`）；
3. **Event（事件/Fact）**：触发写入的 `Fact` / `ChronicleEntry` kind 与 `text_key + args`（例：`Fact::BuildingDone{kind}`、`Fact::TechLearned{tech}`、`Fact::FirstBronzePour`）；
4. **Art（美术）**：五轴取值或图标 id（`icon_item_<id>` / `icon_bld_<id>`，32×32 或 28×28，见 25 章）；
5. **Text（本地化）**：`loc.item.<id>.name/.desc`、`loc.bld.<id>.name/.desc`、`loc.tech.<id>.name/.desc`、`loc.job.<id>.name`。

**命名规范（硬约束）**：

- id：`[a-z][a-z0-9_]*`，≤32 字符；物品用「材料_形态」或「材质_品类」（`iron_sword`, `plank`, `hearth_shrine`）；建筑用「功能」或「种族_功能」（`granary`, `tree_dwelling`）；配方用「动词_产物」（`smelt_iron`, `bake_bread`）；科技用「领域_对象」（`bronze_tools`, `code_of_law`）；职业用「工种」（`blacksmith`, `tax_collector`）。
- 同一概念只允许一个 id；别名（如 lore 中的 `totem_pole` 与 `totem`）视为不同建筑，禁止重复语义。
- 数值：价格/重量/工时/概率全部整数；禁止在 RON 写浮点（编辑器导出浮点由导入器 ×4096 取整）。
- 文本：中文源语言；名称 ≤8 个汉字，描述 ≤40 个汉字；不得出现现实品牌/人名。

### 0.5 读者最短路径

- **07 章作者**：§0.2 → §2.2（三档建造）→ §2.1（`BuildingDef`）→ §3.1（`RecipeDef`/效率）→ §6.1（RON 样例）→ §7.5（与生态/灾害交叉）。
- **08 章作者**：§0.3 → §4（时代/科技）→ §6.3（价格表与 T1 参数）→ §5.4（职业产出）→ §1.2（Good 映射）。
- **13 章作者**：§0.3 → §3.1（进度公式整数化）→ §5.4（产出速率）→ §6.4（平衡约束）。
- **20 章作者**：§1（物品目录）→ §1.4（战利品 ↔ 生物 `drops`）→ §7.5（交叉引用表）→ 样例 `items_buildings_tech.sample.ron`。
- **内容生产/Mod**：§7.3（命名）→ §7.6（新增条目最小改动路径）→ §7.1–7.4（统计与 lint）。

---

## 1. 物品目录（≥80 种；本版 271）

### 1.1 分类与字段（`ItemDef`）

**22 个类目（`ItemCat`，闭集）**：`Raw`（原材料）、`Food`（食物）、`Drink`（饮料）、`Tool`（工具）、`Weapon`（武器）、`Armor`（护甲）、`Clothing`（服饰）、`Herb`（药材）、`Alchemy`（炼金）、`Mineral`（矿物）、`Wood`（木材）、`Stone`（石料）、`Textile`（织物）、`Luxury`（奢侈品，含战利品）、`Artifact`（神器）、`Fuel`（燃料）、`Currency`（货币）、`Seed`（种子）、`Totem`（图腾）、`Book`（书籍）、`Magic`（魔法素材）、`Misc`（杂项，预留）。

| 字段 | 类型 | 必填 | 语义 / 取值 | 校验 |
|---|---|---|---|---|
| `id` | `ItemId` | 是 | 全局唯一稳定字符串 | 唯一、snake_case |
| `name_zh` | `String` | 是 | 中文名（源语言） | ≤8 字 |
| `cat` | `ItemCat` | 是 | 22 类目之一 | 枚举合法 |
| `rarity` | `Rarity` | 是 | `Common / Uncommon / Rare / Epic / Legendary / Mythic` | 与生物稀有度同集 |
| `source` | `[Source]` | 是 | `Gather / Farm / Hunt / Fish / Log / Mine / Quarry / Drop / Craft / Trade / God / Ruin` 子集 | 至少 1 项；`Craft` 必须存在对应配方 |
| `price_q12` | `u32` | 是 | T0 基准价（4096 = 1.00 粮）；不可交易物写 0 | 0 或 ∈ [205, 2_000_000] |
| `weight_cw` | `u16` | 是 | 分载（100 = 1 人份载重） | 0..=600 |
| `stack` | `u16` | 是 | 最大堆叠（Bulk 账本上限；Entity 固定 1） | ≥1；Bulk 200..=1000 |
| `spoil_ticks` | `Option<u32>` | 否 | 腐坏 tick；`None` = 不腐坏 | 若 `cat ∈ {Food, Drink, Herb}` 且为生鲜则必填 |
| `track` | `ItemTrack` | 是 | `Bulk`（资源账本）/ `Entity`（实体物品） | 工具/武器/护甲/服饰/神器/书籍/图腾/货币类金币必须 `Entity` |
| `good` | `Option<Good>` | 否 | 映射到 16 商品集合；`None` 为扩展商品（标 `ext`） | 引用合法 `Good` |
| `tags` | `[Tag]` | 是 | 用途/交互主索引：`fuel, textile_raw, preservative, ammo, travel_food, luxury_raw, trophy, flammable, magic, cord, fodder, seed` 等 | 每个 tag 在 `tags.ron` 登记 |
| `use` | `ItemUse` | 否 | 携带/使用效果（见 §1.5）：`Food{nutrition, morale}` / `Weapon{…}` / `Armor{…}` / `Tool{…}` / `Medicine{…}` / `Fuel{…}` / `Seed{…}` / `Totem{…}` / `Book{…}` / `Magic{…}` / `Currency{…}` | 按 `cat` 匹配对应变体 |
| `loc` | `LocPrefix` | 否 | 默认 `item.<id>` | 本地化键存在（zh） |

> 字段表与 RON 样例见 §6.1；样例文件 `data/items_buildings_tech.sample.ron` 含 16 条 `ItemDef`。

### 1.2 物品双轨与 16 商品 `Good` 映射

- **`Bulk` 资源账本轨**：粮、木、石、矿、布、药材、锭、木板等大宗物资进聚落 `Stock`（`GoodMap<i32>` + 扩展 `BTreeMap<ItemId, i32>`），可合并、可预留额度、按 40 tick 周期结算腐败与磨损；**不生成逐件实体**（专题 15 §P6；草案 07 §1.8）。
- **`Entity` 实体物品轨**：工具、武器、护甲、服饰、药瓶、神器、书籍、图腾、宝石、战利品等单件物品，`Item{id, def, quality, durability, loc, container, reserved_by}`，一物一 `ItemId`、单调不复用；容器嵌套 ≤2 层。
- **兑换规则**：宏观资源「实体化」只能由配方/工单显式创建（如 `plank×1 + flint×1 + sinew×1 → arrow×12`：先 `transfer` 材料到 `Location::Consumed`，再在设施格生成实体批次）；实体拆解回资源同理；禁止隐式兑换。
- **16 商品映射**（D-05）：`Grain←grain`、`Flour←flour`、`Bread←bread`、`Meat←raw_meat/cooked_meat/pemmican`、`Fish←fish/dried_fish`、`Hide←raw_hide/fur`、`Wood←log`、`Plank←plank`、`Stone←stone`、`Ore←ore_copper/ore_tin/ore_iron`、`Ingot←ingot_*`、`Tool←axe/pick/hammer/saw/hoe/sickle/net/spear_tool/plow`、`Weapon←*_sword/iron_spear/bow_*/crossbow/…`、`Cloth←cloth/linen/wool_cloth`、`Coin←coin`、`Luxury←spice/glass/porcelain/jewelry_*/wine/pelt_white/…`。其余物品为 `ext` 扩展商品（不进 `GoodMap`，只走库存与实体轨，T1 市场可选启用扩展槽）。

### 1.3 物品总表（按类目）

> 列说明：**基价** = T0 基准价（单位「粮」，1.00 = 4096 Q12）；**重** = 分载；**堆叠** = 最大堆叠；**腐坏** = tick（`—` 不腐）；**轨** = B/E（Bulk/Entity）。同 id 的完整数值以 `items.ron` 为准，本表为单一事实源。

#### 1.3.1 原材料 `Raw`（20）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `straw` | 秸秆 | Raw | common | Farm | 0.10 | 5 | 500 | 1200 | B | 饲料/低质燃料/编绳；tags: fodder, fuel_low |
| `raw_hide` | 生皮 | Raw | common | Hunt | 0.60 | 15 | 100 | 600 | B | 鞣皮原料；good: Hide |
| `wool` | 羊毛 | Raw | common | Farm | 0.50 | 5 | 200 | — | B | 纺线/毛毡；tags: textile_raw |
| `flax` | 亚麻 | Raw | common | Farm | 0.40 | 4 | 200 | 1600 | B | 纺麻布；tags: textile_raw |
| `hemp_fiber` | 麻纤维 | Raw | common | Farm/Gather | 0.30 | 3 | 200 | — | B | 绳/帆/网；tags: textile_raw, cord |
| `bone` | 兽骨 | Raw | common | Hunt/Drop | 0.25 | 6 | 200 | — | B | 骨器/骨胶/肥料；tags: bone |
| `sinew` | 兽筋 | Raw | common | Hunt | 0.35 | 2 | 200 | 800 | B | 弓弦/缝线；tags: cord |
| `clay` | 黏土 | Raw | common | Gather | 0.15 | 20 | 300 | — | B | 陶/砖；tags: clay |
| `sand` | 沙 | Raw | common | Gather | 0.10 | 20 | 300 | — | B | 玻璃/建筑；tags: sand |
| `salt` | 盐 | Raw | uncommon | Gather/Trade | 0.80 | 4 | 200 | — | B | 防腐（×3 腐坏时间）/调味；tags: preservative, seasoning |
| `resin` | 树脂 | Raw | common | Gather | 0.30 | 2 | 200 | — | B | 火把/胶/熏香；tags: resin, flammable |
| `bark` | 树皮 | Raw | common | Gather | 0.15 | 4 | 300 | — | B | 鞣皮/药；tags: tannin |
| `sulfur` | 硫磺 | Raw | uncommon | Gather(volcano) | 0.90 | 5 | 100 | — | B | 火油/药/火药；tags: alchemy, flammable |
| `saltpeter` | 硝石 | Raw | uncommon | Gather(cave/desert) | 1.00 | 5 | 100 | — | B | 火药/防腐；tags: alchemy |
| `ivory` | 象牙 | Raw | rare | Hunt | 6.00 | 10 | 20 | — | E | 奢侈品原料/雕刻；tags: luxury_raw |
| `paper` | 纸 | Raw | uncommon | Craft | 1.20 | 1 | 200 | 4000 | B | 书籍/卷轴/舆图；tags: paper |
| `ink` | 墨 | Raw | uncommon | Craft | 1.50 | 1 | 100 | — | B | 书写/印刷；tags: ink |
| `dye` | 染料 | Raw | uncommon | Craft | 1.60 | 1 | 100 | — | B | 染布/贵族衣；tags: dye |
| `lime` | 石灰 | Raw | common | Craft | 0.50 | 8 | 200 | — | B | 砌筑/造纸/卫生；tags: binder |
| `wax` | 蜂蜡 | Raw | uncommon | Farm | 0.70 | 2 | 100 | — | B | 蜡烛/封印/防水；tags: wax |

#### 1.3.2 食物 `Food`（18）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `grain` | 谷物 | Food | common | Farm | 1.00 | 2 | 500 | 4800 | B | 主食/种子/酿造；营养 1.0；good: Grain |
| `flour` | 面粉 | Food | common | Craft | 1.50 | 2 | 300 | 1600 | B | 烘焙；营养 1.0；good: Flour |
| `bread` | 面包 | Food | common | Craft | 2.50 | 3 | 200 | 600 | B | 即食；营养 1.6，心情 +1；good: Bread |
| `raw_meat` | 生肉 | Food | common | Hunt/Drop | 0.90 | 5 | 100 | 200 | B | 需烹饪；营养 0.9（生食 10% 致病）；good: Meat |
| `cooked_meat` | 烤肉 | Food | common | Craft | 1.80 | 4 | 100 | 300 | B | 营养 1.8，心情 +2 |
| `fish` | 鱼 | Food | common | Fish | 0.70 | 4 | 100 | 160 | B | 营养 1.0；good: Fish |
| `dried_fish` | 鱼干 | Food | common | Craft | 1.40 | 3 | 200 | 2400 | B | 营养 1.2；tags: travel_food |
| `berries` | 浆果 | Food | common | Gather | 0.35 | 2 | 100 | 200 | B | 营养 0.5，心情 +1 |
| `mushroom` | 蘑菇 | Food | common | Gather | 0.40 | 1 | 100 | 240 | B | 营养 0.6；未辨识 10% 轻微中毒 |
| `root_veg` | 根茎 | Food | common | Gather/Farm | 0.45 | 3 | 150 | 900 | B | 营养 0.8 |
| `fruit` | 水果 | Food | common | Gather/Farm | 0.60 | 2 | 100 | 240 | B | 营养 0.7，心情 +2；可酿酒 |
| `egg` | 蛋 | Food | common | Farm | 0.50 | 1 | 100 | 400 | B | 营养 0.6 |
| `milk` | 奶 | Food | common | Farm | 0.55 | 3 | 50 | 60 | B | 营养 0.7；需即饮或制酪 |
| `cheese` | 奶酪 | Food | common | Craft | 1.80 | 3 | 100 | 1600 | B | 营养 1.4，心情 +2 |
| `honey` | 蜂蜜 | Food | uncommon | Farm/Gather | 1.60 | 2 | 100 | — | B | 营养 1.0，心情 +3；药引/蜜酒 |
| `stew` | 炖菜 | Food | common | Craft | 2.40 | 4 | 50 | 240 | B | 营养 2.2，心情 +4 |
| `pemmican` | 肉干粮 | Food | uncommon | Craft | 2.60 | 2 | 200 | 3200 | B | 营养 1.8；tags: travel_food（行军/远航口粮） |
| `cake` | 糕点 | Food | uncommon | Craft | 3.20 | 2 | 50 | 400 | B | 营养 1.4，心情 +6；节庆/贵族 |

#### 1.3.3 饮料 `Drink`（8）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `fresh_water` | 清水 | Drink | common | Gather | 0.10 | 2 | 200 | 80 | B | 解渴 1.0；水源格/水窖/水囊补给 |
| `ale` | 麦酒 | Drink | common | Craft | 1.20 | 3 | 100 | 1200 | B | 解渴 0.8，心情 +3；微醉（命中 −5%，200 tick） |
| `beer` | 啤酒 | Drink | common | Craft | 1.80 | 3 | 100 | 1600 | B | 心情 +4；节庆需求 |
| `wine` | 葡萄酒 | Drink | uncommon | Craft | 4.00 | 3 | 50 | — | B | 心情 +6；祭祀/宴饮；good: Luxury |
| `mead` | 蜂蜜酒 | Drink | uncommon | Craft | 4.50 | 3 | 50 | — | B | 心情 +7；婚礼/节庆 |
| `kumis` | 马奶酒 | Drink | uncommon | Craft | 2.50 | 3 | 50 | 300 | B | 心情 +5；游牧特产（逐水民/半人马） |
| `tea` | 茶 | Drink | uncommon | Craft | 3.00 | 1 | 100 | — | B | 心情 +4；清醒：200 tick 内研究/手工效率 +5% |
| `herbal_tea` | 药茶 | Drink | uncommon | Craft | 3.40 | 1 | 50 | 200 | B | 缓解轻症（fever_slight/cough）；药引 |

#### 1.3.4 工具 `Tool`（20）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `flint_knife` | 燧石刀 | Tool | common | Craft | 0.80 | 4 | 1 | — | E | tool:knife，效率 1.0；屠宰/采集 +10% |
| `stone_axe` | 石斧 | Tool | common | Craft | 1.20 | 12 | 1 | — | E | tool:axe，效率 1.0；伐木工步 12→9 |
| `stone_pick` | 石镐 | Tool | common | Craft | 1.30 | 12 | 1 | — | E | tool:pick，效率 1.0；采矿/采石 |
| `stone_hammer` | 石锤 | Tool | common | Craft | 1.10 | 14 | 1 | — | E | tool:hammer，效率 1.0；建造进度 +1 |
| `axe` | 铁斧 | Tool | uncommon | Craft | 5.00 | 14 | 1 | — | E | tool:axe，效率 1.6；伐木工步 12→6 |
| `pick` | 铁镐 | Tool | uncommon | Craft | 5.20 | 14 | 1 | — | E | tool:pick，效率 1.6；可采硬岩/深层矿 |
| `hammer` | 木匠锤 | Tool | uncommon | Craft | 4.80 | 10 | 1 | — | E | tool:hammer，效率 1.5；建造进度 +1 |
| `saw` | 锯 | Tool | uncommon | Craft | 6.00 | 8 | 1 | — | E | tool:saw，效率 1.5；木料需求 −20% |
| `hoe` | 锄头 | Tool | common | Craft | 1.50 | 8 | 1 | — | E | tool:hoe，效率 1.2；农耕 |
| `sickle` | 镰刀 | Tool | common | Craft | 2.00 | 6 | 1 | — | E | tool:sickle，效率 1.3；收获 +20% |
| `fishing_net` | 渔网 | Tool | common | Craft | 2.20 | 6 | 1 | — | E | tool:net，效率 1.4；捕鱼/渔堰 |
| `spear_tool` | 猎矛 | Tool | common | Craft | 2.00 | 10 | 1 | — | E | tool:spear，效率 1.2；可猎大型猎物 |
| `plow` | 犁 | Tool | uncommon | Craft | 4.00 | 30 | 1 | — | E | tool:plow，效率 1.5；农田产出 +25% |
| `cart` | 手推车 | Tool | uncommon | Craft | 7.00 | 120 | 1 | — | E | 载重 255→1024 分载；移动速度 ×0.8 |
| `torch` | 火把 | Tool | common | Craft | 0.40 | 3 | 20 | 400 | E | 照明；夜间工作效率不降；可点燃 |
| `waterskin` | 水囊 | Tool | common | Craft | 0.90 | 2 | 1 | — | E | 携水 20 单位；远行/沙漠必备 |
| `backpack` | 背篓 | Tool | common | Craft | 1.60 | 5 | 1 | — | E | 载重 +80 分载 |
| `rope` | 绳索 | Tool | common | Craft | 0.50 | 4 | 20 | — | E | 建造/航海/攀爬材料；tags: cord |
| `spyglass` | 望远镜 | Tool | rare | Craft | 14.00 | 4 | 1 | — | E | 侦察视野 +4 格；航海/军事 |
| `lockpick` | 撬锁工具 | Tool | uncommon | Craft | 3.00 | 1 | 5 | — | E | 开锁/潜入（哥布林特色） |

#### 1.3.5 武器 `Weapon`（22）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果（伤害/距离/冷却 tick） |
|---|---|---|---|---|---|---|---|---|---|---|
| `club` | 木棒 | Weapon | common | Craft | 0.70 | 10 | 1 | — | E | 钝击 4，近 1，cd 24；无门槛 |
| `stone_spear` | 石矛 | Weapon | common | Craft | 1.60 | 10 | 1 | — | E | 穿刺 7，近 2，cd 26 |
| `sling` | 投石索 | Weapon | common | Craft | 1.00 | 2 | 1 | — | E | 钝击 4，射程 6，cd 30；无需弹药 |
| `bow_short` | 短弓 | Weapon | common | Craft | 3.50 | 5 | 1 | — | E | 穿刺 6，射程 8，cd 28；需 `arrow` |
| `arrow` | 箭 | Weapon | common | Craft | 0.10 | 1 | 50 | — | E | 弹药：穿刺 6；tags: ammo |
| `javelin` | 标枪 | Weapon | common | Craft | 1.20 | 6 | 5 | — | E | 穿刺 8，射程 5，cd 34；近战 −20% |
| `trident` | 三叉戟 | Weapon | uncommon | Craft | 5.50 | 14 | 1 | — | E | 穿刺 11，近 2；水中伤害 +20%（海民） |
| `bronze_sword` | 青铜剑 | Weapon | uncommon | Craft | 8.00 | 9 | 1 | — | E | 斩击 11，近 1，cd 24 |
| `bronze_axe` | 青铜战斧 | Weapon | uncommon | Craft | 8.50 | 12 | 1 | — | E | 斩击 13，近 1，cd 30 |
| `scimitar` | 弯刀 | Weapon | uncommon | Craft | 9.00 | 8 | 1 | — | E | 斩击 12，近 1，cd 20；沙商/骑兵 |
| `iron_sword` | 铁剑 | Weapon | rare | Craft | 14.00 | 9 | 1 | — | E | 斩击 17，近 1，cd 22 |
| `iron_spear` | 铁矛 | Weapon | rare | Craft | 13.00 | 11 | 1 | — | E | 穿刺 15，近 2，cd 28 |
| `longbow` | 长弓 | Weapon | rare | Craft | 12.00 | 5 | 1 | — | E | 穿刺 14，射程 11，cd 34；需 `arrow` |
| `crossbow` | 弩 | Weapon | rare | Craft | 15.00 | 8 | 1 | — | E | 穿刺 18，射程 9，cd 60；需 `bolt` |
| `bolt` | 弩矢 | Weapon | uncommon | Craft | 0.20 | 1 | 50 | — | E | 弹药：穿刺 18；tags: ammo |
| `war_hammer` | 战锤 | Weapon | rare | Craft | 16.00 | 16 | 1 | — | E | 钝击 20，破甲 +4，近 1，cd 40 |
| `lance` | 骑枪 | Weapon | rare | Craft | 18.00 | 18 | 1 | — | E | 骑乘冲锋 26 穿刺；步战 −30% |
| `halberd` | 长戟 | Weapon | rare | Craft | 17.00 | 16 | 1 | — | E | 斩/刺 19，近 3，cd 38 |
| `fire_lance` | 火枪 | Weapon | epic | Craft | 40.00 | 14 | 1 | — | E | 穿刺 30，射程 10，cd 90；需 `powder_keg` 拆分的火药；蒸汽时代 |
| `cannon` | 火炮 | Weapon | epic | Craft | 90.00 | 150 | 1 | — | E | 攻城 120，射程 14，cd 200；需 2 人操作 |
| `powder_keg` | 火药桶 | Weapon | rare | Craft | 6.00 | 12 | 5 | — | E | 爆破/攻城（结构伤害 80）；tags: flammable, explosive |
| `magic_glaive` | 灵纹长戟 | Weapon | epic | Craft | 120.00 | 15 | 1 | — | E | 斩击 28 + 灵伤 8，近 3，cd 38；需 `aether_forging` |

#### 1.3.6 护甲 `Armor`（13）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果（护甲值：斩/刺/钝 + 特殊） |
|---|---|---|---|---|---|---|---|---|---|---|
| `padded_armor` | 棉甲 | Armor | common | Craft | 2.20 | 14 | 1 | — | E | 斩 2/刺 1/钝 2；保暖 2 |
| `hide_armor` | 皮甲 | Armor | common | Craft | 3.00 | 16 | 1 | — | E | 斩 3/刺 2/钝 1；保暖 3 |
| `leather_cap` | 皮盔 | Armor | common | Craft | 1.20 | 5 | 1 | — | E | 头部：钝 2/斩 1 |
| `wooden_shield` | 木盾 | Armor | common | Craft | 1.80 | 12 | 1 | — | E | 副手：格挡 15%，钝 2 |
| `bone_helm` | 骨盔 | Armor | common | Craft | 2.00 | 6 | 1 | — | E | 头部：钝 2/斩 2；兽人/巨民 |
| `bronze_cuirass` | 青铜胸甲 | Armor | uncommon | Craft | 12.00 | 28 | 1 | — | E | 斩 5/刺 4/钝 3 |
| `round_shield` | 圆盾 | Armor | uncommon | Craft | 6.00 | 14 | 1 | — | E | 副手：格挡 22%，刺 2 |
| `iron_helmet` | 铁盔 | Armor | uncommon | Craft | 6.50 | 9 | 1 | — | E | 头部：斩 4/刺 4/钝 3 |
| `scale_armor` | 鳞甲 | Armor | rare | Craft | 18.00 | 30 | 1 | — | E | 斩 6/刺 5/钝 4 |
| `chainmail` | 锁子甲 | Armor | rare | Craft | 20.00 | 26 | 1 | — | E | 斩 7/刺 5/钝 2 |
| `tower_shield` | 塔盾 | Armor | rare | Craft | 14.00 | 28 | 1 | — | E | 副手：格挡 35%；移速 −15% |
| `plate_armor` | 板甲 | Armor | epic | Craft | 45.00 | 45 | 1 | — | E | 斩 9/刺 8/钝 6；移速 −10% |
| `dragon_scale_mail` | 龙鳞甲 | Armor | legendary | Craft | 260.00 | 30 | 1 | — | E | 斩 10/刺 8/钝 6/火 10；需 `red_dragon_scale` |

#### 1.3.7 服饰 `Clothing`（12）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `linen_tunic` | 麻布衣 | Clothing | common | Craft | 1.00 | 4 | 1 | — | E | 保暖 1；遮体 |
| `wool_cloak` | 毛披风 | Clothing | common | Craft | 1.80 | 5 | 1 | — | E | 保暖 3 |
| `fur_cloak` | 毛皮披风 | Clothing | uncommon | Craft | 4.50 | 8 | 1 | — | E | 保暖 5；寒带/高山 |
| `fur_hat` | 皮帽 | Clothing | common | Craft | 1.20 | 2 | 1 | — | E | 保暖 2 |
| `straw_hat` | 草帽 | Clothing | common | Craft | 0.50 | 1 | 1 | — | E | 防暑 +1；农夫/盛夏 |
| `leather_boots` | 皮靴 | Clothing | common | Craft | 2.00 | 5 | 1 | — | E | 移速 +3%；崎岖地形减 penalty |
| `robe` | 长袍 | Clothing | uncommon | Craft | 3.50 | 5 | 1 | — | E | 保暖 2；学者/祭司身份 |
| `noble_robe` | 贵族袍 | Clothing | rare | Craft | 18.00 | 6 | 1 | — | E | 心情 +2；官员/贵族身份 |
| `silk_robe` | 丝绸袍 | Clothing | epic | Craft | 40.00 | 4 | 1 | — | E | 心情 +3；王室/外交 |
| `snow_garb` | 御寒服 | Clothing | uncommon | Craft | 3.80 | 8 | 1 | — | E | 保暖 6；极地/苔原 |
| `turban` | 缠头 | Clothing | common | Craft | 0.90 | 2 | 1 | — | E | 防暑 +1；沙商民 |
| `ceremonial_mask` | 仪式面具 | Clothing | rare | Craft | 10.00 | 2 | 1 | — | E | 祭祀 favor +1/季；图腾 |

#### 1.3.8 药材 `Herb`（10）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `herb_common` | 寻常草 | Herb | common | Gather | 0.40 | 1 | 100 | 800 | B | 药膏/药剂基料 |
| `herb_blood` | 止血草 | Herb | uncommon | Gather | 0.90 | 1 | 100 | 800 | B | 止血；治疗药膏主料 |
| `herb_fever` | 退热草 | Herb | uncommon | Gather | 0.95 | 1 | 100 | 800 | B | 退热剂主料 |
| `herb_antidote` | 解毒草 | Herb | uncommon | Gather | 1.00 | 1 | 100 | 800 | B | 解毒剂主料 |
| `herb_sleep` | 安眠花 | Herb | uncommon | Gather | 1.10 | 1 | 100 | 400 | B | 安神/麻醉/香水 |
| `herb_poison` | 毒草 | Herb | uncommon | Gather | 1.20 | 1 | 100 | 1200 | B | 毒液/吹箭/涂毒 |
| `herb_mana` | 灵息草 | Herb | rare | Gather | 4.00 | 1 | 50 | 400 | B | 生命灵药/魔法素材 |
| `ginseng` | 老参 | Herb | rare | Gather | 6.00 | 1 | 20 | — | E | 大补；生命灵药主料 |
| `bandage` | 绷带 | Herb | common | Craft | 0.35 | 1 | 50 | — | B | 止血：heal 5/tick × 20 tick |
| `moss_dressing` | 苔藓敷料 | Herb | common | Gather | 0.30 | 1 | 50 | 200 | B | 消炎；感染 −20% |

#### 1.3.9 炼金 `Alchemy`（10）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `healing_salve` | 治疗药膏 | Alchemy | common | Craft | 2.20 | 1 | 20 | 1200 | B | 外敷 heal 8/tick × 30 tick；伤口 |
| `potion_heal` | 治疗药剂 | Alchemy | uncommon | Craft | 6.00 | 1 | 10 | 1600 | E | 饮：回复 40% 生命 |
| `potion_antidote` | 解毒剂 | Alchemy | uncommon | Craft | 5.00 | 1 | 10 | 1600 | E | 解毒/瘟疫早期 |
| `potion_fever` | 退热剂 | Alchemy | uncommon | Craft | 4.50 | 1 | 10 | 1200 | E | 解热病 |
| `potion_stamina` | 体力药剂 | Alchemy | uncommon | Craft | 5.50 | 1 | 10 | 1200 | E | 体力 +50%，持续 200 tick |
| `elixir_life` | 生命灵药 | Alchemy | epic | Craft | 80.00 | 1 | 5 | — | E | 回满生命；延寿一次（寿命 +10%） |
| `poison_vial` | 毒液瓶 | Alchemy | uncommon | Craft | 4.00 | 1 | 10 | — | E | 涂武器：+毒伤 20 tick；暗杀 |
| `fire_flask` | 火油瓶 | Alchemy | uncommon | Craft | 3.50 | 2 | 10 | — | E | 投掷：6 格内点燃；tags: flammable |
| `acid_flask` | 酸液瓶 | Alchemy | rare | Craft | 6.50 | 2 | 10 | — | E | 破甲/腐蚀（护甲 −3）；攻城 |
| `smoke_bomb` | 烟雾弹 | Alchemy | uncommon | Craft | 2.80 | 1 | 10 | — | E | 遮蔽视野 5 格 × 40 tick；撤退 |

#### 1.3.10 矿物 `Mineral`（17）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `flint` | 燧石 | Mineral | common | Gather | 0.25 | 2 | 200 | — | B | 石器/箭镞/火镰 |
| `obsidian` | 黑曜石 | Mineral | uncommon | Gather(volcano) | 1.50 | 4 | 100 | — | B | 利器/祭祀/龙裔 |
| `ore_copper` | 铜矿石 | Mineral | common | Mine | 1.00 | 12 | 100 | — | B | 冶炼铜；good: Ore |
| `ore_tin` | 锡矿石 | Mineral | uncommon | Mine | 1.30 | 12 | 100 | — | B | 冶炼锡；good: Ore |
| `ore_iron` | 铁矿石 | Mineral | common | Mine | 1.40 | 14 | 100 | — | B | 炼铁；good: Ore |
| `ore_gold` | 金矿石 | Mineral | rare | Mine | 6.00 | 10 | 50 | — | B | 金锭/金饰 |
| `ore_silver` | 银矿石 | Mineral | rare | Mine | 4.50 | 10 | 50 | — | B | 银锭/货币/饰品 |
| `coal` | 煤 | Fuel | common | Mine | 0.60 | 10 | 200 | — | B | 燃料 80 tick；冶炼/蒸汽；tags: fuel |
| `gem_rough` | 原石 | Mineral | uncommon | Mine | 1.80 | 1 | 50 | — | B | 切割宝石原料 |
| `gem_ruby` | 红宝石 | Mineral | rare | Mine/Trade | 16.00 | 1 | 10 | — | E | 珠宝/奢侈品 |
| `gem_sapphire` | 蓝宝石 | Mineral | rare | Mine/Trade | 15.00 | 1 | 10 | — | E | 珠宝/奢侈品 |
| `gem_emerald` | 祖母绿 | Mineral | rare | Mine/Trade | 17.00 | 1 | 10 | — | E | 珠宝/奢侈品 |
| `gem_diamond` | 钻石 | Mineral | epic | Mine/Trade | 45.00 | 1 | 5 | — | E | 顶级珠宝/神器材料 |
| `pearl` | 珍珠 | Mineral | rare | Gather(reef) | 7.00 | 1 | 20 | — | E | 珠宝；海民特产；good: Luxury |
| `amber` | 琥珀 | Mineral | uncommon | Gather | 2.60 | 1 | 20 | — | E | 珠宝/药材/贸易品 |
| `crystal` | 水晶 | Mineral | rare | Mine | 8.00 | 2 | 20 | — | B | 灵晶原料/建筑装饰 |
| `meteor_iron` | 陨铁 | Mineral | epic | Drop(meteor) | 30.00 | 6 | 20 | — | B | 星铁武器/神器材料；陨石事件产出 |

#### 1.3.10b 金属锭 `Mineral`（7；`good: Ingot`）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `ingot_copper` | 铜锭 | Mineral | common | Craft | 2.50 | 10 | 100 | — | B | 青铜/铜器/铸币原料；good: Ingot |
| `ingot_tin` | 锡锭 | Mineral | uncommon | Craft | 3.00 | 10 | 100 | — | B | 青铜原料；good: Ingot |
| `ingot_bronze` | 青铜锭 | Mineral | uncommon | Craft | 4.00 | 10 | 100 | — | B | 青铜工具/武器/铸币；good: Ingot |
| `ingot_iron` | 铁锭 | Mineral | uncommon | Craft | 5.00 | 12 | 100 | — | B | 铁器/钢/机械；good: Ingot |
| `ingot_steel` | 钢锭 | Mineral | rare | Craft | 10.00 | 12 | 50 | — | B | 板甲/火器/铁路/工厂；good: Ingot |
| `ingot_silver` | 银锭 | Mineral | rare | Craft | 4.00 | 10 | 50 | — | B | 银饰/货币/祭器；good: Ingot |
| `ingot_gold` | 金锭 | Mineral | rare | Craft | 20.00 | 10 | 50 | — | B | 金饰/金币/神器；good: Ingot |

#### 1.3.11 木材 `Wood`（7）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `log` | 原木 | Wood | common | Log | 0.75 | 40 | 50 | — | B | 木板/梁/燃料；good: Wood |
| `plank` | 木板 | Wood | common | Craft | 0.80 | 20 | 100 | — | B | 建造/家具/箭矢；good: Plank |
| `hardwood` | 硬木 | Wood | uncommon | Log | 1.40 | 35 | 50 | — | B | 弓/工具柄/梁木 |
| `timber_beam` | 梁木 | Wood | uncommon | Craft | 2.20 | 50 | 20 | — | B | 高级建筑/船/桥 |
| `firewood` | 柴薪 | Fuel | common | Craft | 0.20 | 10 | 200 | — | B | 燃料 30 tick；tags: fuel |
| `bamboo` | 竹 | Wood | common | Gather | 0.50 | 8 | 100 | — | B | 轻建材/引水/箭杆/筏 |
| `living_wood` | 活木 | Wood | epic | Gather(elf) | 25.00 | 15 | 5 | — | E | 魔法素材；精灵圣树产物；可修复树屋；tags: magic |

#### 1.3.12 石料 `Stone`（7）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `stone` | 石块 | Stone | common | Quarry | 0.50 | 30 | 100 | — | B | 建造/石墙/石堡；good: Stone |
| `cut_stone` | 方石 | Stone | common | Craft | 1.00 | 28 | 100 | — | B | 高级建筑/城墙/奇观 |
| `brick` | 砖 | Stone | common | Craft | 0.90 | 18 | 200 | — | B | 建筑/城墙/厂房 |
| `marble` | 大理石 | Stone | uncommon | Quarry | 2.20 | 30 | 50 | — | B | 奇观/神庙/雕像 |
| `granite` | 花岗岩 | Stone | uncommon | Quarry | 1.80 | 32 | 50 | — | B | 城墙/石堡/防震（抗震 +15%） |
| `slate` | 板岩 | Stone | common | Quarry | 0.90 | 22 | 100 | — | B | 屋顶/瓦 |
| `glass` | 玻璃 | Stone | uncommon | Craft | 3.00 | 4 | 50 | — | B | 窗/镜/奢侈品；good: Luxury |

#### 1.3.13 织物 `Textile`（9）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `cloth` | 布 | Textile | common | Craft | 1.20 | 2 | 200 | — | B | 衣/绷带/帆/箭囊；good: Cloth |
| `linen` | 亚麻布 | Textile | common | Craft | 1.30 | 2 | 200 | — | B | 衣/袍/床单 |
| `wool_cloth` | 毛料 | Textile | common | Craft | 1.60 | 3 | 150 | — | B | 御寒衣/毡/披风 |
| `leather` | 皮革 | Textile | common | Craft | 1.80 | 4 | 100 | — | B | 甲/靴/书/水囊 |
| `fur` | 毛皮 | Textile | uncommon | Hunt/Craft | 3.20 | 5 | 50 | — | B | 御寒/披风；good: Hide |
| `silk` | 丝绸 | Textile | rare | Craft | 9.00 | 1 | 50 | — | B | 贵族衣/奢侈品/外交礼 |
| `sailcloth` | 帆布 | Textile | uncommon | Craft | 3.40 | 4 | 100 | — | B | 船帆/帐篷/商队篷 |
| `felt` | 毛毡 | Textile | common | Craft | 2.00 | 4 | 100 | — | B | 帐篷/御寒（逐水民/半人马） |
| `seaweed_fiber` | 海藻纤维 | Textile | common | Gather(sea) | 0.45 | 2 | 100 | 400 | B | 海民织布原料 |

#### 1.3.14 奢侈品 `Luxury`（12；战利品另列 §1.4）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `spice` | 香料 | Luxury | uncommon | Trade/Gather | 5.00 | 1 | 50 | 2400 | B | 烹饪心情 +2；good: Luxury；沙商民/雨林/蜥蜴人 |
| `incense` | 熏香 | Luxury | uncommon | Craft | 3.00 | 1 | 50 | — | B | 祭祀 favor +1/季；神庙/圣地 |
| `perfume` | 香水 | Luxury | rare | Craft | 8.00 | 1 | 20 | — | B | 贵族心情 +3；外交礼物 |
| `jewelry_gold` | 金饰 | Luxury | rare | Craft | 22.00 | 1 | 10 | — | E | 身份/彩礼；good: Luxury |
| `jewelry_gem` | 宝石饰 | Luxury | epic | Craft | 60.00 | 1 | 5 | — | E | 王室/神器材料；good: Luxury |
| `porcelain` | 瓷器 | Luxury | uncommon | Craft | 4.00 | 4 | 20 | — | E | 贸易品；good: Luxury |
| `tapestry` | 挂毯 | Luxury | rare | Craft | 14.00 | 6 | 5 | — | E | 宫殿/神庙装饰；good: Luxury |
| `furniture` | 家具 | Luxury | uncommon | Craft | 3.50 | 25 | 10 | — | E | 住房舒适 +1（心情/生育小幅加成）；good: Luxury |
| `ivory_carving` | 牙雕 | Luxury | rare | Craft | 12.00 | 3 | 10 | — | E | 贸易/外交礼物；good: Luxury |
| `coral_carving` | 珊瑚雕 | Luxury | rare | Craft | 9.00 | 3 | 10 | — | E | 海民特产；good: Luxury |
| `dragon_glass` | 火山琉璃 | Luxury | rare | Craft | 15.00 | 2 | 10 | — | E | 龙裔特产；good: Luxury |
| `pelt_white` | 白化毛皮 | Luxury | rare | Drop | 18.00 | 4 | 10 | — | E | 稀有皮毛（白化变体掉落）；good: Luxury |

#### 1.3.15 神器 `Artifact`（11）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果（不参与普通市场） |
|---|---|---|---|---|---|---|---|---|---|---|
| `relic_dragon_shed` | 龙蜕 | Artifact | legendary | Ruin/God | 0 | 20 | 1 | — | E | 龙脉圣教圣物；进入 `mythic_age` 条件之一；持者声望 +20；可建 `roost_tower` |
| `relic_hearth_ember` | 不灭火种 | Artifact | epic | God/Ruin | 0 | 2 | 1 | — | E | 聚落火种不灭；`hearth_shrine` favor +2/季 |
| `relic_tide_pearl` | 潮汐明珠 | Artifact | epic | Ruin(reef) | 0 | 1 | 1 | — | E | 航海不迷航（偏航 −80%）；`moon_tide` favor + |
| `relic_sun_disc` | 曜日轮盘 | Artifact | epic | Ruin | 0 | 3 | 1 | — | E | 驱散亡灵（半径 6 格）；昼间士气 +10% |
| `relic_storm_spear` | 雷矛 | Artifact | legendary | Ruin | 0 | 8 | 1 | — | E | 武器：穿刺 26 + 雷伤 10（30 tick 冷却）；`storm_cult` 圣物 |
| `relic_forest_seed` | 林母之种 | Artifact | epic | Ruin(forest) | 0 | 1 | 1 | — | E | 每日复苏 1 格植被；`grove_shrine` favor + |
| `relic_oath_stone` | 誓约石 | Artifact | rare | Ruin(mountain) | 0 | 40 | 1 | — | E | 所属政权稳定度 +5；背誓者遭雷击（Modifier） |
| `relic_forge_heart` | 炉心 | Artifact | legendary | Ruin(volcano) | 0 | 10 | 1 | — | E | 所属聚落锻炉效率 +25%；`forge_flame` 圣物 |
| `relic_sleep_eye` | 沉眠之眼 | Artifact | legendary | Ruin(deep) | 0 | 2 | 1 | — | E | 灾害预警提前 100 tick；`sleepers_whisper` 圣物 |
| `relic_void_shard` | 虚渊裂隙碎片 | Artifact | mythic | Drop/God | 0 | 2 | 1 | — | E | 诅咒/召唤（`curse` 半径 8）；`void_chaos` 圣物 |
| `relic_moon_tear` | 月泪 | Artifact | epic | Ruin | 0 | 1 | 1 | — | E | 治愈（`heal` 半径 4，120 tick 冷却）；灵能素材 |

#### 1.3.16 燃料 `Fuel`（4；`peat/coal/firewood/charcoal/oil_animal` 另见表）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `charcoal` | 木炭 | Fuel | common | Craft | 0.45 | 6 | 200 | — | B | 燃料 60 tick；冶炼/炼钢/火药；tags: fuel |
| `oil_animal` | 兽脂油 | Fuel | uncommon | Craft | 1.00 | 4 | 100 | 1200 | B | 燃料 80 tick；灯油/药剂/火油；tags: fuel |
| `kindling` | 火绒 | Fuel | common | Craft | 0.10 | 1 | 200 | — | B | 引火：生火成功率 +30%；tags: fuel_low |
| `candle` | 蜡烛 | Fuel | common | Craft | 0.60 | 1 | 50 | — | E | 照明 400 tick；室内心情 +1 |

#### 1.3.17 货币 `Currency`（3）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `coin` | 通用币 | Currency | common | Craft | 1.00 | 0 | 1000 | — | B | 面值 1.00 粮；good: Coin；T2 工资/税/贸易 |
| `coin_gold` | 金币 | Currency | rare | Craft | 20.00 | 0 | 100 | — | B | 面值 20 粮；大额贸易/国库/外交 |
| `tally_stick` | 契木 | Currency | common | Craft | 0.50 | 1 | 50 | — | E | 粮本位记账凭证；无币时代的以物易物媒介 |

#### 1.3.18 种子 `Seed`（8）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果（种植：生长 tick / 产量） |
|---|---|---|---|---|---|---|---|---|---|---|
| `seed_grain` | 谷种 | Seed | common | Farm | 0.30 | 1 | 100 | 1600 | B | 种 `grain`；100 tick，产 8 + 秸秆 4 |
| `seed_flax` | 亚麻籽 | Seed | common | Farm | 0.25 | 1 | 100 | 1600 | B | 种 `flax`；100 tick，产 4 + 回种 1 |
| `seed_vegetable` | 菜种 | Seed | common | Farm | 0.25 | 1 | 100 | 1200 | B | 种 `root_veg`；80 tick，产 6 |
| `seed_herb` | 药草籽 | Seed | uncommon | Farm/Trade | 0.80 | 1 | 50 | 1200 | B | 种 `herb_common`；100 tick，产 3 |
| `seed_grape` | 葡萄苗 | Seed | uncommon | Farm | 1.20 | 2 | 50 | 800 | B | 种葡萄（`fruit`）；300 tick 挂果，产 8 |
| `sapling_oak` | 橡树苗 | Seed | common | Farm | 0.60 | 4 | 20 | 600 | B | 造林；12 年后成材（`log`/`hardwood`） |
| `sapling_pine` | 松树苗 | Seed | common | Farm | 0.50 | 3 | 20 | 600 | B | 寒带造林；8 年后成材 |
| `seed_mushroom` | 菌种 | Seed | uncommon | Gather | 0.70 | 1 | 50 | 400 | B | 蘑菇棚；60 tick，产 4 |

#### 1.3.19 图腾 `Totem`（8）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `totem_hearth` | 灶火图腾 | Totem | common | Craft | 1.50 | 8 | 1 | — | E | 放置：聚落 `fire_known=true`；`hearth_ancestors` favor +1/季 |
| `totem_ancestor` | 祖灵牌 | Totem | common | Craft | 1.80 | 4 | 1 | — | E | 家族/墓地；Folk 信仰；丧葬 favor +1 |
| `totem_wolf` | 狼图腾 | Totem | uncommon | Craft | 3.00 | 8 | 1 | — | E | 猎人/兽人；狩猎产出 +5% |
| `totem_storm` | 雷图腾 | Totem | uncommon | Craft | 3.50 | 9 | 1 | — | E | `storm_cult`；雷雨事件 favor +2 |
| `totem_sun` | 日轮图腾 | Totem | uncommon | Craft | 3.50 | 9 | 1 | — | E | `solar_order`；驱夜（亡灵伤害 −5%） |
| `totem_tide` | 潮汐图腾 | Totem | uncommon | Craft | 3.50 | 9 | 1 | — | E | 海民；渔获 +5%；潮月教 favor +1/季 |
| `charm_fertility` | 丰穰符 | Totem | common | Craft | 2.00 | 1 | 1 | — | E | `grain_mother`；所属农田产出 +5% |
| `ward_evil` | 辟邪符 | Totem | uncommon | Craft | 2.60 | 1 | 1 | — | E | 亡灵伤害 −10%；住宅；`solar_order` 祝福 |

#### 1.3.20 书籍 `Book`（8）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `clay_tablet` | 泥板 | Book | common | Craft | 1.20 | 6 | 20 | — | E | 研究点 +10；易碎（耐久 20） |
| `scroll_basic` | 书卷 | Book | uncommon | Craft | 3.50 | 1 | 20 | — | E | 研究点 +25；学者/书吏 |
| `codex_law` | 法典 | Book | rare | Craft | 16.00 | 4 | 5 | — | E | 解锁法典政策；所属政权稳定度 +3；需 `code_of_law` |
| `book_herbal` | 本草书 | Book | rare | Craft | 10.00 | 3 | 5 | — | E | 草药/医术研究 +15%；药园效率 +10% |
| `book_craft` | 匠作书 | Book | rare | Craft | 10.00 | 3 | 5 | — | E | 锻造/木工研究 +15%；工坊效率 +5% |
| `book_star` | 星象书 | Book | rare | Craft | 12.00 | 3 | 5 | — | E | 历法/航海研究 +15%；航行风险 −10% |
| `book_holy` | 圣典 | Book | rare | Craft | 12.00 | 3 | 5 | — | E | 所属信仰 favor +1/季；传教 +5% |
| `map_region` | 舆图 | Book | uncommon | Craft | 5.00 | 1 | 5 | — | E | 探索/贸易路线成本 −10%；侦察视野 +2 格 |

#### 1.3.21 魔法素材 `Magic`（10）

| id | 中文名 | 类别 | 稀有度 | 来源 | 基价 | 重 | 堆叠 | 腐坏 | 轨 | 用途 tags 与效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `mana_crystal` | 灵晶 | Magic | rare | Mine/Gather | 12.00 | 2 | 20 | — | E | 灵能科技/神器材料；`aether_forging` 输入 |
| `aether_dust` | 灵尘 | Magic | epic | Craft/Gather | 40.00 | 1 | 20 | — | B | 灵锻/附魔；灵纹武器护甲主料 |
| `rune_stone` | 符文石 | Magic | rare | Craft | 9.00 | 5 | 20 | — | E | 铭文/结界/建筑增益（`consecrated_sanctum` 建材） |
| `dragon_blood` | 龙血 | Magic | legendary | Drop | 90.00 | 1 | 5 | 400 | E | 生命灵药/半神血脉；`dragonkin` 仪式 |
| `red_dragon_scale` | 赤龙鳞 | Magic | epic | Drop | 30.00 | 3 | 10 | — | E | 龙鳞甲主料；赤龙掉落 |
| `phoenix_feather` | 凤羽 | Magic | legendary | Drop | 70.00 | 1 | 5 | — | E | 复活/治疗神器材料；凤凰掉落 |
| `unicorn_horn` | 独角 | Magic | epic | Drop | 45.00 | 2 | 5 | — | E | 解毒/净化（`heal` 增强）；独角兽掉落 |
| `spirit_essence` | 精魄 | Magic | rare | Drop | 15.00 | 1 | 20 | — | E | 附魔/亡灵研究；亡灵类掉落 |
| `ember_core` | 余烬核 | Magic | rare | Drop | 10.00 | 2 | 10 | — | E | 火系/锻造增益；火元素掉落 |
| `dragon_heart` | 龙心 | Magic | mythic | Drop | 400.00 | 6 | 1 | 200 | E | 神话材料；生命灵药/神器；赤龙极低概率掉落 |

### 1.4 战利品（`Luxury`，`tags: [trophy]`；与 `creatures.sample.ron` 的 `drops.rare` 1:1）

> 全部 `Entity`、来源 `Drop`、不可堆叠、不腐坏、不进 16 商品（`good: None`）。效果统一：放入聚落「战利品架/宫殿」→ 聚落士气 +（按稀有度 1–5）、所属政权声望 +（5–50）；图鉴解锁对应生物条目；可作为外交礼物。`creature.drops.rare` 中的 `(item_id, prob)` 直接引用下表 id。

| 战利品 id | 中文名 | 对应生物（CreatureId） | 稀有度 | 基价 | 声望 | 备注 |
|---|---|---|---|---|---|---|
| `panda_trophy` | 熊猫战利品 | `panda` | rare | 8.00 | +6 | 温带森林/竹林 |
| `tiger_trophy` | 虎战利品 | `tiger` | rare | 14.00 | +8 | 森林/雨林 |
| `lion_trophy` | 狮战利品 | `lion` | rare | 14.00 | +8 | 稀树草原 |
| `mammoth_trophy` | 猛犸战利品 | `mammoth` | rare | 30.00 | +12 | 苔原；巨民驯养 |
| `whale_trophy` | 鲸战利品 | `whale` | rare | 35.00 | +14 | 深海；海民 |
| `giant_turtle_trophy` | 巨龟战利品 | `giant_turtle` | rare | 20.00 | +10 | 浅海/海滩 |
| `mimic_trophy` | 拟态怪战利品 | `mimic` | rare | 18.00 | +8 | 废墟/宝箱 |
| `moss_golem_trophy` | 苔魔战利品 | `moss_golem` | rare | 22.00 | +10 | 森林/沼泽 |
| `griffin_trophy` | 狮鹫战利品 | `griffin` | epic | 40.00 | +18 | 高山/高原 |
| `treant_trophy` | 树精战利品 | `treant` | epic | 35.00 | +16 | 古林；精灵禁忌（盗伐） |
| `unicorn_trophy` | 独角兽战利品 | `unicorn` | epic | 45.00 | +20 | 草甸；精灵/林母禁忌 |
| `hydra_trophy` | 九头蛇战利品 | `hydra` | epic | 60.00 | +24 | 沼泽 |
| `roc_trophy` | 鹏战利品 | `roc` | epic | 70.00 | +26 | 高山巢 |
| `jiao_trophy` | 蛟战利品 | `jiao` | epic | 70.00 | +26 | 深潭/大河 |
| `vampire_trophy` | 吸血鬼战利品 | `vampire` | epic | 55.00 | +22 | 夜间/废墟 |
| `lich_trophy` | 巫妖战利品 | `lich` | epic | 90.00 | +30 | 古墓/遗迹 |
| `crystal_golem_trophy` | 水晶魔像战利品 | `crystal_golem` | epic | 50.00 | +22 | 山地/洞穴 |
| `sandworm_trophy` | 沙虫战利品 | `sandworm` | epic | 40.00 | +18 | 沙漠/恶地 |
| `kraken_trophy` | 海怪战利品 | `kraken` | legendary | 120.00 | +40 | 深海 |
| `red_dragon_trophy` | 赤龙战利品 | `red_dragon` | legendary | 150.00 | +45 | 火山；龙裔死罪（`taboo_godslay`） |
| `phoenix_trophy` | 凤凰战利品 | `phoenix` | legendary | 140.00 | +42 | 火山/圣地 |
| `bone_dragon_trophy` | 骨龙战利品 | `bone_dragon` | legendary | 110.00 | +38 | 亡灵 |
| `valkyrie_trophy` | 女武神战利品 | `valkyrie` | legendary | 180.00 | +48 | 神话事件 |
| `sea_god_trophy` | 海神战利品 | `sea_god` | mythic | 220.00 | +60 | 神祇化身（`myth_tier 4`） |
| `mountain_spirit_trophy` | 山神战利品 | `mountain_spirit` | mythic | 220.00 | +60 | 神祇化身 |
| `seraph_trophy` | 炽天使战利品 | `seraph` | mythic | 260.00 | +70 | 神使 |
| `demon_lord_trophy` | 魔王战利品 | `demon_lord` | mythic | 300.00 | +80 | 恶魔领主；虚渊教 |

### 1.5 携带效果速查

| 效果类 | 字段（`ItemUse`） | 作用点 | 规则（整数） |
|---|---|---|---|
| 食物 | `Food{nutrition_q8, morale, water_q8}` | 进食（06 需求） | `hunger −= nutrition × 256`；`morale += morale`；生食有 10% 致病（`stream(seed, HEALTH, …) % 100 < 10`） |
| 武器 | `Weapon{type, dmg, reach, range, cooldown, armor_pen, ammo}` | 战斗命中结算（05/15 章） | 单次伤害 = 武器 `dmg` + 力量加成 − 目标对应护甲；`cooldown` 为攻击间隔 tick；`ammo` 每击消耗 1 |
| 护甲 | `Armor{cut, pierce, bash, fire, magic, block_permille, warmth, move_permille}` | 受伤结算/体温/移动 | 按伤害类型减伤；`block_permille` 为格挡概率；`warmth` 进体温；`move_permille` 为移速乘子（1000 = 不变） |
| 工具 | `Tool{kind, efficiency_permille, wear_per_use, work_bonus}` | 工单效率（07 §6.1） | `work_ticks = base × 1000 / (efficiency × tech_mult / 1000)`；每次使用 `durability −= wear_per_use`，归零 `broken` |
| 药材/药剂 | `Medicine{heal_per_tick, ticks, cures, cure_chance_permille}` | 健康/疾病 | 仅对匹配病症/伤口生效；`cures` 引用 `DiseaseId` 列表 |
| 燃料 | `Fuel{burn_ticks, heat}` | 配方消耗/取暖/照明 | 配方输入按 `Fuel` 类或具体 id；1 单位燃料提供 `burn_ticks` |
| 种子 | `Seed{crop, grow_ticks, yield, byproducts, seasons}` | 农田/果园 | 季节匹配才生长；`yield` 为收获量，受 `farming` 技能与 `plow` 修正 |
| 图腾 | `Totem{faith, favor_per_season, aura}` | 信仰/聚落光环 | 需放置于聚落范围或随身；每季结算 1 次 `favor += favor_per_season` |
| 书籍 | `Book{research_points, skill_bonus, tech_hint}` | 研究（08 §3） | 学者在场阅读后一次性加研究点或永久加成（每聚落每书 1 次） |
| 魔法素材 | `Magic{tier, affinity}` | 配方/神器/仪式 | 仅作配方输入或 `PowerOp` 参数；不直接产生效果 |
| 货币 | `Currency{face_q12}` | 市场/工资/税 | `coin` 面值 4096；`coin_gold` 面值 81920；可兑换（`mint` 配方） |

---

## 2. 建筑目录（≥40 种；本版 105）

### 2.1 分类与字段（`BuildingDef` / `BlueprintDef`）

**11 个类目（`BldCat`，闭集）**：`Housing`（居住）、`Storage`（仓储）、`Production`（生产）、`Agriculture`（农业）、`Military`（军事）、`Faith`（信仰）、`Culture`（文化）、`Admin`（行政）、`Transport`（交通）、`Wonder`（奇观）、`Myth`（神话）。

`BuildingDef` 继承 `BlueprintDef`（草案 07 §5.6），字段如下：

| 字段 | 类型 | 必填 | 语义 / 取值 | 校验 |
|---|---|---|---|---|
| `id` | `BuildingId` | 是 | 全局唯一稳定 id；`Faith.shrine` / `Recipe.facility` / `Tech.learn.facility` 引用它 | 唯一、snake_case |
| `name_zh` | `String` | 是 | 中文名 | ≤8 字 |
| `cat` | `BldCat` | 是 | 11 类目之一 | 枚举 |
| `footprint` | `(u8, u8)` | 是 | 占地格数（1..=8） | 旋转后仍在 1..=8 |
| `rotatable` | `bool` | 是 | 是否可旋转（门口/通行边） | — |
| `era` | `EraId` | 是 | 最早可出现时代 E0–E6 | 单调（≤ 解锁科技 `era`） |
| `tech` | `Option<TechId>` | 否 | 解锁科技；`None` 表示 E0 起可建 | 引用存在且 `tech.era ≤ era` |
| `stages` | `[StageDef; 4]` | 是 | 默认四阶段 `Foundation / Frame / Envelope / Roof`；每阶段 `materials / min_workers / progress_per_worker_tick` | 非空；材料为合法 `ItemId` |
| `work_ticks` | `u32` | 是 | 四阶段合计工步（1 名工人 × tick） | 20..=2000 |
| `deps` | `[BuildingId]` | 否 | 建筑依赖（如 `shipyard` 需 `dock`） | 无环（Kahn） |
| `inputs` / `outputs` | `[ItemId]` | 否 | 生产类：可执行配方集合（`recipes.ron` 中 `facility == id`）；非生产类为空 | 生产类至少 1 条配方 |
| `workers` | `u8` | 是 | 同时在场工人上限（0 = 无人设施） | 0..=8 |
| `jobs` | `[JobId]` | 否 | 可在此执行的职业模板 | 引用存在 |
| `maintenance` | `[(ItemId, u16)]` | 否 | 每 40 tick 周期扣料；扣不出则 `durability −` | 材料存在 |
| `durability` | `u32` | 是 | 满耐久（默认 100；城墙/石堡 300+） | >0 |
| `salvage` | `[u16; 4]` | 是 | 拆除残料千分比，默认 `[300,400,500,600]`（按阶段） | ≤1000 |
| `repair_cost` | `[(ItemId, u16)]` | 否 | 每次 `Repair` 满修材料（按缺失耐久折算） | — |
| `upgrade_to` | `Option<BuildingId>` | 否 | 升级路径；完工时替换 `kind` 并保留库存/住户 | 无环 |
| `capacity` | `u16` | 否 | 住房人数（`Housing`）或库存上限（`Storage`） | — |
| `indoor` | `bool` | 是 | 是否封闭成房间（体温/房间温度/腐败） | — |
| `races` | `[RaceId]` | 否 | 种族专属建筑；空 = 全族可建 | 引用 `races.ron` 的 12 原型 |
| `biome_req` | `[BiomeId]` | 否 | 必须邻接/位于的群系（如 `weir` 需水体群系） | 26 群系 id 子集 |
| `effects` | `[BldEffect]` | 否 | 特殊效果：`Light{r}`, `Aura{…}`, `Favor{faith, per_season}`, `Research{permille}`, `TradeBonus{permille}`, `Defense{value}`, `HazardResist{kind, permille}`, `MarketSlot`, `Heal{…}`, `Train{…}`, `SummonCap{…}` 等 | 枚举 |
| `priority_class` | `BuildPriority` | 是 | `Housing > Storage > Workshop > Decoration`（可由议案/玩家覆盖） | 枚举 |
| `loc` | `LocPrefix` | 否 | 默认 `bld.<id>` | 本地化键存在 |

**四阶段材料拆分规则（`StageSplit`，确定性整数）**：`Foundation` 取全部石料类（`stone/cut_stone/brick/marble/granite/slate/方石`）与 50% 木料；`Frame` 取 25% 木料 + 全部铁/铜类；`Envelope` 取剩余 20% 木料 + 玻璃/纸/布类；`Roof` 取剩余 5% 木料 + 板岩/瓦（无则取 1 木）。表内「造价」为四阶段合计；`progress_per_worker_tick` 默认 `2`（`hammer` +1，`saw` 使木料需求 −20%）。

### 2.2 三档建造（B0 / B1 / B2，与草案 07 §5.7 一致）

| 档 | 适用 | 表示 | 流程 | 预算 / 说明 |
|---|---|---|---|---|
| **B0 抽象建造** | 离屏/宏观 LOD（L3/L2 或离屏聚落） | `BuildOrder{kind, cell, rot, start_tick, done_tick}`，不建逐格工地 | 一次性检查造价并**预留** `reserved` → 到 `done_tick` 按 `work_ticks / workers` 结算 → 完工落建筑、写 `Fact::BuildingDone`；取消释放预留 | 每聚落每 40 tick 结算一次（`ECONOMY` 周期）；无逐格搬运工单；展开为 B1/B2 时补建 `BuildSite` 并把预留材料实体化到 `Site` |
| **B1 简化工地** | 聚落常规建造（L1 离屏具名，非玩家重点） | `BuildSite` 单/多格，单进度条 `0..100` | 预留 → `HaulJob` 运料 → `Working` 累计 `work_done`（每工步按 `progress_per_worker_tick`）→ `Acceptance` 完工 | 默认主力档；四阶段表合并为单进度；进 L0 自动升 B2、离屏降 B0 |
| **B2 四阶段工地** | 玩家可见/玩家指令/重点建筑（L0 在场） | `BuildSite` + 四阶段 `StageDef` + 按格 `PartState{Foundation, Wall, Door, Roof}` | 每阶段独立材料、`min_workers`、进度与完成效果；可逐阶段损坏/维修 | 逐 tick 在场工人 `work_done += 1 × skill_factor × tool_factor × morale_factor`（千分比整数）；`L0` 上限受 13 章约束 |

- **升降档**：`B0→B1/B2` 按已结算进度换算 `work_done`，已预留未送达材料实体化到 `Site`；`B2→B1` 合并当前阶段进度；`B1→B0` 记录剩余 `work_ticks` 与 `start_tick` 并释放逐格 `BuildSite`；每次升降写 `BuildLodChanged` 事件并保持总量守恒（草案 07 §5.7）。
- **与玩家指令**：玩家手动建造一律走 B2（可见四阶段）；议案/自动规划远处建筑走 B0/B1。
- **档位判定**：由逻辑状态（06 LOD 档、`OrderOrigin`、关注命令）决定，**不得由渲染相机决定**（C-03）。
- **材料预留替代预付**：`commission` 只加 `reserved`，不动 `amount`；取消只释放额度，已送达材料落地成堆并派 `retrieve`；拆除按阶段残料 `salvage[stage]` 落堆，绝不删除（草案 07 §5.4）。

### 2.3 建筑总表（按类目）

> 列说明：**尺寸** = `宽×高`（格）；**时代/科技** = `E0–E6 / TechId`（`—` 表示无科技门槛）；**造价** = `材料合计; 工时`（材料用物品 id 简写：木=log、板=plank、石=stone、方石=cut_stone、砖=brick、铁=ingot_iron、铜=ingot_bronze、钢=ingot_steel、皮=leather、生皮=raw_hide、帆= sailcloth、绳=rope、毛毡=felt、骨=bone）；**工人·职业** = 上限人数与 `JobId`；**维护** = 每 40 tick 材料；`—` 表示无。未写种族 = 全族可建。

#### 2.3.1 居住 `Housing`（13）

| id | 中文名 | 尺寸 | 时代/科技 | 造价(材料;工时) | 功能/输入→输出 | 工人·职业 | 维护 | 升级→ | 种族 | 特殊效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `campfire` | 火堆 | 1×1 | E0 / `fire_keeping` | 木2+石2; 20 | 聚落核心：`fire_known`、取暖、烤食 | — | — | — | 全族 | 首个触发 `first_fire`；照明半径 6；雨天熄灭需重燃 |
| `tent` | 兽皮帐 | 1×1 | E0 / `hide_working` | 木2+生皮2; 40 | 居住 2 | — | — | `hut` | 全族 | 保暖 +1 |
| `hut` | 茅屋 | 1×1 | E0 / — | 木4+秸秆4; 60 | 居住 3 | — | 木1 | `house_small` | 全族 | 保暖 +2；怕火 |
| `house_small` | 小屋 | 2×2 | E1 / `permanent_housing` | 石4+木14; 120 | 居住 6 | — | 木2 | `house_stone`、`house_large` | 全族 | 沿用草案四阶段样板（石4/木6/木4+石2/木4） |
| `house_stone` | 石屋 | 2×2 | E2 / `masonry` | 石10+方石4+木8; 180 | 居住 8 | — | 石1 | `house_large` | 全族 | 防火（着火概率 −60%）；抗震 +10% |
| `house_large` | 大屋 | 2×2 | E2 / `permanent_housing` | 石8+砖6+木16; 220 | 居住 10（2 户） | — | 木2 | `manor` | 全族 | 舒适 +1；可设家庭工坊 |
| `manor` | 宅邸 | 3×3 | E4 / `feudalism` | 石16+方石10+木14+玻璃2; 420 | 居住 14；领主/贵族住所 | 官员 1 | 石2 | — | 全族 | 舒适 +2；税收 +2%；驻 1 名官员 |
| `longhouse` | 长屋 | 3×2 | E1 / `permanent_housing` | 木18+石4+秸秆8; 200 | 居住 12（2 户）；议事 | — | 木2 | `house_large` | 炉民 | 共同取暖：冬季心情 −减半；户单位；节庆/议事点 |
| `yurt` | 牧帐 | 2×2 | E1 / `herding` | 木4+毛毡6+生皮4; 80 | 居住 5 | — | 毛毡1 | — | 逐水民、半人马 | 可打包迁移（拆卸返还 60%）；适配草原/苔原 |
| `round_tent` | 风帐 | 2×2 | E1 / `herding` | 木4+毛毡4+生皮4; 70 | 居住 4 | — | 毛毡1 | — | 半人马 | 轻便；邻 `race_course` 士气 + |
| `tree_dwelling` | 树屋 | 2×2 | E1 / `permanent_housing` | 木10+绳4; 140 | 居住 4 | — | 木1 | — | 精灵 | 不破坏所在格 `tree`；林中隐蔽 +；防火差（火伤 ×2） |
| `reef_hall` | 珊瑚庐 | 2×2 | E1 / `fishing` | 石6+木6+海藻纤维8; 150 | 居住 6 | — | 海藻纤维1 | — | 海民 | 需邻接 `beach/shallow_sea/reef`；渔获 +5% |
| `bone_tent` | 兽骨帐 | 2×2 | E1 / `hunting` | 骨12+生皮6+木4; 90 | 居住 4 | — | 骨1 | — | 巨民 | 保暖 +2；可建 `tundra/alpine` |

#### 2.3.2 仓储 `Storage`（6）

| id | 中文名 | 尺寸 | 时代/科技 | 造价(材料;工时) | 功能/输入→输出 | 工人·职业 | 维护 | 升级→ | 种族 | 特殊效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `granary` | 谷仓 | 2×2 | E1 / `settled_farming` | 木12+石4+秸秆6; 140 | 存 `grain/flour/bread`，上限 2000 | — | — | `warehouse_large` | 全族 | 鼠害/火灾 −；饥荒时开仓事件；`grain_mother` 稷坛旁 favor + |
| `storehouse` | 仓库 | 2×2 | E1 / — | 木10+石4; 120 | 通用库存 +600 | — | 木1 | `warehouse_large` | 全族 | 支持 `AcceptFilter` 与 `earmarked`（留种/军粮） |
| `stockpile` | 堆场 | 2×2 | E0 / — | 木2; 20 | 露天堆区 +255/格；可设过滤 | — | — | — | 全族 | 无顶棚：食物腐坏 ×1.5；淋雨受潮 |
| `cistern` | 水窖 | 1×1 | E2 / `cistern_irrigation` | 石8+石灰2; 100 | 储水 200；旱季保命 | — | 石1 | — | 沙商民、全族 | `drought` 时供水不减；降低饥荒/疫病 |
| `cold_cellar` | 冰窖 | 1×1 | E2 / `masonry` | 石6+木4+秸秆6; 90 | 食物腐坏时间 ×2 | — | — | — | 全族 | 需温带/寒带或冬季储冰 |
| `warehouse_large` | 大仓 | 3×2 | E4 / `guilds` | 石12+砖10+木14; 320 | 通用库存 +2000；市场库存池 | 书吏 1 | 石1 | — | 全族 | 商队装卸 +20%；T1 `Market` 库存点 |

#### 2.3.3 生产 `Production`（26）

| id | 中文名 | 尺寸 | 时代/科技 | 造价(材料;工时) | 功能/输入→输出 | 工人·职业 | 维护 | 升级→ | 种族 | 特殊效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `minehead` | 矿口 | 2×2 | E0 / `stone_tools` | 木8+石6; 120 | 矿脉→`ore_*`/`coal`/`stone` | 4·矿工 | 木1 | — | 全族 | 需邻接 `mountain/alpine/badlands` 矿脉格；深层矿触发 `sleepers_whisper` |
| `quarry` | 采石场 | 2×2 | E1 / `masonry_basic` | 木6+石4; 100 | 岩格→`stone/marble/granite/slate` | 4·采石工 | 木1 | — | 全族 | 需邻接裸岩/山地；石材再生慢 |
| `lumber_camp` | 伐木场 | 2×2 | E0 / `stone_tools` | 木4+石2; 80 | 林地→`log/hardwood`；补种树苗 | 4·伐木工 | 木1 | — | 全族 | 可持续：伐后 `recover`；精灵对过度砍伐 opinion − |
| `weir` | 渔堰 | 2×2 | E0 / `fishing` | 木8+绳4; 90 | 水域→`fish`（季节/鱼汛） | 4·渔夫 | 木1 | — | 海民、全族 | 需邻接 `river/lake/shallow_sea`；冬季冰封与干旱减产 |
| `workshop` | 工坊 | 2×2 | E0 / — | 木8+石4; 120 | 通用制作（工具/陶/木器/书） | 4·工匠 | 木1 | `forge`、`smithy` | 全族 | 可升 L1–L3；L1 学徒 2 人；L3 可研究 |
| `forge` | 锻炉 | 2×2 | E2 / `smelting` | 石10+砖6+木6; 180 | `ore+fuel`→`ingot`；工具/武器 | 4·冶炼工、铁匠 | 木1 | `smithy` | 矮人、龙裔、全族 | `forge_flame` 圣地（`shrine`）；效率 +10%；不邻住宅 |
| `burning_forge` | 粗熔炉 | 2×2 | E2 / `smelting` | 石8+木4+骨4; 140 | `ore+fuel`→`ingot`（品质 −2）/粗制武器 | 3·冶炼工 | 木1 | — | 兽人 | 工时 −30%；邻住宅心情 −1 |
| `ember_vault` | 火窟 | 3×2 | E2 / `smelting` | 石14+黑曜石6; 260 | 矿+锻一体（`ore→ingot→weapon`） | 5·矿工、铁匠 | 木1 | — | 龙裔 | 需邻接 `volcano`；火山灾害时产能 ×0.5 但修复快 |
| `sawmill` | 锯木场 | 2×2 | E1 / — | 木6+石2; 90 | `log`→`plank/timber_beam` | 3·木匠 | 木1 | `carpenter` | 全族 | 需邻水或风；`saw` 使木料需求 −20% |
| `mill` | 磨坊 | 2×2 | E1 / `settled_farming` | 木10+石8; 130 | `grain`→`flour` | 2·磨坊工 | 石1 | — | 全族 | 需邻 `stream/river`；E4 `mechanical_mill` 后效率 +50% |
| `bakery` | 面包房 | 2×2 | E1 / `settled_farming` | 石8+木6+黏土4; 120 | `flour+fuel`→`bread/cake` | 3·面包师 | 石1 | — | 全族 | 节庆需求 +；邻 `mill` 效率 +10% |
| `kitchen` | 伙房 | 2×2 | E1 / `fire_keeping` | 木8+石6; 110 | 烹饪：烤肉/炖菜/奶酪/肉干/鱼干 | 3·厨师、屠夫 | 木1 | — | 全族 | 降低食物中毒；公共食堂心情 +2 |
| `tannery` | 鞣皮坊 | 2×2 | E1 / `hide_working` | 木8+石4+树皮2; 110 | `raw_hide+bark`→`leather`；`fur` | 3·鞣皮匠 | 木1 | — | 全族 | 需临水；邻住宅心情 −1 |
| `weaver` | 织坊 | 2×2 | E1 / `weaving` | 木10+石4; 120 | `wool/flax`→`cloth/linen/wool_cloth/sailcloth` | 4·织工 | 木1 | — | 全族 | 可缝制衣/袍（`tailoring` 技能） |
| `pottery` | 陶窑 | 1×1 | E1 / `pottery` | 石6+黏土2; 80 | `clay+fuel`→`porcelain`（陶器，Luxury） | 2·陶匠 | 石1 | — | 全族 | 需黏土；邻 `kiln` 效率 +10% |
| `kiln` | 砖窑 | 1×1 | E2 / `masonry` | 石6+黏土2; 90 | `clay/stone`→`brick/lime/charcoal/glass` | 2·窑工 | 石1 | — | 全族 | 燃木/煤；烟尘（邻住宅心情 −1） |
| `mint` | 铸坊 | 2×2 | E3 / `coinage` | 石10+砖6+木6; 160 | `ingot_bronze/silver/gold`→`coin/coin_gold` | 2·铸币工 | 石1 | — | 沙商民、全族 | 需 `coinage`；T3 铸币税 |
| `herb_garden` | 药园 | 2×2 | E1 / — | 木6+石2; 90 | `herb_*` 种植/采收 | 3·采药人 | 木1 | — | 精灵、全族 | 需 `meadow/forest/grove`；药效 +10%；精灵特产 |
| `alchemist` | 炼金房 | 2×2 | E3 / `alchemy` | 石10+木8+玻璃2; 200 | 草药+油→药膏/药剂/毒/火油 | 3·炼金师 | 木1 | — | 全族 | 需 `alchemy`；火灾风险（着火 +） |
| `brewery` | 酒坊 | 2×2 | E1 / `brewing` | 木10+石6; 120 | `grain/fruit/honey`→`ale/beer/wine/mead/kumis` | 3·酿酒师 | 木1 | — | 全族 | 需水源；节庆/祭祀需求 + |
| `carpenter` | 木工坊 | 2×2 | E1 / — | 木8+石2; 110 | `plank`→家具/箭/弓/盾/车/梁 | 3·木匠 | 木1 | — | 全族 | 邻 `sawmill` 效率 +10% |
| `smithy` | 铁匠铺 | 2×2 | E3 / `iron_tools` | 石10+木8+铁2; 180 | `ingot`→工具/武器/甲 | 3·铁匠 | 木1 | — | 全族 | 需 `iron_tools`；铁匠技能 ≥3 产高品质 |
| `trap_works` | 陷阱坊 | 2×2 | E1 / `hunting` | 木8+兽筋4; 90 | 木/筋/铁→陷阱/捕兽夹 | 2·陷阱师 | 木1 | — | 哥布林 | 狩猎产出 +15%；可布防 |
| `scrap_pit` | 废料堆 | 2×2 | E1 / — | 木2; 40 | 回收废料→`Tool/Ore`（50% 返还） | 3·拾荒者 | — | — | 哥布林 | 建在废墟/矿口旁效率 +20% |
| `factory` | 工厂 | 3×3 | E5 / `factory` | 砖16+铁8+钢4; 480 | 批量生产（工具/武器/布 批量 ×2） | 6·工人 | 砖2 | — | 全族 | 需煤；效率 +40%；邻住宅健康 − |
| `infirmary` | 医馆 | 2×2 | E5 / `sanitation` | 石10+木8+玻璃2; 220 | 治疗/防疫/收治伤员 | 3·医者 | 木1 | — | 全族 | 瘟疫死亡率 −30%；需 `medicine`/`sanitation` |

#### 2.3.4 农业 `Agriculture`（7）

| id | 中文名 | 尺寸 | 时代/科技 | 造价(材料;工时) | 功能/输入→输出 | 工人·职业 | 维护 | 升级→ | 种族 | 特殊效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `farm_plot` | 农田 | 3×3 | E1 / `settled_farming` | 木2; 40 | 种子+季节→`grain/flax/root_veg/herb_*` | 4·农夫 | — | — | 全族 | 需 `meadow/grassland/grove` 等；冬季休耕；`plow` +25% |
| `orchard` | 果园 | 2×2 | E1 / `settled_farming` | 木4; 80 | 果苗→`fruit/berries` | 2·果农 | — | — | 全族 | 需温带；3 年后盛果；邻 `apiary` +20% |
| `corral` | 牧栏 | 3×3 | E1 / `herding` | 木10+绳4; 100 | 牧养羊/牛/马/驼→`wool/milk/meat/hide` | 3·牧人 | 木1 | — | 逐水民、半人马、全族 | 需 `grassland/savanna` |
| `apiary` | 蜂房 | 1×1 | E1 / — | 木4+秸秆2; 50 | 产 `honey/wax`（季节） | 1·蜂农 | — | — | 全族 | 需 `meadow/grove/forest`；邻果园 +20% |
| `hatchery` | 孵化池 | 2×2 | E1 / `herding` | 石6+木4; 90 | 幼体成长 +20%；产 `egg` | 2·守卵人 | — | — | 蜥蜴人 | 需 `swamp/rainforest`；人口增长加速 |
| `beast_pen` | 兽栏 | 2×2 | E1 / `hunting` | 木10+骨6; 100 | 驯养狼/座狼/野兽 | 2·驯兽师 | 肉1 | — | 兽人 | 产坐骑/战兽；野兽训练 |
| `mammoth_pen` | 猛犸栏 | 3×3 | E1 / `herding` | 木12+骨10+毛皮4; 140 | 驯养猛犸/大型兽 | 2·驯猛犸人 | 秸秆4 | — | 巨民 | 需 `tundra/alpine`；搬运/战争巨兽 |

#### 2.3.5 军事 `Military`（8）

| id | 中文名 | 尺寸 | 时代/科技 | 造价(材料;工时) | 功能/输入→输出 | 工人·职业 | 维护 | 升级→ | 种族 | 特殊效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `palisade` | 木寨墙 | 1×1 | E1 / — | 木4; 30 | 阻挡通行；防御 8/格 | — | 木1 | `stone_wall` | 全族 | 快速建造；火伤 ×2 |
| `stone_wall` | 石墙 | 1×1 | E2 / `walled_town` | 石6+方石2; 80 | 阻挡通行；防御 25/格 | — | 石1 | — | 全族 | 需 `walled_town`；抗震差（地震易损） |
| `gate` | 城门 | 1×1 | E2 / `walled_town` | 木4+石6+铁2; 90 | 可开合通行；防御 30 | 守卫 1 | 石1 | — | 全族 | 攻城目标；关闭时城内通行 |
| `watchtower` | 望塔 | 1×1 | E1 / — | 木8+石2; 70 | 视野 +8 格；预警 | 守卫 1 | 木1 | `keep` | 全族 | 袭击/灾害预警提前 20 tick |
| `barracks` | 兵营 | 2×2 | E2 / `bronze_weapons` | 木10+石8; 160 | 训练/驻扎 8 名士兵 | 8·士兵 | 木1 | `keep` | 全族 | 征兵点；驻军士气 + |
| `armory` | 军械库 | 2×2 | E2 / `bronze_weapons` | 石10+木8+铁2; 150 | 存武器护甲；装备维护 | 2·铁匠 | 石1 | — | 全族 | 装备磨损 −50% |
| `war_drum_tower` | 战鼓台 | 1×1 | E1 / — | 木8+生皮4+骨4; 90 | 集兵/士气半径 12 格 | 1·战士 | 木1 | — | 兽人 | 友军士气 +10%；进攻集结 + |
| `keep` | 石堡 | 3×3 | E4 / `feudalism` | 石20+方石14+花岗岩8+铁4; 520 | 都城核心；防御 60；行政 +1 | 12·守卫、骑士 | 石2 | `palace` | 全族 | 围城核心；地震/陨石抗性 + |

#### 2.3.6 信仰 `Faith`（17）

| id | 中文名 | 尺寸 | 时代/科技 | 造价(材料;工时) | 功能/输入→输出 | 工人·职业 | 维护 | 升级→ | 种族 | 特殊效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `shrine` | 小神龛 | 1×1 | E0 / `oral_tradition` | 石4+木2; 50 | Folk 信仰祭点 | 1·祭司 | — | `temple` | 全族 | 首个 shrine 使 `Faith` 可升 `Organized`（配信徒 ≥12 + 神迹 ≥1） |
| `hearth_shrine` | 灶祠 | 1×1 | E1 / `fire_ritual` | 石4+木4+黏土2; 70 | `hearth_ancestors` 圣地；续火祭 | 1·祭司、守火人 | 木1 | `temple` | 炉民、逐水民 | 每季续火祭 favor +3；`relic_hearth_ember` 加成 |
| `sun_altar` | 日坛 | 2×2 | E2 / `organized_shrine` | 石10+大理石2; 150 | `solar_order` 圣地；日轮祭 | 1·祭司 | 石1 | `cathedral` | 炉民城邦、蜥蜴人 | 夏至日轮祭 favor +4；驱散亡灵（半径 8） |
| `sun_dais` | 日台 | 2×2 | E2 / `organized_shrine` | 石12+黑曜石4; 170 | `solar_order`（蜥蜴人）圣地；定季节 | 1·日祭司 | 石1 | — | 蜥蜴人 | 需 `desert/swamp/rainforest`；日食/长夜预警 |
| `tide_shrine` | 潮祠 | 2×2 | E2 / `organized_shrine` | 石8+木6+珍珠1; 150 | `moon_tide`/`abyss_sea` 圣地；观潮 | 1·潮祭司 | 石1 | `cathedral` | 海民、渔村 | 需临海；潮汐节 favor +4；海啸预警 +50 tick |
| `altar_storm` | 雷坛 | 1×1 | E1 / — | 石6+骨4+木2; 80 | `storm_cult` 圣地；雷鼓节 | 1·萨满 | 石1 | — | 逐水民、兽人 | 夏季雷鼓节 favor +4；雷击事件 favor + |
| `totem` | 图腾柱 | 1×1 | E0 / `oral_tradition` | 木6+生皮2; 50 | 萨满祭点；部族认同 | 1·萨满 | — | `altar_storm` | 逐水民、兽人、半人马 | 游群可用；迁移可带走（返还 70%） |
| `totem_pole` | 尖桩图腾 | 1×1 | E1 / — | 木6+骨4; 60 | 哥布林萨满祭点 | 1·萨满 | — | — | 哥布林 | 巢穴核心；恐惧光环（敌方士气 −5%） |
| `grove_shrine` | 林祠 | 2×2 | E1 / — | 木10+石2; 130 | `forest_breath` 圣地；林醒日 | 1·记岁者 | — | `cathedral` | 精灵 | 不砍周围树；所在林格 `tree` 不降；林母 favor + |
| `dragon_shrine` | 龙祠 | 2×2 | E2 / — | 石14+黑曜石6+火山琉璃1; 200 | `dragon_covenant` 圣地；龙焰祭 | 1·焰祭司 | 石1 | `cathedral` | 龙裔 | 需邻接 `volcano/mountain`；供奉 `relic_dragon_shed` favor +5/季 |
| `stone_ring` | 石环 | 2×2 | E1 / — | 石16; 140 | `mountain_oath` 圣地 + 历法观测 | 1·萨满、霜歌者 | 石1 | `cathedral` | 巨民、矮人、半人马 | 需高地；预测季节/至日；立誓（稳定度 +） |
| `deep_pit` | 深坑 | 1×1 | E1 / `stone_tools` | 石2; 60 | `sleepers_whisper` 秘密祭点；深矿 | — | — | — | 哥布林、矮人 | 需邻接矿脉/废墟；矿工失眠事件；公开即被视为异端 |
| `rift_stone` | 裂隙石 | 1×1 | E3 / — | 黑曜石6+水晶2; 90 | `void_chaos` 祭点 | — | — | — | 亡国遗民、邪教徒 | 需恶地/火山；灾后传播 ×3；多数政权 `banned` |
| `deep_hall` | 祖堂 | 3×2 | E2 / `masonry` | 石18+方石8+木8; 300 | 矮人圣地 + 集会议事 | 2·祭司 | 石1 | `cathedral` | 矮人 | 需邻接 `mountain`；`forge_flame` favor +；议事 +1 |
| `temple` | 神庙 | 2×2 | E2 / `organized_shrine` | 石14+大理石4+木6; 220 | 建制宗教圣地；祭祀/传教 | 2·祭司 | 石1 | `cathedral` | 全族 | `Faith.kind` 升 `Organized`；传教 contact ×1.5 |
| `cathedral` | 大庙 | 3×3 | E4 / `cathedral` | 石24+方石10+大理石10+玻璃4+金饰1; 600 | 国教圣地；加冕/圣战 | 4·祭司 | 石2 | — | 全族 | `medieval_age` 条件之一；`state_faith` favor +2/季；稳定度 + |
| `cemetery` | 墓地 | 1×1 | E0 / `oral_tradition` | 石2; 30 | 安葬；卫生 | — | — | — | 全族 | 首次安葬触发 `first_burial`；瘟疫传播 −10%；`totem_ancestor` 加成 |

#### 2.3.7 文化 `Culture`（8）

| id | 中文名 | 尺寸 | 时代/科技 | 造价(材料;工时) | 功能/输入→输出 | 工人·职业 | 维护 | 升级→ | 种族 | 特殊效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `academy` | 学馆 | 3×2 | E3 / `academy` | 石14+方石8+木10+纸4; 320 | 研究点；培养学者 | 4·学者、教师 | 石1 | `library` | 全族 | `classical_age` 条件；`learn_tick` 主设施；研究 +25% |
| `library` | 图书馆 | 2×2 | E4 / `printing` | 石10+木10+纸8+皮革4; 260 | 研究 +；存书/抄写 | 3·学者、书吏 | 木1 | `grand_library` | 全族 | 研究点 +20%；书籍效果 +25% |
| `amphitheater` | 剧场 | 2×2 | E3 / `code_of_law` | 石12+木6; 200 | 表演/节庆；文化传播 | 2·吟游诗人 | 石1 | — | 全族 | 节庆心情 +；文化扩散 +10% |
| `market_stall` | 集市 | 2×1 | E1 / — | 木6+帆布2; 60 | T1 市场摊位（临时） | 2·行商 | — | — | 逐水民、全族 | 可迁移/临时；T1 `Market` 实体点；交易税 + |
| `tavern` | 酒馆 | 2×2 | E3 / — | 木10+石6+麦酒2; 160 | 社交/情报/招募 | 2·商人 | 木1 | — | 全族 | 佣兵/冒险者招募；消息扩散；心情 + |
| `race_course` | 竞风场 | 2×2 | E1 / — | 木6+绳4; 100 | 节庆/选拔首领（TrialOfSpeed） | — | — | — | 半人马 | 节日士气 +；骑术训练 + |
| `printing_house` | 印书坊 | 2×2 | E4 / `printing` | 木10+石6+纸4; 220 | `paper+ink`→书卷/书/舆图（批量 ×2） | 3·书吏 | 木1 | — | 全族 | 研究点 +15%；文化传播 +20% |
| `sky_shrine` | 观星台 | 2×2 | E1 / — | 石10+木4; 130 | 历法/潮汐/星象观测；`moon_tide` 圣地 | 1·观星者 | 石1 | — | 半人马、海民 | 需高地/海岸；预测季节/日食；航海 +10% |

#### 2.3.8 行政 `Admin`（3）

| id | 中文名 | 尺寸 | 时代/科技 | 造价(材料;工时) | 功能/输入→输出 | 工人·职业 | 维护 | 升级→ | 种族 | 特殊效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `town_hall` | 议事堂 | 2×2 | E1 / `tribal_chiefdom` | 木10+石6; 140 | 聚落行政/议案/税收 | 3·税吏、书吏 | 木1 | `palace` | 全族 | 聚落中心；议案生成；T3 税收点 |
| `palace` | 王宫 | 3×3 | E3 / `code_of_law` | 石20+方石12+大理石8+金饰2; 520 | 首都；王朝/外交/国库 | 6·官员、书吏 | 石2 | — | 全族 | 需 `Realm.rank ≥ Kingdom`；稳定度 +5；外交 +1 |
| `court_house` | 法庭 | 2×2 | E3 / `code_of_law` | 石10+木8+法典1; 180 | 审判/法典/秩序 | 2·法官 | 石1 | — | 全族 | 稳定度 +3；犯罪/叛乱 −；需 `code_of_law` |

#### 2.3.9 交通 `Transport`（8）

| id | 中文名 | 尺寸 | 时代/科技 | 造价(材料;工时) | 功能/输入→输出 | 工人·职业 | 维护 | 升级→ | 种族 | 特殊效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `road` | 道路 | 1×1 | E0 / — | 石2（土路 0）; 8 | 移速 ×1.25；商队成本 − | 1·筑路工 | — | — | 全族 | 沿地形；遇水自动转桥/渡 |
| `bridge` | 桥 | 1×1 | E2 / `engineering` | 木6+石4; 40 | 跨河/溪通行 | 1·建筑工 | 木1 | — | 全族 | 需 `engineering`；可被洪水冲毁 |
| `dock` | 码头 | 2×2 | E1 / `fishing` | 木10+石4; 120 | 停泊/装卸；船坞前置 | 3·水手、搬运工 | 木1 | `shipyard` | 海民、全族 | 需邻接 `shallow_sea/river/lake`；贸易容量 + |
| `shipyard` | 船坞 | 3×2 | E2 / — | 木20+帆6+绳6; 320 | 造独木舟/沿岸船/货船 | 4·船匠 | 木1 | — | 海民、全族 | 三级船：`Canoe/Coaster/CargoCog` |
| `caravanserai` | 商栈 | 2×2 | E1 / — | 石8+木10+帆4; 160 | 商队补给/住宿/交易 | 3·驼商、行商 | 木1 | `warehouse_large` | 沙商民、逐水民 | 商路节点；T2 贸易路线中转；需水源/绿洲 |
| `stable` | 马厩 | 2×2 | E2 / `cavalry` | 木10+石4+秸秆4; 120 | 养马/骑兵训练 | 2·牧人、骑手 | 秸秆2 | — | 全族 | 需 `cavalry`；骑兵单位；移速 + |
| `lighthouse` | 灯塔 | 1×1 | E2 / — | 石12+玻璃2+木4; 140 | 海岸照明；航行安全 | 1·守卫 | 石1 | — | 海民、全族 | 需海岸/礁；附近船只失事 −50% |
| `rail` | 轨道 | 1×1 | E5 / `railway` | 铁2+木2+石2; 30 | 铁路运输（载重 2048，速度 ×3） | 1·筑路工 | 铁1 | — | 全族 | 需 `railway`；连通两聚落 → `first_rail` 事件 |

#### 2.3.10 奇观 `Wonder`（4）

| id | 中文名 | 尺寸 | 时代/科技 | 造价(材料;工时) | 功能/输入→输出 | 工人·职业 | 维护 | 升级→ | 种族 | 特殊效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `aqueduct` | 引水渠 | 1×1 | E3 / `engineering` | 石8+方石4; 60 | 引水/灌溉/卫生 | 1·建筑工 | 石1 | — | 全族 | 需 `engineering`；沿线农田 +15%，聚落健康 + |
| `colosseum` | 大竞技场 | 3×3 | E3 / `engineering` | 石24+方石16+大理石6; 640 | 娱乐/竞技/声望 | 4·表演者 | 石2 | — | 全族 | 聚落士气 +；节庆；声望 + |
| `grand_library` | 大书库 | 3×3 | E4 / `printing` | 石18+方石10+木12+纸16; 560 | 研究点 +40%；科技扩散 | 4·学者 | 石2 | — | 全族 | 王国级奇观；`discoveries` 概率 + |
| `wonder_beacon` | 巨灯塔 | 2×2 | E4 / — | 石20+玻璃8+铁4+木10; 420 | 全域航海安全；声望 | 1·守卫 | 石2 | — | 海民、全族 | 需海岸；海怪/海啸预警；航海贸易 + |

#### 2.3.11 神话 `Myth`（5）

| id | 中文名 | 尺寸 | 时代/科技 | 造价(材料;工时) | 功能/输入→输出 | 工人·职业 | 维护 | 升级→ | 种族 | 特殊效果 |
|---|---|---|---|---|---|---|---|---|---|---|
| `roost_tower` | 栖龙塔 | 2×2 | E6 / `myth_accord` | 石16+方石8+火山琉璃4; 480 | 与 `dragon` 契约栖息 | 1·焰祭司 | 石2 | — | 龙裔 | 需供奉 `relic_dragon_shed`；每图 ≤1 条龙 |
| `myth_gate` | 灵界门 | 2×2 | E6 / `avatar_path` | 石12+符文石8+灵晶6+灵尘4; 520 | 召唤神话生物/神使（`summon_myth` 冷却 −30%） | 1·祭司 | 灵晶1 | — | 全族 | 需 `world_rule.era_mythic`；`Leave` 冷却 400→280 |
| `relic_vault` | 古器库 | 2×2 | E6 / `relic_craft` | 石14+方石8+铁6+符文石4; 400 | 存放/重铸神器；`relic_craft` 主设施 | 2·铭文师、学者 | 石1 | — | 全族 | 神器不掉落；可重铸 `relic_*` |
| `avatar_shrine` | 神使殿 | 2×2 | E6 / `consecrated_lands` | 石16+大理石8+灵晶4+金饰2; 460 | 神使驻留；favor +3/季 | 1·大祭司 | 灵晶1 | — | 全族 | 需 `favor ≥ 60`；神使 `avatar_walks` 事件 |
| `consecrated_sanctum` | 圣域 | 3×3 | E6 / `consecrated_lands` | 石20+方石12+符文石6+灵尘4; 560 | 圣地扩建；全域 favor 传播；`consecrate` 效果 ×2 | 2·祭司 | 灵尘1 | — | 全族 | 需已持有 `Relic ≥ 1`；`mythic_age` 条件 |

### 2.4 升级路径与种族特色建筑

**升级路径（`upgrade_to` 有向无环，`validate()` 用 Kahn 校验）**：

```text
tent → hut → house_small → house_stone → house_large → manor
house_small → house_large（并行分支）；house_large → manor
longhouse → house_large；yurt / round_tent / tree_dwelling / reef_hall / bone_tent（终端，不升级）
stockpile → storehouse → warehouse_large；granary → warehouse_large
workshop → forge → smithy；sawmill → carpenter；palisade → stone_wall；watchtower → keep → palace
shrine → temple → cathedral；hearth_shrine / sun_altar / tide_shrine / grove_shrine / dragon_shrine / stone_ring / deep_hall → cathedral
academy → library → grand_library；dock → shipyard；caravanserai → warehouse_large；totem → altar_storm
```

**种族特色建筑（与 `CONTENT_WORLD_LORE.md` §3 一一对应）**：炉民 `longhouse/hearth_shrine/granary`；逐水民 `yurt/corral/totem/market_stall`；沙商民 `caravanserai/cistern/mint`；矮人 `forge/minehead/deep_hall`；精灵 `tree_dwelling/grove_shrine/herb_garden`；兽人 `war_drum_tower/beast_pen/burning_forge`；哥布林 `trap_works/scrap_pit/totem_pole`；海民 `reef_hall/tide_shrine/weir`；蜥蜴人 `sun_dais/hatchery`；半人马 `round_tent/race_course/sky_shrine`；巨民 `stone_ring/bone_tent/mammoth_pen`；龙裔 `dragon_shrine/ember_vault/roost_tower`。

**信仰圣地映射（`faiths.ron.shrine` 外键，必须存在于本表）**：`hearth_ancestors→hearth_shrine`；`solar_order→sun_altar`（蜥蜴人变体 `sun_dais`）；`moon_tide→tide_shrine`；`storm_cult→altar_storm`（游群 `totem`）；`forge_flame→forge`（矮人祖堂 `deep_hall`）；`forest_breath→grove_shrine`；`abyss_sea→tide_shrine`；`dragon_covenant→dragon_shrine`；`grain_mother→granary`；`mountain_oath→stone_ring`；`sleepers_whisper→deep_pit`；`void_chaos→rift_stone`。

### 2.5 维护、耐久与灾害易损

- **维护**：每 40 tick 经济周期按 `maintenance` 扣料；扣不出则 `durability −= 5`；耐久归零设施失效（`derived.tech` 相关进度清零、以它为条件的配方停用），需 `Repair` 工单（材料 = `repair_cost × missing/max`，向上取整，千分比整数）。
- **灾害易损表**（`HazardResist`，千分比减伤；基准伤害取 `research-weather-disaster-powers.md:530-658`：地震 45、洪水 `depth×2/40t`、陨石 `120×power`、火山 60、龙卷风 60/s、海啸 4×H、飓风 `strength×30/1000/40t`）：

| 建筑材质类 | 地震 | 洪水 | 火灾 | 陨石/火山 | 龙卷风 | 备注 |
|---|---|---|---|---|---|---|
| 木/茅草（tent, hut, longhouse, yurt, palisade, sawmill, lumber_camp） | −10% | −20% | +100%（火伤 ×2） | +10% | +20% | 易燃；`fire_break` 事件 |
| 砖石（house_stone, stone_wall, keep, forge, cathedral） | −15%（花岗岩 −30%） | 0% | −70% | −15% | −20% | 抗震差于木构但防火 |
| 帐篷/骨帐（tent, yurt, round_tent, bone_tent） | 0% | −30% | +100% | +10% | +50% | 可快速重建（工时 −30%） |
| 水上/海岸（dock, shipyard, weir, reef_hall, lighthouse, tide_shrine） | 0% | +50%（洪水/海啸） | 0% | 0% | +20% | 海啸/洪水优先摧毁 |
| 地下/山体（minehead, deep_pit, deep_hall, ember_vault） | +30% | 0% | 0% | +20%（火山） | 0% | 地震易塌方；火山喷发摧毁 `ember_vault` |
| 神话（roost_tower, myth_gate, relic_vault, avatar_shrine, consecrated_sanctum） | −50% | −50% | −50% | −50% | −50% | 仅 `PowerOp`/末日可毁 |
| 奇观（aqueduct, colosseum, grand_library, wonder_beacon） | −30% | −10% | −30% | −30% | −30% | 倒塌写 `Fact::WonderFallen`（Permanent） |

---

## 3. 配方与生产链（≥30 条；本版 87）

### 3.1 `RecipeDef` 字段与效率公式

| 字段 | 类型 | 必填 | 语义 / 取值 | 校验 |
|---|---|---|---|---|
| `id` | `RecipeId` | 是 | 全局唯一；「动词_产物」 | 唯一 |
| `facility` | `BuildingId` | 是 | 执行设施（须 `cat ∈ {Production, Agriculture, Culture, Admin, Faith}` 或 `campfire`） | 存在；非空 |
| `tech` | `Option<TechId>` | 否 | 解锁科技；`None` = 无门槛 | 存在且 `tech.era ≤ facility.era` |
| `inputs` | `[Consume]` | 是 | `Consume{kind: ItemId, qty: u16, optional: bool}`；至少 1 条必需 | `qty > 0`；物品存在 |
| `outputs` | `[(ItemId, u16)]` | 是 | 主产物（1–2 种） | 非空 |
| `byproducts` | `[(ItemId, u16, u16)]` | 否 | `(物品, 数量, 概率‰)`；概率用派生流 `stream(seed, CRAFT, site, tick, salt(kind)) % 1000 < permille` | `permille ≤ 1000` |
| `work_ticks` | `u32` | 是 | 1 名合格工人完成 1 批的基准工步 | `> 0`；20..=400 |
| `skill` | `Option<(SkillId, u8)>` | 否 | 所需技能与最低等级（0–10） | 技能存在 |
| `tool` | `Option<ToolKind>` | 否 | 所需工具（缺工具效率 ×0.6 或 `TechLocked`） | 枚举 |
| `batch_max` | `u16` | 是 | 单工单最大批量（批量折扣仅 P2） | ≥1 |
| `spoil_ticks` | `Option<u32>` | 否 | 产出腐坏 tick（缺省取产物 `ItemDef.spoil_ticks`） | — |
| `quality_from_skill` | `bool` | 是 | 品质是否由工匠技能决定 | — |
| `conditions` | `RecipeCond` | 否 | `season: [Season]`、`biome: [BiomeId]`、`weather: [WeatherKind]`、`race: [RaceId]`、`needs_live_animal: bool`、`night_only: bool` | 引用合法枚举 |
| `good_equiv` | `Option<Good>` | 否 | 产出折算到 16 商品的等价物（供 T1 市场统计） | 合法 `Good` |

**两级效率取最小 + 整数进度（草案 07 §6.2，Mindustry `Consume` 整数化）**：

```text
eff_input = min over 必需 inputs ( held(Site, kind) × 1000 / qty )        # 千分比，封顶 1000
if eff_input == 0 → Blocked(Empty)
eff = eff_input × tool_bonus / 1000 × skill_mult / 1000 × tech_mult / 1000  # 全部千分比整数
edelta = max(recipe.work_ticks × eff / 1000, 1)
progress += edelta
if progress ≥ recipe.work_ticks:  progress −= recipe.work_ticks; 消耗输入 → 产出 outputs → 判 byproducts
```

- `skill_mult = 1000 + (skill_level − min_level) × 60`（封顶 1300）；`tech_mult` 取 `TechDef.unlocks.work_mult`（默认 1000）；`tool_bonus` 取工具 `efficiency_permille`（缺工具 600）。
- **校验**：`wb_data::validate()` 检查 `facility`/`tech`/`kind`/`skill`/`tool` 存在、`work_ticks > 0`、`outputs` 非空、`byproducts.permille ≤ 1000`、`inputs` 至少 1 条必需、`conditions` 引用的群系/季节/天气/种族合法、`facility` 的 `era ≤ 配方 tech.era`（或 `tech=None` 时 `facility.era` 允许）。
- **工单生成**：由 `WorkOrderDef`（库存阈值/缺料/缺房/损坏 → `CraftJob` 模板，草案 07 §10）驱动；`CraftJob.steps = [GoTo(facility), Craft{recipe, count}]`，与建造共用 `Job` 状态机与 `transfer` 守恒。
- **腐败**：产出若 `spoil_ticks` 有值则设 `Item.spoil_at = tick + spoil_ticks × env_mult / 1000`（`cold_cellar` 2000、盐渍 3000、干燥气候 1500、淋雨 667），在 40 tick 周期结算，损耗记 `lost.spoiled`。

### 3.2 配方总表（87 条）

> 记法：`A×2 + B×1 → C×3`；**工时**为 `work_ticks`；**技能**为 `(SkillId, 最低等级)`；**副产物**写作 `物品×数量@‰`；**条件**为空则无。未写科技 = 设施自带门槛。`field` 类配方的输入为种子、产出为收获。

#### 3.2.1 食物与饮料链（16）

| id | 设施 | 科技 | 输入 → 输出 | 工时 | 技能 | 副产物 | 条件 |
|---|---|---|---|---|---|---|---|
| `mill_flour` | `mill` | `settled_farming` | `grain×2 → flour×2` | 40 | milling 0 | — | 磨坊邻水/风 |
| `bake_bread` | `bakery` | `settled_farming` | `flour×2 + firewood×1 → bread×3` | 60 | cooking 1 | — | — |
| `roast_meat` | `campfire`/`kitchen` | `fire_keeping` | `raw_meat×1 + firewood×1 → cooked_meat×1` | 30 | cooking 0 | — | — |
| `cook_stew` | `kitchen` | `fire_keeping` | `raw_meat×1 + root_veg×2 + fresh_water×1 → stew×2` | 60 | cooking 1 | — | — |
| `smoke_fish` | `kitchen` | `fire_keeping` | `fish×2 + salt×1 + firewood×1 → dried_fish×3` | 50 | cooking 1 | — | 需 `salt` |
| `make_cheese` | `kitchen` | `settled_farming` | `milk×2 → cheese×1` | 80 | cooking 1 | — | — |
| `make_pemmican` | `kitchen` | `settled_farming` | `raw_meat×1 + berries×1 → pemmican×2` | 40 | cooking 1 | — | — |
| `make_cake` | `bakery` | `settled_farming` | `flour×2 + honey×1 + egg×1 → cake×2` | 80 | cooking 2 | — | 节庆需求 + |
| `render_oil` | `kitchen` | `fire_keeping` | `raw_meat×2 → oil_animal×1` | 40 | cooking 0 | — | — |
| `brew_ale` | `brewery` | `brewing` | `grain×2 + firewood×1 → ale×3` | 60 | brewing 1 | `straw×1@250` | — |
| `brew_beer` | `brewery` | `brewing` | `grain×3 + herb_bitter×1 → beer×3` | 80 | brewing 2 | `straw×1@250` | 需 `herb_bitter`（= `herb_common` 变体，见注） |
| `make_wine` | `brewery` | `brewing` | `fruit×3 → wine×1` | 120 | brewing 2 | — | 秋季葡萄/水果 |
| `make_mead` | `brewery` | `brewing` | `honey×2 + fresh_water×2 → mead×2` | 100 | brewing 2 | — | — |
| `make_kumis` | `kitchen` | `herding` | `milk×3 → kumis×1` | 80 | brewing 1 | — | 种族：逐水民/半人马 |
| `make_tea` | `kitchen` | `fire_keeping` | `herb_common×1 + fresh_water×2 → tea×2` | 30 | herbalism 1 | — | — |
| `make_herbal_tea` | `kitchen` | `fire_keeping` | `herb_fever×1 + fresh_water×2 → herbal_tea×2` | 40 | herbalism 2 | — | — |

> 注：`brew_beer` 的 `herb_bitter` 可由 `herb_common` 以 `dried` 形态替代（`Consume{kind: herb_common, qty: 1, optional: true}` 的占位；正式数据直接写 `herb_common`）。

#### 3.2.2 田间与采集（9）

| id | 设施 | 科技 | 输入 → 输出 | 工时 | 技能 | 副产物 | 条件 |
|---|---|---|---|---|---|---|---|
| `grow_grain` | `farm_plot` | `settled_farming` | `seed_grain×1 → grain×8 + straw×4` | 100 | farming 0 | — | 季节 春/夏；群系 meadow/grassland/grove |
| `grow_flax` | `farm_plot` | `settled_farming` | `seed_flax×1 → flax×4 + seed_flax×1` | 100 | farming 0 | — | 季节 春 |
| `grow_vegetable` | `farm_plot` | `settled_farming` | `seed_vegetable×1 → root_veg×6` | 80 | farming 0 | — | 季节 春/夏/秋 |
| `grow_herb` | `herb_garden` | — | `seed_herb×1 → herb_common×3` | 100 | herbalism 1 | `herb_blood×1@100` | 季节 春/夏；群系 meadow/forest/grove |
| `grow_grape` | `orchard` | `settled_farming` | `seed_grape×1 → fruit×8` | 300 | farming 1 | — | 果园 ≥3 年；季节 秋 |
| `slaughter` | `kitchen`/`corral` | `fire_keeping` | `活畜×1 → raw_meat×6 + raw_hide×1 + bone×2 + sinew×1` | 40 | butchering 1 | — | `needs_live_animal=true` |
| `shear_wool` | `corral` | `herding` | `羊×1 → wool×3` | 30 | animal_handling 1 | — | 季节 春/秋；`needs_live_animal=true` |
| `milk_animal` | `corral` | `herding` | `奶牛/羊×1 → milk×3` | 20 | animal_handling 1 | — | 需草料（`straw`）；`needs_live_animal=true` |
| `fish_weir` | `weir` | `fishing` | `— → fish×6` | 100 | fishing 1 | `pearl×1@20`（reef 邻接） | 季节 春/夏/秋；冬季冰封减产 50% |

#### 3.2.3 木材、造纸与石料链（20）

| id | 设施 | 科技 | 输入 → 输出 | 工时 | 技能 | 副产物 | 条件 |
|---|---|---|---|---|---|---|---|
| `saw_plank` | `sawmill` | — | `log×2 → plank×3` | 40 | carpentry 1 | `straw×1@250`（锯末） | — |
| `hew_beam` | `sawmill` | — | `log×2 → timber_beam×1` | 50 | carpentry 2 | — | — |
| `make_firewood` | `lumber_camp` | `fire_keeping` | `log×1 → firewood×3` | 20 | — | — | — |
| `make_charcoal` | `kiln` | `masonry` | `log×3 + firewood×1 → charcoal×2` | 80 | — | — | — |
| `make_arrow` | `carpenter` | — | `plank×1 + flint×1 + sinew×1 → arrow×12` | 30 | carpentry 1 | — | — |
| `make_bow` | `carpenter` | — | `hardwood×1 + sinew×1 → bow_short×1` | 80 | carpentry 2 | — | — |
| `make_longbow` | `carpenter` | `iron_tools` | `hardwood×2 + sinew×2 + resin×1 → longbow×1` | 140 | carpentry 3 | — | — |
| `make_shield` | `carpenter` | — | `plank×2 + leather×1 → wooden_shield×1` | 50 | carpentry 1 | — | — |
| `make_furniture` | `carpenter` | — | `plank×3 + rope×1 → furniture×1` | 60 | carpentry 2 | — | — |
| `make_cart` | `carpenter` | `smelting` | `plank×4 + log×2 + ingot_iron×1 → cart×1` | 120 | carpentry 3 | — | — |
| `make_rope` | `weaver` | — | `hemp_fiber×2 → rope×2` | 20 | — | — | — |
| `make_torch` | `workshop` | `fire_keeping` | `log×1 + resin×1 → torch×4` | 20 | — | — | — |
| `make_paper` | `workshop` | `writing` | `log×2 + lime×1 + fresh_water×2 → paper×4` | 60 | lore 1 | — | — |
| `make_ink` | `workshop` | `writing` | `charcoal×1 + oil_animal×1 → ink×2` | 30 | lore 1 | — | — |
| `make_clay_tablet` | `workshop` | `writing` | `clay×2 + firewood×1 → clay_tablet×1` | 40 | lore 1 | — | — |
| `cut_stone` | `quarry` | `masonry` | `stone×2 → cut_stone×1` | 40 | masonry 1 | — | — |
| `make_brick` | `kiln` | `masonry` | `clay×2 + firewood×1 → brick×2` | 50 | — | — | — |
| `make_lime` | `kiln` | `masonry` | `stone×2 + firewood×1 → lime×1` | 60 | — | — | — |
| `make_glass` | `kiln` | `glassmaking` | `sand×2 + firewood×2 → glass×1` | 80 | glassmaking 1 | — | — |
| `make_pottery` | `pottery` | `pottery` | `clay×2 + firewood×1 → porcelain×2` | 50 | pottery 1 | — | — |

#### 3.2.4 矿石—金属—工具/武器链（19）

| id | 设施 | 科技 | 输入 → 输出 | 工时 | 技能 | 副产物 | 条件 |
|---|---|---|---|---|---|---|---|
| `smelt_copper` | `forge` | `smelting` | `ore_copper×2 + firewood×1 → ingot_copper×1` | 60 | smelting 1 | — | — |
| `smelt_tin` | `forge` | `smelting` | `ore_tin×2 + firewood×1 → ingot_tin×1` | 60 | smelting 1 | — | — |
| `smelt_bronze` | `forge` | `smelting` | `ingot_copper×2 + ingot_tin×1 → ingot_bronze×3` | 80 | smelting 2 | — | 触发 `first_bronze_pour`（首个 `Ingot` 产出） |
| `smelt_iron` | `forge` | `smelting` | `ore_iron×2 + charcoal×1 → ingot_iron×1` | 100 | smelting 2 | 炉渣不入账 | 需 `charcoal` |
| `smelt_steel` | `forge` | `steel` | `ingot_iron×2 + charcoal×2 → ingot_steel×1` | 120 | smelting 3 | — | — |
| `forge_stone_axe` | `workshop` | `stone_tools` | `stone×1 + log×1 → stone_axe×1` | 30 | carpentry 0 | — | — |
| `forge_stone_pick` | `workshop` | `stone_tools` | `stone×2 + log×1 → stone_pick×1` | 35 | carpentry 0 | — | — |
| `forge_bronze_sword` | `smithy` | `bronze_weapons` | `ingot_bronze×2 + plank×1 → bronze_sword×1` | 100 | smithing 2 | — | — |
| `forge_iron_sword` | `smithy` | `iron_tools` | `ingot_iron×2 + leather×1 → iron_sword×1` | 120 | smithing 3 | — | — |
| `forge_iron_axe` | `smithy` | `iron_tools` | `ingot_iron×1 + plank×1 → axe×1` | 80 | smithing 2 | — | — |
| `forge_iron_pick` | `smithy` | `iron_tools` | `ingot_iron×1 + plank×1 → pick×1` | 80 | smithing 2 | — | — |
| `forge_iron_spear` | `smithy` | `iron_tools` | `ingot_iron×1 + hardwood×1 → iron_spear×1` | 90 | smithing 2 | — | — |
| `forge_chainmail` | `smithy` | `iron_tools` | `ingot_iron×3 + leather×1 → chainmail×1` | 180 | smithing 3 | — | — |
| `forge_plate` | `smithy` | `heavy_cavalry` | `ingot_steel×3 + leather×2 + cloth×1 → plate_armor×1` | 240 | smithing 4 | — | — |
| `forge_crossbow` | `smithy` | `crossbow` | `hardwood×2 + ingot_iron×1 + sinew×1 → crossbow×1` | 140 | carpentry 3 | — | — |
| `forge_dragon_mail` | `smithy` | — | `red_dragon_scale×6 + leather×2 + ingot_steel×1 → dragon_scale_mail×1` | 300 | smithing 5 | — | 需赤龙鳞 |
| `mint_coin` | `mint` | `coinage` | `ingot_bronze×1 → coin×4` | 60 | minting 1 | — | — |
| `mint_gold_coin` | `mint` | `coinage` | `ingot_gold×1 → coin_gold×1` | 80 | minting 2 | — | — |
| `make_jewelry` | `workshop` | `coinage` | `ingot_gold×1 + gem_ruby×1 → jewelry_gem×1` | 100 | gemcutting 2 | — | 需宝石 |

#### 3.2.5 皮革—织物—服饰链（11）

| id | 设施 | 科技 | 输入 → 输出 | 工时 | 技能 | 副产物 | 条件 |
|---|---|---|---|---|---|---|---|
| `tan_leather` | `tannery` | `hide_working` | `raw_hide×1 + bark×1 → leather×1` | 50 | leatherwork 1 | — | 需临水 |
| `spin_wool` | `weaver` | `weaving` | `wool×2 → wool_cloth×1` | 40 | weaving 1 | — | — |
| `weave_cloth` | `weaver` | `weaving` | `hemp_fiber×2 → cloth×2` | 40 | weaving 1 | — | — |
| `weave_linen` | `weaver` | `weaving` | `flax×2 → linen×2` | 40 | weaving 1 | — | — |
| `make_felt` | `weaver` | `weaving` | `wool_cloth×2 + fresh_water×2 → felt×1` | 50 | weaving 1 | — | — |
| `make_sailcloth` | `weaver` | `weaving` | `cloth×4 + rope×1 → sailcloth×1` | 80 | tailoring 2 | — | — |
| `sew_tunic` | `weaver` | — | `cloth×2 + sinew×1 → linen_tunic×1` | 40 | tailoring 1 | — | — |
| `sew_robe` | `weaver` | — | `cloth×3 + dye×1 → robe×1` | 60 | tailoring 2 | — | — |
| `sew_fur_cloak` | `weaver` | — | `fur×2 + leather×1 → fur_cloak×1` | 50 | tailoring 2 | — | — |
| `sew_armor_padded` | `weaver` | — | `cloth×3 + wool×2 → padded_armor×1` | 60 | tailoring 2 | — | — |
| `make_bandage` | `weaver` | — | `cloth×1 → bandage×3` | 20 | — | — | — |

#### 3.2.6 草药—炼金链（8）

| id | 设施 | 科技 | 输入 → 输出 | 工时 | 技能 | 副产物 | 条件 |
|---|---|---|---|---|---|---|---|
| `make_salve` | `alchemist` | — | `herb_common×2 + herb_blood×1 + oil_animal×1 → healing_salve×2` | 60 | herbalism 1 | — | — |
| `make_potion_heal` | `alchemist` | `alchemy` | `herb_common×1 + herb_blood×2 + fresh_water×1 → potion_heal×1` | 80 | alchemy 2 | — | — |
| `make_potion_antidote` | `alchemist` | `alchemy` | `herb_antidote×2 + charcoal×1 → potion_antidote×1` | 60 | alchemy 2 | — | — |
| `make_potion_fever` | `alchemist` | `alchemy` | `herb_fever×2 + fresh_water×1 → potion_fever×1` | 60 | alchemy 1 | — | — |
| `make_poison` | `alchemist` | `alchemy` | `herb_poison×2 + oil_animal×1 → poison_vial×2` | 80 | alchemy 2 | — | — |
| `make_fire_flask` | `alchemist` | `alchemy` | `oil_animal×1 + cloth×1 + sulfur×1 → fire_flask×2` | 60 | alchemy 2 | — | — |
| `make_incense` | `alchemist` | — | `resin×1 + herb_common×1 → incense×2` | 40 | herbalism 1 | — | — |
| `make_elixir_life` | `alchemist` | `aether_forging` | `ginseng×1 + herb_mana×1 + dragon_blood×1 → elixir_life×1` | 200 | alchemy 4 | — | 需龙血（赤龙掉落） |

#### 3.2.7 书籍与图腾（4）

| id | 设施 | 科技 | 输入 → 输出 | 工时 | 技能 | 副产物 | 条件 |
|---|---|---|---|---|---|---|---|
| `make_scroll` | `printing_house` | `printing` | `paper×2 + ink×1 + leather×1 → scroll_basic×1` | 80 | lore 2 | — | — |
| `write_codex` | `court_house` | `code_of_law` | `paper×4 + ink×2 + leather×2 → codex_law×1` | 160 | law 3 | — | 每政权限 1 本 |
| `make_map` | `library` | `writing` | `paper×2 + ink×1 → map_region×1` | 80 | cartography 2 | — | — |
| `make_totem_hearth` | `carpenter` | `fire_ritual` | `log×2 + resin×1 + cloth×1 → totem_hearth×1` | 60 | carpentry 1 | — | — |

> 合计 87 条（16 + 9 + 20 + 19 + 11 + 8 + 4）；样例文件收录 12 条：`mill_flour, bake_bread, saw_plank, smelt_bronze, smelt_iron, forge_iron_sword, grow_grain, brew_ale, tan_leather, weave_cloth, make_potion_heal, mint_coin`）。

### 3.3 六条典型生产链图解

**链 1：木材 → 木板 → 家具 / 箭矢（建造与军事前置）**

```text
[森林/疏林] --伐木(伐木工, 工步12→6 有斧)--> log 原木(0.75粮, 40分载)
   └─ sawmill: saw_plank  log×2 → plank×3 (40 tick, 木匠1, 锯末 straw@250‰)
         ├─ carpenter: make_furniture  plank×3 + rope×1 → furniture×1 (60 tick, 木匠2, 3.50粮)
         ├─ carpenter: make_arrow      plank×1 + flint×1 + sinew×1 → arrow×12 (30 tick, 木匠1)
         ├─ carpenter: make_shield     plank×2 + leather×1 → wooden_shield×1 (50 tick, 木匠1)
         └─ sawmill:   hew_beam        log×2 → timber_beam×1 (50 tick, 木匠2)
   └─ kiln: make_charcoal  log×3 + firewood×1 → charcoal×2 (80 tick) ──→ 冶炼/炼钢
   价值校验：log 1.50 → plank 2.25（+50% 劳动）→ furniture 3.50（+56%）
```

**链 2：矿石 → 铁锭 → 工具 / 武器（青铜→铁器升级轴）**

```text
[mountain 矿脉] --采矿(矿工, 镐)--> ore_iron(1.40粮) / ore_copper(1.00) / ore_tin(1.30)
   ├─ forge: smelt_copper  ore_copper×2 + firewood×1 → ingot_copper×1 (60 tick, 冶炼1)
   ├─ forge: smelt_tin     ore_tin×2 + firewood×1    → ingot_tin×1    (60 tick, 冶炼1)
   ├─ forge: smelt_bronze  ingot_copper×2 + ingot_tin×1 → ingot_bronze×3 (80 tick, 冶炼2)  [触发 first_bronze_pour]
   ├─ forge: smelt_iron    ore_iron×2 + charcoal×1   → ingot_iron×1   (100 tick, 冶炼2)
   ├─ forge: smelt_steel   ingot_iron×2 + charcoal×2 → ingot_steel×1  (120 tick, 冶炼3, 需 steel)
   └─ smithy:
         forge_iron_axe   ingot_iron×1 + plank×1     → axe×1          (80 tick, 锻造2)
         forge_iron_sword ingot_iron×2 + leather×1   → iron_sword×1   (120 tick, 锻造3)
         forge_chainmail  ingot_iron×3 + leather×1   → chainmail×1    (180 tick, 锻造3)
         forge_plate      ingot_steel×3 + leather×2 + cloth×1 → plate_armor×1 (240 tick, 锻造4, 需 heavy_cavalry)
   价值校验：ore_iron×2(2.80)+charcoal(0.45) → ingot_iron 5.00（+53%）；ingot_iron×2(10)+leather(1.8) → iron_sword 14.00
```

**链 3：麦 → 面粉 → 面包（人口口粮基本盘）**

```text
[meadow 农田] --grow_grain(农夫, 季节春/夏, 100 tick)--> grain×8 + straw×4（种子 grain_seed×1）
   ├─ mill:    mill_flour   grain×2 → flour×2      (40 tick, 磨坊工)      1.00×2 → 1.50×2
   ├─ bakery:  bake_bread   flour×2 + firewood×1 → bread×3 (60 tick, 厨师1) 3.00+0.20 → 2.50×3
   ├─ kitchen: make_cake    flour×2 + honey×1 + egg×1 → cake×2 (80 tick, 厨师2)
   ├─ brewery: brew_ale     grain×2 + firewood×1 → ale×3 (60 tick, 酿酒1, straw@250‰)
   └─ 口粮换算：成人 5–6 营养单位/年；grain 1.0/单位 → 1 个 3×3 农田(约 8 单位/100 tick)可养 5–6 人
```

**链 4：草药 → 药膏 / 药剂（健康与瘟疫反制）**

```text
[meadow/forest 采集或 herb_garden] --采药(采药人)--> herb_common(0.40) / herb_blood(0.90) / herb_fever / herb_antidote / herb_poison
   ├─ alchemist: make_salve          herb_common×2 + herb_blood×1 + oil_animal×1 → healing_salve×2 (60 tick, 草药1)
   ├─ alchemist: make_potion_heal    herb_common×1 + herb_blood×2 + fresh_water×1 → potion_heal×1 (80 tick, 炼金2, 需 alchemy)
   ├─ alchemist: make_potion_antidote herb_antidote×2 + charcoal×1 → potion_antidote×1 (60 tick, 炼金2)
   ├─ alchemist: make_poison         herb_poison×2 + oil_animal×1 → poison_vial×2 (80 tick, 炼金2)
   └─ alchemist: make_elixir_life    ginseng×1 + herb_mana×1 + dragon_blood×1 → elixir_life×1 (200 tick, 炼金4, 需 aether_forging)
   对应玩法：`heal` 神力可解瘟疫；`potion_antidote` 为瘟疫早期反制（医学/炼金双通道）
```

**链 5：羊毛 / 亚麻 → 布 → 衣（保暖、护甲与帆）**

```text
[corral 牧栏] --剪毛(牧人, 春/秋)--> wool(0.50)     [farm_plot] --grow_flax(春)--> flax(0.40)
   ├─ weaver: spin_wool   wool×2 → wool_cloth×1        (40 tick, 织工1)
   ├─ weaver: weave_linen flax×2 → linen×2             (40 tick, 织工1)
   ├─ weaver: weave_cloth hemp_fiber×2 → cloth×2       (40 tick, 织工1)
   ├─ tannery: tan_leather raw_hide×1 + bark×1 → leather×1 (50 tick, 制皮1)
   ├─ weaver: sew_tunic   cloth×2 + sinew×1 → linen_tunic×1 (40 tick, 裁缝1, 保暖1)
   ├─ weaver: sew_robe    cloth×3 + dye×1 → robe×1      (60 tick, 裁缝2)
   ├─ weaver: sew_armor_padded cloth×3 + wool×2 → padded_armor×1 (60 tick, 裁缝2)
   └─ weaver: make_sailcloth cloth×4 + rope×1 → sailcloth×1 (80 tick, 裁缝2) ──→ shipyard/dock
```

**链 6：种子 → 作物 → 食物 / 酒（农业—酿造—节庆）**

```text
seed_grain(0.30) --farm_plot 春/夏 100t--> grain×8 + straw×4 ──→ flour/bread（链 3）
                                         └─ brewery: brew_ale / brew_beer → ale/beer ──→ tavern/节庆（心情+）
seed_grape(1.20) --orchard 秋 300t--> fruit×8 ──┬─ 直接食用（营养0.7, 心情+2）
                                                 └─ brewery: make_wine fruit×3 → wine×1 (120 tick, 酿酒2) ──→ 祭祀/宴饮/贸易(Luxury)
seed_flax(0.25) --farm_plot 春 100t--> flax×4 + 回种1 ──→ linen/cloth（链 5）
seed_herb(0.80) --herb_garden 100t--> herb_common×3 (+herb_blood@100‰) ──→ 链 4
[apiary] honey ──→ make_mead（蜜酒）/ make_cake；[bee] 生态位与 `abundance` 神力联动
```

### 3.4 副产物、腐败与季节条件

- **副产物**：概率走 `stream(seed, Sys::CRAFT, site.0, tick, salt_of(kind)) % 1000 < permille`（确定性、可回放；禁全局 RNG，草案 07 §6.2）；同 tick 同设施同物品结果唯一。
- **腐败**：`spoil_at` 在 40 tick 经济周期结算；环境乘子（千分比）：`cold_cellar` 2000、盐渍/烟熏产物 3000、干燥气候（`desert/badlands` 或 `drought`）1500、露天 `stockpile` 667；损耗入守恒账本 `lost.spoiled`（草案 07 D-07-12）。
- **季节条件**：`grow_*` 类配方只在 `conditions.season` 匹配时推进；冬季（冬 300–400 tick）农田 `eff=0`（休耕）；`fish_weir` 冬季 50%；`shear_wool` 春/秋；`grow_grape` 秋；不满足条件时工单不生成（不是失败）。
- **天气条件**：`drought` 时 `grow_*` 效率 ×0.5（有 `cistern`/`aqueduct` 则 ×1.0）；`rain` 时 `bake_*`/`make_charcoal` 露天设施效率 ×0.8；`coldwave` 时 `tannery`/`brewery` 效率 ×0.85。

---

## 4. 科技与时代树

### 4.1 时代定义与进入条件（`eras.ron`，E0–E6，与 `CONTENT_WORLD_LORE.md` §2 一致）

时代是**政权级**（`Realm.era`）而非全球强制；世界时代 = 各政权按人口加权的众数，只影响 UI 徽记/音乐/天气主题与时代事件。进入条件由 `wb_sim::civ::check_era(realm, world) -> Eras{ready, missing}` 在年 400 tick 检查；推进只写 `Fact::EraAdvanced` 与 `Realm.era`，不改成员表、不凭空生成人口或物。**已进入的时代不回退**。

| EraId | id | 中文名 | 一句话定义 | 代表科技（本表 id） | 进入条件（人口 / 科技数 / 资源设施 / 信仰组织 / 其它）[设计初值，源: LORE §2.2] | 世界规则开关 |
|---:|---|---|---|---|---|---|
| 0 | `stone_age` | 石器时代 | 火、采集、狩猎与临时营地；无固定粮仓 | `fire_keeping`, `stone_tools`, `foraging`, `hunting`, `fishing`, `hide_working`, `oral_tradition` | 开局默认 | 固定 |
| 1 | `tribe_age` | 部落时代 | 定居长屋/帐篷、酋长与祭火；余粮与分工出现 | `settled_farming`, `pottery`, `herding`, `weaving`, `permanent_housing`, `masonry_basic`, `tribal_chiefdom`, `fire_ritual`, `brewing` | 单聚落 ≥12 名册成员（≥3 户）；已学科技 ≥2；火种建筑 1 + 存粮 ≥1 个经济周期（40 tick）；`shrine`/图腾 ≥1 或多数信仰 `Folk`；定居 ≥400 tick | 固定 |
| 2 | `bronze_age` | 青铜时代 | 冶炼、城墙、祭祀建制化；工坊与分工等级 | `smelting`, `bronze_tools`, `masonry`, `walled_town`, `bronze_weapons`, `organized_shrine`, `cistern_irrigation`, `glassmaking` | 人口 ≥60；已学科技 ≥6；工坊 L1 + 持续 `Ore` 供给（自产或贸易到达）；有圣地且 `favor ≥ 10` 或 `Faith.kind ≥ Organized`；至少 1 座住房升级；聚落等级 ≥ Village | 固定 |
| 3 | `classical_age` | 古典时代（铁器） | 铁器、文字、法典、学馆与常备军；帝国可能 | `iron_tools`, `iron_weapons`, `writing`, `code_of_law`, `academy`, `coinage`, `engineering`, `cavalry`, `alchemy`, `medicine` | 人口 ≥150；已学科技 ≥12；`academy` + 都城（Capital）+ 聚落数 ≥2；国教 `Organized` 且信徒 ≥30%；政体 `Kingdom` 或 `Republic/League`；`writing` 已学 | 固定 |
| 4 | `medieval_age` | 中世纪 | 封建契约、骑士/重甲、大庙或教堂、行会与纹章 | `feudalism`, `heavy_cavalry`, `guilds`, `cathedral`, `printing`, `crossbow`, `mechanical_mill`, `banking` | 人口 ≥300；已学科技 ≥20；城墙 + 大庙/大祭坛；`Weapon` 稳定产出；`state_faith` 已设且 `favor ≥ 20`；`Realm.rank ≥ Kingdom`；至少 1 个附庸/骑士团或等价 `heavy_cavalry` | 固定（默认终局时代） |
| 5 | `steam_age` | 蒸汽时代（可选） | 煤铁、蒸汽机、铁路与工厂；城市人口爆发 | `steam_engine`, `steel`, `railway`, `factory`, `firearms`, `coal_mining`, `sanitation` | 人口 ≥800（或都城 ≥ City）；已学科技 ≥30；`Ore + Ingot` 累计 ≥400 且工坊 L3；大学/学馆 L2；`favor ≥ 30` 或世俗化（`piety ≤ 0` 亦可）；`ingenuity` 发现已解锁 | `world_rule.era_steam`，默认 **false** |
| 6 | `mythic_age` | 灵能·神话复兴（可选） | 神迹常态化、圣地扩建、神使巡游、古物复兴 | `consecrated_lands`, `avatar_path`, `relic_craft`, `myth_accord`, `oracle`, `aether_forging` | 人口 ≥400；已学科技 ≥20；圣地 ≥1 + 持有 `Relic ≥ 1`；`favor ≥ 60`；信仰多样性 ≥2 且至少 1 次 `Fact::MiracleWitnessed`；`Era ≥ classical_age` | `world_rule.era_mythic`，默认 **false**（需 `no_deities=false`） |

> 时代事件（`era_events.ron`，见 LORE §2.3）：`first_fire`、`first_burial`、`tribe_formed`、`first_harvest`、`first_raid`、`first_bronze_pour`（`smelt_bronze` 完成）、`first_wall`、`shrine_raised`、`law_proclaimed`、`academy_founded`、`first_coin`、`crown_anointed`、`guild_charter`、`holy_war_called`、`first_engine`、`first_rail`、`miracle_renewal`、`avatar_walks`。科技与时代只是这些事件的**数据触发条件**，事件效果仍走既有系统。

### 4.2 科技字段（`TechDef`）

| 字段 | 类型 | 必填 | 语义 / 取值 | 校验 |
|---|---|---|---|---|
| `id` | `TechId` | 是 | 全局唯一；`领域_对象` | 唯一 |
| `name_zh` | `String` | 是 | 基准中文名（可被文化变体覆盖） | ≤10 字 |
| `era` | `EraId` | 是 | 所属时代 E0–E6 | 0..=6 |
| `requires` | `[TechId]` | 否 | 前置科技（DAG 边）；空 = 根节点 | 全部存在；无环（Kahn） |
| `cost` | `TechCost{points, items}` | 是 | 研究点 + 一次性资源（千分比整数） | `points ∈ 15..=300` |
| `learn` | `LearnReq{facility, facility_level, learners, skill, min_skill}` | 是 | 学习设施/等级、在场学习者数、技能门槛 | 设施存在；`learners ∈ 1..=4` |
| `unlocks` | `Unlocks` | 是 | `buildings[], recipes[], jobs[], items[], units[], policies[], powers{}, work_mult, maintenance, enables_era` | 引用存在；`work_mult ∈ 1000..=2000` |
| `knowledge_req` | `u16` | 否 | 聚落知识（0–1000）门槛，默认 0 | — |
| `discovery` | `Option<DiscoveryReq>` | 否 | 事件/贸易/征服/机遇发现条件（`DiscoveryDef`） | — |
| `names` | `Option<[RaceNameVariant]>` | 否 | 文化/种族命名变体（§4.4） | 前缀/后缀在词表内 |

### 4.3 科技总表（55 项，按时代）

> 列说明：**前置** = `requires`；**学习** = `设施 Lx / 学习者数 / 技能门槛`；**研究点** = `cost.points`（另需 `cost.items` 时在括号内写材料，如 `+木16+矿12`）；**解锁** = 建筑 / 配方 / 职业 / 单位 / 政策 / 神力效率（`powers` 千分比，如 `fire 1150` = 神力效率 ×1.15，实现取“效果千分比”）。`work_mult` 为全局工作乘子（千分比，默认 1000）。

#### E0 石器时代（7 项）

| id | 中文名 | 前置 | 学习 | 研究点 | 解锁 |
|---|---|---|---|---|---|
| `fire_keeping` | 守火 | — | `campfire` L1 / 1 / firekeeping 0 | 20 | 建筑 `campfire`；配方 `roast_meat, make_firewood, make_torch, make_tea`；职业 `campfire_keeper`；神力 `fire 1100` |
| `stone_tools` | 石器 | `fire_keeping` | `workshop` L1 / 1 / carpentry 0 | 25 | 建筑 `minehead, lumber_camp`；配方 `forge_stone_axe, forge_stone_pick`；工具 `stone_axe, stone_pick, stone_hammer`；职业 `miner, lumberjack` |
| `foraging` | 采集 | — | `campfire` L1 / 1 / foraging 0 | 15 | 职业 `forager, herbalist`；可采集物 `berries, root_veg, mushroom, flax, hemp_fiber, clay, sand, salt, resin, bark` |
| `hunting` | 狩猎 | `stone_tools` | `campfire` L1 / 1 / hunting 0 | 20 | 职业 `hunter`；建筑 `trap_works, beast_pen, bone_tent`；工具 `spear_tool`；单位 `hunter` |
| `fishing` | 渔业 | `stone_tools` | `weir` L1 / 1 / fishing 0 | 20 | 建筑 `weir, dock, reef_hall`；配方 `fish_weir`；职业 `fisher`；工具 `fishing_net` |
| `hide_working` | 制皮 | `hunting` | `campfire` L1 / 1 / leatherwork 0 | 20 | 建筑 `tent, tannery`；配方 `tan_leather`；护甲 `hide_armor, leather_cap`；职业 `tanner` |
| `oral_tradition` | 口传 | `fire_keeping` | `campfire` L1 / 2 / lore 0 | 20 | 建筑 `shrine, totem, cemetery`；物品 `totem_ancestor`；职业 `shaman`；允许 `Folk` 信仰；政策 `oral_law` |

#### E1 部落时代（9 项）

| id | 中文名 | 前置 | 学习 | 研究点 | 解锁 |
|---|---|---|---|---|---|
| `settled_farming` | 定居农耕 | `foraging, stone_tools` | `campfire` L1 / 2 / farming 0 | 40 (+木8) | 建筑 `farm_plot, orchard, granary, mill, bakery`；配方 `grow_grain, grow_flax, grow_vegetable, grow_grape, mill_flour, bake_bread, make_cheese, make_pemmican, make_cake`；职业 `farmer, miller, baker`；`enables_era: tribe_age` |
| `pottery` | 陶器 | `fire_keeping` | `workshop` L1 / 1 / pottery 0 | 30 | 建筑 `pottery, kiln`；配方 `make_pottery, make_brick`；物品 `porcelain`；职业 `potter` |
| `herding` | 畜牧 | `hunting` | `corral` L1 / 1 / animal_handling 0 | 35 | 建筑 `corral, yurt, apiary, hatchery, mammoth_pen`；配方 `shear_wool, milk_animal, make_kumis`；职业 `herder, beastmaster` |
| `weaving` | 纺织 | `hide_working, settled_farming` | `weaver` L1 / 1 / weaving 0 | 35 | 建筑 `weaver`；配方 `spin_wool, weave_cloth, weave_linen, make_felt, make_sailcloth, make_rope, sew_tunic, sew_robe, sew_fur_cloak, sew_armor_padded, make_bandage`；职业 `weaver` |
| `permanent_housing` | 定居长屋 | `settled_farming, masonry_basic` | `workshop` L1 / 2 / carpentry 1 | 40 | 建筑 `house_small, house_large, longhouse, tree_dwelling`；升级链 `hut→house_small→house_stone→house_large` |
| `masonry_basic` | 夯土砌筑 | `stone_tools` | `quarry` L1 / 1 / masonry 0 | 30 | 建筑 `quarry, storehouse, round_tent`；配方 `cut_stone, make_charcoal, make_lime`；职业 `quarryman` |
| `tribal_chiefdom` | 酋邦 | `oral_tradition, settled_farming` | `town_hall` L1 / 2 / governing 1 | 45 | 建筑 `town_hall`；政策 `chiefdom, tribute`；职业 `tax_collector`；政体 `Chiefdom`；`enables_era: tribe_age` |
| `fire_ritual` | 祭火 | `oral_tradition, fire_keeping` | `shrine` L1 / 1 / religion 1 | 30 | 建筑 `hearth_shrine`；物品 `totem_hearth`；配方 `make_totem_hearth`；允许 `Organized` 信仰；神力 `fire 1150, bless 1100` |
| `brewing` | 酿造 | `settled_farming, pottery` | `brewery` L1 / 1 / brewing 0 | 30 | 建筑 `brewery`；配方 `brew_ale, brew_beer, make_wine, make_mead`；物品 `ale, beer`；职业 `brewer` |

#### E2 青铜时代（8 项）

| id | 中文名 | 前置 | 学习 | 研究点 | 解锁 |
|---|---|---|---|---|---|
| `smelting` | 冶炼 | `masonry_basic, fire_keeping` | `forge` L1 / 2 / smelting 1 | 60 (+木12+矿10) | 建筑 `forge, burning_forge, ember_vault`；配方 `smelt_copper, smelt_tin, smelt_bronze, smelt_iron, make_cart`；职业 `smelter`；物品 `ingot_copper, ingot_tin` |
| `bronze_tools` | 青铜工具 | `smelting, stone_tools` | `forge` L1 / 2 / smithing 1 | 70 | 工具升级；`work_mult: 1300`（工艺类）；物品 `ingot_bronze`；解锁青铜兵种前置 |
| `masonry` | 砌筑 | `masonry_basic` | `quarry` L2 / 2 / masonry 2 | 55 | 建筑 `house_stone, kiln, cold_cellar, deep_hall`；配方 `make_brick, make_lime`；`work_mult: 1100`（建造） |
| `walled_town` | 城墙 | `masonry, bronze_tools` | `quarry` L2 / 2 / masonry 2 | 70 | 建筑 `stone_wall, gate`；政策 `fortify`；单位 `militia, spearman` |
| `bronze_weapons` | 青铜兵器 | `bronze_tools` | `forge` L1 / 2 / smithing 2 | 70 | 建筑 `barracks, armory`；配方 `forge_bronze_sword`；物品 `bronze_sword, bronze_axe, bronze_cuirass, round_shield`；单位 `bronze_infantry, archer` |
| `organized_shrine` | 建制祭祀 | `fire_ritual, masonry_basic` | `temple` L1 / 2 / religion 2 | 65 | 建筑 `temple, sun_altar, sun_dais, tide_shrine, dragon_shrine`；`Faith.kind` 可升 `Organized`；神力 `bless 1100, consecrate 1100` |
| `cistern_irrigation` | 水窖灌溉 | `settled_farming, masonry_basic` | `cistern` L1 / 1 / masonry 1 | 50 | 建筑 `cistern`；`drought` 下农田效率不减；`work_mult: 1050`（农业） |
| `glassmaking` | 玻璃 | `pottery, smelting` | `kiln` L1 / 1 / glassmaking 0 | 45 | 配方 `make_glass`；物品 `glass, perfume`；`work_mult: 1100`（奢侈品） |

#### E3 古典时代（10 项）

| id | 中文名 | 前置 | 学习 | 研究点 | 解锁 |
|---|---|---|---|---|---|
| `iron_tools` | 铁器 | `bronze_tools, smelting` | `forge` L2 / 3 / smelting 2 | 90 (+木16+矿12) | 建筑 `smithy`；配方 `forge_iron_axe, forge_iron_pick, forge_iron_spear, make_longbow`；职业 `blacksmith`；`work_mult: 1400`（工艺类） |
| `iron_weapons` | 铁兵 | `iron_tools, bronze_weapons` | `smithy` L1 / 3 / smithing 3 | 100 | 配方 `forge_iron_sword, forge_chainmail`；物品 `iron_sword, iron_spear, iron_helmet, scale_armor`；单位 `legionary`；`work_mult: 1100`（军事） |
| `writing` | 文字 | `tribal_chiefdom, pottery` | `workshop` L2 / 2 / lore 1 | 80 | 配方 `make_paper, make_ink, make_clay_tablet, make_map`；物品 `paper, ink, clay_tablet, scroll_basic`；`work_mult: 1100`（研究） |
| `code_of_law` | 法典 | `writing, tribal_chiefdom` | `town_hall` L1 / 2 / law 1 | 100 (+纸8) | 建筑 `court_house, palace, amphitheater`；配方 `write_codex`；物品 `codex_law`；政策 `law_code`；稳定度 +5；触发 `law_proclaimed` |
| `academy` | 学馆 | `writing` | `academy` L1 / 3 / lore 2 | 110 (+纸12+石8) | 建筑 `academy`；职业 `scholar, teacher`；`work_mult: 1250`（研究）；触发 `academy_founded` |
| `coinage` | 铸币 | `smelting, writing` | `mint` L1 / 2 / minting 1 | 90 (+铜锭4) | 建筑 `mint`；配方 `mint_coin, mint_gold_coin, make_jewelry`；物品 `coin, coin_gold`；解锁 T2 贸易/工资；触发 `first_coin` |
| `engineering` | 工程 | `masonry, iron_tools` | `quarry` L2 / 3 / masonry 3 | 120 (+木20+石20) | 建筑 `bridge, aqueduct, colosseum`；政策 `public_works`；`work_mult: 1150`（建造） |
| `cavalry` | 骑兵 | `herding, bronze_weapons` | `stable` L1 / 2 / riding 1 | 80 | 建筑 `stable`；单位 `lancer, horse_archer`；`work_mult: 1100`（军事） |
| `alchemy` | 炼金 | `glassmaking, writing` | `alchemist` L1 / 2 / alchemy 1 | 90 (+玻璃2) | 建筑 `alchemist`；配方 `make_potion_heal, make_potion_antidote, make_potion_fever, make_poison, make_fire_flask`；职业 `alchemist` |
| `medicine` | 医道 | `writing, settled_farming` | `shrine` L1 / 1 / medicine 1 | 85 (+草8) | 职业 `healer, caretaker`；配方 `make_salve` 效率 +20%；政策 `quarantine`；神力 `heal 1100` |

#### E4 中世纪（8 项）

| id | 中文名 | 前置 | 学习 | 研究点 | 解锁 |
|---|---|---|---|---|---|
| `feudalism` | 封建 | `code_of_law, iron_weapons` | `keep` L1 / 3 / governing 2 | 140 (+铁锭6) | 建筑 `manor, keep`；政策 `fief, feudal_levy`；单位 `knight`；政体 `Kingdom` |
| `heavy_cavalry` | 重骑 | `cavalry, iron_weapons` | `stable` L2 / 3 / riding 3 | 150 (+铁锭10) | 配方 `forge_plate`；物品 `plate_armor, war_hammer, lance`；单位 `knight, heavy_cavalry`；`work_mult: 1100`（军事） |
| `guilds` | 行会 | `coinage, iron_tools` | `workshop` L2 / 3 / smithing 3 | 150 (+木16+铁4) | 建筑 `warehouse_large`；`work_mult: 1600`（工艺类）；政策 `guild_charter`；触发 `guild_charter` 事件 |
| `cathedral` | 大庙 | `organized_shrine, masonry` | `temple` L2 / 4 / religion 3 | 160 (+石24+大理石6) | 建筑 `cathedral`；政策 `state_faith`；神力 `bless 1200, consecrate 1150` |
| `printing` | 印刷 | `writing, academy` | `printing_house` L1 / 2 / lore 3 | 130 (+纸10) | 建筑 `printing_house, library`；配方 `make_scroll`；物品 `book_herbal, book_craft, book_star, book_holy`；`work_mult: 1150`（研究） |
| `crossbow` | 弩 | `iron_tools, engineering` | `smithy` L1 / 2 / carpentry 2 | 100 (+铁锭4) | 配方 `forge_crossbow`；物品 `crossbow, bolt`；单位 `crossbowman`；建筑防御 + |
| `mechanical_mill` | 机械磨坊 | `engineering, settled_farming` | `mill` L1 / 2 / carpentry 2 | 110 (+木12+铁锭2) | `mill` 效率 `work_mult: 1500`（磨粉）；`bakery` 效率 +10% |
| `banking` | 钱庄 | `coinage, writing` | `mint` L1 / 2 / accounting 2 | 130 (+金锭1) | 解锁 T2 商队信贷/贸易路线；`caravanserai` 容量 +50%；政策 `tariff`；`work_mult: 1200`（贸易） |

#### E5 蒸汽时代（7 项，可选；`world_rule.era_steam`）

| id | 中文名 | 前置 | 学习 | 研究点 | 解锁 |
|---|---|---|---|---|---|
| `steam_engine` | 蒸汽机 | `mechanical_mill, iron_tools` | `workshop` L3 / 4 / smithing 4 | 200 (+钢4+铁锭8) | 建筑 `factory`；政策 `steam_power`；`work_mult: 1200`（工业） |
| `steel` | 钢 | `steam_engine, iron_tools` | `forge` L2 / 3 / smelting 4 | 180 (+煤16) | 配方 `smelt_steel`；物品 `ingot_steel`；`work_mult: 1250`（冶炼） |
| `railway` | 铁路 | `steam_engine, engineering` | `factory` L1 / 3 / masonry 3 | 220 (+钢8+铁锭10) | 建筑 `rail`；触发 `first_rail`；贸易路线成本 −40% |
| `factory` | 工厂 | `steam_engine, guilds` | `workshop` L3 / 4 / carpentry 3 | 210 (+砖16+钢4) | 建筑 `factory`；批量配方 ×2；`work_mult: 1400`（工艺类） |
| `firearms` | 火器 | `steam_engine, iron_weapons` | `smithy` L2 / 3 / smithing 4 | 200 (+钢6+煤8) | 物品 `fire_lance, cannon, powder_keg`；单位 `line_infantry, artillery`；`work_mult: 1150`（军事） |
| `coal_mining` | 煤铁开采 | `steam_engine, masonry` | `minehead` L2 / 3 / mining 3 | 170 (+铁镐4) | `coal` 产出 +50%；深层矿；`smelt_steel` 效率 +15% |
| `sanitation` | 公共卫生 | `medicine, masonry` | `town_hall` L2 / 2 / medicine 3 | 160 (+石灰12) | 建筑 `infirmary`；瘟疫死亡率 −30%；`work_mult: 1200`（医疗） |

#### E6 灵能·神话复兴（6 项，可选；`world_rule.era_mythic` 且 `no_deities=false`）

| id | 中文名 | 前置 | 学习 | 研究点 | 解锁 |
|---|---|---|---|---|---|
| `consecrated_lands` | 圣地 | `cathedral, code_of_law` | `temple` L2 / 4 / religion 4 | 240 (+大理石10+灵晶4) | 建筑 `avatar_shrine, consecrated_sanctum`；神力 `consecrate 1300, bless 1250` |
| `avatar_path` | 神使道 | `consecrated_lands, writing` | `avatar_shrine` L1 / 3 / religion 4 | 260 (+符文石4) | 建筑 `myth_gate`；`summon_myth` 冷却 −30%；单位 `avatar`；神力 `summon_myth 1200` |
| `relic_craft` | 古器重铸 | `consecrated_lands, coinage` | `relic_vault` L1 / 3 / lore 4 | 260 (+灵尘4+金锭2) | 建筑 `relic_vault`；可重铸 `relic_*`；神力 `relic_grant 1100` |
| `myth_accord` | 神话契约 | `avatar_path, herding` | `roost_tower` L1 / 3 / religion 4 | 280 (+龙蜕1) | 建筑 `roost_tower`；单位 `wyvern_rider`；神力 `summon_myth 1250` |
| `oracle` | 神谕 | `consecrated_lands, writing` | `temple` L2 / 3 / religion 4 | 220 (+圣典1) | 政策 `oracle`；灾害预警 +100 tick；神力 `inspire 1200` |
| `aether_forging` | 灵锻 | `relic_craft, steel` | `forge` L3 / 4 / smithing 5 | 300 (+灵晶8+钢6) | 配方 `make_elixir_life, magic_glaive, rune_stone`；物品 `aether_dust, rune_stone, magic_glaive`；`work_mult: 1300` |

### 4.4 科技命名前后缀与文化变体

**规则**：`id` 与 `name_zh` 为基准（学院/通用语）；每种文化可在 `TechDef.names` 提供 `prefix + root + suffix` 变体，渲染时 `name = prefix + root_zh + suffix`，id 不变（存档/事件/外键永用 id）。`loc.tech.<id>.name` 为兜底；变体缺失时回退基准名。科技名长度 3–8 字；不得与建筑/物品重名。

| 文化/种族（NameBase） | 前缀词表（领域） | 后缀词表（体裁） | 示例变体（对应 tech id） |
|---|---|---|---|
| 炉民 `nb_hearth_zh` | 耕、织、冶、礼、律、学 | 术、法、制、典 | 冶铁术（`iron_tools`）、礼法典（`code_of_law`）、耕织制（`settled_farming`）、守火法（`fire_keeping`） |
| 逐水民 `nb_nomad_zh` | 牧、雷、风、骑、帐 | 法、约、礼 | 牧马法（`herding`）、雷鼓礼（`fire_ritual`）、骑风术（`cavalry`） |
| 沙商民 `nb_dune_zh` | 契、算、泉、铸、驿 | 术、约、制 | 铸币制（`coinage`）、水窖术（`cistern_irrigation`）、商契约（`banking`） |
| 矮人 `nb_dwarf_norse` | 锻、铭、契、山、炉 | 法、约、诀 | 锻铁法（`iron_tools`）、山契约（`masonry`）、铭炉诀（`smelting`） |
| 精灵 `nb_elf_syl` | 林、息、岁、叶、星 | 诀、礼、典 | 林息诀（`fire_ritual`）、岁历典（`writing`）、叶织礼（`weaving`） |
| 兽人 `nb_wild_tongue` | 裂、血、鼓、战、骨 | 祭、法、道 | 血鼓战道（`bronze_weapons`）、裂骨祭（`hunting`） |
| 哥布林 `nb_wild_tongue` 变体 | 拾、巧、坑、陷、机 | 窍、法 | 拾荒窍（`foraging`）、陷阱法（`hunting`）、坑机术（`engineering`） |
| 海民 `nb_sea_poly` | 潮、渊、帆、珠、汐 | 礼、术、歌 | 潮汐礼（`fishing`）、帆航术（航海）、珠贝歌（`glassmaking`） |
| 蜥蜴人 `nb_lizard_swamp` | 日、泥、鳞、卵、沙 | 祭、法 | 日轮祭（`organized_shrine`）、泥耕法（`settled_farming`） |
| 半人马 `nb_nomad_zh` 变体 | 风、蹄、星、草、弓 | 礼、术、歌 | 星象歌（`writing`）、竞风礼（`cavalry`） |
| 巨民 `nb_giant_frost` | 霜、石、骨、山、歌 | 歌、法、誓 | 霜骨歌（`oral_tradition`）、石环誓（`masonry_basic`） |
| 龙裔 `nb_dragon_high` | 焰、蜕、脉、鳞、炉 | 仪、典、约 | 龙焰仪（`smelting`）、蜕骨典（`relic_craft`）、脉炉仪（`steam_engine` 变体） |
| 通用/学院 `nb_common_lat` | 冶铸、法典、工程、医道 | 学、术、论 | 冶铸论（`smelting`）、法典学（`code_of_law`）、工程术（`engineering`） |

> **校验**：`validate()` 检查 `names` 的前缀/后缀均在该文化 `NameBase.lexicon` 或 `tech_affix` 词表内；每个时代至少 2 个变体示例；禁止变体名与建筑/物品 `name_zh` 冲突。内容生产时可按「文化 × 科技」批量生成变体表（54 科技 × 12 文化 ≈ 648 条文本，进本地化键 `loc.tech.<id>.name@<race>`）。

### 4.5 解锁条件汇总（人口 / 建筑 / 资源 / 信仰 / 研究点）与发现机制

| 条件类 | 作用点 | 阈值示例（`[设计初值]`） | 数据位置 |
|---|---|---|---|
| 人口 | 时代进入 / 部分科技 | `tribe_age` ≥12；`bronze_age` ≥60；`classical_age` ≥150；`medieval_age` ≥300；`steam_age` ≥800；`mythic_age` ≥400 | `eras.ron.enter_reqs` |
| 建筑 | 科技学习设施 + 等级；时代设施条件 | `learn.facility` + `facility_level`；`bronze_age` 需工坊 L1；`classical_age` 需 `academy`+都城；`medieval_age` 需城墙+大庙；`steam_age` 需工坊 L3 | `tech.ron.learn`；`eras.ron` |
| 资源 | 科技 `cost.items`；时代资源累计 | 例：`iron_tools` 木16+矿12；`steam_age` `Ore+Ingot ≥400` | `tech.ron.cost`；`eras.ron` |
| 信仰 | 时代/科技 | `bronze_age`：圣地 + `favor ≥10` 或 `Organized`；`medieval_age`：`state_faith` + `favor ≥20`；`mythic_age`：`favor ≥60` + 持有 `Relic ≥1` | `eras.ron`；`faiths.ron` |
| 研究点 | 科技学习进度 | `learn_tick`：每 tick 每名在场合格学习者 `+= craft_skill`（0–10）；达 `cost.points` 且材料齐 → 解锁；年 400 tick 汇总 | 草案 08 §3；`wb_sim::tech` |
| 知识 | 科技门槛（可选） | `knowledge_req` 0–1000；由学馆/图书馆累计 | `tech.knowledge_req` |
| 发现（Discovery） | 绕过 DAG 的旁路解锁 | `DiscoveryDef{id, requires_tech, trigger: Event/Trade/Conquest/Chance, weight}`；例：目睹火山→`pyromancy`；雷击幸存→`lightning_omen`；商路→`crop_exchange`；目睹陨石→`curiosity`（`origin_starfall`） | `discoveries.ron`；`TechState.discoveries: BitSet` |
| 技术扩散 | 贸易回执/征服 | 低等级聚落向高等级聚落扩散；`stream(seed, CULTURE, min(a,b), tick, SALT_TECH_DIFF)` 判定 | 草案 08 §3；C-09 |

> **硬约束**：设施必须属于本聚落、完工且 `durability > 0`；学习者必须是本聚落成员且人在设施格；数量不足不涨点；缺前置直接短路；`work_ticks = base × 1000 / tech_mult`（千分比整数除）；维护扣不出 → 设施耐久下降 → 耐久归零 → 以它为条件的 `derived.tech` 项清零（草案 08 §3）。

---

## 5. 职业与工作（≥30 种；本版 52）

### 5.1 `JobDef` 字段与 `JobKind` / `JobStep` 对齐（C-01）

职业是**纯数据模板**：它不引入新的 AI 范式，只声明「哪种工单、在哪个设施、要什么技能、按什么 `JobStep` 序列执行、产出什么、晋升到哪」。可见个体（≤约 2,000）沿用 C-01 的「效用/权重选择 + 纯数据 Job（阶段枚举）+ 按 `JobKind` 分桶 driver + 声明式预留」；`JobDef` 只是工单生成器与技能/职业匹配的查表来源。

**`JobKind` 粗粒度桶（28 个，`validate()` 闭集；桶数 ≤32 以保证 driver 分桶表定长）**：
`Gather, Forage, Farm, Harvest, Hunt, Fish, Log, Mine, Quarry, Haul, Build, Craft, Cook, Brew, Heal, Research, Pray, Patrol, Fight, Trade, Care, Tame, Study, Govern, Teach, Perform, Sail, Guard`。
> 细分「工种」不新增 `JobKind`：由 `JobDef.skill`（如 `milling/baking/smithing/weaving/tailoring`）与 `RecipeDef.facility` 区分；这样工单桶/匹配矩阵规模与 20 章生物规则桶解耦。

**`JobStep`（与 `research-humans-…md:339-405` 完全一致）**：
`GoTo(TargetRef)`, `PickUp{lot, from, qty}`, `Haul{to, qty}`, `HandOver{to, qty}`, `Work{ticks, tool, skill}`, `Craft{recipe, count}`, `WaitFor{cond, timeout}`, `Release(TargetRef)`。

**`JobDef` 字段表**：

| 字段 | 类型 | 必填 | 语义 / 取值 | 校验 |
|---|---|---|---|---|
| `id` | `JobId` | 是 | 全局唯一；工种名 | 唯一 |
| `name_zh` | `String` | 是 | 中文名 | ≤6 字 |
| `kind` | `JobKind` | 是 | 28 桶之一（驱动 `jobs_by_kind` 索引） | 枚举 |
| `buildings` | `[BuildingId]` | 否 | 可执行设施；空 = 野外/任意 | 存在 |
| `skill` | `(SkillId, u8)` | 是 | 主技能与最低等级（0–10） | 技能存在；`min ≤ 10` |
| `steps` | `[JobStep]` | 是 | 有序步骤模板；`Craft{recipe}` 引用 `RecipeDef` | 非空；引用存在 |
| `tool` | `Option<ToolKind>` | 否 | 需要的工具（`ReserveTarget::Tool`） | 枚举 |
| `xp_per_action` | `u16` | 是 | 每完成一次动作的技能 XP（1–20；技能等级 XP 0–1000） | 范围 |
| `promote_to` | `[JobId]` | 否 | 晋升链（技能达门槛 + 空缺/效用选择） | 无环 |
| `needs` | `[(ItemId, u16)]` | 否 | 开工前自备/领取的消耗（如 `torch`、`potion`） | 存在 |
| `produces` | `[ItemId]` | 否 | 产出物（供 UI 与测试断言） | 存在 |
| `races` | `[RaceId]` | 否 | 种族专属职业；空 = 全族 | 引用 `races.ron` |
| `priority` | `u8` | 是 | 基础工单优先级（0–255；饥饿/火/救人走硬抢占不经匹配） | 范围 |

### 5.2 技能、经验与晋升链

- **技能表（`SkillId`，43 个，`skills.ron` 注册，可扩展）**：`farming, foraging, hunting, fishing, logging, mining, masonry, carpentry, smithing, smelting, cooking, brewing, butchering, tanning, weaving, tailoring, pottery, glassmaking, herbalism, alchemy, medicine, animal_handling, combat, archery, riding, sailing, trade, research, lore, religion, performance, governing, law, accounting, building, gemcutting, shipbuilding, trapping, scavenging, firekeeping, cartography, milling, minting`。
- **等级与经验**：`skills: BTreeMap<SkillId, u8>`（0–10；XP 0–1000，每级 100 XP；`research-humans-…md:1107`）。等级档：学徒 0–2 / 熟手 3–5 / 师傅 6–8 / 宗师 9–10。
- **经验来源**：每完成 `JobStep::Work/Craft` 一次 `xp += xp_per_action × (1000 + morale_bonus) / 1000`（确定性整数）；`xp ≥ 1000 → level += 1, xp −= 1000`（封顶 10）。
- **晋升**：`promote_to` 只是候选池；个体是否转岗由效用/权重（技能匹配、收入、需求、文化偏好）与岗位空缺决定，不由 `JobDef` 强制；`JobRole` 由「缺口 × 价格 × 技能」驱动（`research-humans-…md:781`）。
- **派工评分**（八因子，千分比整数，草案 07 §3.3）：`skill 30 / travel 20 / danger 15 / hunger 10 / urgency 15 / wait 10 / tool 5 / role 5`；候选桶 + Top-K + 每 tick 每 `(priority, kind)` ≤20×20 有界匈牙利匹配（贪心回退，`Matcher` 可替换）；`wait_full = 400`；抢占冷却 40 tick；预留 TTL 400 tick、16 tick 巡检。

### 5.3 职业总表（52 个）

> 列说明：**JobKind** = 驱动桶；**建筑** = 所属设施（`—` = 野外/任意）；**技能(门槛)** = `SkillId min`；**JobStep 模板** = 有序步骤（简写：`GoTo→Work→Haul→HandOver`，`Craft(r)` 表示按配方 `r` 制作）；**产出 / 需求** = 主要产出或开工条件；**晋升链**。

| id | 中文名 | JobKind | 建筑 | 技能(门槛) | JobStep 模板 | 产出 / 需求 | 晋升链 |
|---|---|---|---|---|---|---|---|
| `forager` | 采集者 | Forage | — | foraging 0 | `GoTo(cell) → Work{20, skill} → HandOver(store)` | `berries/root_veg/mushroom/flax/hemp_fiber` | `herbalist` |
| `hunter` | 猎手 | Hunt | — | hunting 0 | `GoTo(prey) → Work{40, tool:spear/bow} → Haul(carcass) → HandOver` | `raw_meat/raw_hide/bone/sinew`；需 `spear_tool` 或弓 | `trapper`、`archer` |
| `fisher` | 渔夫 | Fish | `weir`、`dock` | fishing 0 | `GoTo(water) → Work{30, tool:net} → HandOver` | `fish`；需邻水 | `navigator` |
| `pearl_diver` | 采珠人 | Gather | — | sailing 1 | `GoTo(reef) → Work{60, skill} → HandOver` | `pearl`、`coral_carving` 原料（海民） | `trader` |
| `lumberjack` | 伐木工 | Log | `lumber_camp` | logging 0 | `GoTo(tree) → Work{12, tool:axe} → Haul(log) → HandOver` | `log/hardwood`；斧使工步 12→6 | `carpenter` |
| `miner` | 矿工 | Mine | `minehead` | mining 0 | `GoTo(vein) → Work{20, tool:pick} → Haul(ore) → HandOver` | `ore_*/coal/stone` | `smelter` |
| `quarryman` | 采石工 | Quarry | `quarry` | masonry 0 | `GoTo(rock) → Work{18, tool:pick} → Haul(stone) → HandOver` | `stone/marble/granite/slate` | `builder` |
| `farmer` | 农夫 | Farm | `farm_plot`、`orchard` | farming 0 | `GoTo(field) → Work{犁/播/锄/收, 季节} → HandOver` | `grain/flax/root_veg/fruit`；`plow` +25% | `miller`、`baker` |
| `herder` | 牧人 | Tame | `corral` | animal_handling 0 | `GoTo(corral) → Care{10} → HandOver` | `wool/milk/meat/hide`；`Craft(shear_wool/milk_animal)` | `beastmaster` |
| `beekeeper` | 蜂农 | Harvest | `apiary` | farming 0 | `GoTo(apiary) → Work{15} → HandOver` | `honey/wax` | `herder` |
| `herbalist` | 采药人 | Forage | `herb_garden` | herbalism 1 | `GoTo(cell) → Work{25, skill:herbalism} → HandOver` | `herb_*`；药效 +10% | `alchemist` |
| `trapper` | 陷阱师 | Hunt | `trap_works` | trapping 1 | `GoTo(trap) → Work{20} → HandOver` | `hide/meat`；狩猎产出 +15% | `hunter` |
| `scavenger` | 拾荒者 | Gather | `scrap_pit` | scavenging 0 | `GoTo(ruin) → Work{20} → HandOver` | 回收 `Tool/Ore`（50% 返还） | `blacksmith` |
| `miller` | 磨坊工 | Craft | `mill` | milling 0 | `GoTo(mill) → Craft(mill_flour) → HandOver` | `flour` | `baker` |
| `baker` | 面包师 | Cook | `bakery` | cooking 1 | `GoTo(bakery) → Craft(bake_bread/make_cake) → HandOver` | `bread/cake` | `cook` |
| `cook` | 厨师 | Cook | `kitchen` | cooking 1 | `GoTo(kitchen) → Craft(cook_stew/roast_meat/…) → HandOver` | `stew/cooked_meat/cheese/pemmican` | `baker`（互转） |
| `brewer` | 酿酒师 | Brew | `brewery` | brewing 1 | `GoTo(brewery) → Craft(brew_ale/…) → HandOver` | `ale/beer/wine/mead` | `cook` |
| `butcher` | 屠夫 | Craft | `kitchen`、`corral` | butchering 1 | `GoTo(pen) → Craft(slaughter) → HandOver` | `raw_meat/raw_hide/bone/sinew`；需活畜 | `cook` |
| `tanner` | 鞣皮匠 | Craft | `tannery` | tanning 1 | `GoTo(tannery) → Craft(tan_leather) → HandOver` | `leather/fur` | `weaver` |
| `weaver` | 织工 | Craft | `weaver` | weaving 1 | `GoTo(weaver) → Craft(spin_wool/weave_cloth/…) → HandOver` | `cloth/linen/wool_cloth/felt/sailcloth` | `tailor` |
| `tailor` | 裁缝 | Craft | `weaver` | tailoring 2 | `GoTo(weaver) → Craft(sew_tunic/sew_robe/…) → HandOver` | `linen_tunic/robe/fur_cloak/padded_armor` | `weaver`（互转） |
| `carpenter` | 木匠 | Craft | `carpenter`、`sawmill` | carpentry 1 | `GoTo(shop) → Craft(saw_plank/make_arrow/…) → HandOver` | `plank/arrow/bow/shield/furniture/cart` | `builder` |
| `smelter` | 冶炼工 | Craft | `forge`、`ember_vault` | smelting 1 | `GoTo(forge) → Craft(smelt_bronze/smelt_iron/…) → HandOver` | `ingot_copper/tin/bronze/iron/steel` | `blacksmith` |
| `blacksmith` | 铁匠 | Craft | `smithy`、`forge` | smithing 2 | `GoTo(smithy) → Craft(forge_iron_sword/…) → HandOver` | `axe/pick/iron_sword/chainmail/plate_armor` | `jeweler` |
| `potter` | 陶匠 | Craft | `pottery` | pottery 1 | `GoTo(pottery) → Craft(make_pottery) → HandOver` | `porcelain`（Luxury） | `glassmaker` |
| `glassmaker` | 玻璃匠 | Craft | `kiln` | glassmaking 1 | `GoTo(kiln) → Craft(make_glass) → HandOver` | `glass` | `alchemist` |
| `jeweler` | 珠宝匠 | Craft | `workshop` | gemcutting 2 | `GoTo(workshop) → Craft(make_jewelry) → HandOver` | `jewelry_gem/jewelry_gold` | `blacksmith` |
| `alchemist` | 炼金师 | Craft | `alchemist` | alchemy 2 | `GoTo(alchemist) → Craft(make_potion_heal/…) → HandOver` | `potion_*/poison_vial/fire_flask` | `healer` |
| `healer` | 医者 | Heal | `infirmary`、`temple` | medicine 2 | `GoTo(patient) → Work{30, skill:medicine} → HandOver(store)` | 治疗/止血/防疫；需 `bandage/healing_salve` | `scholar` |
| `scribe` | 书吏 | Study | `town_hall`、`warehouse_large` | lore 1 | `GoTo(site) → Work{20} → HandOver` | 研究点 +；账目/库存对账 | `scholar` |
| `scholar` | 学者 | Research | `academy`、`library` | lore 2 | `GoTo(site) → Work{30, skill:lore} → HandOver` | 研究点 +25%；科技学习主力量 | `teacher` |
| `teacher` | 教师 | Teach | `academy` | lore 3 | `GoTo(site) → Work{30, skill:lore}` | 儿童/学徒技能成长 +；研究点 + | `scholar` |
| `priest` | 祭司 | Pray | `shrine`、`temple`、`cathedral` | religion 1 | `GoTo(shrine) → Work{20, skill:religion} → HandOver` | 季祭 favor +；传教 | `大祭司`（称号） |
| `shaman` | 萨满 | Pray | `totem`、`altar_storm` | religion 1 | `GoTo(totem) → Work{20, skill:religion}` | 部族祭点 favor +；雷鼓节 | `priest` |
| `lorekeeper` | 记岁者 | Pray | `grove_shrine`、`sky_shrine` | lore 2 | `GoTo(shrine) → Work{25, skill:lore}` | 记录历史/历法；精灵/半人马 | `scholar` |
| `bard` | 吟游诗人 | Perform | `amphitheater`、`tavern` | performance 1 | `GoTo(site) → Work{30, skill:performance}` | 士气 +；文化传播 +10%；消息扩散 | `scholar` |
| `trader` | 行商 | Trade | `market_stall`、`caravanserai` | trade 1 | `GoTo(market) → Trade{route, cargo} → HandOver` | 市场出清；价差套利；T2 商队 | `caravaner` |
| `caravaner` | 驼商 | Trade | `caravanserai` | trade 2 | `GoTo(a) → PickUp(cargo) → Haul(b) → HandOver(b)` | 跨聚落 `TradeRoute` 运输 | `trader` |
| `tax_collector` | 税吏 | Govern | `town_hall` | accounting 1 | `GoTo(site) → Work{15, skill:accounting}` | T3 税收/国库；欠税催缴 | `magistrate` |
| `magistrate` | 法官/执政 | Govern | `court_house`、`palace` | law 2 | `GoTo(court) → Work{25, skill:law}` | 稳定度 +；议案/审判 | `官员`（称号） |
| `guard` | 守卫 | Patrol | `watchtower`、`barracks`、`gate` | combat 1 | `GoTo(post) → Patrol{radius} → Fight?` | 治安/预警；城门值守 | `soldier` |
| `soldier` | 士兵 | Fight | `barracks` | combat 1 | `GoTo(post) → Patrol → Fight{target}` | 战斗；需 `Weapon/Armor` | `knight` |
| `archer` | 弓手 | Fight | `barracks` | archery 1 | `GoTo(post) → Fight{target, range}` | 远程战斗；需弓 + 箭 | `soldier` |
| `knight` | 骑士 | Fight | `stable`、`keep` | riding 3 + combat 3 | `GoTo(post) → Fight{target, mounted}` | 重骑冲锋；需 `plate_armor/lance` | `officer`（称号） |
| `sailor` | 水手 | Sail | `dock`、`shipyard` | sailing 1 | `GoTo(dock) → Sail{route} → Work{deck}` | 操船/装卸；三级船 | `navigator` |
| `navigator` | 领航 | Sail | `dock`、`sky_shrine` | sailing 2 + cartography 2 | `GoTo(dock) → Sail{route, avoid}` | 航线规划；偏航 −50% | `captain`（称号） |
| `beastmaster` | 驯兽师 | Tame | `beast_pen`、`mammoth_pen` | animal_handling 2 | `GoTo(pen) → Work{25, skill:animal_handling}` | 驯化/训练战兽；骑乘 | `herder`（互转） |
| `builder` | 建筑工 | Build | 任意工地 `Site` | masonry 0 | `GoTo(site) → [PickUp → Haul → HandOver]×阶段 → Work{progress, tool:hammer}` | 推进 `BuildSite`；`Work` 阶段逐 tick +1 | `carpenter` |
| `hauler` | 搬运工 | Haul | `storehouse`、`stockpile` | —（strength 0） | `GoTo(src) → PickUp → Haul(dst) → HandOver` | 库存转运；载重 255（`cart` 1024） | `trader` |
| `campfire_keeper` | 守火人 | Care | `campfire`、`hearth_shrine` | firekeeping 1 | `GoTo(campfire) → Work{15, skill:firekeeping}` | 维持火种不灭；雨天重燃；favor + | `priest` |
| `caretaker` | 照护者 | Care | `house`、`infirmary` | medicine 0 | `GoTo(patient) → Care{20} → HandOver` | 照料儿童/病人/老人；心情 + | `healer` |
| `shipwright` | 船匠 | Build | `shipyard` | shipbuilding 2 | `GoTo(shipyard) → Craft(ship_*) → Work{finish}` | 造 `Canoe/Coaster/CargoCog` | `carpenter` |

> 合计 52 行（含 `pearl_diver`、`lorekeeper` 等种族向职业）；样例文件收录 12 个：`forager, farmer, lumberjack, miner, smelter, blacksmith, baker, weaver, scholar, priest, builder, hauler`。

### 5.4 工作产出速率与需求（平衡基线，`[设计初值]`）

| 职业 / 动作 | 基准速率（每 100 tick，合格工具 + 技能 3） | 需求 / 消耗 | 对应配方 / 工步 | 备注 |
|---|---|---|---|---|
| 采集 `forager` | 8–12 食物单位（季节波动 ±25%） | 无 | `Work{20}` | 采集受群系 NPP 与 `recover` 限制 |
| 狩猎 `hunter` | 2–4 次成功狩猎 / 季；每次 `raw_meat 6–50`（按体型） | 矛/弓 + 弹药 | `Work{40}` | 直接引用 `CreatureDef.drops` |
| 捕鱼 `fisher` | 6 `fish` / 100 tick（`weir`） | 渔网 | `fish_weir` | 冬季 50% |
| 伐木 `lumberjack` | 8 `log` / 100 tick（铁斧 12；石斧 9） | 斧 | `Work{12}` | 树木 `recover` 需 600–1200 tick |
| 采矿 `miner` | 5 `ore` / 100 tick（铁镐 8） | 镐 | `Work{20}` | 矿脉枯竭/深层矿事件 |
| 农耕 `farmer` | 每 100 tick 1 轮：`grain 8` / `flax 4` / `root_veg 6` | 种子 + 季节 | `grow_*` | 1 农夫管 1 块 3×3；`plow` +25% |
| 磨粉 `miller` | 5 `flour` / 100 tick | 谷物 | `mill_flour`（40 tick/批） | `mechanical_mill` ×1.5 |
| 烘焙 `baker` | 5 `bread` / 100 tick | 面粉 + 燃料 | `bake_bread`（60 tick/批） | 面包腐坏 600 tick |
| 冶炼 `smelter` | 1.5 `ingot_iron` / 100 tick（青铜 2.5） | 矿石 + 炭 | `smelt_iron`（100 tick/批） | 炉心/火窟 +10% |
| 锻造 `blacksmith` | 1.2 `iron_sword` / 100 tick | 铁锭 + 皮革 | `forge_iron_sword`（120 tick/批） | 品质由技能决定 |
| 织造 `weaver` | 5 `cloth` / 100 tick | 麻/毛 | `weave_cloth`（40 tick/批） | — |
| 裁缝 `tailor` | 3 `linen_tunic` / 100 tick | 布 + 筋 | `sew_tunic`（40 tick/批） | — |
| 制皮 `tanner` | 2 `leather` / 100 tick | 生皮 + 树皮 | `tan_leather`（50 tick/批） | — |
| 炼金 `alchemist` | 1.25 `potion_heal` / 100 tick | 草药 + 水 | `make_potion_heal`（80 tick/批） | 需 `alchemy` |
| 酿造 `brewer` | 5 `ale` / 100 tick | 谷物 + 燃料 | `brew_ale`（60 tick/批） | — |
| 研究 `scholar` | 研究点 = 在场学者 `lore` 技能之和 / tick | 设施 + 书 | `learn_tick` | 年 400 tick 汇总 |
| 建筑 `builder` | 每 tick `work_done += 1 × skill × tool × morale`（千分比） | 材料送达 `Site` | `BuildSite` 四阶段 | 石屋 180 工步 ≈ 3 人 × 60 tick |
| 搬运 `hauler` | 255 分载/趟；速度 1.2 格/tick（负重 ×0.5） | — | `Haul` | `cart` 1024 分载 |
| 贸易 `trader` | 1 支商队 / 路线 / 40 tick | 货 + 路 | `TradeRoute` | 价差 > 运输+关税+风险才发车 |

> 口粮校验：成人 5–6 营养单位/年（`research-humans-…md:1097`）= 每 100 tick 约 1.4 单位；`grain` 1.0 单位/件 → 1 名农夫（`grain 8/100t`）可养约 5–6 人，与「1 农夫养 5 人」的经典比例一致。

---

## 6. 物品/建筑/科技数据结构 Schema、统计与平衡

### 6.1 RON 样例（节选；完整见 `data/items_buildings_tech.sample.ron`）

```ron
// items.ron 节选
ItemDef(
  id: "iron_sword", name_zh: "铁剑", cat: Weapon, rarity: Rare,
  source: [Craft], price_q12: 57344, weight_cw: 9, stack: 1, spoil_ticks: None,
  track: Entity, good: Some(Weapon), tags: ["weapon", "melee", "iron"],
  use: Weapon(type: Cut, dmg: 17, reach: 1, range: 0, cooldown: 22, armor_pen: 1, ammo: None),
  loc: "item.iron_sword",
),
ItemDef(
  id: "grain", name_zh: "谷物", cat: Food, rarity: Common,
  source: [Farm], price_q12: 4096, weight_cw: 2, stack: 500, spoil_ticks: Some(4800),
  track: Bulk, good: Some(Grain), tags: ["staple", "seed_source"],
  use: Food(nutrition_q8: 256, morale: 0, water_q8: 0),
  loc: "item.grain",
),

// buildings.ron 节选
BuildingDef(
  id: "house_small", name_zh: "小屋", cat: Housing, footprint: (2, 2), rotatable: true,
  era: 1, tech: Some("permanent_housing"),
  stages: [
    Stage(name: Foundation, materials: [("stone", 4)], min_workers: 1, progress_per_worker_tick: 2),
    Stage(name: Frame, materials: [("log", 6)], min_workers: 2, progress_per_worker_tick: 2),
    Stage(name: Envelope, materials: [("log", 4), ("stone", 2)], min_workers: 2, progress_per_worker_tick: 3),
    Stage(name: Roof, materials: [("log", 4)], min_workers: 1, progress_per_worker_tick: 3),
  ],
  work_ticks: 120, deps: [], inputs: [], outputs: [], workers: 0, jobs: [],
  maintenance: [("log", 2)], durability: 100, salvage: [300, 400, 500, 600],
  repair_cost: [("log", 2)], upgrade_to: Some("house_large"), capacity: 6, indoor: true,
  races: [], biome_req: [], priority_class: Housing, effects: [], loc: "bld.house_small",
),

// recipes.ron 节选
RecipeDef(
  id: "smelt_iron", facility: "forge", tech: Some("smelting"),
  inputs: [Consume(kind: "ore_iron", qty: 2, optional: false),
           Consume(kind: "charcoal", qty: 1, optional: false)],
  outputs: [("ingot_iron", 1)], byproducts: [], work_ticks: 100,
  skill: Some(("smelting", 2)), tool: Some("bellows"), batch_max: 8,
  spoil_ticks: None, quality_from_skill: true, conditions: None, good_equiv: Some(Ingot),
),

// tech.ron 节选
TechDef(
  id: "bronze_tools", name_zh: "青铜工具", era: 2,
  requires: ["smelting", "stone_tools"],
  cost: TechCost(points: 70, items: [("log", 16), ("ore_iron", 12)]),
  learn: LearnReq(facility: "forge", facility_level: 1, learners: 2, skill: Some("smithing"), min_skill: 1),
  unlocks: Unlocks(buildings: [], recipes: [], jobs: ["blacksmith"], items: ["ingot_bronze"],
                   units: ["bronze_infantry"], policies: [], powers: {}, work_mult: 1300,
                   maintenance: [], enables_era: None),
  names: Some([RaceNameVariant(race: "human_hearth", name: "青铜术")]),
  loc: "tech.bronze_tools",
),

// jobs.ron 节选
JobDef(
  id: "smelter", name_zh: "冶炼工", kind: Craft, buildings: ["forge", "ember_vault"],
  skill: ("smelting", 1), tool: Some("hammer"),
  steps: [GoTo(Site), Craft(recipe: "smelt_iron", count: 1), HandOver(to: Store)],
  xp_per_action: 8, promote_to: ["blacksmith"], needs: [], produces: ["ingot_iron"],
  races: [], priority: 120, loc: "job.smelter",
),

// eras.ron 节选
EraDef(
  id: "bronze_age", era: 2, name_zh: "青铜时代", requires_techs: 6, requires_pop: 60,
  requires_buildings: ["workshop"], requires_faith: Some((favor_min: 10)),
  requires_other: [settled_ge: 0, housing_upgrade: 1, settlement_level: "Village"],
  world_rule_flag: None, enables_events: ["first_bronze_pour", "first_wall", "shrine_raised"],
),
```

> 注：样例中 `ToolKind::Bellows`/`Some("bellows")` 为示意；正式枚举以 `tools.ron` 登记为准（`Axe, Pick, Hammer, Saw, Net, Spear, Cart, Knife, Hoe, Sickle, Shovel, Plow, Bellows`）。`Craft(recipe: …)` 为 `JobStep::Craft{recipe, count}` 的简写。

### 6.2 价格区间与粮本位（Q12 定点）

- **粮本位**：`price_q12` 以 `Grain = 4096` 为锚；T0 阶段一切价值以「粮」计；T2 起 `Coin` 作为普通商品进入 `GoodMap`（面值 `4096 = 1.00 粮`），工资/税/贸易可用粮或币（`barter_ratio` 允许以物易物）；**不做一般均衡**（D-05）。
- **价格区间（`[设计初值]`）**：原材料/燃料 0.10–1.50 粮；食物/饮料 0.10–4.50；药材 0.30–6.00；织物/皮革 1.20–9.00；工具 0.40–16.00；武器 0.10（弹药）–120.00；护甲 1.20–260.00；奢侈品 3.00–60.00（战利品 8–300）；书籍/图腾 0.50–18.00；神器 0（不可交易）；魔法素材 9.00–400.00；金币 20.00。
- **T1 价格反馈（Project Alice 简化，Q12/Q16 整数化）**（`themes/09-…md:121-163`；D-05）：

```text
每 40 tick 对每个 Market × Good 更新一次：
  supply = 期初库存 + 本周期产出 + 可信在途
  demand = 本周期消费 + 预留 + 外销订单
  r      = demand × 4096 / max(supply, 1)                 # Q12
  p_sell = min(r, 4096);  p_buy = min(4096 × 4096 / max(r, 1), 4096)
  x      = p_sell − p_buy                                 # Q12, ∈ [−4096, 4096]
  delta  = x × (4096 + (2048 + x / 6)) / 4096             # 对应 (1 + (0.5 + x/6)·x)·x，Q12
  price' = clamp(price + price × delta / 4096 × speed_q16 / 65536, price_min, price_max)
  ema'   = (4 × ema + price') / 5                         # 0.8/0.2 阻尼
  confidence' = clamp(confidence × min(r, 4096²/r) / 4096 + 180, 6, 65536)   # +1/365≈180（Q16）
```

- `speed = 0.02 → speed_q16 = 1311`；`smoothing = 0.0075 → 492`（仅用于置信度/EMA 混频）；`confidence` 初值见 §6.3；置信度低时波动放大（`delta × (65536 + (65536 − confidence) / 2) / 65536`，可选 P2）；价格夹在 `[price_min, price_max]`（默认 `[base/2, base×2]`；Coin 为 `[base×7/8, base×9/8]`；Luxury 为 `[base/2, base×3]`）。

### 6.3 T0 基准价格表（24 商品）与 T1 价格弹性 / 置信度参数

> 16 个 `Good` 为 `GoodMap` 定长槽（D-05）；8 个 `ext` 为扩展商品（`BTreeMap` 或 T1 可选槽）。`speed=0.02`、`smoothing=0.0075` 对全部商品相同（首次调参只动 speed，`themes/09-…md:329`）；`conf₀` 为开局置信度（Q16 小数）；`ε` 为需求价格弹性（Q8 定点，负值）；`floor/target/ceiling` 为 T0 补货阈值（单位：件）。

| # | 商品（Good / ext） | 映射物品 | T0 基准价（Q12） | 价带 [min, max]（Q12） | floor/target/ceiling | conf₀ | ε | 备注 |
|---:|---|---|---:|---|---|---|---:|---|
| 1 | `Grain` | `grain` | 4096 (1.00) | [2048, 8192] | 40/120/240 | 0.80 | −0.25 | 粮本位锚 |
| 2 | `Flour` | `flour` | 6144 (1.50) | [3072, 12288] | 20/60/120 | 0.60 | −0.30 | — |
| 3 | `Bread` | `bread` | 10240 (2.50) | [5120, 20480] | 20/50/100 | 0.60 | −0.35 | 腐坏 600 tick |
| 4 | `Meat` | `raw_meat` | 3686 (0.90) | [1843, 7373] | 15/45/90 | 0.65 | −0.40 | 腐坏 200 tick |
| 5 | `Fish` | `fish` | 2867 (0.70) | [1434, 5734] | 15/45/90 | 0.65 | −0.45 | 冬季供给 −50% |
| 6 | `Hide` | `raw_hide`、`fur` | 2458 (0.60) | [1229, 4915] | 10/30/60 | 0.50 | −0.30 | 狩猎副产 |
| 7 | `Wood` | `log` | 3072 (0.75) | [1536, 6144] | 40/120/240 | 0.70 | −0.20 | — |
| 8 | `Plank` | `plank` | 3277 (0.80) | [1638, 6554] | 20/60/120 | 0.55 | −0.25 | — |
| 9 | `Stone` | `stone` | 2048 (0.50) | [1024, 4096] | 30/90/180 | 0.70 | −0.20 | — |
| 10 | `Ore` | `ore_copper/tin/iron` | 5734 (1.40) | [2867, 11469] | 15/45/90 | 0.45 | −0.15 | 按铁矿石计 |
| 11 | `Ingot` | `ingot_iron`（及铜/锡/青铜/钢） | 20480 (5.00) | [10240, 40960] | 8/24/48 | 0.40 | −0.10 | 按铁锭计 |
| 12 | `Tool` | `axe/pick/hammer/saw/…` | 20480 (5.00) | [12288, 40960] | 4/10/20 | 0.40 | −0.20 | 按铁斧计 |
| 13 | `Weapon` | `iron_sword` 等 | 57344 (14.00) | [36864, 114688] | 2/6/12 | 0.35 | −0.15 | 按铁剑计 |
| 14 | `Cloth` | `cloth/linen/wool_cloth` | 4915 (1.20) | [2458, 9830] | 10/30/60 | 0.50 | −0.30 | — |
| 15 | `Coin` | `coin` | 4096 (1.00) | [3584, 4608] | 50/200/800 | 0.90 | 0.00 | 货币锚，价带 ±12.5% |
| 16 | `Luxury` | `spice/glass/porcelain/jewelry_*/wine/…` | 20480 (5.00) | [10240, 61440] | 4/10/20 | 0.30 | −0.60 | 高弹性，价带 ×0.5–3 |
| 17 | ext `Potion` | `potion_heal` | 24576 (6.00) | [12288, 49152] | 2/6/12 | 0.30 | −0.50 | 需 `alchemy` |
| 18 | ext `Seed` | `seed_grain` | 1229 (0.30) | [614, 2458] | 20/60/120 | 0.55 | −0.20 | 留种 `earmarked` |
| 19 | ext `Ale` | `ale` | 4915 (1.20) | [2458, 9830] | 10/30/60 | 0.45 | −0.40 | 节庆需求 + |
| 20 | ext `Herb` | `herb_common` | 1638 (0.40) | [819, 3277] | 8/24/48 | 0.40 | −0.35 | 按寻常草计 |
| 21 | ext `Leather` | `leather` | 7373 (1.80) | [3686, 14746] | 8/24/48 | 0.45 | −0.25 | — |
| 22 | ext `Charcoal` | `charcoal` | 1843 (0.45) | [922, 3686] | 15/45/90 | 0.60 | −0.15 | 冶炼刚需 |
| 23 | ext `Salt` | `salt` | 3277 (0.80) | [1638, 6554] | 6/18/36 | 0.45 | −0.25 | 防腐/腌渍 |
| 24 | ext `Glass` | `glass` | 12288 (3.00) | [6144, 24576] | 2/6/12 | 0.35 | −0.45 | 需 `glassmaking` |

> **置信度增长**：每周期 `+1/365`（Q16 约 +180，封顶 65536；下限 6）；开局可选预演 200–800 步（每步 1 个 40 tick 周期，纯配置，不依赖构建宏；`themes/09-…md:329`）。`exp_pb/act_pb`（期望/实际购买概率）初值 0.5，按 P2 公式更新。`Market` 结构见 `themes/09-…md:289-325`（`MarketGood` 32 B × 16 = 512 B + 劳动带；≈1 KiB/聚落）。

### 6.4 工时、产出速率与平衡约束

| 量 | 设计区间 | 说明 / 校验 |
|---|---|---|
| 配方 `work_ticks` | 20–400 tick | 单批 1 工人；批次数 = 100 tick / `work_ticks`（1.5–5 批/100 tick） |
| 施工 `work_ticks` | 20–640 tick | 四阶段合计；`builder` 每 tick `work_done += 1 × 千分比乘子`；石屋 120、大屋 220、石堡 520、大庙 600 |
| 建筑 `durability` | 50–400 | 默认 100；城墙/石堡 300；奇观 400 |
| 科技 `cost.points` | 15–300 | 每时代 7–10 项；时代累计约 150 / 330 / 520 / 730 / 960 / 1320 |
| 价格区间 | 见 §6.2 | 一切配方：`Σ(outputs×price) / Σ(inputs×price) ∈ [1.15, 1.90]`（工艺）；田间 `[1.5, 3.0]`（含地力/季节风险） |
| 食物营养 | 0.5–2.2 单位/件 | 成人 5–6 单位/年 → 1 农夫养 5–6 人 |
| 武器伤害 | 4–30（普通） / 攻城 80–120 | 冷却 20–90 tick；DPS 普通 ≤ 1.5/tick、神话 ≤ 4/tick |
| 护甲值 | 1–10/通道 | 板甲 9/8/6；龙鳞甲 10/8/6/火 10 |
| 住房容量 | 1 格 ≈ 2.5–3 人 | 小屋 6、大屋 10、长屋 12、宅邸 14 |
| 仓储 | 堆场 255/格；仓库 600；大仓 2000；谷仓 2000 | 粮/木/矿 999 以上用 `i32` |
| 科技学习速率 | 每 40 tick 周期 `+= Σ learners.skill` | **注意**：草案 08 §3 `learn_tick` 按 tick 累加；按 40 tick 周期调用才使 20 点科技 ≈ 1–3 周期（见 INBOX 上报） |
| 维护 | 每 40 tick 扣料 | 扣不出 → `durability −5`；归零失效 |
| 商队 | 1 支/路线/40 tick | 价差 > 运输 + 关税 + 风险才发车 |

---

## 7. 内容量产与校验

### 7.1 数量统计（本文件 v1.0）

| 表 | 条目数 | 分解 |
|---|---:|---|
| 物品 `ItemDef` | **271** | Raw 20 / Food 18 / Drink 8 / Tool 20 / Weapon 22 / Armor 13 / Clothing 12 / Herb 10 / Alchemy 10 / Mineral 17 / 金属锭 7 / Wood 7 / Stone 7 / Textile 9 / Luxury 12 + 战利品 27 / Artifact 11 / Fuel 4 / Currency 3 / Seed 8 / Totem 8 / Book 8 / Magic 10 |
| 建筑 `BuildingDef` | **105** | Housing 13 / Storage 6 / Production 26 / Agriculture 7 / Military 8 / Faith 17 / Culture 8 / Admin 3 / Transport 8 / Wonder 4 / Myth 5 |
| 配方 `RecipeDef` | **87** | 食物饮料 16 / 田间采集 9 / 木材石料 20 / 矿石金属 19 / 皮革织物 11 / 草药炼金 8 / 书籍图腾 4 |
| 科技 `TechDef` | **55** | E0 7 / E1 9 / E2 8 / E3 10 / E4 8 / E5 7 / E6 6 |
| 时代 `EraDef` | **7** | E0–E4 固定 5 + E5/E6 可选 2 |
| 职业 `JobDef` | **52** | 采集/生产/建造/研究/信仰/行政/军事/航海/照护 九组 |
| `JobKind` 桶 | 28 | 闭集，≤32 |
| `SkillId` | 43 | 可扩展（`skills.ron`） |
| 战利品映射 | 27 | 与 `creatures.sample.ron` 的 `drops.rare` 1:1 |
| 样例文件 | 71 条 | `data/items_buildings_tech.sample.ron`：Item 16 / Building 12 / Recipe 12 / Tech 12 / Job 12 / Era 7 |

### 7.2 覆盖自检

| 检查项 | 目标 | 现状 |
|---|---|---|
| 16 `Good` 全部有物品映射 | 16/16 | ✅ Grain/Flour/Bread/Meat/Fish/Hide/Wood/Plank/Stone/Ore/Ingot/Tool/Weapon/Cloth/Coin/Luxury 均有 `good: Some(…)` |
| 12 信仰的 `shrine` 均存在于建筑表 | 12/12 | ✅ §2.4 映射表 |
| 12 种族均有 ≥2 个特色建筑 | 12/12 | ✅ §2.4 |
| 7 时代各有 6–10 项科技 | 7/7 | ✅ 7/9/8/10/8/7/6 |
| 6 条生产链均有 ≥3 个配方与完整图解 | 6/6 | ✅ §3.3 |
| 每类目 ≥1 条 | 21/21 物品类目、11/11 建筑类目 | ✅ |
| 所有 `Recipe.facility` 存在于建筑表 | 100% | ✅（`campfire` 亦可为设施） |
| 所有 `Recipe.inputs/outputs` 存在于物品表 | 100% | ✅（`活畜`/`羊`/`奶牛` 为 `needs_live_animal` 占位，不是物品 id） |
| 战利品 ↔ 生物掉落 | 27/27 | ✅ §1.4 |
| 每件 Entity 物品有 `use` 或 `tags` | 100% | ✅ |
| 科技 `requires` 无环 | 是 | ✅（按 era 单调，前置只指向同代或前代） |
| 建筑 `upgrade_to` 无环 | 是 | ✅ §2.4 |

### 7.3 命名规范（量产检查清单）

1. `id` 只允许 `[a-z][a-z0-9_]{1,31}`；全局唯一（跨 5 张表也唯一，避免 `plank` 与建筑重名）。
2. 物品 id 用「材质/属性 + 品类」：`iron_sword`, `hearth_shrine`（建筑用「功能」）；配方「动词_产物」：`smelt_iron`；科技「领域_对象」：`code_of_law`；职业「工种」：`blacksmith`；时代固定 7 个 id。
3. `name_zh` ≤8 字（科技 ≤10），不含标点；同一类目内不得重名；科技文化变体不得与建筑/物品重名。
4. 本地化键：`loc.item.<id>.name/.desc`、`loc.bld.<id>.name/.desc`、`loc.recipe.<id>.name`、`loc.tech.<id>.name/.desc`（+`@<race>` 变体）、`loc.job.<id>.name`；缺键由 `validate()` 报错（L2）。
5. 图标 id：`icon_item_<id>`（28×28）/ `icon_bld_<id>`（32×32）/ `icon_tech_<id>`（32×32）/ `icon_job_<id>`（24×24），走 11/25 章注册表与 24 px 可辨检查。
6. 禁止在 id 中出现种族名（种族差异用 `races` 字段或 `names` 变体表达；`longhouse` 等历史约定除外）。

### 7.4 平衡约束与 lint（L1/L2/L3 门禁，与 20 章 §6.6 同构）

| 层 | 检查 | 阻断级别 |
|---|---|---|
| L1 Schema | RON 可解析；必填字段；枚举合法；`deny_unknown_fields`；范围（`price_q12`、`weight_cw ≤600`、`work_ticks`、`permille ≤1000`、`footprint 1..=8`） | error |
| L1 内容规则 | id 唯一；`extends/upgrade_to/requires` 无环（Kahn）；`stages` 非空；`outputs` 非空；`inputs` 至少 1 条必需 | error |
| L2 引用完整性 | `good`、`biome_req`（⊆26 群系）、`tech`、`facility`、`inputs/outputs/byproducts`、`skill`、`job`、`races`（⊆12）、`shrines`、`drops.rare`（↔ 战利品 id）全部可达 | error |
| L2 数值 Lint | 配方价值比 ∈ [1.15, 1.90]；价格在类目区间内；`tech.points ∈ 15..=300`；每时代科技数 6–10；`work_mult ∈ 1000..=2000`；`DPS` 上限；食物营养 ∈ [0.5, 2.2] | warning（CI 阻断 error） |
| L2 覆盖门禁 | 16 Good 全覆盖；12 信仰 shrine 全覆盖；6 条链完整；战利品 27/27 | error |
| L3 逻辑测试 | `bake_bread` 效率取最小/缺料 `Blocked`/副产物可复现（同种子同 tick）；`smelt_bronze` 触发 `first_bronze_pour`；`grow_grain` 冬季 `eff=0`；`learn_tick` 缺前置不涨点；`mint_coin` 价值守恒；腐败入 `lost.spoiled` | error |
| L3 模拟 smoke | `wb_headless --seed 135 --ticks 40000 --scenario fire_to_realm`：`stock_balance_ok`、`Market` 价格收敛、无 `panic`、P99 tick 预算 | error |
| L3 确定性 | 同种子 1 vs 8 线程 `world_hash` 相同；`data_hash` 变更旧档提示 | error |

### 7.5 交叉引用表

**(a) 生物掉落 → 物品（`CreatureDef.drops`，`creatures.sample.ron`）**

| `drops` 字段 / 条目 | 映射物品 | 规则 |
|---|---|---|
| `meat: N` | `raw_meat` ×N | 1:1；`hunter`/`slaughter` 进账本；`N=0` 不产 |
| `hide: 1` | `raw_hide` ×1 | 1:1；部分生物 → `fur`（羊/狼/熊等毛皮类由 `variant` 指定） |
| `bones: 1` | `bone` ×1 | 1:1；巨兽 `bones: 4–12` |
| `rare: [("trophy_*", 0.05)]` | 27 个战利品（§1.4） | 1:1；概率 `permille = prob × 1000`（0.05 → 50‰）；走派生流 `stream(seed, HUNT, creature_id, tick, salt)` |
| `butcher.tool_req: "knife"` | `flint_knife` / `knife`（`ToolKind::Knife`） | 无刀屠宰效率 ×0.5 |
| 特殊产物（由规则/变体挂接，非 `drops` 字段） | `red_dragon_scale`（赤龙）、`dragon_blood`（龙/赤龙）、`dragon_heart`（赤龙 0.05）、`phoenix_feather`（凤凰）、`unicorn_horn`（独角兽）、`spirit_essence`（亡灵类）、`ember_core`（火元素）、`pelt_white`（白化变体 0.02）、`living_wood`（树精/圣树）、`ivory`（猛犸/海象类）、`oil_animal`（鲸/海兽） | 挂 `CreatureDef.drops.rare` 或 `myth.loot_special`；`validate()` 校验物品存在 |
| 驯化产物（非击杀） | 羊→`wool`/`milk`；牛→`milk`/`raw_meat`；鸡→`egg`；蜂→`honey`/`wax`；骆驼→运输/`milk`；猛犸→搬运 | 由 `corral`/`apiary`/`mammoth_pen` 配方表达（`needs_live_animal`） |
| 海洋采集 | `pearl`（reef）、`coral_carving` 原料、`seaweed_fiber`、`fish`、`salt`（beach） | `weir`/`dock`/采集工单 |

**(b) 生态 / 群系 → 资源与建筑**

| 群系（26 中的相关项） | 采集/种植产出 | 关键建筑 | 备注 |
|---|---|---|---|
| `meadow` | `grain`, `berries`, `flax`, `herb_common`, `honey` | `farm_plot`, `orchard`, `apiary`, `herb_garden`, `corral` | 农耕第一优先；`grain_mother` 核心区 |
| `grassland` / `savanna` | `root_veg`, 放牧（`wool/milk/meat/hide`） | `corral`, `yurt`, `round_tent` | 游牧/半人马；旱季 `moist` 跌 |
| `grove` / `forest` | `log`, `hardwood`, `berries`, `mushroom`, `bark`, `resin`, `herb_*` | `lumber_camp`, `tree_dwelling`, `grove_shrine`, `herb_garden`, `apiary` | 精灵家园；伐木与护林冲突 |
| `pine` | `log`, `hardwood`, `resin`, `fur` | `lumber_camp`, `tent` | 寒带木料/毛皮 |
| `rainforest` | `spice`, `fruit`, `herb_mana`, `hardwood`, `bamboo` | `herb_garden`, `hatchery` | 高 NPP、疾病风险；Luxury 来源 |
| `swamp` | `peat`, `fish`, `herb_poison`, `seaweed_fiber`, `clay` | `sun_dais`, `hatchery`, `weir` | 蜥蜴人/哥布林；疫病通道 |
| `beach` / `shallow_sea` / `reef` | `fish`, `salt`, `pearl`, `sand`, `coral_carving` 原料 | `weir`, `dock`, `reef_hall`, `tide_shrine`, `lighthouse`, `shipyard` | 海民；港口与航线 |
| `lake` / `pond` / `river` / `stream` | `fish`, `fresh_water`, `clay`, `sand` | `weir`, `mill`, `dock`, `bridge`, `cistern`, `aqueduct` | 聚落水源；磨坊需临水 |
| `tundra` / `alpine` / `mountain` | `ore_*`, `coal`, `stone`, `marble`, `granite`, `flint`, `fur` | `minehead`, `quarry`, `bone_tent`, `mammoth_pen`, `stone_ring`, `deep_hall`, `roost_tower` | 矮人/巨民/龙裔；矿脉富集 |
| `desert` / `badlands` | `salt`, `saltpeter`, `gem_*`, `clay`, `sand` | `cistern`, `caravanserai`, `sun_dais`, `mint`, `deep_pit`, `rift_stone` | 沙商民/哥布林；无水不可农耕 |
| `volcano` | `obsidian`, `sulfur`, `ore_*`, `meteor_iron`（事件） | `ember_vault`, `dragon_shrine`, `forge`, `roost_tower` | 火山灰沃土两季后转肥；`volcano` 神力被 `Refused` |
| `deep_sea` | `fish`（远洋）、`whale` 掉落 | `dock`（仅岸边）、`lighthouse`、`wonder_beacon` | 海怪风险；不可建港 |
| `ice` / `falls` | 冰钓 `fish`（冬季） | `cold_cellar`（储冰）、`aqueduct`/磨坊（落差） | 冬季越河；蒸汽时代水力 |

**(c) 天气 / 灾害 / 神力 → 建筑 / 物品**

| 事件（`research-weather-disaster-powers.md`） | 受影响对象 | 缓解/反制物品与建筑 | 规则落点 |
|---|---|---|---|
| `drought`（旱） | `farm_plot` 产出 ×0.5；`weir` 减产；水井干涸 | `cistern`, `aqueduct`, `waterskin`, `fresh_water`；`cistern_irrigation` 科技 | `Recipe.conditions.weather`；`BldEffect` |
| `flood` / `tsunami`（洪/海啸） | `stockpile`/`granary` 受潮（腐坏 ×1.5）；`dock`/`weir`/`bridge` 摧毁；木构受损 | `house_stone`, `stone_wall`, `keep`, `granary`（离水高地）；`lighthouse` 预警 | `HazardResist` 表（§2.5） |
| `fire`（野火/神力火） | 木/茅草建筑 ×2 火伤；`palisade`, `sawmill`, `lumber_camp`, `tent`, `yurt` | `house_stone`, `kiln`, `stone_wall`；`fire_flask`/`torch` 慎用；`campfire_keeper` | `HazardResist`；`Burns` 接口 |
| `coldwave` / `snow`（寒潮） | 作物停长；体温下降；`weir` 冰封 | `snow_garb`, `fur_cloak`, `fur_hat`, `wool_cloak`, `tent`；`cold_cellar`；`campfire` | `ItemUse.Armor.warmth`；`season` 条件 |
| `heatwave`（热浪） | 食物腐坏 ×1.3；体温上升；体力消耗 + | `straw_hat`, `turban`, `cold_cellar`, `waterskin`, `fresh_water` | 同上 |
| `volcano`（火山） | `ember_vault`/`dragon_shrine`/`forge` 摧毁；`obsidian`/`sulfur` 喷出；`ground_mod=2` | `stone_wall` 抗性 +；`ember_vault` 修复快；`relic_forge_heart` | §2.5 表；`WorldMap::edit` |
| `quake`（地震） | 建筑耐久 `−=45×M×(1−d/R)`；`minehead`/`deep_pit`/`deep_hall` 易塌方 | `granite` 建材（抗震 +15%）；`keep`/`cathedral` 抗性；`relic_oath_stone` | §2.5 表；`HazardResist` |
| `meteor` / `meteor_shower` | 建筑 120×power；点燃；产出 `meteor_iron`（陨石坑） | `myth_gate`/`consecrated_sanctum` 抗性；`meteor_iron` → 星铁武器 | §2.5 表；`Drop(meteor)` |
| `tornado` / `hurricane` | 木构 +20–50%；`palisade`/`tent`/`yurt` 拔起；船只受损 | `house_stone`, `stone_wall`, `lighthouse` 预警；`myth_*` 免疫 | §2.5 表 |
| `plague` / `locust`（疫/蝗） | 人口健康；`farm_plot` 被啃食；市场 `Grain` 需求激增 | `infirmary`, `potion_antidote`, `potion_fever`, `herbal_tea`, `bandage`, `cemetery`（−10% 传播）；`sanitation`；`heal` 神力 | `Medicine.cures`；`Hazard` |
| `bless` / `curse` | 生产/战斗/生育修正；诅咒扩散 | `ward_evil`, `ceremonial_mask`, `totem_*`, `book_holy`；`bless` 神力反制 | `Modifier` 读点乘法 |
| `consecrate` | 生成/升级圣地（`shrine`→`temple`/`cathedral`） | 12 信仰圣地建筑（§2.4）；`consecrated_sanctum` | `PowerOp` → 建筑 id |
| `spawn_building` | 直接放置建筑（需合法地基，不绕过材料） | 任意 `BuildingDef` | `PowerOp` 参数 `kind: BuildingId` |
| `relic_grant` / `ruin_relic` | 授予/遗迹产出神器 | `relic_*` 11 件（§1.3.15）；`relic_vault` 存放/重铸 | `Relic` 表；`mythic_age` 条件 |
| `abundance` / `inspire` / `heal` / `fund` | 增产/研究/治疗/资源注入 | 增产 `orchard`/`apiary`；研究 `book_*`；治疗 `potion_*`；注入走 `released` 账本 | `PowerOp`；不凭空生成人口 |

**(d) 信仰 / 种族 → 建筑 / 物品**

| 信仰 / 种族 | 圣地建筑（`shrine`） | 特色建筑 | 特色物品 |
|---|---|---|---|
| `hearth_ancestors` 炉火先祖教 | `hearth_shrine` | `longhouse`, `granary`, `campfire` | `totem_hearth`, `totem_ancestor`, `bread`, `ale` |
| `solar_order` 曦阳正教 | `sun_altar`（蜥蜴人 `sun_dais`） | `sun_altar`, `sun_dais`, `temple`, `cathedral` | `totem_sun`, `relic_sun_disc`, `ceremonial_mask` |
| `moon_tide` 潮月教 | `tide_shrine` | `tide_shrine`, `sky_shrine`, `reef_hall` | `relic_tide_pearl`, `totem_tide`, `pearl` |
| `storm_cult` 雷祀 | `altar_storm`（游群 `totem`） | `altar_storm`, `totem`, `war_drum_tower` | `totem_storm`, `relic_storm_spear` |
| `forge_flame` 炉心火教 | `forge`（祖堂 `deep_hall`） | `forge`, `deep_hall`, `ember_vault`, `smithy` | `relic_forge_heart`, `ingot_bronze/iron/steel` |
| `forest_breath` 林息自然教 | `grove_shrine` | `grove_shrine`, `tree_dwelling`, `herb_garden` | `relic_forest_seed`, `living_wood`, `herb_*` |
| `abyss_sea` 渊海教 | `tide_shrine` | `tide_shrine`, `weir`, `lighthouse` | `relic_tide_pearl`, `coral_carving`, `dried_fish` |
| `dragon_covenant` 龙脉圣教 | `dragon_shrine` | `dragon_shrine`, `ember_vault`, `roost_tower` | `relic_dragon_shed`, `dragon_glass`, `red_dragon_scale`, `dragon_blood` |
| `grain_mother` 丰穰母教 | `granary` | `granary`, `farm_plot`, `bakery` | `charm_fertility`, `bread`, `cake`, `mead` |
| `mountain_oath` 山契教 | `stone_ring` | `stone_ring`, `deep_hall`, `quarry` | `relic_oath_stone`, `granite`, `marble` |
| `sleepers_whisper` 沉眠者秘教 | `deep_pit` | `deep_pit`, `minehead` | `relic_sleep_eye`, `spirit_essence` |
| `void_chaos` 虚渊教 | `rift_stone` | `rift_stone` | `relic_void_shard`, `dragon_heart` |
| 12 种族 | 见 §2.4 | 见 §2.4 | 特产：炉民 `grain/bread/cloth/porcelain`；逐水民 `raw_meat/raw_hide/wool_cloth/felt`；沙商民 `spice/coin/tool`；矮人 `ingot/tool/weapon/stone`；精灵 `log/living_wood/herb_*`；兽人 `raw_meat/raw_hide/粗制 weapon`；哥布林 `tool/ore/粗制 weapon`；海民 `fish/pearl/seaweed_fiber`；蜥蜴人 `fish/raw_meat/spice/herb_poison`；半人马 `raw_meat/raw_hide/wool_cloth`；巨民 `raw_meat/raw_hide/stone/ivory`；龙裔 `weapon/ingot/dragon_glass` |

### 7.6 新增条目最小改动路径（无代码改动）

| 新增 | 需要改的文件 | 步骤 |
|---|---|---|
| 物品 | `items.ron` + `loc` + 图标注册表 | ① 填 `ItemDef`（`id/name_zh/cat/rarity/source/price_q12/weight_cw/stack/track/good/tags/use`）→ ② 加本地化键 `loc.item.<id>.name/.desc` → ③ 若 `source: Craft` 加 `recipes.ron` 配方 → ④ 若 `Drop` 在对应 `CreatureDef.drops.rare` 引用 → ⑤ 图标 `icon_item_<id>` → ⑥ `validate()` |
| 建筑 | `buildings.ron` + `loc` + 图标 | ① 填 `BuildingDef`（含四阶段 `stages`、`tech`、`upgrade_to`）→ ② 若为生产类在 `recipes.ron` 填 `facility` → ③ 若为圣地更新 `faiths.ron.shrine` → ④ 本地化与图标 → ⑤ `validate()`（无环、外键） |
| 配方 | `recipes.ron` + `loc` | ① 填 `RecipeDef`（`facility/inputs/outputs/byproducts/work_ticks/skill/conditions`）→ ② 价值比 lint ∈ [1.15, 1.90] → ③ 在 `tech.ron.unlocks.recipes` 或 `facility` 默认配方列表登记 → ④ `validate()` |
| 科技 | `tech.ron` + `loc` +（可选）`names` | ① 填 `TechDef`（`era/requires/cost/learn/unlocks`）→ ② 前置必须同代或前代 → ③ 解锁项全部已存在 → ④ 文化变体 → ⑤ Kahn 校验 |
| 职业 | `jobs.ron` + `loc` | ① 填 `JobDef`（`kind ∈ 28 桶`、`skill`、`steps` 引用现有 `RecipeId`）→ ② `promote_to` 无环 → ③ `validate()` |

---

## 8. 结构化样例 `synthesis/blueprint/data/items_buildings_tech.sample.ron`

- **文件**：`synthesis/blueprint/data/items_buildings_tech.sample.ron`（RON；`schema_version: 1`；顶层 `ContentSample(items, buildings, recipes, techs, jobs, eras)`）。
- **条目数**：**71**（≥40 要求）：`ItemDef` 16、`BuildingDef` 12、`RecipeDef` 12、`TechDef` 12、`JobDef` 12、`EraDef` 7。
- **覆盖**：
  - 物品 16：`grain, bread, log, plank, stone, ore_iron, ingot_iron, iron_sword, hide_armor, potion_heal, herb_common, cloth, coin, relic_dragon_shed, dragon_scale_mail, seed_grain`（覆盖 Food/Weapon/Armor/Alchemy/Herb/Textile/Currency/Artifact/Seed/Wood/Stone/Mineral）。
  - 建筑 12：`campfire, house_small, granary, forge, mill, bakery, sawmill, farm_plot, stone_wall, academy, hearth_shrine, dock`（覆盖 Housing/Storage/Production/Agriculture/Military/Faith/Culture/Transport）。
  - 配方 12：`mill_flour, bake_bread, saw_plank, smelt_bronze, smelt_iron, forge_iron_sword, grow_grain, brew_ale, tan_leather, weave_cloth, make_potion_heal, mint_coin`。
  - 科技 12：`fire_keeping, stone_tools, settled_farming, smelting, bronze_tools, iron_tools, writing, code_of_law, coinage, guilds, steam_engine, consecrated_lands`（覆盖 E0–E6）。
  - 职业 12：`forager, farmer, lumberjack, miner, smelter, blacksmith, baker, weaver, scholar, priest, builder, hauler`。
  - 时代 7：E0–E6。
- **与完整 Schema 的差异**：① `names` 文化变体只在部分科技给出 1 条示例；② `conditions` 用简化 `Some(Season([Spring, Summer]))`；③ `stages` 仅对 `house_small` 展开四阶段，其余建筑用 `stages: default_four(...)` 省略写法并在注释标明总造价；④ `ToolKind` 以字符串形式书写（`Some("axe")`），正式数据为枚举；⑤ 省略 `loc`/`icon` 字段（由 `id` 派生）。所有条目自洽、外键指向样例内或本文件总表内已定义的 id。

---

## 9. 自测与回执

**读完必须能回答的 8 问**：

1. 物品双轨如何划分？→ §1.2：Bulk 进 `Stock`/`GoodMap`，Entity 单件一 `ItemId`；兑换只能由配方显式创建；16 商品映射固定。
2. 价格怎么算？→ §6.2–6.3：粮本位 Q12（4096=1 粮）；T1 每 40 tick 按 `demand/supply` 反馈，`speed 0.02`、`smoothing 0.0075`、`EMA 0.8/0.2`、`confidence +1/365`，夹在价带内。
3. 三档建造的差别？→ §2.2：B0 抽象（`BuildOrder` + 预留）、B1 单进度工地、B2 四阶段 `BuildSite` + `PartState`；档位由逻辑 LOD 决定不由相机。
4. 配方效率如何整数化？→ §3.1：两级效率取最小、千分比乘子、`edelta = max(work_ticks × eff / 1000, 1)`、副产物走 `stream(seed, CRAFT, …)`。
5. 7 个时代怎么进入？→ §4.1：政权级、年 400 tick 检查、人口/科技数/设施/信仰/其它五类阈值；E5/E6 默认关。
6. 55 项科技怎么组织？→ §4.3：按时代 7/9/8/10/8/7/6；DAG 只指同代或前代；`unlocks` 覆盖建筑/配方/职业/物品/单位/政策/神力效率；文化变体见 §4.4。
7. 职业如何与 C-01 对齐？→ §5.1：`JobDef` 纯数据；`JobKind` 28 桶；`JobStep` 8 变体；`JobPhase` 11 态；按 `(priority, kind)` 分桶匹配。
8. 内容如何校验？→ §7.4：L1 Schema/规则、L2 引用/数值/覆盖、L3 逻辑/smoke/确定性三层门禁；`validate()` 启动期报错并输出 `ContentDiagnostic`。

**本文件统计**：物品 271、建筑 105、配方 87、科技 55、时代 7、职业 52、战利品映射 27、交叉引用表 4 张；样例文件 71 条；`[设计初值]` 数值均可在平衡表调整，不构成实测结论。

**待主进程/下游确认（已同步 INBOX）**：① 草案 08 §3 `learn_tick` 的调用频率（按 tick 或 40 tick 周期）；② `Good` 16 槽是否保留 `Potion` 扩展槽（`themes/09` P9 曾列 `Potion` 而 D-05 定长 16 不含）；③ 建筑 `campfire`/`stockpile`/`road` 等 1×1 非房间设施是否计入 `L0` 可见实体预算；④ 战利品是否进 16 商品 `Luxury` 槽（本文件默认 `good: None`，仅走实体轨）。





