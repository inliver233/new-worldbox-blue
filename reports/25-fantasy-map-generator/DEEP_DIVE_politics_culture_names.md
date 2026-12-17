# Azgaar Fantasy Map Generator 专项深挖：政治/领土、文化/宗教、贸易/路线

> 版本：v1.162.0（commit 65c74ff）。本文为独立专项追加深挖，不重复主报告 `REPORT.md` 的概览性结论；主报告已覆盖的"存在什么"略写，本文聚焦"怎么算、参数是多少、能否迁移、哪里会踩坑"。
>
> 路径基准：`repos/25-fantasy-map-generator/`。所有 `路径:行号` 均为该仓库内相对路径。凡属本文作者的归纳判断标 `[归纳]`，未经运行验证的推论标 `[推断]`，代码与文档冲突处单列证据。
>
> 阅读范围：`src/model/political/*`、`src/model/society/*`、`src/model/society/names/*`、`src/model/economy/routes-generator.ts`、`trade-routes.ts`、`markets-generator.ts`、`src/model/story/*`、`src/model/generation-pipeline.ts`、`src/utils/*`、`src/data/name-*.ts`、`src/data/name-bases/*`、`src/data/culture-sets.ts`、`src/data/diplomacy.ts`、`src/data/development.ts`、`docs/domain/semantic-names.md`、`docs/prd/events.md`、`docs/prd/semantic-names.md`、`docs/architecture/{generation-pipeline,data-model}.md`。核心文件均以 Read 工具全文读取；超长字典类数据文件（`cultures-generator.ts` 中的默认文化集文本、`religions-generator.ts` 中的词表、`routes-generator.ts` 中的前缀表）读取结构与非文本部分，仅对条目数与表格边界做精确计数。

---

## 1. 在生成管线中的位置与顺序约束

FMG 的领域生成不是"各模块自行调度"，而是声明式管线 `GenerationPipeline`（`src/model/generation-pipeline.ts:39-84`），共 46 个步骤（含 0–84 的编号区间中的 46 个具名步骤），每一步在 `src/model/pipeline.ts:22` 的 `Pipeline.run` 中顺序执行，`aside(result)` 等待异步步骤（`src/app/lifecycle.ts:77-91` 的 `generate()` 先 `setSeed` 再 `Options.randomize` 再 `GenerationPipeline.run`）。与本文六大主题相关的步骤及先后关系：

| 序 | 步骤（pipeline 行） | 做什么 | 对后序的硬依赖 | 锚点 |
|---|---|---|---|---|
| 56 | goods | 资源点分布 | 被 rankCells 的可居度加分引用 | `src/model/generation-pipeline.ts:56` |
| 57 | rankCells | 给每格算可居度/人口 | burgs、states、cultures 都按 `cells.pop` 加权 | `src/model/society/population-generator.ts:29-71` |
| 58 | cultures | 选文化集→选中心→定类型/扩张性→命名→登记 | 扩张要 cells.pop | `src/model/society/cultures-generator.ts:1615-1807` |
| 59 | culturesExpand | 文化 Dijkstra 扩张 | states 成本引用 `culture` 与中心 `cultureCenter` | `src/model/society/cultures-generator.ts:1870-1947` |
| 60 | nameBases | 名字库就绪（含扩展基） | 词义系统 | `src/model/society/names/name-bases.ts:25-28` |
| 61 | cultureNames | 文化名（Toponyms/Meanings） | — | `src/model/society/names/names-generator.ts:119` |
| 62 | lore | 历法 | events 的年份基准 | `src/model/story/lore.ts:11-16` |
| 63 | riversSpecify | 河名/河段 | routes 河路 | — |
| 64 | featureNames | 地形要素名 | — | — |
| 65 | burgs | 首都/城镇/港口选址 | states 以 `burg.i === state.i` 作为首都 | `src/model/political/burgs-generator.ts:91-209` |
| 66 | states | 选首府→扩张→归一→州名→外交/战争 | provinces、markets、military 依赖 | `src/model/political/states-generator.ts:443-454` |
| 67 | routes | 道路/海路/小径 | development、markets、religions 的 passageCost 引用 | `src/model/economy/routes-generator.ts:238-249` |
| 68 | development | 发展度 | states/provinces 的形态与税率阈值 | `src/model/society/development-generator.ts:27-49` |
| 69 | religions | 民间/组织/异端→合并→起源→扩张 | states 的 defineStateForms 依赖宗教扩张范围 | `src/model/society/religions-generator.ts:634-655` |
| 70 | burgsSpecify | 补全 burg 人口/纹章/特征 | — | `src/model/political/burgs-generator.ts:613-627` |
| 71 | routeNames | 路线命名 | — | `src/model/economy/routes-generator.ts:1052-1082` |
| 72 | stateStatistics | 统计 | — | — |
| 73 | stateForms | 政体/税收/腐败/开支/警觉 | 依赖发展度与宗教 | `src/model/political/states-generator.ts:877-1023` |
| 74 | provinces | 行政区 | 依赖 states、burgs | `src/model/political/provinces-generator.ts:92-370` |
| 75 | provincePoles | 省极点 | — | `src/model/political/provinces-generator.ts:595-603` |
| 76 | markets | 市场选址/评分 | 依赖 routes 的 crossroads 判定 | `src/model/economy/markets-generator.ts:40` |
| 77–78 | production / taxes | 产值与税基 | 依赖 marketFee/税率 | — |
| 79 | military | 军团征募与战线 | 依赖 states/religions/cultures | `src/model/political/military-generator.ts:198-202` |
| 80 | markers | 标记（战场等读取 war 事件） | 依赖 events | `src/model/story/markers-generator.ts:1114` |
| 81 | zones | 世界事件覆盖层（入侵/叛乱/传教/十字军/瘟疫…） | 依赖 states/religions | `src/model/political/zones-generator.ts:140-155` |
| 82–83 | addedLabels / journeys | 标签、旅程故事 | — | `src/model/story/journeys/journeys-generator.ts` |
| 84 | legends | 图例 | — | — |

**顺序约束的两个隐性耦合**（迁移时最容易忽略）：
1. `cultures` 早于 `states`，所以 `expandStates` 可以对文化成本做折扣（同文化 −9、异文化 +100，`src/model/political/states-generator.ts:497-504`），并用**文化中心的 biome**去算 state 的 biomeCost（`getBiomeCost` 在 `src/model/political/states-generator.ts:424-429` 以 `cultureCenter` 的 biome 为文化偏好）**[归纳]**。
2. `religions` 晚于 `states` 而 `stateForms` 又晚于 `religions`：`defineStateForms` 会读 `state.center` 格上宗教的 `expansion === "state"` 与类型判定神权政体（`src/model/political/states-generator.ts:877-1023` 内），而 `religions.generate` 里若文化/国家都不可用会把 expansion 回退为 global（`src/model/society/religions-generator.ts:752-790` 中 762 行附近）。这就是"先定国、后定教、再由教反推政体"的三段式 **[归纳]**。

---

## 2. 政治与领土

### 2.1 底层：人口/宜居度打分（`rankCells`）

所有政治扩张的"预算"来自 `pack.cells.pop`，其计算集中在 `src/model/society/population-generator.ts:29-71`，常量在 `9-25`：

- 基础分 `score = habitability`（biome 的可居度，来自生物群系表）。
- 河流加分：`+ RIVER_SCORE(25) + 12 * log2(1 + (fl + conf)/30)`（`RIVER_SCORE` 在 `population-generator.ts:10` 附近，公式在 `29-71`）。
- 海拔惩罚：`-(h - 50)/5`（同上）。
- 海岸加分：`COAST_SCORES`（`population-generator.ts:15-25` 区间的常量组，含 15–25 的三档）。
- 归一化：`s = score / 5`；`goods` 额外加分受 `MAX_GOOD_SCORE(20)` 与 `MIN_GOOD_LAND(.25)` 约束；最终 `pop = s > 0 ? s * area / meanArea : 0`。
- `setArea`（`population-generator.ts:94-121`）把格面积写入 `cells.area`。

**迁移要点**：FMG 的"人口"是格上的连续密度而非整数人口，后来 `burgs.definePopulation` 才把 burg 人口写成整数（`src/model/political/burgs-generator.ts:401-410`：`s/5 × 首都 1.5 × connectivityRate × gauss(1,1,0.25,4,5)`，下限 0.01）。即"格上密度"与"城镇人口"是两个数量级完全不同的量，**不要混用** **[归纳]**。

### 2.2 burgs：城镇选址、港口与人口

`src/model/political/burgs-generator.ts`（1168 行，全文读取）。

**选址（`generate` `91-209`）**分两轮：
1. **首都**（`106-143`）：候选分数 `s * (0.5 + rand * 0.5)`，其中 `s` 为格的可居度；最小间距 `(w + h) / 2 / capitalsNumber`，冲突则整体间距 `/1.2` 重试（最多若干轮）。
2. **城镇**（`145-182`）：`townScore = s * gauss(1, 0.35, 0.3, 2, 3)`（打分函数 `1166` 行），间距 `(w + h) / 150 / (n^0.7 / 66)`，再乘以 `minSpacing * gauss(1, 0.3, 0.2, 2, 2)`，每轮失败把间距减半。
3. 数量上限（`191-208`）：自动 burg 上限 `rn(populated / 5 / (points / 10000)^0.8)`，且不超过 `populated/2`；`options.burgs.limit` 默认 `AUTO_BURG_LIMIT = 1000`（`src/model/options/options-schema.ts:34`、`options-model.ts:108-112`）。
4. 命名顺序：首都先命名（`189` 行），再由 `Toponyms.nameBurgs` 统一走词义系统（见 §5）。

**港口（`assignPorts` `233-255`）**：`collectPortCandidates`（`258-299`）→ `selectPorts`（`301-332`）：基础排序分 `2000`（冻结值），首都 −1000，有海港地形再加 `+harbor`；候选少于 2 个则返回空（港口至少成对）。`promoteToPort`（`334-341`），`getCloseToEdgePoint`（`343-354`）用于贴岸，`shiftTowardsRiverBank`（`357-393`）把河口城挪到河岸。

**人口（`definePopulation` `401-410`）**：`s/5 × (首都 ? 1.5 : 1) × connectivityRate × gauss(1,1,0.25,4,5) + 未取整小数`，下限 0.01。`connectivityRate` 来自道路/海路/小径（见 §4.4）。**[归纳] 这意味着港口与路网中心会显著推高城市人口，是一个正反馈。**

**纹章（`defineEmblem` `412-426`）**：同文化血缘系数 0.25（`±0.1`），首都 −0.1，港口 −0.25，文化不匹配额外调整；`getShield` 在 `src/model/political/emblems-generator.ts:617-624` 按 `culture/state/emblemShape` 取盾形。`getDefaultGroups`（`458-529`）与 `defineGroup`（`545-609`）生成"城市族群/区划"。

**增删改**：`add`（`800-834`）、`regenerate`（`836-930`）、`seatProvince`（`933-943`）、`setCapital`（`1047`）、`move`（`1079-1106`）、`remove`（`1147-1160`）。

**Burg 字段表**（`36-69`）：

| 字段 | 语义 | 备注 |
|---|---|---|
| `i` | 主键 | 与首都格/州首府对齐 |
| `cell` / `x` / `y` | 所在格与坐标 | `shiftTowardsRiverBank` 可能改坐标 |
| `name` | 名 | 来自 Toponyms |
| `culture` / `state` / `province` | 归属 | 0 表示无 |
| `capital` | 是否首府 | 1/0 |
| `port` | 是否港口 | 1/0 |
| `type` | 类型 | `getType` `211-230`，按人口/属性判定 |
| `population` | 人口 | `definePopulation` 产物 |
| `emblem` / `coa` | 纹章与颜色 | — |
| `feature` / `features` | 邻近地形特征 | `defineFeatures` `428-438` |
| `groups` | 城区分组 | 与 `getDefaultGroups` 对应 |

### 2.3 states：从首府到领土

`src/model/political/states-generator.ts`（1755 行，全文读取）。

**入口 `generate()`（`443-454`）**：先清空 `pack.events = []`（444 行），再递归调用扩张。注意 `generate()` 内**没有**调用 `defineStateForms`（那在管线 73 步），所以"初生成"的 states 还没有政体，这是常见的误解点。

**`recreate()`（`257-364`）** 与 **`createStates()`（`366-392`）**：
- `recreate()` 用 `Math.random = Alea(generateSeed())`（258 行）重置随机源——**非确定性**，是给"重新随机州" UI 用的。
- `createStates()`（366-392）：每个首都 burg 造一个 state，`i = burg.i`，扩张性 `expansionism = rn(random * sizeVariety + 1, 1)`（范围 `[1, 1+sizeVariety]`），`coa` 一并生成。
- `nameStates()`（`395-411`）：调用 Toponyms 给州起名（通常从"首都根词"派生，见 §5.4）。

**扩张成本（`expandStates` `456-522`）——迁移最值得抄的"成本预算 Dijkstra"**：
- 密度：`density = sqrt(10000 / points)`（465 行），`points = pack.cells.i.length`（即格数）。
- 总预算：`maxExpansionCost = (cells.length / 2) * density * states.growthRate`（466 行），`growthRate` 默认 1、随 `Options.randomize` 在 `gauss(1+random,1)`（`src/model/options/options-model.ts:280-297` 区间）。
- 每格成本（497–504）：
  - `cultureCost`：与本州文化相同的格 −9（鼓励同文化），否则 +100（`src/model/political/states-generator.ts:497-504`）。
  - `populationCost`：`h < 20 ? 0 : (s ? max(20 - s, 0) : 5000)`——即海拔 <20 的荒地不花钱，有人口的地方按"离 20 还差多少"收，无人格 5000（劝退）。
  - `biomeCost`：由**文化中心的群系**决定（`getBiomeCost` `424-429`）。
  - `heightCost`：`getHeightCost`（`431-441`）。
  - `riverCost` / `typeCost`：从 cultures-generator 导入（`getRiverCost` `2124-2128`，`getTypeCost` `2131-2136`）。
  - 合计：`totalCost = p + 10 + cellCost / expansionism`（p 为当前累计代价，FlatQueue Dijkstra 的 priority）。只把 `h >= 20` 的格纳入领土（结尾赋值处条件）。
- **与文化的区别**：`expandStates` 的 `biomeCost` 是"文化中心偏好"，而 `cultures.expand` 的 biome 成本是"文化自己的原生群系"（`cultures-generator.ts:1896-1901`）。两套打分不共享函数，但共享 Dijkstra 框架 **[归纳]**。

**归一化 `normalize()`（`524-541`）**：把被包围的小块/飞地按邻居最大面积归属重分，保证连通性（细节见源码）。

**州极点 `getPoles()`（`544-552`）**：用 `polylabel`（`src/utils/path-utils.ts:254-267`，precision 20）求每个州多边形的最远内点，供标签/首都放置。

**邻接 `findNeighbors()`（`554-581`）**：遍历格邻接建立州邻接矩阵，供外交与战争使用。

**配色 `assignColors()`（`583-603`）**：`d3.schemeSet2` 的 6 色作为基底，贪心着色（避免相邻同色），再做色相旋转，用 `getMixedColor`（`src/utils/color-utils.ts:94-98`）混合出变体。

**统计 `collectStatistics()`（`606-628`）**：聚合面积、人口、burg 数等，写入 state 字段（`State` 接口 `39-71`）。

**名称 `getFullName()`（`1142-1168`）**：按 `adjForms` 列表给出"全称"（如王国/公国等，见 §2.4），支持多语言形态。

**增删改**：`setRelation`（`1228-1238`）、`recalculate`（`1241-1247`）、`add`（`1250-1264`）、`found`（`1267-1328`，立国）、`remove`（`1331-1358`）、`merge`（`1361-1412`，吞并）、`logAnnexation`（`1415-1426`）、`demoteToProvince`（`1444-1470`）、`setCells`（`1617-1641`）、`adjustProvinces`（`1644-1739`）。

### 2.4 政体、财政、税收、腐败与警觉

**政体表 `STATE_FORMS`（`108-187`）**：5 大形态，每类含若干头衔（titles），共 23+14+13+19+5 = 74 个头衔。核心分类：

| 形态 | 头衔数 | 默认税率（民/贵/市场费） | 腐败基线 | 开支（行政/基建/军事 %） | 备注 |
|---|---|---|---|---|---|
| Monarchy 君主制 | 23 | 0.08 / 0.07 / 30 | 15 | 20 / 10 / 8 | 默认首选 |
| Republic 共和 | 14 | 0.05 / 0.05 / 15 | 12 | 5 / 20 / 12 | 基础设施倾向 |
| Union 联盟 | 13 | 0.10 / 0 / 0 | 8 | 5 / 20 / 12 | 不收贵族税 |
| Theocracy 神权 | 19 | 0.05 / 0.07 / 50 | 4 | 30 / 10 / 8 | 高市场费，源自宗教扩张 |
| Anarchy 无政府 | 5 | 0 / 0 / 0 | 0 | — | 概率极低 |

常量锚点：`DEFAULT_TAX_BY_FORM`（`199-205`）、`CORRUPTION_BY_FORM`（`208-214`）、`DESPOTIC_FORMS`（`215`）、`SIZE_CORRUPTION=15`（`216` 附近）、`DIVERSITY_CORRUPTION=10`、`EXPENSES_BY_FORM`（`220-226`）、`SIZE_ADMINISTRATION=15`、`URBAN_INFRASTRUCTURE=20`、`MILITARY_SPENDING=25`、`ALERT_MILITARY=20`。

**政体决定 `defineStateForms()`（`877-1023`）**：通用权重 `{Monarchy:25, Republic:2, Union:1}`，海军型 `{25, 8, 3}`（`884-892`）；先按面积统计出 tier（`getTier` `420-422`：`min(floor(area/median*2.6), 4)`，0–4 级），以 `empireMin & expTiers`（`884-892`）决定君主制头衔阶梯 `[Duchy, Grand Duchy, Principality, Kingdom, Empire]`；宗教条件：首府宗教 `expansion === "state"` 或 `P(0.1)` 且类型为 Organized/Cult，则转为 Theocracy；无政府概率 `P(0.01 - tier/500)`；按名字库 base 生成具体头衔（`946-1010`），共和有 Free City / City-state，神权有多个变体。**部落形态 `getTribalForm()`（`1026-1038`）**：发展度 `< TRIBAL_DEVELOPMENT = 12`（190 行）时使用 Tribe / Chiefdom / Paramount Chiefdom / Horde / Tribal Council / Clans Union / Shamanate。

**税率 `defineTaxRates()`（`1134-1140`）**、**市场费 `defineMarketFee()`（`1127-1132`）**、**开支 `defineExpenses()`（`1074-1087`）**、**腐败 `defineCorruption()`（`1090-1096`）**：按形态取基线，再叠加规模（`SIZE_CORRUPTION`）与多样性（`DIVERSITY_CORRUPTION`）；`getDiversities()`（`1110-1124`）一半看文化不匹配、一半看宗教与首府信仰不一致。**注意**：`getDiversity` 有默认参数会在无参时遍历全格（O(cells)），只有 `defineStateForms` 预先缓存过；在 UI 中频繁无参调用会重复计算 **[归纳，见 §9 坑表]**。

**警觉 `defineAlert()`（`1041-1068`）**：由邻国关系、军事开支等推得 0–1 的警戒值，影响 `military.draft` 的征募系数。

### 2.5 外交、战争与附庸

**关系模型** `src/data/diplomacy.ts:13-70`：9 种 `RELATIONS`：`Ally, Friendly, Neutral, Suspicion, Enemy, Unknown, Rival, Vassal, Suzerain`；`getInverseRelation`（`73-74`）互为逆（Vassal↔Suzerain）。

**外交生成 `generateDiplomacy()`（`663-842`）**：
- 关系采样表（`676-679`）：邻国 `{Ally:1, Friendly:2, Neutral:1, Suspicion:10, Rival:9}`；邻国的邻国 `{Ally:10, Friendly:8, Neutral:5, Suspicion:1}`；远方 `{Friendly:1, Neutral:12, Suspicion:2, Unknown:6}`；隔海 `{Neutral:1, Suspicion:2, Rival:1, Unknown:1}`。用 `rw`（`src/utils/probability-utils.ts:81`）。
- 附庸化（`696-711` 复制、`733-736` 判定）：条件为有邻接 && `P(0.8)` && 属国人口大于均值 && 宗主人口小于均值 && `ratio > 2`（即"大邻国吃小邻国，且体量差 2 倍以上"）。
- 宣战（`741-824`）：需要关系为 Rival、非 Vassal、非 Enemy；随机挑一个 rival；实力比 `ap / dp` 与 `gauss(1.6, 0.8, 0, 10, 2)` 比较；战争名 `${an}-${trimVowels(dn)}ian War`（`trimVowels` 在 `src/utils/language-utils.ts:20`）；开战年 `year - gauss(2,3,0,10)`，结束年另加 `gauss(4,5,1,year-start-3)`，80% 概率具名；宗主会被拖入；防守方盟友在"非 Rival 且实力比 > 2 × gauss"时割席；进攻方盟友仅在防守方是 Rival 或 `P(0.2)` 或 `ap <= dp*1.2` 时才避免参战；`Enemy` 关系做全交叉（818–822）。写入用 `Events.add`（`827-836`），开始时间取 `History.getOngoingStart`（`src/model/story/history-generator.ts:92-96`），最后 `writeVassalages`（`837`）。
- **关税 `defineTariffs()`（`844-874`）**：默认 0.05；Ally/Friendly/Vassal/Suzerain 为 0（自由贸易）；Suspicion 0.2；Rival 0.3；Enemy 直接 `"embargo"`（禁运）。

**历史战争 `rollWars()`（`631-654`）**：每个州权重表 `{War:6, Conflict:2, Campaign:4, Invasion:2, Rebellion:2, Conquest:2, Intervention:1, Expedition:1, Crusade:1}`；开始年 `gauss(year - 100, 150, year - 750, year - 6)`，持续 `gauss(4,5,1, ...)`，80% 命名；`generatePastWars()`（`657-660`）。采样公平性由 `History.pick`（`src/model/story/history-generator.ts:30-49`）的轮转实现，`WARS_PER_STATE=0.6`、`MAX_WARS=20`（`19-20`）。

### 2.5.1 九种关系态的行为速查

| 关系态 | 关税（`defineTariffs` `844-874`） | 外交/战争含义 |
|---|---|---|
| Ally 盟友 | 0（自由贸易） | 可被拖入战争（防守方参战）；可结盟 |
| Friendly 友好 | 0（自由贸易） | 低敌意，不直接宣战 |
| Neutral 中立 | 基线 0.05（推断：未在 `defineTariffs` 特判） | 默认 |
| Suspicion 猜疑 | 0.2 | 倾向于升级为 Rival |
| Rival 敌对 | 0.3 | **可宣战**的必要条件（`741-824`） |
| Enemy 交恶 | `"embargo"` 禁运（关税最高） | 已决裂，不可再作为"宣战条件"的起点 |
| Vassal 附庸 | 0（自由贸易） | 不能主动宣战；随宗主参战 |
| Suzerain 宗主 | 0（自由贸易） | 被拖入附庸的战争 |
| Unknown 未知 | 未特判 | 远方未接触的默认态 |

**[归纳]** 这张表是"关系态 → 行为"的唯一真相源，非常简单；迁移时若要做"贸易 + 外交"耦合，可以直接照这张表翻译。

### 2.6 行政区（provinces）

`src/model/political/provinces-generator.ts`（606 行，全文读取）。

- `BURG_NAMED = 0.35`（20 行）：35% 概率省以 burg 名为名（其余走 Toponyms/普通命名）。
- 形态表 `forms`（`47-85`）：省的头衔（County、Province、District、March、Prefecture 等），随政体不同权重不同，**并带自增强**（`159-160`：某形态权重 +10，同一国家倾向于重复同一种省制）**[归纳]**。
- `generate()`（`92-370`）：
  - 增长上限 `maxGrowth`（`120-121`）：`ratio === 100 ? 1000 : gauss(20,5,5,100) * sqrt(max(ratio, 1)) * density`；`ratio` 默认 20（`options-model.ts:108-112` 区间 provinces.ratio）。
  - 省数 `provincesNumber = max(ceil(stateBurgs * ratio / 100), 2)`（`147`，即默认每 5 个 burg 一个省）。
  - 扩张高度/地形成本（`205` 附近）：`100 / 30 / 10 / 100`（高/中/低/水域挡板）。
  - 形状合理性（`218-236`）。
  - 荒野省（`238-366`）：没有国家的陆地上也生成"野省"，用 `isPassable` BFS 保证连通（`346-361`）；殖民地命名（`305-312`）。
- `setState`（`426-454`）产生"割让/划转"政治事件；`declareIndependence`（`494-514`）产生"独立"事件；`add`（`457-491`）、`merge`（`529-547`）、`getPoles`（`595-603`）。

**Province 字段表**（`22-44`）：

| 字段 | 含义 |
|---|---|
| `i` | 主键 |
| `name` | 省名 |
| `state` | 所属州 |
| `burg` | 省会 burg |
| `form` | 省形态（头衔） |
| `cells` | 格数 |
| `area` / `population` | 面积/人口 |
| `center` / `pole` | 中心格 / 极点坐标 |

**三层行政结构 `[归纳]`**：FMG 的地图行政是 `state → province → burg` 三层，但三者并非严格树：burg 直接挂 `state` 与 `province` 两个指针（`Burg` 36–69 中 `state`、`province` 字段），省与州共享格，因此"一个省里可以有跨省/直属于州的城市"。这种"格归省、点归州"的混合使界面可以同时画省界与城市归属，但也要求编辑操作同时维护两套归属（`seatProvince` 933–943、`adjustProvinces` 1644–1739）。

**荒野省与殖民地**：`provinces.generate`（`238-366`）对没有国家的陆地也用 `isPassable` BFS（`346-361`）划出"野省"（Pirate/Free 等形态）；有母国但位置偏远的定居点则用 `colonyOf`（`toponyms-generator.ts:534-539`）按母国词根命名（`305-312` 前的分支负责生成殖民地名）。这意味着"未宣称的土地"在 FMG 里不是空白，而是"地理上有区划、政治上无归属"的过渡层。迁移时可以照搬：在玩家建国之前先把地块分好组，建立"荒地省"概念，可以减少后期扩张时重排省界的成本。

### 2.6.1 省形态的自增强

`provinces-generator.ts:159-160` 记录：某州用过一种省形态后，下次给该州省份命名时该形态权重 +10。效果是同一国家的大多数省份叫 County/Province，偶尔出现一个 March/District 作为"边区"感；这是用 3 行代码换来的"国家内部制度统一感"。**[归纳] 迁移价值高、成本极低：任何"给对象随机选类型"的地方都可以加"同类上次的选择倾斜"来避免打散。**

### 2.7 军事（military）

`src/model/political/military-generator.ts`（部分读取：结构、常量、draft/deploy 主干）。

- `Regiment` 结构 `15-38`；常量 `53-59`：`UPKEEP_COST=20`、`MIN_UPKEEP=0.05`、`EQUIPMENT=0.365`、`FRONT_DEPTH=2`、`RESERVE=0.3`、`REACH=150`、`REGIMENT_SIZE=3`。
- 修正表：`STATE_MODIFIER`（`63-128`）、`CELL_MODIFIER`（`130`）、`BURG_MODIFIER`（`163`）。
- **征募 `draft()`（`300-482`）**：每格农村人口/100 × `unit.rural` × 格类型修正 × 州修正 × 警觉；文化不匹配 `/2`（Union 仅 `/1.2`）、宗教不匹配 `/1.4`（Theocracy `/2.2`）、跨陆块 `/1.8`（Naval `/1.2`）；首都 `×1.2`；装备不足时降级为 levies（民兵）。
- `form`（`485-517`）组建军团、`gather`（`520-557`）集结、`deployToFronts`（`573-658`）按 `FRONT_DEPTH`/`REACH` 布置到战线；`getName`（`660-672`）、`getEquipped`（`675-696`）、`getUpkeep`（`699-709`）、`getBattleUpkeep`（`717-719`）、`getPower`（`722-724`）、`generateNote`（`762`，战争中挑事由 `782`）。单位战力 `getUnitPower`（`src/model/political/battle/military-units.ts:10-20`，`FOOT_SPEED 4.3`、`RANGE_POWER 680`）。

**战斗时间基准**：`ROUND_TICKS = 6`（`src/model/political/battle/movement.ts:39`），每 tick 对应 `TICK_SECONDS`（`docs/domain/battles.md` 记为 8 秒，即一轮约 48 秒）；`battle.ts:1569` 附近以 `maxRounds × ROUND_TICKS` 作兜底上限。**FMG 的战斗是"播放"而非"运算"**——单位推进在 UI tick 中模拟，地图状态的改动通过 `MapEvent`/`logAct` 写回。

### 2.8 稳定度（stability）

`src/model/political/stability.ts`（全文读取）：
- `STABILITY_PARTS`（`9-18`）共 9 个分项：`BASE, PROSPERITY, COURT, ARMY, REMOTENESS, DIVERSITY, CORRUPTION, BURDEN` 等。
- 常量（`23-34`）：`BASE=0.5`、`PROSPERITY 0.5/0.5`、`COURT=0.25`、`ARMY 0.15/0.005`、`REMOTENESS=0.15`、`DIVERSITY=0.2`、`CORRUPTION 0.2/40`、`BURDEN 0.15/0.5`。
- `get`（`41-55`）加权求稳定度；`getProvinces`（`64-97`）按省分解（省稳定 = 州稳定 ± 省自身项）；`index`（`100-118`）。

**[归纳]** 稳定度公式是"线性加权 + 截断到 [0,1]"，没有反馈回路；它是一个**静态评估函数**，不是动态系统，迁移时不能期待"叛乱会自动发生"——叛乱来自 `zones.addRebels` 的显式采样（见 §2.9）。

### 2.9 世界事件覆盖层（zones）

`src/model/political/zones-generator.ts`（部分读取）：`Zone`（`16-26`）、配置表（`39-52`）定义 12 类事件的权重/规模：invasion 2、rebels 1.5、proselytism 1.6、crusade 1.6、disease 1.4、disaster 1、eruption 1、avalanche 0.8、fault 1、flood 1、tsunami 1、famine 1。`generate`（`140-155`）按权抽样；`addInvasion`（`157-222`）、`addRebels`（`224-319`）、`addProselytism`（`321-367`）、`addCrusade`（`369-392`）、`addDisease`（`394-462`）、`addFamine`（`488-528`）、`addDisaster`（`603-659`）、`addEruption`（`661`）、`addAvalanche`（`697`）、`addFault`（`733`）、`addFlood`（`769`）、`addTsunami`（`817`）。

**[归纳]** FMG 的"世界动态"是**一次性生成的覆盖层**：地图生成后不再推进，zones 只是"标注将来会怎样"；zones 与 `pack.events`（见 §6）是两套东西，zones 未必写 events，events 才是时间线。迁移时要把二者合流。

### 2.10 抽象：领域扩张的通用模式

| 领域 | 扩张函数 | 预算公式 | 成本项 | 是否写入 events |
|---|---|---|---|---|
| 文化 | `cultures.expand` `1870-1947` | `cells.length * 0.6 * growthRate`（`1877`） | biome（原生 10；Hunting×5；Nomadic forest×10；一般 ×2，`1896-1901`）、height（`1903-1916`，水域用 area）、biomeChange 20、`cellCost = (…)/expansionism`（`1916` 后） | 否 |
| 国家 | `states.expandStates` `456-522` | `(cells.length/2)*density*growthRate`（`466`） | cultureCost(−9/+100)、populationCost、biomeCost、heightCost、riverCost、typeCost；`p+10+cellCost/expansionism` | 是（历史战争） |
| 省 | `provinces.generate` `92-370` | `gauss(20,5,5,100)*sqrt(ratio)*density`（`120-121`） | 高程成本 `100/30/10/100`（`205`） | 是（割让/独立） |
| 宗教 | `religions.expandReligions` `1077-1125` | `cells.length/20*density*cultures.growthRate`（`1071-1074`） | cultureCost 10、stateCost 10、passageCost；`p+10+cellCost/max(expansionism, 0.1)` | 否 |
| 异端 | `expandHeresies` `1127-1165` | 同宗教 | `religionCost = 0`（母教格）否则 2000；`normalizeHeresiesForExpansion` `1167-1213` | 否 |
| 市场 | `markets.scoreBurgs` `54-67` | 无 Dijkstra，按 burg 打分 | 首都 ×2.5、港口 ×1.2、十字路口加成、费率扣减、噪声 ×(random×2+0.5) | 否 |
| 旅程 | `journeys` | `ON_ROAD_DISCOUNT .5, OFF_ROAD_PENALTY 5, BASELINE_BIOME_COST 50` | 见 `src/model/story/journeys/journeys-generator.ts:15-22` | 是 |
| 贸易 | `TradeRoutes.search` `25` | 2 状态 Dijkstra（`land`/`water`） | `WATER_COST 0.2`（`trade-routes.ts:4`） | 否 |

**迁移结论**：这套"以固定预算 + 每格成本/扩张性"的 Dijkstra 扩张是 FMG 可直接搬到 WorldBox-like 的**第一资产**。它的优点是：结果确定（给定 seed + 成本表）、天然连通、自然形成"文化/国家/宗教边界不一致"的有机感。缺点是所有成本都是硬编码常量、没有反馈（一旦地形/人口固定，结果就固定） **[归纳]**。

### 2.11 政治实体的生命周期与一致性维护

FMG 的州不是"只增不减"的：地图编辑和生成器都通过一组**受控操作**改动它，每一步都要维护邻接、省归属、外交关系与事件引用。以下按函数职责归纳（具体内部分支以源码为准）：

| 操作 | 入口 | 主要职责 | 关联的事件/联动 |
|---|---|---|---|
| 立国 | `add` `1250-1264`、`found` `1267-1328` | 新建州、设首都、注册到 map | 写 `Events`（探索/建立类） |
| 并入 | `merge` `1361-1412` | 源州格划入目标、首都降格、省改属、统计合并 | `Events.remapStates`（`events.ts:292-324`）+ `logAnnexation` `1415-1426` |
| 删除 | `remove` `1331-1358` | 清除州、重分配格/邻接 | 依赖事件层 `remapStates` 清引用 |
| 降为省 | `demoteToProvince` `1444-1470` | 小国/飞地 -> 省 | 省列表 + 事件 |
| 改格集合 | `setCells` `1617-1641` | 重算 `cells.state` | 需重算 minimize |
| 省界重建 | `adjustProvinces` `1644-1739` | 保证每省连通、省界对齐 | 性能热点（§9 #14） |

**一致性设计**：FMG 用"单写入者 + 显式修复函数"而不是事务：所有对 `pack.events` 的修改走 `Events.add/update/remove`，所有对州的批量改动配 `recalculate()`（`1241-1247`）与 `Events.remapStates`。**[归纳] 这与事件系统的 `auto` 标记、`repair`（`events.ts:355-385`）配合，形成"能自愈的存档"**：位置错的战场会被 `relocateBattles`（`388-398`）挪走，进行中的战争会被 `closeOngoing`（`401-405`）收尾，缺参战方的会被 `validate`（`703-735`）判无效。

**迁移建议**：自研若坚持"编辑即事务"，可以没有这些 repair；但只要有"玩家/AI 删并国家"的操作，就一定要**有事件引用重映射表**（stateId、burgId、cultureId、religionId 四张），否则历史文本会指向不存在的实体 **[归纳]**。

### 2.12 参数速查表（政治/经济/军事）

| 参数 | 默认/范围 | 定义位置 | 作用 |
|---|---|---|---|
| `cultures.limit` | 12（随机 `gauss(12,3,5,30)`） | `options-model.ts:108-112`、`280-297` | 文化数量上限 |
| `states.limit` | 18（随机 `gauss(18,5,2,30)`） | 同上 | 国家数量上限 |
| `states.sizeVariety` / `cultures.sizeVariety` | 4（随机 `gauss(4,2,0,10,1)`） | 同上 | 扩张性 `expansionism = rn(random*variety+1,1)` |
| `growthRate` | 1（随机 `rn(1+random,1)`） | 同上 | 州与文化共享的扩张预算倍率 |
| `provinces.ratio` | 20（随机 `gauss(20,10,20,100)`） | 同上 | 每 100 burg 对应省数（`provinces.generate` `147`） |
| `religions.limit` | 6（随机 `gauss(6,3,2,10)`） | 同上 | 组织宗教上限 |
| `burgs.limit` | 1000（= `AUTO_BURG_LIMIT`） | `options-schema.ts:34` | 城镇数量上限 |
| `TRIBAL_DEVELOPMENT` | 12 | `states-generator.ts:190` | 低于此发展度用部落形态 |
| `DEFAULT_TAX_BY_FORM` | 见 §2.4 表 | `states-generator.ts:199-205` | 见 §2.4 |
| `SIZE_CORRUPTION` / `DIVERSITY_CORRUPTION` | 15 / 10 | `states-generator.ts:216-218` | 腐败修正 |
| `UPKEEP_COST` / `MIN_UPKEEP` / `EQUIPMENT` | 20 / 0.05 / 0.365 | `military-generator.ts:53-59` | 军团维持/装备 |
| `FRONT_DEPTH` / `RESERVE` / `REACH` / `REGIMENT_SIZE` | 2 / 0.3 / 150 / 3 | 同上 | 战线深度/预备队/抵达距离/团规模 |
| `WARS_PER_STATE` / `MAX_WARS` | 0.6 / 20 | `history-generator.ts:19-20` | 历史战争密度 |
| `BURG_NAMED` | 0.35 | `provinces-generator.ts:20` | 省以 burg 命名的概率 |

---

## 3. 文化与宗教

### 3.1 文化

`src/model/society/cultures-generator.ts`（2136 行，读取了结构与全部算法段：1–130、1128–1300、1400–2121、2124–2136）。

**文化集 `CULTURE_SETS`（`src/data/culture-sets.ts:2-11`）与默认选法**：

| set | 默认条目数 | `max` | 概率 |
|---|---|---|---|
| world（all-world） | 59 | 32 | 10 |
| european | 21 | 21 | 10 |
| oriental | 21 | 21 | 2 |
| english | 10 | 10 | 5 |
| antique | 19 | 10 | 3 |
| highFantasy | 21 | 21 | 11 |
| darkFantasy | 37 | 18 | 3 |
| random | 动态 | 100 | 1 |

`randomCultureSet`（`options-model.ts:371-373`）用 `CULTURE_SETS[*].probability` 经 `rw` 抽取。**注意条目数与 `max` 的差**：antique 19 条但 `max=10`，darkFantasy 37 条但 `max=18`，world 59 条但 `max=32`——意味着这两个大集合在 `selectCultures` 中会先被 `max` 截断，部分名字（如 antique 的重复 Roman 条目）永远不会被抽到 **[归纳]**。`Culture` 接口在 `23-49`。

**文化类型 `src/data/culture-types.ts:1-3`**：7 种（Generic、River、Lake、Naval、Nomadic、Hunting、Highland）**[归纳]**。

**放置 `generate()`（`1615-1807`）**：
1. 数量 `count = min(limit, set.max)`（`1620-1622`）；`populated < count * 25` 时按 `populated/25` 缩减（`1625`）。
2. `selectCultures`（`1668-1694`）：带"奇数拒绝"循环（最多 200 次）以打散默认顺序。
3. `placeCenter`（`1704-1721`）：`biased(0, max, 5)` 偏向已有人口处；最小间距 `spacing × 0.9`；最多 100 次重试。
4. `defineCultureType`（`1724-1738`）：按地形与邻接判定类型（如临湖→Lake、沿海→Naval、沿河→River、高海拔→Highland 等）。
5. `defineCultureExpansionism`（`1740-1749`）：Lake 0.8、Naval 1.5、River 0.9、Nomadic 1.5、Hunting 0.7、Highland 1.2、Generic 1.0。
6. 锁定文化重编号（`1752-1771`）；`Wildlands` 用 `unshift` 插到最前（`1798-1806`，作为"荒野文化"占位）。
7. `defineNames()`（`1810-1819`）：把文化集名写入 culture 的 name；`add()`（`1822-1868`）。

**扩张 `expand()`（`1870-1947`）**：
- 预算 `maxExpansionCost = cells.length * 0.6 * growthRate`（`1877`）。
- biome 成本（`1896-1901`）：原生 10；Hunting 为 ×5；Nomadic 对森林（biome 5..9）额外 +10；一般禁止项 ×2。
- height 成本（`1903-1916`）：用水域面积（area）做判断，避免穿过不可能的水域。
- biomeChange 20；`cellCost = cellCost / expansionism`（`1916` 附近）；仅 `pop > 0` 的格被赋值（`1941`）。
- `getNameDevelopment`（`52-56`）：用 FNV-1a hash 把文化名映射到 15–42 的"发展度偏移"，**刻意不消耗 PRNG**——这是为了"文化名不影响随机序列"的确定性设计，值得抄。
- `recalculate`（`1999`）、`remove`（`2005-2022`）、`regenerate`（`2099-2120`）、`getRiverCost`（`2124-2128`）、`getTypeCost`（`2131-2136`）。

**Culture 字段表**（`23-49`）：

| 字段 | 含义 |
|---|---|
| `i` / `name` | 主键与名 |
| `origin` | 源文化（派生时） |
| `type` | 7 类之一 |
| `expansionism` | 扩张性（0.7–1.5） |
| `race` | 种族（仅显示） |
| `center` | 文化中心格 |
| `cells` | 覆盖格数 |
| `area` | 面积 |
| `rural` / `urban` | 乡村/城市人口系数 |
| `nameBase` | 名字库 id（1..80+） |
| `color` | 颜色 |
| `shield` | 纹章形状 |
| `code` | 三字母代码 |
| `lock` | 是否锁定 |

### 3.2 宗教

`src/model/society/religions-generator.ts`（1549 行，主体读取）。

**类型与扩张**：`RELIGION_TYPES`（`30`）为 Folk / Organized / Cult / Heresy / Non-theism / Animism 等；`RELIGION_EXPANSIONS`（`31`）为 `["global", "state", "culture"]`。**[归纳] `docs/architecture/data-model.md:284` 只写 culture/global 两个，已与代码漂移。**

**命名方法 `approach`（`49-64`）**：14 种方法加权（如 "The X"、"X of Y"、"Xism"、"Cult of X" 等），`base`（`74-403`）提供 7 类词表：number 12、being 39、animal 85、adjective 110、genitive 28、theGenitive 24、color 29（合计 327 词）；`forms`（`405-434`）、`namingMethods`（`436-565`）、`types`（`567-608`）。`getDeityName`（`1477-1484`）返回 `${Names.getCultureDeity}, The ${meaning}`；`generateReligionName`（`1486-1523`）、`generateMeaning`（`1525-1546`）。

**扩张性 `expansionismMap`（`610-615`）**：Folk 0；Organized `gauss(5,3,0.1,10,1)`；Cult `gauss(0.5,0.5,0.1,5,1)`；Heresy `gauss(1,0.5,0.1,5,1)`。

**生成流程**（`generate` `634-655`）：
1. `generateFolkReligions`（`657-689`）：每个文化（或每个血脉组，按 `getKinCultures` `618-622`）一个民间信仰。
2. `generateOrganizedReligions`（`691-750`）：`required = limit − 已锁定的 Organized/Cult`；候选是 burg（按人口）或格（`s > 2`）；间距 `(w+h)/2/desired`；10–40% 概率生成 Cult（`700` 行附近）。
3. `specifyReligions`（`752-790`）：Non-theism/Animism 的 `deity = null`；`expansion` 若为 `"state"` 但没有 state 则回退 `"global"`（`762`）；分配颜色（`782-789`）。
4. `combineReligions`（`793-903`）：合并/去重；**锁定 id 槽位**；保留 `"Removed religion"` 的 `reservedOriginIds`；改名的旧宗教加 `"Old "` 前缀（`886-902`）。
5. `defineOrigins`（`906-950`）：随机游走聚类，`clusterSize = 100/max 2`（Organized）、`50/3`（Cult）；若 `expansion === "culture"` 且 `each(2)(center)` 则基于民间信仰派生。
6. `generateHeresies`（`952-990`）：对 expansionism ≥ 3 的 Organized 宗教在边界格生成异端，偏移 `gauss(0,1,0,3)`；`createHeresy`（`992-1014`）；工具函数 `getReligionsInRadius`（`1016-1052`）、`wouldCreateOriginCycle`（`1054-1068`）防环。
7. `expandReligions`（`1077-1125`）：预算 `cells.length/20*density*cultures.growthRate`（`1071-1074`，**借用了 cultures 的 growthRate**）；按 expansion 限制（culture 只走同文化、state 只走同国）；`cultureCost 10`、`stateCost 10`、`passageCost`；`total = p + 10 + cellCost / max(expansionism, 0.1)`。
8. `getPassageCost`（`1215-1222`）：水路 50（有海路 500，数值见锚点），陆路 1，有道路则 1、否则 biome/3，无路线时 biome 成本 **[归纳]**。
9. `spreadFolkReligions`（`1225-1259`）、`checkCenters`（`1261-1273`）、`recalculate`（`1276-1283`）、`add()`（`1404-1474`）。

**Religion 字段表**（`16-28`）：

| 字段 | 含义 |
|---|---|
| `i` / `name` | 主键与名 |
| `colony` | 母教（自派/异端） |
| `culture` | 绑定文化（culture 扩张时） |
| `type` | Folk/Organized/Cult/Heresy/… |
| `form` | 命名形态 |
| `expansion` | `global`/`state`/`culture` |
| `expansionism` | 扩张性数值 |
| `origin` | 起源地格 |
| `deity` | 神名（可为 null） |
| `center` | 中心格 |
| `cells` / `area` | 覆盖格数/面积 |
| `color` | 颜色 |
| `lock` | 锁定 |

### 3.3 文化、宗教与国家的三向联动

三个子系统并不是并列关系，而是互相"读字段"形成闭环。梳理已核实的耦合点：

| 耦合 | 方向 | 代码证据 | 效果 |
|---|---|---|---|
| 文化 → 国家扩张 | 读 `cell.culture`、文化中心群系 | `states-generator.ts:497-504`、`424-429` | 同文化格 −9、异文化 +100；国家倾向在"文化母土"上成型 |
| 文化 → 国家政体 | 读首府文化的名字库形态 | `states-generator.ts:946-1010` | 政体头衔用文化的名字库 |
| 宗教 → 国家政体 | 读首府宗教 `expansion==="state"`/类型 | `states-generator.ts:877-1023` | 生成神权政体（Theocracy） |
| 国家 → 宗教扩张 | 读 `cell.state` | `religions-generator.ts:1077-1125` | `state` 模式的宗教只在本国扩张 |
| 文化 → 宗教扩张 | 读 `cell.culture` | 同上 | `culture` 模式只在本文化扩张 |
| 路线 → 宗教传播 | 读 `getPassageCost` | `religions-generator.ts:1215-1222` | 沿路便宜、跨海极贵 |
| 文化/宗教多样性 → 稳定 | 读 `getDiversities` | `states-generator.ts:1110-1124`、`stability.ts` | 异质国家稳定度下降 |
| 文化/宗教多样性 → 征兵 | 读 culture/religion 匹配 | `military-generator.ts:300-482` | 异文化/异教征兵减半（Union/Theocracy 部分豁免） |
| 文化/宗教 → 纹章 | 文化决定盾形与配色 | `emblems-generator.ts:617-624` | 文化一致的邻国纹章相似 |

**[归纳] 这张表就是"文明系统地图"的骨架**：如果要自研 WorldBox-like，可以先实现其中 3 条最便宜的（文化→扩张折扣、宗教→神权政体、多样性→稳定），就能得到"看起来彼此关联"的文明世界。其余耦合可按需加。

**一个易混淆点**：宗教的 `expansionism` 与国家的 `expansionism` 名字相同但量纲完全不同——宗教的来自 `gauss(5,3,0.1,10,1)`（Organized）等（`religions-generator.ts:610-615`），国家的来自 `rn(random*sizeVariety+1,1)`（`states-generator.ts:366-392`）。两者仅在公式中都作为"每格成本的分母"（`cellCost / expansionism`）而形式相似 `[归纳]`。

---

## 4. 贸易与路线

### 4.1 路线生成总览（`src/model/economy/routes-generator.ts`，1145 行）

常量（`20-31`）：`ROUTES_SHARP_ANGLE = 135`、`VERY_SHARP = 115`、`MIN_PASSABLE_SEA_TEMP = -4`、`RIVER_TYPE_MODIFIER = 1.5`、`ROUTE_TYPE_MODIFIERS = {-1:1, -2:1.8, -3:4, -4:6, default:8}`。模型（`36-49`）：`Route`（`185-198`）；前缀表 `51-157`（104 条）、描述词 `158-176`（16 条）、后缀 `177-181`。

**入口 `generate()`（`238-249`）**：`Math.random = Alea(seed)`（239 行，注意这是又一个改写全局随机源的位置）。

**生成四类道路**：
1. **主干道 `generateMainRoads`（`453-475`）**：先 `calculateUrquhartEdges`（`286-325`）——从 Delaunay 三角网计算 Urquhart 图（每条边若不属于任何三角形的"最长边"则保留），作为道路的**候选边**；再用 `sortBurgsByFeature`（`260-281`）排序，按 `findPathSegments`（`421-428`）逐段连。
2. **小径 `generateTrails`（`488-510`）**：连接更偏远的 burg，路径成本用 `getLandPathCost`。
3. **海路 `generateSeaRoutes`（`512-534`）**：`getWaterPathCost`；`createWaterExitCheck`（`408-419`）保证海路从陆地出口下水。
4. **河路**：`findRiverRuns`（`559-592`）沿河段找可通航run，`emitRiverRun`（`604-639`）生成路线，`addMeandering`（`641-660`）做蜿蜒化；`buildRiverEdges`（`764-781`）。

**成本函数**：
- 陆路 `getLandPathCost`（`327-342`）：按地形坡度等。
- 水路 `getWaterPathCost`（`344-373`）：按海温（`MIN_PASSABLE_SEA_TEMP -4` 不可通航）等；`getRouteSegments`（`379-405`）把路径离散步长化；`getCellAnchor`（`548-554`）把格映射回锚点。

**后处理**：`mergeRoutes`（`708-734`）合并重叠路线；`getPoints`（`662-705`）用角度平滑（`ROUTES_SHARP_ANGLE 135`、`VERY_SHARP 115`）简化折线；`createRoutesData`（`736-761`）写入数组；`buildLinks`（`795-816`）建立**格-路线**邻接（后续 connectivity / 旅程 / 宗教 passageCost 都读它）；`connect`（`829-861`）；`isCrossroad`（`889-898`）判定"十字路口"（多条路线交汇的格）供市场加分；`add`（`901-930`）。

**连通率 `getConnectivityRate`（`1031-1050`）**：基础 0.8；有道路/海路 +0.2；有小径 +0.1。该值直接乘进 `burgs.definePopulation`（见 §2.2），也影响 `development` 的输入 **[归纳]**。

**命名 `generateName`（`1052-1082`）**：`ROUTE_CURVES` 等；`getPath`（`1083`）、`sync`（`1108`）、`mergeRoutePoints`（`1123-1136`）；`PAIR_BASE = 2**21`（`1140`）用于把 (a,b) 对压成整型 key。

**Route 字段表**（`185-198`）：

| 字段 | 含义 |
|---|---|
| `i` | 主键 |
| `group` | 类型（road/trail/sea/river） |
| `feature` | 依赖的地形要素（河/山口等） |
| `points` | 路径点数组 |
| `cells` | 经过的格 |
| `name` | 名称 |
| `burgs` | 连接的城市序列 |
| `length` | 长度 |

### 4.2 贸易图 `TradeRoutes`（`src/model/economy/trade-routes.ts`，全文读取）

- `WATER_COST = 0.2`（4 行）、`SWITCH_SPACINGS = 4`（5 行）、`LANDING_SPACINGS = 40`（6 行）。
- `search`（`25`）：**两状态 Dijkstra**（每个格两个状态：陆/水），水陆切换有代价；`measure`（`73`）度量；`buildGraph`（`113`）建图。
- **[归纳]** 它把"陆运便宜还是海运便宜"建模成状态图最短路的自然结果，而不是预设；这是把"贸易路线"直接接在路网之上、且与 `burgs.port` 一致的简洁做法。迁移时如果只要"城镇连通度"而不需要逐格贸易流，可直接用 `getConnectivityRate` 替代。

### 4.3 市场（`src/model/economy/markets-generator.ts`，部分读取）

`MARKET_FEE_DETERRENCE = 35`、`MARKET_MARGIN = 0.035`、`CROSSROADS_BONUS = 0.25`（`16`）。`generate` 在 `40` 行也做 `Math.random = Alea(options.map.seed)`（`!regenerate` 时）。`scoreBurgs`（`54-67`）：`capital ×2.5`、`port ×1.2`、`crossroads`（读 `routes.isCrossroad`）、marketFee 扣减、噪声 `×(random*2 + 0.5)`。

### 4.4 路线 × 发展度 × 宗教的耦合

- `development-generator` 在 `src/model/society/development-generator.ts:10-15` 有 `RIVER=1`、`COAST=1`、`SMOOTHING=2`、`NOISE=9`、`WAVES=3`、`MIN_BURG=5`；`generate`（`27-49`）**不读道路**。`docs/domain/development.md:78` 明确写着 "routes never enter it"。
- 但 `docs/domain/glossary.md:60` 写 Development "spread along routes"，与代码和 development.md 冲突（**文档漂移，见 §9**）。
- 宗教的 `getPassageCost` 读路线（`religions-generator.ts:1215-1222`），所以"路先于教"是硬依赖（管线 67 < 69）。

### 4.5 路网生成的三个取舍

1. **候选边来自 Urquhart 图而不是全 Delaunay**（`routes-generator.ts:286-325`）。全 Delaunay 边太多、路会织成网；Urquhart 图保留"每个三角形除去最长边"的骨架，天然是稀疏平面图，接近真实道路网的拓扑。代价是"某些合理直连"会因恰好落在某三角形的非最长边而缺失，所以还要有小径（`generateTrails` `488-510`）补连接。**[归纳] 迁移时如果城镇数 < 100，可以直接用 Delaunay 的 k-近邻边替代，省掉 Urquhart 的实现。**
2. **海路有温度禁区**：`MIN_PASSABLE_SEA_TEMP = -4`（`routes-generator.ts:20-31`），极地海不能通航，这会让北/南极附近的港口只靠陆路，形成"半孤立"地区。这是一个**用环境常量制造区域差异**的廉价手法。
3. **河流既是地形也是道路**：`generateRiverRuns`/`emitRiverRun`/`addMeandering` 让河段成为可通行路径，且 `RIVER_TYPE_MODIFIER = 1.5` 与 `ROUTE_TYPE_MODIFIERS`（`-1:1, -2:1.8, -3:4, -4:6, 默认:8`）把"道路等级"转成路径成本。宗教的 `getPassageCost` 正是用这套成本来做"沿河传播快"。**[归纳] 用一个成本乘数表把同一张路网复用到"贸易、宗教、旅程"三个系统，是 FMG 的经典复用技巧。**
4. **路线命名也走模板**：前缀 104 条、描述词 16 条、后缀（`routes-generator.ts:51-181`），`generateName`（`1052-1082`）按 `ROUTE_CURVES` 等模板拼装，而不是逐一设名。因为路多而人不会细看，模板化是合理的。

---

（第一部分结束；第二部分见 `DEEP_DIVE_politics_culture_names_part2.md`：命名生成器、历史/事件/时间、数据结构字段表、迁移算法与避坑清单。）
