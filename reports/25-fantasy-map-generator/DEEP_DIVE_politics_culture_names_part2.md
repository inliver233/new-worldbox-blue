# Azgaar Fantasy Map Generator 专项深挖（第二部分）：命名生成器、历史/事件/时间、数据结构、迁移算法与避坑清单

> 接 `DEEP_DIVE_politics_culture_names.md`。路径基准 `repos/25-fantasy-map-generator/`。`[归纳]` 为作者归纳，`[推断]` 为未运行验证的推论。

---

## 5. 命名生成器

### 5.1 总体架构：两步语义命名

FMG 当前的命名不是"音节拼接"，而是**"先抽词义（Meaning），再由词义渲染成字符串"**的两步架构。设计文档 `docs/domain/semantic-names.md` 用如下小节组织：Terms（20）、Elements（46）、Patterns（68）、What gets a meaning（87）、Lands and islands（104）、How a burg's meaning is picked（116）、How a meaning becomes a name（134）、Appropriation（149）、Where forms come from（165）、Name and meaning are independent（178）、Using it in code（208）、Preparing a name base（230）、Rules to keep（377）、Tests（388）。开发计划 `docs/prd/semantic-names.md` 在 645 行给出 Implementation status，656/667/679 行分别说明 Phase 2/3/4 的差异，11 行指出仍有硬编码残留。

**核心抽象（`src/types/names.ts`）**：
- `NameBase`（`69-94`）：一个名字库，包含 `id, name, extends?, length, joining, settled, places, waters, people, grammar, lexicon, patterns` 等。`female?`（94 行）是 `patterns` 上的字段，注释写"owners 人名中女性的比例"；但 93 行有一条 TODO："`female` 应属于 culture 而非 pattern"——即这条设计尚未落完。
- `Pattern`（`27-37`）：命名模板，如 `modifier-generic`、`owner-generic`、`generic-of`、`root-land` 等。
- `Formant`（`41-49`）：词素（形位）定义，含书写形式、语义、类别。
- `Grammar`（`54-59`）、`Template`（`64-67`）、`PatternLayout`（`97-100`）。
- `Meaning`（`123-133`）：**语义对象**，含 `pattern`（模式）、`tokens`（选中的概念）、`origin`（来源）、`salt`、`own`、`after`、`gloss`（释义）、`land` 等。`Named`（`135-137`）是"带名字的对象"接口。
- `SoundRule`（`8-17`）：音变规则；`Corpus`（`21-25`）：语料（音节/词首/词尾池）。

**运行时数据结构（`src/model/society/names/meanings.ts`）**：`Meaning` 的读写（`read 68-96`，`write 63-65`），`render`（`123-125`）与 `compose`（`129-132`）是纯渲染入口；`Composition.compose`（`163-196`）是核心算法（见 §5.5）。

**[归纳] 架构上的关键判断**：语义与字符串**解耦**——同一个 Meaning 在不同名字库下会渲染出不同字符串，同一字符串也可来自不同 Meaning。这样"改名不丢设定、换名字库不改设定"。这是 FMG 最新一代设计里最值得抄的**思想**，但其工程实现（80 个 name base、426 个概念、40 个 beam 置换）对一个中小型自研项目来说过重，建议只抄"Meaning 对象 + 渲染器"的壳（见 §8.2）。

### 5.2 NameBase：80 个名字库

- `src/data/name-bases/index.ts:5-88` 列出 80 个内置名字库 id；`94` 行 `import.meta.glob` 延迟加载；`readNameBase`（`97-102`）。
- **继承**：`NameBase.extends`（`types/names.ts` 69–94 区间）。加载与合并逻辑在 `src/model/society/names/name-bases.ts`：`resolve`（`70-76`）解析继承链；`entry`（`59-61`）、`uniqueId`（`37-46`）、`compose`（`31-34`）、`all`（`25-28`）、`sea: "human-generic"`（`17`）。
- **名字库结构示例（`src/data/name-bases/english.ts`）**：`length: [5,12]`（5）、`joining: ["of","the","upon"]`（6）、`settled: 0.65`（7）、`places`（9）从 1 起、`waters`（339）、`people`（508，male/female 两池）、`grammar`（754）、`lexicon`（755–1187，按 `city:` `+chester 3`、`land:` `+land 7` 形式列词尾与权重）、`patterns`（1188–1204，其中 `owner-generic weight 25`，`female 0.05`）。`human-generic.ts` 仅 `extends: "english"`（5）并把 `settled` 改为 0.5（7）——即"继承 + 少量覆写"。`chinese.ts` 的 `length [5,10]`、`settled 0.5`、`mode pick` 在 234/302/367、lexicon 在 409。
- **`extends` 带来的确定性风险**：继承链在运行时展平；如果名字库被迁移（`auto-update.ts` v1.160.0 的 nameBases 迁移，`LEGACY_BASES` 在 `43` 行）后 id 不保，存档内引用的 `culture.nameBase` 会对不上 **[归纳]**。

**`name-bases.ts` 其他接口**：`loadUsed`（`94-99`，记录已用名）、`loadLineage`（`111-124`）与 `lineage`（`127-134`）名字世系、`inherited`（`137-143`）、`joiningOf`（`146-148`）、`capitalize`（`151-154`）、`rulesOf`（`157-172`）、`peopleOf`（`175-180`）、`genderOf`（`184-196`）、`watersOf`（`199-201`）、`placeLength`（`204-206`）、`femaleFounders`（`209-211`）、`edit`（`236-238`）、`add`（`240-243`）、`copy`（`246-249`）、`replace`（`271-274`）。

### 5.3 概念与模式：426 概念、10 模板

**`src/data/name-concepts.ts`**：`SiteTag`（`2-29`）27 个地名标签；`SETTLEMENTS` 4 个（`41`：city/town/village/hamlet）；`PLACES` 111 个（`49-163`）；`MODIFIERS` 293 个（`164-460`）；`NUMERALS` 8 个（`461-471`）；`LANDS` 10 个（`473-485`）；`KINDS`（`486`）；`CONCEPTS` 总表（`489`），合计 4+111+293+8+10 = **426**；`GROUP_SETTLEMENTS`（`506-517`）；`OPPOSITES`（`545`）。

**`src/data/name-patterns.ts`**：`PATTERNS`（`15-58`）共 10 个模板及权重：

| 模板 | 权重 | 说明 |
|---|---|---|
| `proper` | 0 | 只用专名（如 "London"） |
| `feature` | 3 | 地形特征 |
| `modifier-generic` | 40 | 修饰词 + 通名（"New Town" 类） |
| `owner-generic` | 35 | 领有人 + 通名（"Johnson's Ford" 类） |
| `generic-of` | 10 | "X of Y" |
| `compound` | 8 | 复合词 |
| `relative` | 5 | 方位相对 |
| `description` | 0 | 描述型 |
| `root-land` | 65 | `isLand`，大陆级命名 |
| `modifier-land` | 35 | `isLand`，大陆级命名 |

`TAKES`（`61-68`）描述每个模板可接哪些概念类别；`kindsOf`（`70`）、`isPattern`（`73`）。

**`src/data/name-rules.ts`**：`JOIN_RULES`（`8-12`）、`SHARED_RULES`（`14-17`）、`NEAREST_LETTERS`（`20-54`，用于音变/连写）、`DEFAULT_LEXICON`（`56-58`，仅 `land: +ia`）——说明当名字库没有 lexicon 时回退到极简规则 **[归纳]**。

### 5.4 Toponyms：决定"给什么起名、抽什么义"

`src/model/society/names/toponyms-generator.ts`（884 行，全文读取）。

**常量（`81-106`）**：`SETTLED .85`、`LANDMARK .3`、`LAND_SITES 86-90`、`BIG_DESCRIBED .2`、`LAND_LENGTH 10`、`LAND_REDRAWS 3`、`FOUNDED .4`、`OWN_PEOPLE .1`、`CAPITAL_ROOT .2`、`WATER_SHARE .5`、`POOL_CELLS 4`、`SEA_DESCRIBED .8`、`NEIGHBOR_SHARE 40`、`LEVEL_CLIMB 8`、`TRIES 12`、`LAND_TRIES 48`、`RENAMES 16`、`NUMBERED .12`；`SEA_WORDS`（`109-176`，66 词）。

**流程**：
- `namings`（`182-233`）：按对象类型（burg/state/river/sea/lake/island/land…）组织命名策略。
- `drawFor`（`237-239`）：`seeded([seed, type, id, roll].join("|"))`——**按 (seed, 类型, 对象 id, 试次) 派生局部 PRNG**，保证"某个对象改不改名不影响别的对象"。
- `nameBurgs`（`258-275`）→ `burg`（`289-320`）→ `pickBurg`（`323-326`）→ `fillBurg`（`328-360`）→ `regrouped`（`364-383`）。
- **州名 `state`（`393-404`）**：`CAPITAL_ROOT .2` 概率以首都名根词起名（如"伦敦国"），否则走 `coinLand`。
- 陆地 `land`（`516-525`）、`nameIn`（`441-448`）、`placesOf`（`451-455`）、`renameIn`（`459-466`）、`renamedAfter`（`470-499`，被事件改名：以人名/事件命名，`RENAMES 16` 次尝试）、`colonyOf`（`534-539`，殖民地名随母国）、`setMeaning`（`542-551`）、`properOf`（`554-557`）。
- 水系：`nameRivers`（`584-594`）、`river`（`598-617`）、`sea`（`621-625`）、`lake`（`628-644`）、`island`（`648-660`）。
- 工具：`getCapitalRoot`（`686-689`）、`getPeopleRoot`（`692-697`）、`getSide`（`700-705`）、`getLandRoot`（`708-714`）、`accept`（`717-725`）、`getWater`（`736-756`）、`borrow`（`759-762`）、`getNeighbor`（`765-792`，`NEIGHBOR_SHARE 40`：引用邻国/邻文化名字以制造边界感）、`pickPattern`（`800-803`）、`settledShare`（`806-808`）、`sample`（`812-846`）、`isLongLand`（`854-855`）、`proper`（`868-872`）、`plainMode`（`875-878`）。

**唯一性/冲突处理 `accept`（`717-725`）**：用盐值 `salt = 0, 1, 2` 依次重抽；配合 `loadUsed` 检查全局已用名。**[归纳] 这是"轻量冲突解决"：冲突时不是加序号，而是换盐重抽；`NUMBERED .12` 才是兜底的加数字。** 这一点在迁移时值得照搬：**换盐重抽比加后缀自然，但要有上限**（`TRIES 12` / `LAND_TRIES 48`）。

### 5.5 Meanings：语义合成与三级宽松度

`src/model/society/names/meanings.ts`（445 行，全文读取）。

- 常量：`CLIPPED 2/3`（15）、`UNSAID 16`、`STRICT/LOOSE/ANY`（17）、`MIN_NAME 3`（19）、`STUTTER 20`、`LEFT_OVER 21`、`PLACE_ROOTS 22`。
- `gloss`（`49-60`）、`read`（`68-96`）、`proper`（`99-101`）、`coinedIn`（`115-120`）、`render`（`123-125`）、`compose`（`129-132`）。
- **核心 `Composition.compose`（`163-196`）**：以 `seededRandom(`${base.id}|${pattern}|${tokens}|${salt}`)` 为源；给出**严格度阶梯** `STRICT → LOOSE → ANY`（找不到合适的拼写形式就降一级），再加 `effort 0..3` 重试；最后用 `whole` 标志输出。这保证了"总能拼出一个名字"，且名字库越弱降级越多。
- 校验与适配：`isStub`（`199-203`）、`fittingAt`（`205-209`）、`layoutsOf`（`212-239`）、`standingAt`（`242-261`）、`agrees`（`264-275`）、`headClass`（`278-284`）、`personClass`（`287-294`）、`counts/counted`（`296-306`）、`join`（`313-345`）、`standsAt`（`349-357`）、`fitsBase`（`359-362`）、`wordsOf`（`377-393`）、`sitesOf`（`396-414`）、`isRoot`（`426`）、`goesUnsaid`（`430`）。

**[归纳] "严格度阶梯 + effort" 是防止死名的关键模式**：不是去写"重试直到成功"的随机循环，而是显式的"降级路径"。自研时可以简化为：候选形式 → 连写规则 → 截断到最小长度（`MIN_NAME 3`）→ 失败则回退到编号名。

### 5.6 Lexicon 与 Corpora：从"词形"到"新造词"

- **Lexicon（`src/model/society/names/lexicon.ts`，214 行）**：`SETTLEMENT_ENDINGS 15`（3）、`FLUENT 2/3`（16）、`DERIVED 19-22`（派生词尾表）。接口：`formsOf`（`48-51`）、`standInForms`（`54-57`）、`derivedForms`（`63-82`，由词干+词尾派生，如 `+chester`）、`authoredForms`（`85-88`，作者手写词形）、`spoken`（`107-111`）、`templatesOf`（`114-120`）、`patternWeight`（`123-125`）、`vocabularyOf`（`132-149`）、`coinedForms`（`165-174`）、`coin`（`177-209`，新造词）。
- **Corpora（Markov，`src/model/society/names/corpora.ts`，222 行）**：`SYLLABIC 16`、`MIN_CUT 3`（18）、`REDRAWS 12`（19）、`WALK_STEPS 20`（20）。`draw`（`43-55`）、`strangeness`（`58-63`）、`isFamiliar`（`66-72`）、`cut`（`86-91`）、`close`（`94-100`）、`walkChain`（`108-126`，马尔可夫游走）、`mineEndings`（`129-151`）、`calculateChain`（`153-166`）、`syllables`（`169-205`）、`closingOf`（`216-220`）。
- **关系**：名字库够强时走 `authoredForms / derivedForms`（"作者词典"）；缺词时 `coin` 与 `Corpora.syllables`（马尔可夫/音节拼接）兜底。`strangeness/isFamiliar` 用来做"听起来像不像这个词库"的门控 **[归纳]**。

### 5.7 Appropriation：借词改装（beam search）

`src/model/society/names/appropriation.ts`（219 行，全文读取）。

- `COSTS`（`11-23`）、`FIRST 3` / `TAIL .5`（24）、`TAIL_LENGTH 3`（25）、`FAMILIAR 3.5`（26）、`STRANGE_END 3`（27）、`PAIR_PRIOR 2` / `TRIPLE_PRIOR 12`（28）、`OTHERS .2`（29）、`BEAM 40`（30）。
- `adapt`（`54-71`）→ `adopt`（`74-85`）→ `writes`（`88-96`）→ `measure`（`109-132`，评分）→ `respell`（`135-168`，在候选拼写中做宽度 40 的 beam search）→ `standsFor`（`171-197`）→ `strangeness`（`200-214`）；`UNMARKED/plainOf`（`216-217`）。
- 用途：远方的地名不是凭空造，而是从另一个文化的名字"改装"而来——`COSTS` 表里对"保留首音节（FIRST 3）"的成本远高于"保留尾音（TAIL .5）"，即**优先保留词尾**以让名字"听起来像当地语言" **[归纳]**。

### 5.8 SoundRules 与音变

`src/model/society/names/sound-rules.ts`（178 行，全文读取）：`apply`（`40-42`）、`applyForeign`（`45-47`，外来音变）、`join`（`52-64`，连写规则）、`capitalize`（`68-84`）、`joiningOf`（`86`）、`doublesRule`（`106-111`，避免双写）、`sort`（`130-146`，规则按顺序应用）、`RULE_PURPOSES`（`154`）、`purposeOf`（`156`）。

`src/model/society/names/notation.ts`（部分读取）：`SILENT "_"`（12）、`STAR 14`，解析器 `read`（`20-34`）、`parseFormants`（`43-57`）、`formatFormants`（`59`）、`parseLexicon`（`81`）、`parseGrammar`（`98`）、`parseTemplates`（`138`）、`parseRules`（`152`）——即名字库文本用一套**迷你声明式记法**（`+chester 3`、`_` 静音、`*` 通配）书写，由 notation 解析成对象。**[归纳] 这套"记法解析器"是用数据驱动代替代码规则的核心，80 个名字库全部靠它声明；自研若不想维护 426 个概念，可先只做 lexicon + 模板两层。**

### 5.9 人名、族名与神名

`src/model/society/names/names-generator.ts`（204 行，全文读取）：常量 `PEOPLE_NAME 4`、`PEOPLE_TRIES 12`、`STEM_LENGTH 4`、`WORD_TRIES 60`、`WORD_PATIENCE 12`、`PEOPLE_LENGTH [4,8]`（`11-17`）。`getPerson`（`24-32`）、`womenShare`（`35-38`）、`getCulturePerson`（`41-43`）、`getCultureDeity`（`46-49`）、`getWater`（`53-59`）、`coin`（`62-66`）、`getWord`（`69-84`）、`getBase`（`87-116`）、`getCulture`（`119`）、`getBaseShort`（`129-134`）、`getStem`（`137-149`）、`getPeople`（`152-165`，族名）、`mapBase`（`168-171`）、`getEra`（`174-176`）、`getDemonym`（`188-201`，国民/形容词）。**`getCulturePerson`（`41-43`）用 `seeded` 隔离且只消耗一次环境随机**；`getCultureDeity`（`46-49`）供宗教 `getDeityName` 调用（`religions-generator.ts:1477-1484`）。

### 5.10 唯一性与确定性：三条规则

1. **局部 PRNG 优先**：`drawFor` 用 `[seed, 类型, id, roll]` 派生（`toponyms-generator.ts:237-239`）；`Composition.compose` 用 `base.id|pattern|tokens|salt`（`meanings.ts:163-196`）；`seededRandom` 为 FNV-1a + mulberry32（`src/utils/probability-utils.ts:133-142`）。**不消耗环境 PRNG 才能做到"改一个地名不影响后面的随机数"**。
2. **显式盐值重抽**：`accept`（`toponyms-generator.ts:717-725`）以 salt 0/1/2 重抽；`TRIES 12`、`LAND_TRIES 48`、`RENAMES 16`、`NUMBERED .12` 是兜底顺序。
3. **世系继承**：`loadLineage/lineage/inherited`（`name-bases.ts:111-143`）保证殖民地、继承国沿用母国词根；`getNeighbor`（`toponyms-generator.ts:765-792`）以 40% 概率借用邻居名字——**[归纳] 前者保证"历史连续"，后者保证"地理贴邻"。**

**反例（破坏确定性）**：文化/州生成阶段对 Toponyms 的调用多数直接吃环境 PRNG（如 `states.nameStates`、`religions.generateReligionName` 没有独立 seed 参数），所以"改一个参数会改变整条随机序列"。这是 FMG 仍存在的耦合 **[归纳]**。

### 5.11 命名系统的"可回归性"与测试边界

`docs/domain/semantic-names.md` 专设 "Rules to keep"（377）与 "Tests"（388）两节，说明作者把命名系统当作**有契约的子系统**而不是自由发挥的随机文本。可总结为四条可测试的性质：

1. **名字与语义独立**（178 行 "Name and meaning are independent"）：序列化 `Meaning` 后能重新渲染出同一字符串（相同 base/salt）；反过来说，改 `culture.nameBase` 不应让 `Meaning` 失效。
2. **渲染是纯函数**：`Meanings.compose`（`meanings.ts:129-132`）与 `Composition.compose`（`163-196`）的随机源完全由参数串出，不读全局状态——所以可以离线做"给定 (base, pattern, tokens, salt) 的 golden 快照"。
3. **失败有兜底路径**：严格度阶梯到 `ANY` 仍不行时，`goesUnsaid`（`meanings.ts:430`）允许某些词素"不说"（省掉），再由 `COIN` 或编号兜底；因此**任何输入都应产出非空串**。
4. **重名是受控的**：`accept` 的盐值重抽 + `TRIES/LAND_TRIES` 上限 + `NUMBERED` 是三级策略，测试可以断言"在小地图上不出现编号名"、"在极端重复语料下不崩"。

**迁移提示**：自研如果要抄语义命名，至少应保留性质 2（纯函数渲染）与 3（兜底路径），并写一条"给定 seed 两次生成结果完全一致"的回归测试——FMG 的 `seededRandom`/`drawFor` 就是为这条测试服务的。至于 80 个名字库，不必一次做完：先用 2–3 个（如 english 类、chinese 类）打通管线即可 **[归纳]**。

### 5.12 一个最小的"名字由来"数据流示例（推演）

以"某州名"为例（按代码路径推演，具体字符串取决于 seed）：
1. `states.nameStates`（`states-generator.ts:395-411`）调 Toponyms 的 `state`（`toponyms-generator.ts:393-404`）。
2. 若命中 `CAPITAL_ROOT .2`（`toponyms-generator.ts:81-106`），取首都名的根（`getCapitalRoot` `686-689`），加一个 land 类后缀（`lexicon.ts` 的 `land: +ia` 是 `src/data/name-rules.ts:56-58` 的默认词法）→ 得到"首都词干 + 通用后缀"的国名。
3. 否则走 `coinLand`（`toponyms-generator.ts:407-437`），以 `root-land` 或 `modifier-land` 模板（`name-patterns.ts:15-58` 中 `isLand` 两项）抽概念（`LANDS` 仅 10 个，`name-concepts.ts:473-485`）再渲染。
4. 若该州是由殖民地独立而来，`colonyOf`（`534-539`）会继承母国词根；若是被事件改名，`renamedAfter`（`470-499`）以人名/事件命名。
5. 名字的 `Meaning` 通过 `setMeaning`（`542-551`）写回对象，UI 可显示 gloss。

**[归纳]** 这条链解释了为什么 FMG 的地名"有既视感"：**国家的名字一半概率来自首都**，而首都是按可居度选的；所以"大地名"会沿着"可居度 → 首都 → 国名"链扩散，读起来自然有层级。

---

## 6. 历史、事件与时间

### 6.1 事件模型（`src/model/story/events.ts`，820 行，主体读取）

- `EVENT_TYPES`（`12`）共 12 类；`EventBase`（`14-24`）：`id, type, name, start, end?, note?, auto?, ...`。子类型：`War / Alliance / Vassalage / Battle / Custom`（`26-66`）；`MapEvent`（`68`）、`NewEvent`（`88`）、`EventPatch`（`91`）；`RELATION_KINDS`（`132-137`）；`EventIndex`（`152-156`）。
- **写入 API**：`add`（`248-258`，唯一写入口）、`update`（`261`）、`remove`（`270`）、`insert`（`752-761`，按 `start` 二分插入以保持按时间排序）、`removeUnless`（`782`）、`index/reindex`（`803-819`）。
- **维护**：`shiftYears`（`283-289`，改历法时整体平移）、`remapStates`（`292-324`，州合并/删除后把事件中的州 id 重映射）、`forgetActs`（`327`）、`moveRegiments`（`333`）、`dropRegiments`（`343`）、`repair`（`355-385`）、`relocateBattles`（`388-398`）、`closeOngoing`（`401-405`）、`followRelations`（`408-417`）、`logAct`（`427-444`，把政治行为记成事件）、`pairName`（`458-460`）、`followPair`（`525-550`）、`endRelations`（`553-562`）、`relationEvent`（`565-579`）。
- **用户工作保护**：`holdsUserWork`（`621-623`）、`checkPatch`（`626`）、`patched`（`637`）、`retype`（`668`）、`validate`（`703-735`）。事件用 `auto` 标志区分"生成器自动生成"与"用户手写"；重生成/修复时保护后者。
- **查询**：`list`（`170-184`）按类型/年份过滤（O(n) 扫描）；`index`（`803-819`）以 WeakMap 缓存，其失效依赖数组长度变化 **[归纳，见 §9]**。

**设计文档**：`docs/prd/events.md`（649 行）：Problem（3）、Solution（19）、rules every event keeps（273）、Dates（279）、Events of relations（327）、Political acts（394）、Save/load/migration（560）、Reproducibility（570）。其中 "Reproducibility" 一节强调事件必须可复现——对应 `Events.insert` 的排序与 `History.roll` 的 seed 隔离。

### 6.2 历史采样（`src/model/story/history-generator.ts`，全文读取）

- `WARS_PER_STATE = 0.6`（19）、`MAX_WARS = 20`（20）；`sampleSize`（`24-26`）；`pick`（`30-49`，轮转公平采样，避免总抽到前几个州）。
- `writePastWars`（`52-89`）为每个州写历史战争；`getOngoingStart`（`92-96`）给"现在仍在进行"的战争算起始；`writeVassalages`（`99-121`）：附庸年代 `gauss(40, 30, 1, 200)`。
- `roll`（`148-156`）：`Alea(`${seed}:history:${salt}`)`，并在 `finally` 中恢复 `Math.random`——**这是仓库中 seed 隔离的范例写法**。

**事件时间特点**：绝大多数历史事件是**回溯生成**的——生成地图时先造出现在的国家/宗教，再从 `year-750` 到 `year-6` 回溯补写战争、附庸、联盟，使"今天"的世界有一部自洽的过去。不是逐 tick 模拟出来的 **[归纳]**。

### 6.3 日期（`src/model/story/dates.ts`）

`PATTERN`（15）、`MONTH_DAYS`（16，无闰年）、`YEAR_DAYS`（18）；`parse`（`36-46`）、`write`（`55-63`）、`isValid`（`65-75`）、`ofYear`（`77`）、`compare`（`86`）、`shift`（`98`）、`formatLength`（`141`）、`format`（`161`）、`formatRange`（`173`）。日期以**文本字符串**存储（便于人类读写与本地化），比较与平移靠 parse。

### 6.4 历法 `lore` 与日历联动（`src/model/story/lore.ts`，全文读取）

- `generate`（`11-16`）：`seeded(`${seed}|lore`)` 生成历法（纪元名称、当前年、月名等）。
- `setYear`（`25-32`）：改"当前年"时**同步平移所有事件**（调用 `Events.shiftYears`）。
- `setEra`（`34`）。
- `options-model` 中 lore 的默认年份为 1000（`options-model.ts` 对应字段）。

### 6.5 事件与存档/迁移

- 存档把事件存成 JSON 记录：`src/services/io/save.ts:89`、`205`；读档 `src/services/io/load.ts:56`（`376` 行附近接入）；文化与宗教、省的读写分别在 `load.ts:13 / 29 / 30`。
- `src/services/io/auto-update.ts`：v1.159.0 把旧的 `campaigns` 迁移为 `events`（`2335` 起）；v1.160.0 做 nameBases 迁移（`2466` 起，`LEGACY_BASES` 在 `43`）。**[归纳] 这说明事件模型与名字库迁移是最近两个版本的重构点，文档/教程滞后于代码。**

### 6.6 事件与 Zone、Marker 的关系

- `zones-generator` 的 12 类"世界事件"（入侵、叛乱、传教、十字军、瘟疫、饥荒、灾害…）是地图上的**区域覆盖层**，描述"如果世界继续运转会发生什么"，**不写 `pack.events`** **[归纳，基于对该文件所读段落的判断]**。
- `markers-generator` 的战场等标记会**读** war 事件（`markers-generator.ts:1114`），形成"事件 → 地图标记"的单向派生。
- `journeys` 生成的旅程故事走 `Events` 写入。

**[归纳] 三者语义边界**：`events` = 已发生/正在发生的事实（时间轴）；`zones` = 未发生的可能（空间覆盖层）；`markers` = 事件的视觉派生。迁移时若要做"动态世界"，应当让 zones 在触发时转写为 events，从而把两套统一到时间轴。

### 6.7 时间系统的三个边界情形（迁移时必测）

1. **"进行中"的事件**：`end` 缺省即表示 ongoing；战争开始时 `getOngoingStart`（`history-generator.ts:92-96`）给出起始，`closeOngoing`（`events.ts:401-405`）在修复时收尾。自研要明确"现在"的参照系（`lore` 的年），否则"持续中"的战争永远不结束。
2. **改历法/改当前年**：`lore.setYear`（`lore.ts:25-32`）会把所有事件整体平移（`Events.shiftYears` `283-289`），而不是只改"现在"。这是正确做法：历史是相对的，平移保持间距。
3. **改地图（删国/并国/改教）**：事件里的引用要么重映射（`remapStates` `292-324`），要么整条作废（`removeUnless` `782`）；用户手写的事件被 `holdsUserWork`（`621-623`）保护。**没有这一步，存档会在几次编辑后出现"指向不存在国家的战争"。**

---

## 7. 关键数据结构字段表（补充）

### 7.1 State（`src/model/political/states-generator.ts:39-71`）

| 字段 | 类型/含义 |
|---|---|
| `i` | 主键（= 首都 burg 的 i） |
| `name` / `fullName` | 名/全称（`getFullName` `1142-1168`） |
| `form` | 政体形态（Monarchy/Republic/Union/Theocracy/Anarchy 或部落形态） |
| `formName` | 具体头衔（Kingdom、Duchy…） |
| `color` / `coa` | 颜色/纹章 |
| `center` | 中心格（首都所在） |
| `capital` | 首都 burg 索引 |
| `type` | 国家类型（Generic/Naval…） |
| `expansionism` | 扩张性 `[1, 1+sizeVariety]` |
| `growthRate` | 扩张预算倍率（默认 1） |
| `area` / `population` / `burgs` | 统计量 |
| `provinces` | 所属省数组 |
| `neighbors` | 邻国 id 数组（`findNeighbors` `554-581`） |
| `diplomacy` | 对每个他国的关系数组（`RELATIONS` 索引） |
| `tier` | 规模等级 0–4（`getTier` `420-422`） |
| `alert` | 警觉 0–1（`defineAlert` `1041-1068`） |
| `taxRate` / `marketFee` / `corruption` / `expenses` | 见 `StateFinance` |
| `lock` | 锁定标志 |

**StateFinance（`77-88`）**：`taxRate`、`nobleTax`（或贵族税）、`marketFee`、`corruption`、`expenses`（行政/基建/军事三档）、`debt` 等；默认值见 `DEFAULT_TAX_BY_FORM`（`199-205`）、`EXPENSES_BY_FORM`（`220-226`）、`CORRUPTION_BY_FORM`（`208-214`）。另 `levies`（`91`）与 `noFinance`（`94-105`）。

### 7.2 Event（`src/model/story/events.ts`）

| 字段 | 含义 |
|---|---|
| `id` | 主键 |
| `type` | 12 类之一（War/Alliance/Vassalage/Battle/Custom …） |
| `name` | 名称（如 "A-Bian War"） |
| `start` / `end` | 起止日期（文本，"Y.M.D" 格式；无 `end` 表示进行中） |
| `note` | 备注（自动生成的剧本描述） |
| `auto` | 是否生成器自动生成（`holdsUserWork` 保护用户手写） |
| `x` / `y`、`states`、`regiments` | 关联地理与参战方（不同子类型各自扩展字段：War 有参战州数组，Battle 有坐标/军团等） |

### 7.3 Meaning（`src/types/names.ts:123-133`）

| 字段 | 含义 |
|---|---|
| `pattern` | 模板 id（10 选 1） |
| `tokens` | 选中的概念 token 数组（×426 概念表） |
| `origin` | 语义来源（人名/族名/地形/事件） |
| `salt` | 重抽盐 |
| `own` / `after` | 是否自属/继任 |
| `gloss` | 人类可读释义 |
| `land` | 是否陆地级（`isLand` 模板用） |

### 7.4 NameBase（`src/types/names.ts:69-94`，摘要）

| 字段 | 含义 |
|---|---|
| `id` / `name` | 名字库 id 与名 |
| `extends?` | 继承的父库 id |
| `length` | 名字长度范围 `[min,max]` |
| `joining` | 连接词表（of/the/upon…） |
| `settled` | 定居地命名走模板的概率 |
| `places` / `waters` / `people` | 三套语料（地名/水名/人名） |
| `grammar` / `lexicon` | 语法与词汇（词尾+权重） |
| `patterns` | 模板权重表，含 `female?`（TODO 归属见 §5.1） |

### 7.5 其余已在前文列出的字段表

Burg（§2.2）、Province（§2.6）、Culture（§3.1）、Religion（§3.2）、Route（§4.1）。

---

## 8. 可迁移到自研 WorldBox-like 的宏观文明/文化/命名算法

> 以下按"投入产出比"从高到低排列；每条给出 FMG 依据、简化方案与伪代码。`[归纳]` 为作者建议。

### 8.1 预算驱动的区域扩张（首选，直接可抄）

**FMG 依据**：`cultures.expand`、`states.expandStates`、`provinces.generate`、`religions.expandReligions` 共享同一模式：FlatQueue Dijkstra + 累计预算 `maxExpansionCost` + 每格成本/扩张性（见 §2.10 表）。`FlatQueue` 是二叉最小堆（`src/utils/flat-queue.ts`）。

**伪代码（简化自 `states.expandStates` 456–522）**：

```
def grow(seeds, budget, cost_of, expansionism):
    heap = FlatQueue()
    for s in seeds: heap.push(s, 0)
    spent_or_best = {s: 0 for s in seeds}
    while heap not empty:
        c, p = heap.pop()
        if p > best[c]: continue                 # stale entry
        for n in neighbors(c):
            if n unsuitable: continue            # 如 h < 20
            cell_cost = (
                culture_cost(c, n) +             # 同文化 -9，异文化 +100
                population_cost(n) +             # 无人格 5000，有人格 max(20-s,0)
                biome_cost(n) + height_cost(n) + river_cost(n) + type_cost(n)
            )
            total = p + 10 + cell_cost / expansionism
            if total <= budget and total < best.get(n, INF):
                best[n] = total; owner[n] = seeds_owner; heap.push(n, total)
```

**要点**：① 成本里"同文化 −9"和"异文化 +100"制造自然的族群边界；② `p + 10` 给每步一个固定底价，防止在廉价地形上无限扩张；③ 预算是 `cells.length × 系数 × growthRate`，所以**格数越多国家越大**，天然随地图缩放；④ 只有 `best <= budget` 才落子，否则留白（荒野）。**迁移时把常量表做成数据文件即可。**

### 8.2 最小语义命名器（只抄"Meaning → 渲染"的壳）

**FMG 依据**：`docs/domain/semantic-names.md` 的核心思想是"名字与词义独立"；`Meaning`/`Composition` 在 §5.5。

**建议的简化三层（丢掉 426 概念与 beam search）**：

```
1) 抽义: 按对象类型选 pattern（如 burg → modifier-generic / owner-generic / proper）
         从 15–25 个概念（castle/river/ford/hill/new/old + 人名）抽 tokens
         生成 Meaning {pattern, tokens, salt}
2) 渲染: 对每个 token 查 base.lexicon（词形+权重，配连写规则）；
         若缺词 → derivedForms（词尾派生）→ 若再缺 → Corpora 音节兜底（马尔可夫）
3) 去重: 先 salt=0；冲突则 salt=1,2；再失败则 NUMBERED（加罗马数字）
```

**关键可迁移点**：① **固定"名字的由来"数据**（Meaning），这样 UI 可显示"此地意为'老渡口'"；② **连写规则（sound-rules.join、doublesRule）** 保证不会拼出怪词；③ 名字库用"继承 + 覆写"（`extends`）避免重复定义。

### 8.3 回溯历史事件账本（比"实时 tick 模拟"便宜得多）

**FMG 依据**：`History.writePastWars` 在生成时就回溯补齐 750 年内的战争/附庸（§6.2）；`Events` 单写入者 + 二分插入 + 用户工作保护。

**伪代码**：

```
def write_history(state, now_year, rng):
    for each state in fair_round_robin(sample(states, k = round(states * 0.6))):
        w = relation_weighted_pick(state, {War:6, Conflict:2, ...})
        start = now_year - gauss(100, 150, 750, 6)   # 过去 750–6 年
        end   = start + gauss(4, 5, 1, ...)
        events.add(War(name=..., start=fmt(start), end=fmt(end)))
        if P(0.8): name = f"{an}-{trimVowels(dn)}ian War"
```

**可迁移点**：① **事件必须能被"删除州/合并州"重映射**（`Events.remapStates` 292–324）；② **用户手写事件不能丢**（`auto` 标记 + `holdsUserWork`）；③ **日期是文本**，比较靠解析；④ **按 start 二分插入**以保持列表有序，查询才能用二分。

### 8.4 两状态贸易图（若需要贸易流）或连通率近似（若只要人口加权）

**FMG 依据**：`TradeRoutes` 的 `search`（两状态 Dijkstra，`trade-routes.ts:25`，`WATER_COST 0.2`）与 `routes.getConnectivityRate`（0.8 基础 + 道路 0.2 + 小径 0.1）。

**建议**：若游戏不需要"逐格贸易流向"，直接用 `connectivityRate` 乘进城市人口（`burgs.definePopulation`），成本 O(1)；需要"商路可视化"时再上两状态图。

### 8.5 关系矩阵与战争触发（轻量外交）

**FMG 依据**：`generateDiplomacy`（`663-842`）的 4 张关系采样表、附庸判定（`P(0.8)` 且人口比 > 2）、战争命名与参战判定、关税表（`844-874`）、`RELATIONS` 9 态（`src/data/diplomacy.ts:13-70`）。

**可迁移点**：关系不是连续值而是 9 个离散态 + 逆关系表；这是低复杂度、高表现力的做法 **[归纳]**。

### 8.6 别的可抄的小机制

- **`getNameDevelopment`（`cultures-generator.ts:52-56`）**：用确定性 hash 从名字派生数值属性且不耗 PRNG——迁移到"文明特色由名字 hash 决定"可省掉大量随机字段。
- **`getBiomeCost` 的"原生群系 10 / 一般 ×2 / 特化 ×5~×10"**（`cultures-generator.ts:1896-1901`）：一个系数表就能让"游牧怕森林、渔民爱海岸"。
- **`getRiverCost` / `getTypeCost`**（`cultures-generator.ts:2124-2136`）的"按扩张类型给海岸/平原不同惩罚"，例如 `type === "Nomadic" ? 60 : 20`、`Naval/Lake ? 0`。
- **`getTier`**（`states-generator.ts:420-422`）：`min(floor(area / median * 2.6), 4)` 用"相对中位面积"而不是绝对面积，天然适配不同地图规模。

### 8.7 方案权衡对比（FMG 的选择与代价）

| 维度 | FMG 的选择 | 常见替代 | 代价/局限 | 自研建议 |
|---|---|---|---|---|
| 区域划分 | 每领域一次"预算 + 每格成本"的 Dijkstra（FlatQueue） | 细胞自动机/多智能体逐轮扩散 | 结果冻结、无反馈；常量硬编码；改网格要重标系数 | 直接抄，成本表数据化 |
| 命名 | 语义两步：Meaning（pattern+tokens）× NameBase 渲染 | 纯音节/马尔可夫拼接；纯模板+词表 | 80 个名字库 + 426 概念 + 记法解析器，维护成本高 | 抄"Meaning 对象 + 渲染器 + 连写规则"，词表先小后大 |
| 历史 | 生成时回溯补齐 750 年事件，非逐 tick 正演 | tick 驱动模拟 | 事件间因果弱；需要维护函数（remap/repair） | 先回溯，后接实时 tick 把事件追加 |
| 随机性 | 局部 `seededRandom(…|id|roll|salt)` + 部分全局 PRNG | 全局单一 RNG 流 | 部分调用仍吃环境随机，改参数会牵动后续 | 统一从 `rng` 传参 |
| 贸易 | 格级两状态 Dijkstra（陆/水），另有 O(1) 连通率 | 城市图最短路；只算连通率 | 格级计算较重 | 先连通率，必要时图最短路 |
| 文化/国家关系 | 两套独立扩张，边界自然错位 | 国家由文化派生（同界） | 需额外做"同文化折扣"等弥合（−9/+100） | 独立扩张更耐看；用 2–3 个耦合系数调节重合度 |
| 宗教扩张范围 | `global/state/culture` 三值 | 统一按文化传播 | 三值组合带来更多分支 | 保留三值，但文档要同步 |

**展开说三点**：

1. **"独立扩张"优于"派生边界"**。FMG 里国家边界、文化边界、宗教边界是三次独立的 Dijkstra（只是彼此在成本上给折扣/惩罚），所以会出现"一个帝国横跨三种文化、国境内的宗教又和邻国连成一片"的自然图景。如果自研图省事让"国家=文化"，地图会失去层次感——这也是 FMG 地图"耐看"的主要原因之一 **[归纳]**。
2. **语义命名值不值得抄？** 如果游戏需要"地名显示含义、改语言不丢设定、远方地名有语言亲缘感"，值得抄其**数据结构**（Meaning 可序列化、NameBase 可继承）；如果只是要一批好听的名字，音节的马尔可夫就能满足。FMG 的 80 个名字库与 426 概念本质上是**内容**成本而非**技术**成本，技术骨架并不复杂——难在长期的内容生产与一致性测试（`docs/domain/semantic-names.md` 特设 Rules to keep 与 Tests 两节，正说明这一点）。
3. **回溯历史是"性价比最高"的叙事技术**。它只需在生成结束前跑一次采样，就能给每个国家配上一部可信的过去，且事件的数据结构与实时系统完全一致——未来要接实时模拟时，实时事件只是"再加一段 start 在现在之后的事件" **[归纳]**。

### 8.8 端到端调用链（两条可复核的锚点链）

**链 A：一个城镇名从 seed 到字符串**

1. `src/app/lifecycle.ts:77-91` 的 `generate()`：先 `setSeed`，再 `Options.randomize`，再 `GenerationPipeline.run`；`src/app/seed.ts:14-26` 把 `Math.random` 设为 `Alea(options.map.seed)`。
2. `src/model/generation-pipeline.ts:39-84` 顺序执行；第 65 步 `burgs` → `burgs-generator.ts:91-209`：首都（`106-143`）、城镇（`145-182`）、命名入口（`189`，首都先命名）。
3. `toponyms-generator.ts:258-275` 的 `nameBurgs` → `burg`（`289-320`）→ `pickBurg`（`323-326`）挑策略 → `drawFor`（`237-239`）以 `[seed, type, id, roll]` 派生局部 PRNG → `pickPattern`（`800-803`）按名字库 `patterns` 权重（如 `english.ts:1188-1204`）抽模板 → `Sites`（`sites.ts:151-157`、`161-169`、`172-185`）抽概念 → 组装 `Meaning`（`types/names.ts:123-133`）。
4. `meanings.ts:163-196` 的 `Composition.compose`：`seededRandom(`${base.id}|${pattern}|${tokens}|${salt}`)`，严格度阶梯 `STRICT/LOOSE/ANY`（`meanings.ts:17`）加 `effort 0..3`；词形来自 `lexicon.ts:48-82`（`formsOf/standInForms/derivedForms`），缺词走 `coin`（`177-209`）或 `corpora.ts` 的马尔可夫 `walkChain`（`108-126`）。
5. 去重：`toponyms-generator.ts:717-725` 的 `accept` 以 salt 0/1/2 重试，配合 `name-bases.ts:94-99` 的 `loadUsed`；兜底 `NUMBERED .12`（`toponyms-generator.ts:81-106`）。
6. 结果写入 `burg.name`；随后 `burgs-generator.ts:401-410`（人口）与 `412-426`（纹章），并可在 `save.ts` 的 JSON 记录中看到。

**链 B：一场历史战争从采样到存档**

1. 第 66 步 `states`：`states-generator.ts:443-454` 的 `generate()` 先 `pack.events = []`（`444`），再 `createStates`（`366-392`）/`expandStates`（`456-522`）/`normalize`（`524-541`）。
2. `rollWars`（`631-654`）与 `generatePastWars`（`657-660`）；采样由 `history-generator.ts:52-89` 的 `writePastWars` 负责，随机源是 `history-generator.ts:148-156` 的 `roll`（`Alea(`${seed}:history:${salt}`)`，`finally` 恢复 `Math.random`）。
3. `generateDiplomacy`（`663-842`）：关系表（`676-679`）→ 附庸（`733-736`）→ 宣战与命名（`741-824`）→ `Events.add`（`827-836`）→ `writeVassalages`（`837`）。战争名由 `${an}-${trimVowels(dn)}ian War` 生成，`trimVowels` 在 `src/utils/language-utils.ts:20`。
4. `Events.add`（`events.ts:248-258`）→ `insert`（`752-761`，按 `start` 二分插入）→ 数组保持时间序；`index/reindex`（`803-819`）维护查询缓存。后续 `markers-generator.ts:1114` 读取战争事件生成战场标记。
5. 持久化：`save.ts:89/205` 写 events 记录，`load.ts:56`（`376` 附近）读回；改历法时 `lore.ts:25-32` 调 `Events.shiftYears`（`events.ts:283-289`）整体平移。
6. 编辑国家后：`Events.remapStates`（`events.ts:292-324`）重映射州 id；`repair`（`355-385`）保持结构合法。

**不变量（迁移时应当写成断言）**：① 事件列表按 `start` 有序；② `start <= end`（若有 end）；③ 引用到的 state/burg/culture/religion id 存在或已重映射；④ 自动事件可被重生成，`auto=false` 的用户事件不可被覆盖；⑤ 同一 seed + 同选项 → 同一事件序列（依赖 `History.roll` 的隔离）。

### 8.9 落地顺序建议与"不该抄"的清单

**建议顺序（每步都能独立产出可见效果）**：
1. **数据底座**：格图（可用六边形或 Voronoi）、seed 化 RNG（FNV-1a + mulberry32 一行即可）、`FlatQueue`。
2. **可居度/人口**：照 `population-generator.rankCells` 的"可居度 + 河流 + 海岸 − 海拔"三因子打分（无需 goods）；得到 `pop`。
3. **文化扩张**：4–6 种文化、各带 1.0–1.5 的 expansionism，`expand` 的预算 Dijkstra；这是第一个"看起来像地图"的层。
4. **城镇 + 国家扩张**：burg 选址（首都要分散、后续按人口加权），state 用"同文化折扣"的预算 Dijkstra；加 `normalize`。
5. **最小命名器**：pattern（3 种）+ lexicon（每文化 100 词）+ 连写规则 + 盐值重抽；先不做 Markov/借词。
6. **回溯历史**：战争/联盟/附庸的加权采样 + 文本日期，写入 `events` 列表。
7. **路线**：Urquhart/Delaunay 边 + 陆路成本；连通率回写城镇人口。
8. 之后才是：宗教（三值扩张）、省、市场/贸易图、语义命名的 426 概念与借词系统。

**"不该照抄"的清单**：
- 全局 `Math.random` 赋值（§9 #1）；应统一 `rng` 传参。
- 把"现状类型"和"扩张规则"分别硬编码在两处（§9 #6 的 Nomadic 群系口径问题）。
- 用默认参数做"遍历全格"的查询（§9 #4）。
- 未完成的 `female` 归属语义（§9 #10）。
- 426 概念一次性上齐——先要有 2 个跑通的名字库与渲染管线，再谈内容扩容。
- 直接照搬文档里的旧参数值（§9 #2 已证明文档有漂移，**以源码常量为准**）。

## 9. 避坑清单（均附代码证据）

| # | 坑 | 证据 | 影响/建议 |
|---|---|---|---|
| 1 | **生成器直接改写全局 `Math.random`** | `states-generator.ts:258`（`recreate` 用 `Alea(generateSeed())`）、`routes-generator.ts:239`、`markets-generator.ts:40`、`history-generator.ts:150`（`roll` 恢复它）；同类写法还见于 goods/features/rivers/ice 等生成器 | 并发/嵌套调用会互相污染随机源；且 `recreate` 是**故意非确定**的。自研：所有随机从 `rng` 参数传入，禁用全局 |
| 2 | **文档与代码漂移** | 税率/腐败/市场费：`docs/architecture/data-model.md:215-219` 与代码 `states-generator.ts:199-226` 不符；宗教扩张：`data-model.md:284` 只写 culture/global，代码 `religions-generator.ts:31` 是 global/state/culture 三值；发展度：`docs/domain/glossary.md:60` 写 "spread along routes"，而 `docs/domain/development.md:78` 与 `development-generator.ts` 都表明路线不参与发展度 | 以代码为准；迁移时参数以常量区为准，别照抄文档 |
| 3 | **清空事件** | `states-generator.ts:444` 在 `generate()` 里 `pack.events = []` | 只重生成国家而忘了 remap 会丢历史；改州/并州要调用 `Events.remapStates`（`events.ts:292-324`） |
| 4 | **`getDiversity` 默认参数遍历全格** | `states-generator.ts:1110-1124`；只有 `defineStateForms` 预先缓存 | UI 频繁调用会 O(cells) 卡顿；自研把多样性预先算一次存字段 |
| 5 | **宗教扩张借用文化的 growthRate** | `religions-generator.ts:1071-1074` 里 `getMaxExpansionCost` 用 `cultures.growthRate` | 改文化扩张速度会意外地改宗教扩张速度；自研分开 |
| 6 | **`Culture` 的 Nomadic 判定与扩张惩罚群系口径不同** | 判定 `cultures-generator.ts:1725` 用 `[1,2,4]`；扩张惩罚 `1899` 用 `biome > 4 && biome < 10` | 若调整 biome 枚举，两处要同步；否则"判定为游牧"与"扩张怕森林"错位 |
| 7 | **事件索引缓存失效依赖长度变化** | `events.ts:803-819` 的 WeakMap 缓存 | 原地修改事件字段（不增删）后索引可能不刷新；自研用显式 dirty 标志 |
| 8 | **`Events.list` 线性扫描** | `events.ts:170-184` | 事件多时 UI 列表卡；加按 type/year 的索引 |
| 9 | **`selectCultures` 上限截断导致部分条目不可达** | `culture-sets.ts:2-11`：antique 19 条 `max=10`、darkFantasy 37/18、world 59/32；截断在 `cultures-generator.ts:1620-1622`、抽样在 `1668-1694` | "配置了却没出现"的名字并不是 bug；自研若希望均匀，应把 max 与条目数对齐或在抽样时分层 |
| 10 | **人物/名字的性别归属尚未落完** | `src/types/names.ts:93` TODO：`female` 应属于 culture 而非 pattern | 迁移时不建议照抄 `female` 语义，应显式建模在 culture 上 |
| 11 | **名称唯一性靠盐值重抽，有次数上限** | `toponyms-generator.ts:717-725`（`accept`）、`TRIES 12`、`LAND_TRIES 48`、`RENAMES 16`、`NUMBERED .12` | 大规模地图时名字会开始加编号；自研要大名字池或分层前缀 |
| 12 | **扩张预算公式把"格数"直接当尺度** | `states-generator.ts:466`、`cultures-generator.ts:1877`、`religions-generator.ts:1071-1074` | 换网格粒度（如六边形/四叉树）要重标系数，否则国家大小会整体漂移 |
| 13 | **`getPolesOfInaccessibility` 反复调用代价高** | `path-utils.ts:254-267`（polylabel precision 20）；每州/每省各调一次 | 大图时是热点；可缓存或降到 precision 10 |
| 14 | **`adjustProvinces` 逐省扫全格** | `states-generator.ts:1644-1739`（1734 附近） | 大规模国家修改省界会卡；先建按省索引的格桶 |
| 15 | **`recreate`/`regenerate` 语义不同** | `states-generator.ts:233-255`（regenerate）vs `257-364`（recreate，用 `generateSeed()`） | UI 按钮行为不同，迁移时明确"重随机"与"重排"两种语义 |
| 16 | **zone 与 event 是两套模型** | `zones-generator.ts:39-52`（12 类区域事件）vs `events.ts:12`（12 类时间轴事件） | 未来要"事件驱动世界"时需合流，先想清楚谁是谁的派生 |
| 17 | **日期为字符串，无闰年** | `dates.ts:15-18`、`parse 36-46` | 做长时段模拟时用年-月-日文本可以，但计算时间差要 `parse`；无闰年简化了历法但会偏 |
| 18 | **`Options.randomize` 让国家与文化共享 growthRate/sizeVariety** | `options-model.ts:280-297` | 参数耦合；若 UI 想分别控制需拆开 |
| 19 | **自动城镇上限** | `options-schema.ts:34` `AUTO_BURG_LIMIT 1000`；`burgs-generator.ts:191-208` 自动数量 `rn(populated/5/(points/10000)^0.8)` 且 ≤ populated/2 | 点太多时城镇会骤减；地图尺寸变化时先算这个上限 |
| 20 | **名字库 id 是存档契约** | `auto-update.ts:2466` 起迁移、`LEGACY_BASES`（43）；`name-bases.ts:37-46` `uniqueId` | 别随意改 id；改名库要么加迁移要么保留同 id |

---

## 10. 未验证项与后续

1. 本文所有结论来自静态阅读；**未运行**测试/构建，未做性能测量。§9 中"卡顿"类判断为基于复杂度的推断，标 `[推断]`。
2. `cultures-generator.ts`、`religions-generator.ts`、`routes-generator.ts` 的**词表/前缀表**只核对了条目数与边界，未逐条审阅语义恰当性。
3. `zones-generator.ts` 只读了类型表与各 `add*` 函数的签名/起止，未逐行读完 12 类事件的全部逻辑。
4. `military-generator.ts`、`markets-generator.ts` 为部分读取（结构与主流程）。
5. 战斗模拟（`battle.ts`、`movement.ts`）仅核对时间常量（`ROUND_TICKS=6`、`TICK_SECONDS=8` 来自 `docs/domain/battles.md`），未深入战术算法——它属于"实时模拟"专题，不在本次六主题内。
6. 若后续要落地迁移，建议先做最小切片：**§8.1 的区域扩张 + §8.2 的语义命名壳 + §8.3 的回溯历史账本**，三者共用"确定性 seed + 数据表常量"的基础设施，能在不引入 tick 模拟的前提下得到"看起来有历史的世界"。
