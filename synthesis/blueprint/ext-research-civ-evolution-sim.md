# 扩展来源调研：人类文明演进 / 文明兴衰模拟（开源项目与算法）

> 调研日期：**2026-12-18**。调研方向：civ-evolution-sim（文明演化机制、宏观历史、经济/政权/王朝、确定性历史评测）。
> 服务蓝图：`08-文明经济与政权`（主）、`22-宏观历史与涌现叙事`（主）、`16-里程碑路线图`（验收/演示）、`23-多人联机与Mod架构`（数据表/规则包边界）；并为 Ideas Lab `I-05 活世界导演（D-lite）`、`I-07 世界种子 DSL`、`I-08 演化实验室` 提供外部先例与算法参考。
> 资料落盘：`web_refs/ext-civ/SOURCES.md`（来源台账 S01–S40）、`web_refs/ext-civ/pages/`（Wikipedia 摘要 JSON 与 README 快照）；只读克隆源码：`repos/ext-civ/{thehumanbox,minerva,world-engine,sugarscape,worldbranch,clashvergence}`（`git clone --depth 1`，commit 见 §0.2）。全部克隆**只读**研究，未运行、未构建、未安装任何被调研项目的依赖。
> 证据口径：源码锚点写 `repos/ext-civ/<name>/<文件>:<行号>`；网页写 `S0x`（对应 SOURCES.md 行）；`[自读源码]`＝直接读到源码/文档；`[网页]`＝网页/README 自述；`[归纳]`＝多源归纳；`[推断]`＝由事实推出未验证；`[设计]`＝给本项目的建议；`[待验证]`＝需原型或二次核对。外部常量仅为**先例数值**，不直接当作本项目验收阈值。

---

## 0. 速览与选型表

### 0.1 一句话结论

**文明演进类开源项目分成四条互补路线，没有单一项目可直接照搬：`thehumanbox`（Rust/MIT）是“完整可运行的文明沙盒工程样板”——周期错峰调度、政体/法律状态机、有因战争与条约、记忆衰减、环形编年史、Q 表+部落习俗、LOD 与 256 步幅，代码锚点最密、最值得逐条对照；`world-engine`（Python/GPL-3）与 `worldbranch`（Python/MIT）分别是“学术校准的宏观历史 ABM+系统动力学”与“史实条件句/因果链/分支时间线”的方法论样板；`Clashvergence`（Python，**未声明许可**）是“守恒账本+不变量+进程隔离确定性评测+编年史权重”的工程严谨性样板；`Minerva`（Python/BSD-3）是“王朝/权谋/效用 AI/SQLite 事件溯源”的王朝模拟样板；`sugarscape`（Python/Unlicense）是经典 Epstein–Axtell 社会 ABM 的规则清单（文化标签、交易、借贷、继承、疾病、战斗）。**对本项目最关键的 6 条可直接采纳项**：CE-01 周期错峰+步幅折叠、CE-04 战争理由评分作议案证据、CE-08 展示型编年史与权威账本分离、CE-12 税收先汇总后取整的两段式财政、CE-20 合法性/凝聚力/制度三库存+精英过度生产、CE-26 逐回合守恒账本与不变量测试；**明确不采纳**：浮点/全局随机、LLM 裁决事件、无界事件日志、把演示型编年史入 `world_hash`。

### 0.2 选型总表（6 个只读克隆，2026-12-18）

| # | 项目（clone 路径） | 许可 | 语言/规模 | commit（日期） | 本地大小 | 对本项目的定位 | 采纳建议 |
|---|---|---|---|---|---|---|---|
| 1 | `repos/ext-civ/thehumanbox` | MIT | Rust；`sim-core` 42,800 行 `.rs`（`sim/civ` 约 45,000 行含测试） | `082778be78`（2026-12-16） | 26 MB（瘦身后，见注） | 完整文明沙盒工程样板：45 时代、9 政体、19 法律、战争理由/结局矩阵、条约/记忆衰减、编年史、Q 学习+部落习俗、确定性 headless | **P0/P1 逐条对照 08/12/22**；不搬数值与浮点 |
| 2 | `repos/ext-civ/minerva` | BSD-3-Clause | Python；约 19,300 行（src 约 18k） | `c4385f4882`（2026-04-07，已归档） | 1.6 MB | 王朝模拟：家族/声望等级、效用 AI（Proclivity+加权选择）、权谋 Scheme、继承/摄政、事件类 SQL 落库 | P1 借鉴 AI 效用管线与权谋状态机；不搬 ECS/SQLite |
| 3 | `repos/ext-civ/world-engine` | GPL-3.0 | Python；约 9,800 行（32 模块）+ 测试约 1,800 行 | `563f457910`（2026-04-16） | 13 MB（含多份 zip 快照） | 学术校准的宏观历史引擎：合法性/asabiyyah/制度、精英过度生产、能力 DAG 与流失、有界信任文化 v2、Lanchester 战争、校准表 | P1 借鉴 08 §5/§3/§8 与参数治理；不搬 numpy/浮点 |
| 4 | `repos/ext-civ/sugarscape` | Unlicense（公有领域） | Python；5,507 行 | `9418ed9f6f`（2026-11-25） | 628 KB | Epstein–Axtell 经典社会 ABM：文化标签汉明距离、交易/MRS、借贷与信用、继承、疾病、战斗、29 个 JSON 实验配置 | P2 规则清单与文化标签离散化 |
| 5 | `repos/ext-civ/worldbranch` | MIT | Python（Flask/SQLAlchemy）+ Vue；backend 7,785 行，178 用例 | `2a4e23c78e`（2026-10-30） | 2.1 MB | 史实条件句/改道、分支 fork、因果链、精度档位、决策卡、功高震主忠诚模型 | P1 借鉴 22 因果/Genesis 与 I-05 决策卡、I-06 分叉 |
| 6 | `repos/ext-civ/clashvergence` | **未声明 LICENSE**（默认版权保留，仅读思路，不拷贝代码） | Python；`src` 58,624 行 | `5824b7015f`（2026-12-15） | 7.5 MB | 区域/派系历史模拟：守恒账本与不变量、进程隔离确定性评测、文明七阶段、学说/精英集团、编年史权重、叙事与事实对账 | P0/P1 借鉴不变量与确定性评测口径 |

注：`thehumanbox` GitHub 元数据 67 MB；`--depth 1` 后 55 MB（含 `.git` 17 MB）。为满足“每个 ≤30 MB”，克隆后**移除**了 `.git`、`docs/*.gif`、`docs/art`（美术资源约 7.6 MB）、`apps/web/src/i18n`、`apps/web/public`，保留全部 Rust/Python/文档源码（26 MB）；commit 已在移除 `.git` 前记录。裁剪后 `crates/sim-core` 仍为 42,800 行 `.rs`。其余 5 个仓库未裁剪。

### 0.3 未克隆但纳入网页级比对的候选（见 §1）

- **Unciv**（Kotlin，MPL-2.0，Civ V 开源复刻，~1.5 GB）：开源 4X 的规则 JSON 化/Mod 数据表与城市产出、政策、外交 AI 的最成熟参照，体积超限，仅读 README/Mod 文档 `[网页]`。
- **Freeciv**（C/C++，GPL-2.0，~1.1 GB）：文明系列规则引擎老牌开源实现，仅作历史对照 `[网页]`。
- **Songs of Syx / Dwarf Fortress / Crusader Kings III**：非开源（或闭源），只引公开设计描述（已在 `ext-research-worldsim-projects.md` 与 22 章记过），不重复深挖。
- **Cliodynamics 小型仓库**（如 `dmely/cliodynamics` 76 KB；`hyperpolymath/Cliodynamics.jl` Julia，MPL-2.0）：Turchin 结构性人口理论的模型沙盒，网页/README 级参考，本次未克隆（体量小但成熟度低、与 world-engine 的合法性/精英模型重叠）。

### 0.4 先记住的 6 个工程事实（用于对照本项目）

1. **周期错峰是默认做法**：`thehumanbox` 用一个 `tick_civ` 把 60–1800 tick 不等的 40 多个文明子系统按 `beat::falls(tick, period)` 错峰调度（`crates/sim-core/src/sim/civ/civ_tick/mod.rs:59-160`）；`world-engine` 用“每季层 + 冬季年层”两档（`simulation/tick.py:34-90`）；`Clashvergence` 用“回合内 6 个相位 + 年末相位”（`src/core/simulation.py:307-345`）。与本项目 08 的 40/100/120/400/4000 tick `FREQ_TABLE` 同构。
2. **有因可查是文明层硬需求**：`thehumanbox` 的战争理由 7 类带评分函数（`wars.rs:30-66,160-193`），`worldbranch` 的史实是“条件句”（`engine/history.py:1-45`），`world-engine` 每层返回 `Event` 列表并带年/季（`models/world.py:33-53`）；22 章“议案每条起因指向真实 EventId”“因果链可查”在该类项目中是共识。
3. **展示与权威必须分层**：`thehumanbox` 的部落编年史显式写明“只给玩家看，世界不读、不入存档”（`crates/sim-core/src/sim/simulation/tribe_chronicle.rs:1-6`）；`Clashvergence` 的编年史是事件的派生评述，CoT/LLM 文本不参与状态（`reporting/chronicle.py:1-20`、`narrative/interpretation.py:1-20`）。与 22 章“事实层入 `world_hash`、叙事层不入”一致。
4. **经济可持续性的关键在会计而非公式**：`Clashvergence` 以整数毫单位记账，对人口、粮食、派系库存、领土划分、贸易配对逐回合做守恒对账（`evaluation/invariants.py:35-120`）；`thehumanbox` 的税先是“工资池汇总后按率扣缴”避免逐人取整放大到 100%（`economy_tick.rs:175-200`、`government.rs:225-235`）。直接对应 08 的 I2/I14 与 12 的 world_hash 守恒。
5. **确定性的敌人是顺序与随机流**：`thehumanbox` 文档列明“禁用 HashMap 迭代序、固定浮点累加顺序、无墙钟/线程/全局可变状态、每增删一次随机抽取都会改变后续世界”（`docs/ARCHITECTURE.md` 的 “Rules that keep a world reproducible”）；`Clashvergence` 用 `PYTHONHASHSEED=11/22/33` 多进程隔离逐字节对比产物并做 `split_turn` 续跑（`evaluation/determinism.py:35-60`）。
6. **最大规模的历史感来自“分层 + 克制”**：`thehumanbox` 一个 800×400 网格、上万个体、45 时代的世界靠 LOD（约 3% 个体每 tick 全速，其余休眠/粗时间）+ 256 tick 步幅跑到 5000×（ARCHITECTURE.md）；`world-engine` 12 区域 × 200 年只产生约 2,500 个事件，却足以讲出战争、叛乱、解体、瘟疫与资源危机（README）。**文明层的事件密度应当低，不要每 tick 都产史。**

---

## 1. 候选清单与筛选过程

### 1.1 检索方法

- GitHub Search API（`/search/repositories`，按 stars 排序，经代理 `http://127.0.0.1:7892`，2026-12-18），关键词 30 余组：`civilization simulation`、`history simulator`、`civilization evolution simulation`、`agent based history simulation`、`dynasty simulator`、`unciv`、`sugarscape`、`civilization sandbox`、`civilization agent-based model`、`cliodynamics`、`world history simulation agents`、`civilization history game` 等；另对每个候选抓取 `raw.githubusercontent.com` 的 README/LICENSE 原文。
- 结果：`civilization simulation` 471 个结果，但高星多为“LLM 聊天式文明模拟”或带大量美术资源的游戏前端（项目体量 30 MB–800 MB），**能同时满足“≤30 MB、有真实规则/数据/测试、与本项目 08/22 结构相关”的仓库非常少**；“civilization sandbox”高星前两名是 `thehumanbox`（Rust，MIT）与 `PAX_SAPIENTICA`（C++/CC0，505 MB，GIS/考据 ABM，体积超限未克隆）。
- 学术 ABM 方向：以 `sugarscape`（Epstein–Axtell 1996《Growing Artificial Societies》）为经典基线，结合 `Cliodynamics`（Turchin 学派：历史动力学、结构性人口理论）与 `Mesa` 系框架；筛选出 `world-engine`（自带 30 项校准常数、Turchin 精英过度生产、Ibn Khaldun asabiyyah、Deffuant 有界信任）作为“学术模型工程化”的代表。
- 历史/分支方向：`worldbranch`（中文项目，“史实是条件句”、fork/因果链/快照、178 测试）与 `Clashvergence`（区域/派系历史生成、评测契约、确定性、编年史）在搜索结果里分别以 `history generator simulation`、`civilization simulation` 出现，定位互补。

### 1.2 入选标准与排除决定

| 候选 | 结论 | 理由 |
|---|---|---|
| `1homsi/thehumanbox`（Rust，MIT） | **入选 #1** | 唯一同时具备“完整文明演化机制 + 确定性 headless + 清晰模块化 Rust 代码 + 测试 + 架构文档”的仓库；最贴合本项目语言与 08/22 |
| `ShiJbey/minerva`（Python，BSD-3） | **入选 #2** | 王朝/继承/权谋/效用 AI/事件回溯，入选 08 §5.3/§5.7 与 22 故事线；许可清晰、体量 1.6 MB |
| `jmkorhonen/world-engine`（Python，GPL-3） | **入选 #3** | 学术校准的宏观历史模型，覆盖合法性/凝聚力/精英过度生产/能力 DAG/文化动力学；与 08 §3/§4/§5 直接对应 |
| `nkremerh/sugarscape`（Python，Unlicense） | **入选 #4** | 经典社会 ABM 的最小规则集，文化标签、交易/借贷/继承/疾病/战斗可作规则清单；628 KB；明确公有领域 |
| `Winding20/worldbranch`（Python，MIT） | **入选 #5** | 史实条件句/分叉/因果链/精度档位/决策卡，补 22 与 I-05/I-06 的“历史反事实”视角 |
| `mcrombie/Clashvergence`（Python，未声明许可） | **入选 #6（仅读思路）** | 守恒账本+不变量+进程隔离确定性评测+文明七阶段+编年史权重，工程严谨性最高；**但无 LICENSE 文件，按默认版权保留，只学习设计与不变量口径，不复制代码** |
| `yairm210/Unciv`（Kotlin，MPL-2.0） | 仅网页 | 1.5 GB 超限；提供规则 JSON 化/Mod 数据表与 AI 的成熟参照（README 自述 “moddability-focused … remake of Civ V”，`web_refs/ext-civ/pages/unciv_readme.md`） |
| `freeciv/freeciv`（C，GPL-2.0） | 仅网页 | 1.1 GB 超限；老牌文明规则开源实现，作历史对照（`pages/freeciv_readme.md`） |
| `AsPJT/PAX_SAPIENTICA`（C++，CC0） | 不入选 | 505 MB 超限；偏“语言/考古/人类学数据 + GIS ABM”，与本项目实时 2D 沙盒映射弱 |
| `Zematus/Worlds`（C#，MIT） | 不入选 | 已在 43 目标内（`repos/03-worlds`）；174 MB |
| `Songs of Syx` / `DF` / `Crusader Kings III` | 不入选（已有） | 非开源；此前 `ext-research-worldsim-projects.md` 与 22 章已登记 |
| `dmely/cliodynamics` / `Cliodynamics.jl` 等 | 仅网页 | 小体量模型沙盒，与 world-engine 的合法性/精英模型重叠；不占 6 个克隆名额 |
| `1homsi` 之外的 LLM 文明 sim（`doxa`、`ZELL`、`GenesisSim`、`Clashvergence` 等） | 不入选/仅注 | 多为 LLM 驱动或单文件玩具；`GenesisSim` 为自定义非商业许可；本项目 24 章已定 LLM 仅只读润色，无需再引 |

### 1.3 许可证与复用提示

| 项目 | 许可 | 可复用方式 |
|---|---|---|
| thehumanbox | MIT | 可参考/移植，保留版权声明；建议只借结构，常量重标定 |
| minerva | BSD-3-Clause | 可参考/移植，保留版权与免责声明 |
| world-engine | GPL-3.0 | 只借思想/公式并**重写**（不复制 GPL 代码进本项目，避免许可传染） |
| sugarscape | Unlicense | 公有领域，可自由参考 |
| worldbranch | MIT | 可参考/移植；世界包数据源自公开史料的注明出处 |
| clashvergence | 无 LICENSE | **仅阅读设计**，不得拷贝代码/常量/文本；不变量名称与自查思路可独立重写 |

---

## 2. 分项目深读 A：`thehumanbox`（Rust，MIT；完整文明沙盒工程样板）

克隆：`repos/ext-civ/thehumanbox`（commit `082778be78`，2026-12-16；瘦身后 26 MB；文档 `docs/ARCHITECTURE.md`、`docs/FAQ.md`、`docs/DEVELOPMENT.md`、`docs/ADDING_ACTIONS.md` 均在）。

### 2.1 概况与结构

- 定位：单人/观战向“文明沙盒”——部落发明语言、文化、战争，从石器到星际共 45 个时代；800×400 格、10 群系；约 5,000 个动作、160 个神力工具、13 个图层；Rust 编译为 WASM 在浏览器本地跑，另有原生 server 与 Electron 壳（README）。`[网页]`
- 结构：`crates/sim-core`（无 I/O 的模拟库）、`crates/headless`（确定性无头运行、种子扫描、性能门禁）、`apps/server`（tick 循环/WebSocket/存档）、`apps/web`（xipjs 渲染），见 `docs/ARCHITECTURE.md`。
- 模拟入口：`Simulation::tick`（`crates/sim-core/src/sim/simulation/tick.rs:51`）按“记账与目标 → 更新存活/血统聚合 → `tick_civ` → 季节与物理 → 干旱/疫情/天气 → 农场 → 慢世界演化（每 300 tick）→ 动物 → 每个个体回合”顺序执行；`tick_civ` 见 `sim/civ/civ_tick/mod.rs:59-297`，含 40 多个按周期触发的子系统。
- 个体 AI：10 阶段回合（`setup/threats/decide/act/vitals/ageing/bonds/learning/routines/pairing/mortality`），由 `sim/simulation/organism_tick/` 各模块负责；动作 id 空间 6144，低于 5930 按范围分派，5930–6143 为注册动作（ARCHITECTURE.md；`crates/sim-core/src/sim/actions/action_set.rs:1-5`）。

### 2.2 文明演化机制

**(1) 周期错峰调度与步幅折叠。** `tick_civ` 用 `beat::falls(tick, period)` / `beat::beats(tick, period, phase)` 调度：60 tick（年龄阶段、见证、情绪感染）、120（专业/学徒/抱负）、150（场景道具）、180（建筑光环、天象）、200（政体 `tick_governments`、里程碑）、240（建筑建造、宗教信徒/效果、反思、教学、和解）、300（教育、王朝监视、周年）、400（宗教创立、艺术、书籍）、500（跨血统知识传播）、600（领袖影响、婚礼、篝火）、800（外交）、900（森林）、1200（疫病引入、财富标签）、1600（宗教分裂）、1800（节庆），以及 `economy_tick::tick_economy`（240 财政周期、180 以物易物、220 货币贸易、每日动乱/犯罪）等（`crates/sim-core/src/sim/civ/civ_tick/mod.rs:59-160`；`crates/sim-core/src/sim/civ/society/economy_tick.rs:60-85`）。`beat.rs` 的 `beats()` 在步幅 `span>1` 时返回区间内应触发的次数（`crates/sim-core/src/sim/beat.rs:26-40`），因此 256 tick 的大步幅（5000× 加速）下 600 tick 周期仍按 600 tick 触发；`falls = lands(tick, period, 0)`。**可借用点**：与 08 的 `FREQ_TABLE`/`due()` 等价；`beats()` 的“区间折叠计数”可直接用于本项目 Background/Catch-up 的 40 tick 折叠，但需像该项目一样承认“ raced world ≠ slow world ”并记录偏差（ARCHITECTURE.md：24 种子 21,000 tick 对比，存活 −3%、出生 −4%、时代 −5%、建筑 −3%）。

**(2) 政体：类型机 + 法律即规则。** `GovernmentKind` 9 种（Tribal/Chiefdom/Monarchy/Theocracy/Republic/Democracy/Empire/Federation/Corporate），每类带 `era_unlock()`、`is_hereditary()`、`leader_count()`（0/1/3/5/7）、`default_tax_rate()`（0.02–0.20）（`crates/sim-core/src/sim/civ/society/government.rs:5-72`）；`LawKind` 19 种（NoMurder…Suffrage），带 `era_appearance()`（PreStone→Information）（`government.rs:74-141`）。`Government` 结构含 leader/council、`laws: Vec<Law>`、`tax_rate`、`treasury`、`tax_receipts_pending`、`conscription`（`government.rs:149-163`）。`pick_kind_for(era, pop, literacy_avg)` 用四条阈值链选政体（`government.rs:181-205`）：信息时代且识字>0.75→Federation；现代且>0.6→Democracy；文艺复兴且>0.4→Republic；铁器且人口>40→Empire；铁器→Monarchy；人口>12→Chiefdom；否则 Tribal。`transition_to()` 明确“宪法变更不清空已建制度：法律、国库、税制、军事政策保留，只清理不存在的职位”（`government.rs:207-220`）。`effective_tax_rate()` 只有已颁 `Taxation` 法才生效，并 clamp 到 `[0,0.5]`（`government.rs:225-235`，附单测 `taxation_requires_an_enacted_law`）。**借鉴**：把“法律/政策”做成可查询的仿真规则源（而不是 UI 标签），并保留跨政体转换时的制度存量——对应 08 §5.3 政体与 §5.5 稳定度。

**(3) 宗教、文化、艺术。** `ReligionKind`/`Religion`、`ArtKind`/`Artwork`、`MusicKind`、`FestivalKind`（`crates/sim-core/src/sim/civ/society/culture.rs:5-187`）；宗教 400 tick 创立、1600 tick 分裂（5% 概率、信徒 ≥12、40% 分出去但不分光，`crates/sim-core/src/sim/civ/civ_tick/religion.rs:3-50`）、240 tick 计算信徒与效果；圣典/书籍/艺术品随时代解锁（`crates/sim-core/src/sim/civ/civ_tick/arts.rs`）。文化在 `lineage_eras`、`lineage_names`、`vocabulary`（个体词汇 `organism/vocabulary.rs:6-30`，CONCEPTS 表）、语言科技（`tech/language_tech.rs`）中分散承载——**没有单一“文化向量”**，这是与 08 §4.1 文化对象向量最大的差异，借鉴时应取其“命名/词汇表/宗教实体分开”的清晰边界，而非照搬。

**(4) 外交、战争与条约。**
- 关系与记忆：`MemoryKind` 15 种（Trade/Gift/Relief/Marriage/Aid/Peace/Raid/BattleWon/BattleLost/Betrayal/Border/LandTaken/Tribute/SharedFaith/Festival），每种带每日保留率 `daily_keep`（0.891–0.9931）与上限 `limit`（0.15–0.35），使边界摩擦衰减快、背叛/失地记忆近乎永久（`crates/sim-core/src/sim/civ/society/relations.rs:8-75`）；`tick_diplomacy`（800 tick）按个体 `lineage_attitudes` 均值算双族意见，暖（>0.35 双向）则可能结盟（`crates/sim-core/src/sim/civ/civ_tick/politics.rs:3-70`）。
- 国家：`Nation` 含 capital、ruler、members、colour、cohesion、`sovereign: Option<Sovereign>`（`crates/sim-core/src/sim/civ/society/nations.rs:39-57`）；`Diplomacy` 汇总 relations、wars、nations、claims、marriages 及 `DiplomacyStats` 32 个统计计数器（`crates/sim-core/src/sim/civ/society/diplomacy.rs:10-64`）。
- 战争理由：`CasusBelli` 7 类（Land/Water/Revenge/Ambition/Faith/Independence/Succession），`casus()` 逐项打分取最大且需 > `MIN_REASON=0.2`（`crates/sim-core/src/sim/civ/society/warfare/wars.rs:30-66,160-193`）：Revenge＝对 b 的 grievance；Land＝己方饥饿 ≥0.2 且比对方高 0.1（0.15+hunger），或边界摩擦/拥挤（0.21+friction+crowded）；Water＝己方水 ≤3 且对方 ≥8（0.45）；Succession＝存在对 b 的 claim（0.45）；Ambition＝野心 ≥0.6 且人口 ≥ 对方 0.8 倍（ambition−0.2）；Faith＝信仰不同但同教派（0.4）。**这是“08 议案必须指向真实证据”的极佳外部先例**：每个 casus 都从可查询状态计算，并能输出短语（`phrase()`：“over the land / to avenge their dead …”）。
- 战争状态：`War {id, attacker, defender, allies, reason, raids_before, started_tick, front, score, battles, fought, ended_tick, outcome, winner, towns_ceded, tiles_ceded}`（`wars.rs:89-117`）；`declare_war`（383）、`tick_wars`（498）：`WAR_STEP` 周期检查、参战双方存活 <4 即终战、超过 `WAR_MAX_TICKS` 按分数终战、概率 `WAR_BATTLE_ODDS` 才在前线（`front`）打一场 6–10 人的战斗并拉盟友入战（`join_allies`）；`end_war(wi, winner)`（683-780）用**“理由 × 胜方”矩阵**决定 `WarOutcome`：Independence 胜→Independence / 败→Absorption；其他理由防守方胜→BorderChange；Land/Water 攻方胜→BorderChange；Revenge/Faith 攻方胜→Tribute（并建立 `Vassalage` 条约，9000 tick）；Succession 攻方胜→Absorption；Ambition 攻方胜且兵力 ≥1.5×→Absorption 否则 BorderChange；随后按结果 `cede_land`/`cede_towns`/`absorb_people`（残余 ≤`ABSORB_WHOLE_AT=12` 且无城镇则整族吸收），并写 `MemoryKind::LandTaken/Peace`、签 `NonAggression`（5000–8000 tick 后到期）。**这套“理由→战争目标→结局→条约→记忆”的闭环正是 08 §8.3 战争目标/战争分数与 §8.4 占领/迁都的最佳外部对照**。
- 条约：`TreatyKind` 5 种带态度加成：Alliance +0.4、Defensive +0.25、Trade +0.15、NonAggression +0.05、Vassalage −0.10（`crates/sim-core/src/sim/civ/society/warfare/treaties.rs:38-48`）；`has_active_treaty_between` 以 `signed_tick <= tick < expires_tick` 判定（`treaties.rs:14-30`）。

**(5) 王朝与统治者。** `Reign {name, house, title, since, until}`、`Sovereign {title, predecessors: Vec<Reign>, person, name, dynasty, house, generation, since, traits}`、`Claim {holder, on, house, since, pressed}`、`RoyalMarriage {a, b, tick, spouses}`（`crates/sim-core/src/sim/civ/society/rulers.rs:69-118`）；`RulerTrait` 由个体 traits 阈值派生（aggression 高→Warlike、低→Peaceful；social→Diplomat；curiosity→Builder；有信仰且 resilience 高→Pious），最多取 `MAX_TRAITS` 个（`rulers.rs:37-66,121-143`）；`roll(seed, tick, a, b)` 用 FNV 风格哈希取模 100 做与外层 RNG 流解耦的确定性掷骰（`rulers.rs:146-155`）；`tick_rulers()` 按 `NATION_STEP` 周期加冕、安排联姻、传播信仰（`rulers.rs:169-180`）。**借鉴**：08 §5.3 王朝/等级与继承可保留「统治者特质从个体 traits 派生 + 继承顺位/声索 + 联姻」三件套；“哈希掷骰”可作为不扰动主 RNG 流的局部随机源（但需保证同输入同输出、入档可重放）。

**(6) 时代与科技。** `Era` 枚举 45 个时代（`civ/progress/eras/mod.rs:60+`，PreStone…Rebirth），`EraSpec {name, discoveries, pop_threshold}`（`eras/mod.rs:53-58`）；每时代一个模块（`progress/eras/<era>.rs`）定义该时代的发现门槛；分支 `era_branches` 由 18 种 `Trigger`（Desert/Ice/Forest/Water/Mountain/Steppe/Famine/Plague/WarLost/WarWon/Tyrant/Faith/Fallout/Ash/Trade/Isolated/Collapse/Peace）驱动（`progress/eras/branches/mod.rs:6-25`），表见 `branches/table.rs`（1,799 行）。科技表 `TechNode {name, era, prerequisites, unlocks, discovery_rate}`，按 `ancient/historic/near_future/cosmic/branches` 拼成单一 `TECH` 切片，**声明顺序即发现掷骰顺序**（`tech/tech_tree/mod.rs:1-45`）。里程碑 `tick_milestones`（200 tick）按“首个火/工具/书写/书/宗教/战争/条约/学校/大学/工厂/医院/火车站/机场…”产出 `Milestone`（`crates/sim-core/src/sim/civ/civ_tick/milestones.rs:3-80`）。**借鉴**：08 §3 科技 DAG 的 `discovery_rate` + 前置 + 解锁可以照此建模；“表序=掷骰序”的确定性纪律要写进 12/14。

### 2.3 聚落、人口、经济与动乱

- **财政周期 `run_fiscal_cycle`（240 tick）**：① 先把 pending 税款 remit 入国库（`remit_pending_income_taxes`，198-205）；② 对每个非老年且有所长的活人按其 `specialty` 的 `wage_for` 与生产性收入 `claim_productive_income` 发薪（并声明“私人收入只在产出或工作时创造，公共服务收入由国库支出，避免同一笔钱两次生成”，`economy_tick.rs:130-170`）；③ 汇总全体工资为 `earned[]`，`collect_income_taxes` **先汇总税率再扣缴**，代码注释明确“逐人上取整会把 2–20% 的税变成对生存工资的 100% 税”（`economy_tick.rs:175-200`）；④ `fund_public_services` 按 `FiscalPolicy {tax_rate, education, healthcare, safety_net, military_service, era}` 支出（`economy_tick.rs:98-120,337+`）；⑤ `effective_tax_rate` 仅在 `Taxation` 法已立时生效（`government.rs:225-235`）。
- **市场与交易**：`tick_economy` 每 180 tick `run_barter`（570+）、每 220 tick `run_currency_trade`（751+）。`market_price(good, base, seller, rows, near)` 报价极简：在可达市场半径内统计该商品的需求（库存 ≤1 的邻居）与供给（库存 ≥3 或水 ≥4 且处于 barter 的邻居），若 `demand > supply*2` 则 `base+1`，若 `supply > demand*2` 则 `base-1`（下限 1），否则 `base`；`in_market()` 同族半径 `BARTER_RADIUS`、跨族 ×0.6 的曼哈顿距离（`economy_tick.rs:712-749`）。货币随时代变化（`currency_unit_for_era`：shells→beads→coins→denarii→florins→pounds→dollars→credits→tokens→ergs…，`economy.rs:104+`）。**借鉴**：08 §2B T1 的“16 商品定长 GoodMap + Q12 供需反馈价”比它更完备；`market_price` 的 ±1 档与市场半径概念可作为 T1 的**简化下限/回归测试对照**（避免价格一步跳变）。
- **迁徙**：`MigrationCause` 4 类（Famine/War/Settlement/Work）；`Migration {id, lineage, cause, members, from_town, to_town, host, from, to, path, departed, tries}`（`crates/sim-core/src/sim/civ/society/migration.rs:45-90`）；`Place::famine()` 判据：人数 ≥ `MIN_TOWN` 且饥饿者占比 ≥ `FAMINE_SHARE` 且人均粮 < `FAMINE_FOOD`（`migration.rs:90-105`）。与 08 §1.3 五类迁徙基本同构（少“召募/屯垦”一类），可对照补充判据。
- **动乱**：`tick_unrest`（每日，`crates/sim-core/src/sim/civ/society/unrest.rs:1-70`）先算各血统的基尼与人口（`lineage_inequality`，`inequality.rs`；`STARK_GINI=0.5`），若人数 ≥8、基尼 ≥0.5 且半数以上人财富 ≤1（`POOR_SHARE=0.5`），每日 +0.2 动乱；否则每日 −0.1；在 0.5 阈值先触发**请愿** `petition()`（政府可花钱按 2 币/人把家庭抬到生存线以上），在 1.0 阈值触发**起义** `rise_up()`（最富者财富减半分给穷人，并写入编年史）（`unrest.rs:20-75`）。**借鉴**：08 §5.5 稳定度可在“税收/战争/饥荒”之外补“不平等→请愿（可财政化解）→起义（不可逆）”三段，且所有触发留编年史。

### 2.4 历史记录与编年史

- **展示型部落编年史** `TribeChronicle`：`KEEP_PER_TRIBE=40`、`KEEP_TRIBES=64`（满 64 族时淘汰最久无新事件的族）、`ChronicleEntry {tick, kind, other, word, place}`，kind 仅 9 种：raid/war/era/famine/arrival/split/craft/leader_died/extinct；文件头声明“**只给玩家看，模拟不读它，也不入存档，读档后重新开始**；每条都在世界本来决定事件处写入”（`crates/sim-core/src/sim/simulation/tribe_chronicle.rs:1-80`）；`record_fallen_leaders`、`record_extinction` 等从战斗/死亡结算后补写（`tribe_chronicle.rs:82-140`）。**与 22 章对照**：22 章把“权威 `EventLog`/`ChronicleEntry` 入档入哈希”与“展示/投影/故事卡不入档”分开；thehumanbox 的 `TribeChronicle` 恰好是纯展示缓冲（40 条/族），可作为 22 的 `Minor` 裁剪容量参照，但**绝不能**把展示缓冲当账本。
- **事件日志** `world_events/log.rs`：`MAX_RECENT_EVENTS=600`；`is_news(etype)` 列 22 类新闻（prayer/answered/outbreak/building_ruined/meteor/era/war_declared/battle/treaty/weather/drought/milestone/eruption/danger/theft/murder/trade_route…）；`push_event()` 满 600 时先在最早 300 条里找一条 `!news` 的“闲聊”删掉，否则弹出最旧（`world_events/log.rs:1-50`）。**借鉴**：22 章的事件重要性分级/裁剪可引用“news vs chatter 驱逐”作为低成本实现模型（但 22 已有更完整 0–100 评分与 Permanent 不删，取其“先清 chatter”思想即可）。
- **历史记录/神话作为玩法动作**：`crates/sim-core/src/sim/actions/historical_record/` 约 40 个动作文件（scribe_event、corroborate_record、fabricate? 实为 copy_journal、reconcile_dates、provenance_record、rescue_burnt_record、authenticate_record、publish_chronicle、translate_eyewitness 等）与 `crates/sim-core/src/sim/actions/mythmaking/` 约 50 个（invent_ancestor/founder/trickster、embellish_legend/myth、pass_down_legend/riddle_of_origin、name_a_god/demon/hero、shape_a_saga/epic/cycle、recount_creation/first_fire/first_flood/first_war、cast_omen/prophecy/doom…，`crates/sim-core/src/sim/actions/historical_record/mod.rs`、`crates/sim-core/src/sim/actions/mythmaking/mod.rs`）。**借鉴**：这是 **I-05 D-lite“圣典化/纪念日/口传失真”** 的现成先例——把“记史/传述/神话化”做成由个体执行、产出事件的动作，失真发生在叙事层而非事实层。注意与 22 章“事实与叙事分离”核对：thehumanbox 未把 myth 与历史账本分离得同样严格（其 myth 动作也可能改变个体信念/文化），我们应只让它们在叙事层写，不进 `world_hash`。
- 存档与慢演化：`SAVE_SCHEMA_VERSION=7`（`crates/sim-core/src/sim/simulation/types.rs:3`）；`History` 与 `StoryEntry` 结构（`types.rs:29-90`）；`world_events/evolution.rs:14` `tick_world_evolution` 每 300 tick 演化地貌（洪水、淤泥、植被等），带 `MAX_FLOOD_TILES=8000` 等上限。

### 2.5 AI 决策（个体与文明两级）

- **个体**：感知→情境 key（饥饿/口渴/最近食物与水/亲属/庇护/危险…）→ 可用动作（基表 + 按时代/年龄/在场/地点/资源/资格门控的 band 表，转为位掩码用 `ctx_bits` 判定，`crates/sim-core/src/sim/actions/band_table.rs`、`base_bands.rs`）→ 选择（生存优先，然后带 novelty seeds 与指令的 ε-greedy Q 值，`organism/choose_action.rs:122-200,1501-1610`；ε 随好奇心/年龄衰减并 clamp `[0.02,0.80]`）→ 执行得到奖励 → 学习（带 4 步有界 trace 的 Q-learning 近似，不是神经网络或精确 Watkins Q(λ)，`organism/organism/learning.rs`；稀疏泛化行把相似情境合并，`generalization_key`）→ 意图 `Intent`（目的、目标、到达后行为、时限，被饥饿/口渴/夜晚/风暴/恐惧越级打断）。
- **部落习俗 `Customs`**：`pub type Customs = BTreeMap<String, QRow>`——以与个体相同的分组感知为键、全族共享一张表，每个人把自己的结果喂进去；自己没遇到过的情境会参考部落值（自己的经验优先）；分裂出的 band 复制一份，灭绝则随族消失；随存档保存（`crates/sim-core/src/sim/agents/customs.rs:6`；ARCHITECTURE.md 的 “Learn” 节）。**借鉴**：I-02 极小决策模型 / 06 AI 的“文化=共享行为表”可引用此作为“个体 Q 表 + 部落共享表”的最小可解释实现先例；本项目若采用有限状态效用表，而非 Q-learning，应保留“共享表按族生命周期复制/消亡”的设计。
- **文明级 AI**：领袖影响 `tick_leader_influence`（600 tick）、国家决策与外交在 `tick_diplomacy`/`tick_governments`/`tick_politics`；国家没有集中“计划器”，而是由个体行为（领袖、商人、士兵）与规则阈值耦合涌现——优点是简单、可解释；缺点是无长期战略（如无“国家目标”），本项目 08 的 “议案/议程 + 稳定度/忠诚” 比它更集中，可对照吸收“领袖特质影响”。
- **LOD**：`lod_awake`（`sim/simulation/organism_tick/mod.rs`）与 `town_lod.rs`：活跃个体每 tick 全回合（典型 tick 约 3%），休眠者短回合跟随意图/例行，安宁区域（城镇或 32 格村落，无战斗/火/洪/疫/节庆/饥荒/战线/被追踪者）采用**粗时间**：8 tick 步长，平静 120/600/1800 tick 后升到 16/32/64 tick；在步长内积分 upkeep、每 tick 重复工作、glide 每 tick 走一格（ARCHITECTURE.md “Who takes a turn”）。**对 13 章 LOD 的启示**：区域级粗时间+“排除名单”（旅行者、能量/水低于一半、非 8 tick 步长时补给不足者、缺计划的工作者在工时内保持 8 tick）比“一刀切降频”更稳，且他们给出了调参教训（把无储备者直接升到 8 tick 饥饿翻倍；限制每步工作重复次数会砍技能 40%）。

### 2.6 性能、确定性、存档

- 文档规定的可复现铁律：模拟只能用带种子的模拟 RNG 且顺序固定（增删一次抽取改变其后全部）；不得依赖 `HashMap/HashSet` 迭代序（除非固定 `FxHasher` 且顺序不影响结果）；浮点按固定顺序比较与累加；模拟内禁止墙钟、线程、全局可变状态（ARCHITECTURE.md “Rules that keep a world reproducible”）。代码里大量使用 `BTreeMap`（`TribeChronicle`、`Customs`、`Census` 等）保证顺序。
- 存档：`storage/persistence/` 含 `compact.rs`、`frame_codec.rs`、`packed.rs`、`file_io.rs`（`load_strict`/`load_or_new`、版本迁移、备份、修复 `repair.rs`、尺寸变更 `resize.rs`），`SAVE_SCHEMA_VERSION=7`；未知字段忽略、旧档可迁移（ARCHITECTURE.md）。
- 无头：`crates/headless/src/{main,args,sweep,report,world_report,crowd,learning,motion,rss}.rs`——确定性运行、`--profile`、`--sweep-seeds`、perf gate、RSS 监控。
- 性能取舍已知代价：5000× 的 256 tick 步幅会让“同样种子快进世界 ≠ 慢速世界”，官方给出 24 种子 × 21,000 raced tick 的偏差表（存活 −3%、出生 −4%、时代 −5%、建筑 −3%、饿死 35 vs 10、战斗 6 vs 41、观摩学习 −7%）（ARCHITECTURE.md “Racing at 5000×”）。**对 13/12 的启示**：若本项目做大步幅/catch-up，须公开偏差刻画与门控，且不能与精确回放混用同一档。

### 2.7 可借鉴 / 不可借鉴

- **可借鉴**：周期错峰+步幅折叠计数（CE-01）；政体/法律状态机与制度继承（CE-02/03）；CasusBelli 评分与“战争理由×胜方”结局矩阵（CE-04/05）；记忆衰减表与意见=存量+情绪（CE-06）；条约类型与到期（CE-07）；展示型编年史缓冲与 news/chatter 驱逐（CE-08/09）；历史记录/神话动作（CE-10）；基尼→请愿→起义（CE-11）；税池汇总取整+两段式财政（CE-12）；±1 档市场报价与市场半径（CE-13）；迁徙原因/饥荒判据（CE-14）；王朝/统治者/声索/联姻与哈希掷骰（CE-15）；科技 DAG+表序=掷骰序（CE-16）；个体/部落共享表与 LOD 粗时间（CE-17/18/19）；确定性纪律（CE-25）。
- **不可借鉴**：浮点状态（`f32` 税率/意见/饥饿）直接进裁决（本项目要求 Q12/整数/定点）；45 时代+数千动作的内容量依赖大量生成式名称与浮点随机；没有 `world_hash` 级回放验证；“展示编年史不入档”是刻意设计，若本项目需要读档后保留编年史，必须落 22 章的权威账本；`HashMap` 与线程局部 `SPAN` 的用法需替换为显式参数；`risky` 的地方如 `spans` 加速与慢速不一致——本项目若做 LOD 需用 40 tick 折叠并保持守恒（见 multiscale 报告）。

### 2.8 code anchors（thehumanbox）

| 主题 | 锚点 |
|---|---|
| 主 tick 顺序 | `crates/sim-core/src/sim/simulation/tick.rs:51` |
| 文明调度表（40+ 周期） | `crates/sim-core/src/sim/civ/civ_tick/mod.rs:59-297` |
| 步幅折叠计数 | `crates/sim-core/src/sim/beat.rs:26-45` |
| 政体枚举/法律/转换/税率 | `crates/sim-core/src/sim/civ/society/government.rs:5,74,149,181,207,225-235` |
| 战争理由/结局/状态/掷骰 | `crates/sim-core/src/sim/civ/society/warfare/wars.rs:30-117,160-193,383,498,683-780` |
| 条约类型与到期 | `crates/sim-core/src/sim/civ/society/warfare/treaties.rs:14-48` |
| 关系记忆衰减 | `crates/sim-core/src/sim/civ/society/relations.rs:8-75` |
| 国家/外交汇总 | `crates/sim-core/src/sim/civ/society/nations.rs:39-57`；`diplomacy.rs:10-64` |
| 王朝/统治者/声索/联姻 | `crates/sim-core/src/sim/civ/society/rulers.rs:37-155,169-180` |
| 财政周期/汇总取整/市场报价/货币贸易 | `crates/sim-core/src/sim/civ/society/economy_tick.rs:60-200,712-749,751+` |
| 专业与货币单位 | `crates/sim-core/src/sim/civ/society/economy.rs:5-120` |
| 迁徙原因/饥荒判据 | `crates/sim-core/src/sim/civ/society/migration.rs:45-105` |
| 动乱/请愿/起义 | `crates/sim-core/src/sim/civ/society/unrest.rs:1-75`；`inequality.rs:12` |
| 宗教创立/分裂 | `crates/sim-core/src/sim/civ/civ_tick/religion.rs:3-50`；`society/culture.rs:5-187` |
| 时代/分支触发/科技节点 | `crates/sim-core/src/sim/civ/progress/eras/mod.rs:53-60+`；`progress/eras/branches/mod.rs:6-25`；`tech/tech_tree/mod.rs:1-45` |
| 里程碑 | `crates/sim-core/src/sim/civ/civ_tick/milestones.rs:3-80` |
| 里程碑（世界级） | `crates/sim-core/src/sim/civ/progress/world_milestones.rs:4-97` |
| 部落编年史（展示型） | `crates/sim-core/src/sim/simulation/tribe_chronicle.rs:1-140` |
| 事件日志 news/chatter | `crates/sim-core/src/sim/world_events/log.rs:1-50` |
| 历史记录/神话动作目录 | `crates/sim-core/src/sim/actions/historical_record/mod.rs`；`crates/sim-core/src/sim/actions/mythmaking/mod.rs` |
| 存档版本/History/StoryEntry | `crates/sim-core/src/sim/simulation/types.rs:3,29,75`；`crates/sim-core/src/sim/storage/persistence/file_io.rs:115-220` |
| Q 选择/学习/共享习俗 | `crates/sim-core/src/organism/choose_action.rs:122-200,1501-1610`；`crates/sim-core/src/sim/agents/customs.rs:6` |
| 无头运行与扫描 | `crates/headless/src/main.rs`；`crates/headless/src/sweep.rs` |
| 架构文档（tick/LOD/5000×/可复现规则） | `docs/ARCHITECTURE.md` |

---

## 3. 分项目深读 B：`minerva`（Python，BSD-3；王朝/权谋/涌现叙事）

克隆：`repos/ext-civ/minerva`（commit `c4385f4882`，2026-04-07，作者已声明归档；1.6 MB；`src/minerva` 约 18k 行）。

### 3.1 概况与结构

- 定位：非交互式**王朝模拟器**——程序化生成的人物与家族在同一张地图上争夺影响力与权力，面向涌现叙事研究与数据分析；作者自述灵感为《冰与火之歌》《Shōgun》桌游、WorldBox、CK3 与日本氏族制度；是对 Neighborly 的 fork，刻意收窄为“家族争权”的更有戏剧性的框架（README，`S33`/`web_refs/ext-civ/readmes/minerva.md`）。`[网页]`
- 架构：自研小 ECS（`ecs.py`，`World`/`Entity`/`Component`/`System`/资源）；`Simulation.__init__` 向 `World` 注入 `GameState`、`Config`、`random.Random(seed)`、`Tracery`、`SimDB`（SQLite）、`ActionSystem`、`RelationshipManager`、`AIBehaviorLibrary`、`AIBrainDatabase`、`ProclivityDatabase`、`GlobalEventHistory` 等资源（`src/minerva/simulation.py:90-156`）；`initialize_systems()` 注册约 35 个系统（`simulation.py:157+`），`step()` 每调用一次 = 一年（`simulation.py:334`）。
- 核心数据模型：Territory（程序生成领土，有名字与若干家族）、Family（家族，由 family head 控制）、Character（年龄阶段、性别、物种、技能、特质）、Dynasty、Alliance、War、Ruler、FamilyRole 等，并通过 `SimDB` 写入 SQLite 供外部 SQL 分析（`src/minerva/sim_db.py:23-145`；README）。

### 3.2 文明演化机制（王朝、权谋、继承）

- **家族声望等级**：家族按 prestige 分 1–5 级，阈值 0/20/40/60/80（`src/minerva/characters/family_ranking_system.py:15-19,22-38`）；`FamilyRankSystem` 在等级变化时发 `FamilyRankChange` 事件并落库（同文件 41+）。**借鉴**：08 §5.3 “王朝/等级”不必用连续 prestige，可直接用 5 档阈值表 + 事件触发，更易测。
- **继承系统**：`FamilyHeadSuccessionSystem` 在家族首领离场（`RemoveCharacterFromPlay`）时按“继承人→后代→失败”尝试传位（`systems.py:235-318`）；`RulerSuccessionSystem` 处理统治者继承（`systems.py:319-375`）；`HeirDeclarationSystem` 让统治者指定继承人（默认最长子，`systems.py:1642-1690`）；`OrphanAdoptionSystem` 处理孤儿收养（`systems.py:1692-1750`）；`EmptyFamilyCleanUpSystem` 清理（`systems.py:376-386`）。**借鉴**：继承需要“顺位/指定/收养/失败”四类分支，且失败要有显式事件（对应 08 §5.6 继承危机）。
- **权谋（Scheme）状态机**：三套并行 Scheme 系统——`AllianceSchemeUpdateSystem`（联盟筹建，成员是否有效、成员死亡则出局，`systems.py:1057-1163`）、`WarSchemeUpdateSystem`（战争计划，把联盟成员拉为盟友，`systems.py:1164-1283`）、`CoupSchemeUpdateSystem`（政变密谋，`systems.py:1284-1389`），每步检查有效性并可能被 `CoupSchemeDiscoveredEvent` 发现；对应动作 `StartWarSchemeAction`（`actions/actions.py:555-587`）、`StartCoupSchemeAction`（`actions/actions.py:625-644`，成本 1000、冷却 5 年、标签 `war/deceit`）、`CreateAllianceAction`（`actions/actions.py:645+`）。**借鉴**：08 §5.7 密谋与 22 故事线可用“Scheme 实体 + 参与者列表 + 每周期推进 + 被发现事件”的状态机表达；每个动作带 `__action_cooldown__`、`__action_cost__`、`__action_tags__`（`actions/actions.py:555-560`）。
- **战争结算**：`WarUpdateSystem`（`systems.py:1390-1622`）在每年：双方首领死亡则结束；`calculate_war_score(war.aggressor, allies)` 与 defender 对比得到基础胜率，再按双方首领的 luck 技能各 ±0.1；按 `rng.random() < aggressor_win_probability` 判胜负，发 `WarWonEvent`/`WarLostEvent` 并转移 contested territory。**借鉴**：这是“单次掷骰定胜负”的轻量做法；本项目 08 §8.2/§8.3 采用逐场战斗+战争分数更可信，但其“战争分数→胜率→事件→领土转移”的链路可作 M12 最小版对照。
- **叛乱与抵御**：`TerritoryRevoltSystem`/`RevoltUpdateSystem`（`systems.py:514-585`）推进领地叛乱，`QuellRevoltAction`（`actions/actions.py:496-529`）可镇压；`TerritoryRandomEventSystem`（`systems.py:586-686`）按权重 `relative_frequency` 在领地产生 `nothing_event`、`poor_harvest_event`、`disease_event`、`bountiful_harvest_event`（`systems.py:633-686`）。**借鉴**：08/21 的领地随机事件可直接用“相对频率表 + 显式空事件”实现，保证可测与可调。
- **关系/社交规则数据化**：`content/social_rules.py:13-28` 以 `RelationshipModifier(+10).where(BelongToSameFamily())` 这类“条件→修正”的规则表定义 OPINION_RULES / ATTRACTION_RULES；`traits/effects.py`、`content/default_character_traits.py`（344 行）、`trait_rules.py`、`social_inference_rules.py` 都是数据化内容表。**借鉴**：08 §6 关系的“每次变动留 OpinionDelta + 可解释”可用同样的“条件-修正”表；但本项目要求整数累计与守恒。

### 3.3 AI 决策（效用/倾向/加权选择）

- **倾向等级** `ProclivityLevel`：ALWAYS=999、USUALLY=7、FREQUENTLY=3、LIKELY=1、UNLIKELY=−1、INFREQUENTLY=−3、RARELY=−7、NEVER=−999（`actions/base_types.py:34-45`）。
- **AIBrain**：含 `action_selection_strategy` 与 `sensors`（`actions/base_types.py:56-86`）；`AIAction` 继承 `GameAction`；`Proclivity` 实现按标签/角色/性格/意见动态给出分值（`actions/base_types.py:234-271`）；`get_proclivity_score()`、`score_actions()` 汇总（`base_types.py:359-420`）；`ProclivityTracker` 记录已执行动作（`base_types.py:272-318`）；`ai_proclivities.py:32-58` 把意见/吸引力映射为倾向值（如 `opinion_to_proclivity`），`82-140` 有 Stewardship/Diplomacy/Martial/Intrigue 以及“影响力点目标”等考虑项，`140-250` 有对统治者/联盟领袖/配偶/目标的意见与吸引力考虑项。
- **选择策略**：`MaxUtilActionSelectStrategy` 取过阈值的最优（`actions/selection_strategies.py:13-42`）；`WeightedActionSelectStrategy` 过滤后按分数排序，取前 3 名按权重随机（`selection_strategies.py:44-80`；`utility_threshold` 可配、`rng` 注入）。**借鉴**：08 的“领袖/文明 AI 分层”可引用“硬约束（sensors/preconditions）+ 软效用（Proclivity）+ 加权随机（top-k）”三层；这种“不是永远最优”的随机性对涌现叙事很重要，但须使用本项目 PRNG 并记录抽样顺序。
- **行为系统**：`CharacterBehaviorSystem.get_acting_characters()` 决定谁在本年行动（`systems.py:387-468`），先用传感器更新 blackboard，再 `score_actions` → `choose_action` → 执行；`InfluencePointGainSystem`/`TerritoryInfluencePointBoostSystem` 给“影响力点”（`systems.py:687-743`）。

### 3.4 历史记录与事件溯源

- `events.py` 定义了约 40 个 `Event` 子类（`GlobalEventHistory` 汇总、`Event` 基类；`BecomeFamilyHeadEvent`、`MarriageEvent`、`PregnancyEvent`、`GiveBirthEvent`、`TakeControlOfTerritoryEvent`、`LoseControlOfTerritoryEvent`、`StartAllianceEvent`、`JoinCoupSchemeEvent`、`StartCoupSchemeEvent`、`CoupSchemeDiscoveredEvent`、`StartWarSchemeEvent`、`DeclareWarEvent`、`QuellRevoltEvent`、`TaxTerritoriesEvent`、`RevoltEvent`、`WarWonEvent`、`WarLostEvent`、`UsurpThroneEvent`、`SentenceToDeathEvent`、`CheatOnSpouseEvent`、`SeizeTerritoryEvent`、`BecameRulerEvent` 等；`events.py:18-57,109-1808+`）。每个事件类同时实现 `get_description()`（叙事文本）与 `log_to_db()`（`INSERT INTO …`），例如 `FamilyRankChange`（`family_ranking_system.py:41-80`）。**借鉴**：22 章 `HistoryEvent` 也可采用“一个 kind 一个工厂/模板 + 字段表 + 描述模板”的组织方式；但本项目事件表应为定长 SoA/段表入 `world_hash`，SQLite 只可作为离线分析导出，不作为运行期权威。
- 命名与文本：`pcg/character.py`（655 行）生成人物；`pcg/text_gen.py` 用 `Tracery`（`random.Random(seed)` 驱动，`simulation.py:118`）；内容数据是 `.tracery.json` 名字包（`content/data/`）；`content/got_name_pack.py`、`japanese_name_pack.py`。

### 3.5 性能/确定性/存档与可借鉴性

- 随机源：单一 `random.Random(seed)` 注入 `World` 资源，`WeightedActionSelectStrategy` 也持 `rng`（部分可选）；未提供跨进程/跨版本确定性保证，也没有哈希回放或存档一致性测试；可视化用 PyGame（`viz/game.py`），另有 `--pygame`/headless 模式、`--enable-profiling`、SQLite 导出（`samples/shogun.py`）。
- 存储：世界状态在内存 ECS、事件追加写 SQLite；无快照/分支概念；测试覆盖 `tests/test_character_helpers.py`、`test_content_selection.py`、`test_dynasty_helpers.py`、`test_family_helpers.py`、`test_succession.py`、`test_traits.py`（6 个文件）。
- **可借鉴**：Proclivity 等级与 top-3 加权选择；Scheme 三态（联盟/战争/政变）与“密谋被发现”事件；家族声望 5 档阈值；继承四分支（指定/最长子/收养/失败）；事件类“描述+落库”二合一模板；`relative_frequency` 随机事件表。
- **不可借鉴**：全局可变 `random`（Python 浮点、无显式流分离）；SQLite 作为运行期事件库且事件类与数据库表耦合；每步全量遍历 ECS 查询、无 LOD/周期错峰；缺少输入哈希/存档版本/回放校验；已归档不再维护（2026-04）。

### 3.6 code anchors（minerva）

| 主题 | 锚点 |
|---|---|
| Simulation 组成与系统注册 | `src/minerva/simulation.py:90-156,157+` |
| 每步=一年 | `src/minerva/simulation.py:334` |
| 家族等级阈值/转换/事件 | `src/minerva/characters/family_ranking_system.py:15-38,41-80` |
| 继承/统治者继承/指定继承人/收养 | `src/minerva/systems.py:235-318,319-375,1642-1690,1692-1750` |
| 联盟/战争/政变 Scheme 系统 | `src/minerva/systems.py:1057-1163,1164-1283,1284-1389` |
| 战争结算与胜率 | `src/minerva/systems.py:1390-1622` |
| 领地叛乱/随机事件频率 | `src/minerva/systems.py:514-585,586-686` |
| 倾向等级/大脑/动作评分 | `src/minerva/actions/base_types.py:34-45,56-86,234-271,359-420` |
| 选择策略（最大/加权 top-3） | `src/minerva/actions/selection_strategies.py:13-42,44-80` |
| 意见/性格→倾向考虑项 | `src/minerva/actions/ai_proclivities.py:32-58,82-140,140-250` |
| 动作定义（宣战/政变/镇压/联盟） | `src/minerva/actions/actions.py:496-529,555-587,625-644,645+` |
| 事件类与描述/落库 | `src/minerva/events.py:18-57,109-1808`；`sim_db.py:23-145` |
| 社交规则表 | `src/minerva/content/social_rules.py:13-28` |

---

## 4. 分项目深读 C：`world-engine` 与 `sugarscape`（宏观历史 ABM + 经典社会 ABM）

### 4.1 `world-engine`（Python，GPL-3.0；学术校准的宏观历史引擎）

克隆：`repos/ext-civ/world-engine`（commit `563f457910`，2026-04-16；13 MB 含若干 zip 快照；`world_engine/` 约 9.8k 行，测试约 1.8k 行）。

**定位与架构**：混合“基于主体（polity/faction）”与“系统动力学”的世界历史模拟，目标场景是约 10,000 CE 的可持续经济世界，也可跑简化历史场景；README 自述 v0.5、32 模块、12 区域“内海”测试世界 200 年（季节 tick），典型 200 年约 2,500 个事件且**全部内生、无脚本事件**。代码三层：`models/`（纯 dataclass 可序列化状态：Environment/Economy/Demographics/Culture/Technology/Polity/Diplomacy/Resources/Region/Connection/World）、`simulation/`（每层纯函数 tick）、`calibration.py`（全部经验参数集中、带单位/来源/置信度 HIGH/MEDIUM/LOW）、`capabilities.py`（30 项能力前置图）、`scenario.py`（JSON 场景导入导出）。`[自读源码+README]`

**tick 结构与随机**：`simulate_tick(world)`（`world_engine/simulation/tick.py:34`）每季依次运行环境、经济、资源、外交（季节层），冬季再跑人口、文化、科技、政体、外交发起（年层）；最后统一给每个 `Event` 写 `year`/`season` 并追加到 `world.events`，再 `advance_season()`。随机源为 `np.random.default_rng(world.random_seed + world.tick)`（`tick.py:46`）——即**每 tick 由 (seed, tick) 派生独立流**，tick 间不共享 RNG 状态；这有利于分叉/重放（只依赖 tick 号），但依赖 numpy PCG64 与浮点，本项目不能照搬实现，只能借“按 tick 派生流”的思路（本项目 12 章已有 SplitMix64 无状态流）。[推断] 该派生方式对“跳 tick/分块并行”友好，但 world-engine 未提供哈希回放。

**各层机制**：
- **环境**：按 Miami 模型（Lieth 1975）由气候算 NPP；生态系统存量（土壤、森林、水、海洋）按 logistic 再生 + HANPP 超载的非线性退化；韧性低于临界触发 regime shift（`simulation/environment.py:383` `tick_environment`；README）。`BIOME_NPP_MAX` 等逐群系常量化在 `calibration.py:30+`。
- **经济**：9 产业投入产出，农业受土地/劳动力约束、制造业受资本/能源约束；劳动力参与率随粮食压力在 50–65%；贸易按沿边重力的引力模型；粮食每季腐坏 5%（README；`simulation/economy.py:485`）。`scenario.py:86` 内置 `make_io_matrix()`。
- **人口**：按技能分层的 cohort（UNSKILLED/SKILLED/ELITE，`models/demographics.py:24-85`），Malthus 增长约束、教育投资驱动技能跃迁、推拉迁移、沿贸易路传播的随机瘟疫（`simulation/demographics.py:90-470`）；**精英过度生产**按 Turchin 结构性人口理论跟踪 `elite_overproduction_ratio`（elite_pop / elite_positions，`models/demographics.py:100-120` 注释假设阈值约 1.5）。每个 cohort 带 `food_adequacy`、`food_requirement_per_capita=0.25 t/人/年`、疾病抵抗与 `cultural_traits_id`（`models/demographics.py:24-85`）。
- **文化**：`culture_v2.py` 用 4 轴有界信任（Deffuant）观点动力学——基础影响率 0.05、置信阈值 1.2、精英影响 ×2、制度影响 0.25、物质压力 0.08；**危机收窄置信阈值**（`PROSPERITY_THRESHOLD_GAIN=0.4`、`CRISIS_THRESHOLD_NARROW=0.6`、下限 0.35），**合法性低于 0.30 时制度吸引子反转**（`LEGIT_INVERSION_PIVOT=0.30`），并有“先知”（0.002/cohort/年，单轴跳到 0.6–0.95）与“新意识形态”（0.003/region/年，距离质心 ≥1.6，小 cohort ≤10%）事件（`simulation/culture_v2.py:1-90`；`tick_culture_v2` 在 440 行；`factions_v2.py:483` 做派系聚类与生命周期）。
- **技术**：每产业三参数 (λ, η, μ)；创新概率 = 基础率 × 教育 × 剩余 × 跨区接触 × (1+知识)；采纳随投资渐进；沿贸易/外交边扩散；**能力维护**：`min_practitioners` 不足时 health 每年 −0.05，<0.3 即丢失能力（`simulation/technology.py:1-50,350+`；`capabilities.py:31-318` 的 30 项能力含 `prerequisites`、`required_industry_levels`、`min_practitioners`、`combat_modifier`、`economic_modifier`、`maintenance_energy`）。**对应 08 §3 的“科技可以失传”**，本项目 08 已有“知识/发现”；可评估是否引入“实践者网络阈值→能力衰减”。
- **政体**：`Polity` 含治理多轴（中央集权/包容性/集体决策等）、制度质量（黏性：常态每年 ~0.01，革命可跳 0.2–0.4）、合法性（0–1 存量）、asabiyyah（凝聚力，0–1，随年龄/奢华/文化多样性衰减，被战争/外部威胁/文化同质/治理成功更新）、国库（实物粮/材/财）、税率×征税效率×制度质量、军事力量（`models/polity.py:32-150`）。`simulation/polity.py:1-45` 文档给出核心动力学：合法性 gain/drain、低合法性反馈（征税效率 ×(0.5+0.5·legit)、生产率 ×(0.7+0.3·legit)、外迁推力 +(1−legit)×0.5）；**叛乱**（legit<0.15 且最大派系人口 >30% → 分裂）、**分离**（区域文化距离 >1.5 且 legit<0.25 → 独立）；`compute_legitimacy_factors`（`simulation/polity.py:78`）显式返回 gain/drain/avg_food/alignment 供调试与叙事。`tick_polity` 在 587 行。**对应的 08 §5.5 稳定度**：本项目当前是“目标+惯性 0.8/0.2+软饱和”的单一稳定度；可吸收“精英压力 + 文化距离 + 粮食压力”三项作为稳定度目标函数的输入，以及“请愿/叛乱/分离”的阈值型事件出口（cf. thehumanbox 的基尼→请愿→起义、CE-11）。
- **外交与战争**：`simulation/diplomacy.py:1-30` 文档：关系有自然竞争摩擦、casus belli 与领土宣称、紧张事件；战争生命周期 `Tension → Mobilisation (1 季) → Active Combat → Resolution`，修正 Lanchester 每季按对方强度造成伤亡（受 tier、地形、士气修正），战争疲惫累积超阈值求和；`sync_military`（`diplomacy.py:52`）从经济军事就业与能力等级同步兵力/士气/准备度；`tick_diplomacy_seasonal`（636）/`tick_diplomacy_annual`（645）。
- **校准治理**：`calibration.py:1-25` 声明每个常量含“值+单位+来源+置信度+备注”，来源是 CAL1–CAL3 三份研究文档；示例：农业产出 0.30 t/劳/季、人均粮 200 kg/年、asabiyyah 半衰期 60 年（Ibn Khaldun）、贸易引力 β=2.0（罗马陶器分布）、战争发起概率 ~10–13%/年/主要强权（Levy 1983）（README）。**借鉴**：08/21/证据台账的参数应像这样集中到单一表并带来源与置信度；`[设计]` 可写入 `evidence-ledger.md` 的“参数卡”格式（但本项目用 Q12/整数，非浮点）。
- **可复现与分叉**：`WorldState.snapshot()`（`models/world.py:173`）与 `scenario.py:109 load_scenario` / `export_scenario`（350）/`save_scenario`（443）；`Event` 带 year/season（`models/world.py:33-53`）。README 自述“可序列化、可查询、可快照/分叉，为 LLM umpire 预留但未建设”。**借鉴**：分叉/快照/结构事件日志是 22/I-06 的方向；但 world-engine 未验证快照 hash 等价。

**可借鉴**：合法性/凝聚力/制度三库存与阈值（CE-20，含精英过度生产）；能力 DAG + 实践者阈值 + 流失（CE-21）；有界信任文化 v2 + 危机收窄 + 制度反转 + 先知/新意识形态（CE-22）；战争阶段机 + 修正 Lanchester + 战争疲惫（并入 CE-05 的终局矩阵，见 §4.1）；校准集中治理（CE-31）；每 tick 由 (seed,tick) 派生独立流（CE-25）；`Event` 带年/季与快照接口（CE-33）。
**不可借鉴/注意**：numpy 浮点、PCG64；全图（12 区域）季度式粗粒度——它没有格点空间与个体名册，本项目是 1024² 网格+名册派生，不能照搬其“每层全量重算”的写法；GPL-3.0 代码不得复制，只重写公式与结构。

**code anchors（world-engine）**

| 主题 | 锚点 |
|---|---|
| tick 编排 + 年/季层 + 派生 RNG | `world_engine/simulation/tick.py:34-90,46` |
| 政体模型（合法性/asabiyyah/制度/治理轴/军力） | `world_engine/models/polity.py:32-150` |
| 政体动力学/叛乱/分离阈值 | `world_engine/simulation/polity.py:1-45,78,587` |
| 人口 cohort/精英过度生产/迁移/瘟疫 | `world_engine/models/demographics.py:24-120`；`simulation/demographics.py:90-470` |
| 能力前置图（30 项） | `world_engine/capabilities.py:31-318` |
| 科技层（创新/采纳/扩散/能力流失） | `world_engine/simulation/technology.py:1-50,350` |
| 文化 v2（有界信任/危机收窄/制度反转/先知） | `world_engine/simulation/culture_v2.py:1-90,440` |
| 派系 v2 | `world_engine/simulation/factions_v2.py:483` |
| 战争阶段/军事同步/修正 Lanchester | `world_engine/simulation/diplomacy.py:1-52,636-645+` |
| 经济/环境/资源 | `world_engine/simulation/economy.py:485`；`world_engine/simulation/environment.py:383`；`world_engine/simulation/resources.py:253` |
| 校准表 | `world_engine/calibration.py:1-60+` |
| 场景/快照 | `world_engine/scenario.py:86-109,350,443`；`models/world.py:33-55,173` |

### 4.2 `sugarscape`（Python，Unlicense；Epstein–Axtell 经典社会 ABM）

克隆：`repos/ext-civ/sugarscape`（commit `9418ed9f6f`，2026-11-25；628 KB；5,507 行 Python，含 GUI 850 行与 29 个实验 JSON）。

**定位**：Epstein & Axtell (1996)《Growing Artificial Societies》的可运行复刻，带 29 个 `examples/*.json` 配置对应书中实验（immediate/constant growback、seasonal migration、pollution、reproduction 系列、inheritance、disease、combat、cultural tagging、trade、lending、foresight、determinism、all_features 等；README/`examples/`）。`[自读源码+README]`

**核心机制**：
- 代理 `Agent`（`agent.py:7`）在二维糖/香料格环境上：`doMetabolism`（486）、`findBestCell`/`rankCellsInRange`（721/1400，按糖/香料边际效用与视线选最优格）、`doTrading`（602，邻居间按 MRS 边际替代率交换糖/香料，`findMarginalRateOfSubstitution` 1023）、`doCombat`（274，可夺邻居资源）、`doTagging`（557，文化标签位翻转）+ `findHammingDistanceInTags`（1004，汉明距离判断“同类”）、`doReproduction`（501）、`doInheritance`（374，死亡时资源传子女/亲属）、`doLending`/`addLoanFromAgent`/`isCreditWorthy`/`payDebt`（432/190/1231/1335，有期限与信用的借贷）、`doDisease`/`catchDisease`/`doInfectionAttempt`（316/227/365，传染病沿邻居传播）、`doUniversalIncome`（710）、`findWelfare`/`findHappiness`（1170/1014）。
- 环境 `Environment`（`environment.py:3`）与 `Cell`（`cell.py`）：糖/香料再生（立即/常量/季节性）、污染等；`condition.py` 定义季节与环境条件；`ethics.py` 提供 4 种伦理决策模型（Asimov/Bentham/Leader/Temperance，`ethics.py:8,101,260,393`）作对照。
- 实验配置：`config.json` 与 `examples/*.json` 组合不同开关（如 `determinism.json`）；`sugarscape.py` 为入口与批量/绘图脚本；`tests/` 有测试。

**可借鉴**：文化标签的**离散位串 + 汉明距离**是 08 §4.1 “文化对象向量”之外的轻量替代（省内存、可做“同类偏好/异类冲突/标签翻转”实验），可作文化传播的降维参考（CE-30）；贸易的 MRS 交换与借贷/信用可作为 08 §2A/§2B 的“非货币/实物互换”玩具模型（但 08 已明确不做一般均衡，T1 市场已足够）；“29 个 JSON 配置 + 确定性开关”是 14 章实验矩阵的样板（CE-30：实验即配置，不写代码）。
**不可借鉴**：纯 Python、全局 `random`（无种子可复现承诺）；单文件 1972 行 `sugarscape.py` 混合入口/统计/绘图；每个体每 tick 全量扫描邻居，无空间索引；无存档版本与哈希。

**code anchors（sugarscape）**：`agent.py:7,274,374,432,501,557,602,710,1004,1170`；`environment.py:3`；`ethics.py:8,101,260,393`；`examples/determinism.json`、`examples/all_features.json`；`CREDITS`（公有领域声明）。

---

## 5. 分项目深读 D：`worldbranch` 与 `clashvergence`（历史反事实 + 严谨性样板）

### 5.1 `worldbranch`（Python，MIT；史实条件句 / 分支时间线 / 因果链）

克隆：`repos/ext-civ/worldbranch`（commit `2a4e23c78e`，2026-10-30；2.1 MB；backend 7,785 行 Python + 178 个测试；另有 Vue 前端，未运行）。核心作者把通用引擎抽为独立仓库 `worldbranch-core`（一个世界包 = 4 个 JSON 文件，README），本仓库是其第一个成品世界“安史之乱 755–763”：21 件史实事件、7 处岔路口、17 位人物、8 支军队、真实地理边界（README）。

**设计哲学**：不是聊天机器人，也不是通用世界模拟引擎，而是“一台可以改写一段历史的机器”：**史实不是剧本，而是有前提的条件句**——前提仍在则历史照旧，前提被改则在该处“改道（diverged）”并记录原因；同一个结果可因不同原因产生（例：潼关失守的三条路径结局相同、原因不同）（README；“`engine/history.py:1-35`”）。

**机制**：
- **纯函数规则**：`engine/rules.py:1-207`：常数集中（人均口粮 0.42 石/月；12 月农事强度 `SEASON_FACTOR`（8–10 月秋收 1.85/1.75）；粮价弹性 0.55、安全存粮 4 月、恢复 0.25、单月涨幅上限 1.9、封顶 6.0；缺粮推动民变 2.2/日、回落 0.06、粮价阈值 1.6；军费比 2.0；宫廷固定开销 0.3；赤字合法性惩罚按每百万贯 0.04；调出保底 3 个月存粮；跨道途耗默认 0.08）。`step_region()`（`rules.py:90`）每月：产量 = 耕地 × 季节系数 × 外部乘数；消费 = 人口 × 口粮；净值为负则记短缺并置 0；税收 = 产量 × 税率 × 粮价；粮价按存粮月数向目标价回归并受单月跳涨封顶（`target_price` 80）。**全部纯函数、不碰 DB、不碰随机数**（`rules.py:1-5`），可单独单测——这是“规则层与持久层分离”的干净样板。
- **史实条件引擎**：`check_conditions(conditions, regions, characters, armies)`（`engine/history.py:41-80`）支持 `region_held/region_lost/character_dead/character_alive` 四类条件并返回 `(成立?, 原因)`；`run_historical_events()`（`history.py:84+`）逐月检查到期史实：条件成立→记为发生（`HistoricalFire`），不成立→记 `diverged` 并附原事件为何未发生的说明；有宽限期 `GRACE_MONTHS=2`。
- **决策与朝议**：`engine/decisions.py:64 raise_decisions` 在世界摆到岔路口时主动抛出抉择（每个选项写明代价）；`resolve_decision`（574）结算后果；`engine/counsel.py` 让朝臣按“角色 + 才略 + 忠诚 + 野心 + 选项后果”的规则给出立场（README 声明不是奏议原文）；`engine/military.py` 战力 = 兵员 × 士气/补给 × 主帅系数；`engine/loyalty.py` 实现“功高震主”：每月自然漂移 −0.0015；某将兵力占唐军总战力比 `POWER_CONCERN_SHARE=0.22` 开始功高震主；忠诚 < `WARNING_LOYALTY=0.45` 发拥兵自重警告；忠诚 < `DEFECT_LOYALTY=0.18` 且野心 > `DEFECT_AMBITION=0.5` 则叛离（`loyalty.py:1-90`）。**借鉴**：08 §5.4 忠诚与 22 故事线可引入“功高震主”这一纯规则可计算的忠诚来源（`power_share` + 对外威望 + 野心阈值），并可把“警告→叛离”做成可观测事件链（正好对应 22 的因果链/Story sift）。
- **分支/因果/快照**：
  - `Branch` 模型带 `seed`、`precision`、`current_date`、`tick_index`、`parent_branch_id`、`forked_at`（`backend/app/models.py:488-522`）；`Snapshot` 以 `(branch_id, tick_index)` 唯一存整份状态 JSON（`models.py:633-654`）；`SimEvent` 带 `scope/kind/severity/duration_months/title/summary/region_keys/faction_keys/causes/metrics`（`models.py:585-632`）——`causes` 即因果边，`cause_event_ids()`/`build_event_chain()`/`compare_branches()` 在 `services.py:397-455,569+`。
  - `fork_branch()`（`services.py:153-250`）明确“复制的是此刻状态，不是从模板重开；历史事件只复制 `tick_index <= 当前` 的已发生事实，之后各自隔离”，新分支 `seed+1`；`ancestor_chain()`（546）求祖先链。
  - **确定性随机**：所有随机来自 `random.Random(f"{branch.seed}:{tick_index}:{step}")`（`engine/simulation.py:323,353`），即“每 (seed, tick, 步) 独立派生”，保证同一分支可复现且不同分支/不同月互不扰动；文件头也声明“引擎只算，不做叙述性生成”（`simulation.py:1-6`）。
  - **精度档位** `PRECISION_PROFILE`：macro=(最低事件等级 3, 不生成局部事件, 灾害骰 1 次)、standard=(2,false,1)、fine=(1,false,2)、deep=(1,true,3)（`engine/simulation.py:33-38`）。**借鉴**：这是“历史细节密度随精度档位变化”的一种明确契约，可用于 13 章 LOD/16 章验收档位（低档只保留高严重度事件），但需与本项目 22 章“事实层永不丢”口径对齐：只降“展示/局部事件生成密度”，不降事实账本。
  - **性能**：每批推进先在内存累积事件/快照字典，最后用 Core 批量 INSERT，避免远程数据库逐 tick 往返把 24 个月推进拖到 4.4 秒；事件 id 由引擎自行分配，便于因果引用（`simulation.py:137-160`）。
- **可借鉴**：史实条件句与改道/原因（CE-28）；分支 fork 语义与父链（CE-28，对应 I-06/12）；因果 id 自分配不依赖自增（CE-35）；精度档位（CE-34）；功高震主模型（CE-23）；决策卡 + 朝臣进言（CE-36，对应 I-05 B-lite 只读导演的“值得看的事件/抉择推送”）；纯函数规则层（`rules.py`）与 DB/叙事分离。
- **不可借鉴**：Flask+SQLAlchemy+SQLite 作运行权威（本项目用定长段表入 `world_hash`）；`random.Random` 字符串种子与 Python 浮点；规则常数偏“只有一个世界包”的硬编码（虽作者抽了 4 JSON 世界包，但数学仍在代码里）；`precision` 只影响事件生成密度而非计算成本，不是真正的 LOD。

**code anchors（worldbranch）**

| 主题 | 锚点 |
|---|---|
| 纯函数规则/常数/单月推进/粮价 | `backend/app/engine/rules.py:1-207,75,80,90` |
| 史实条件检查/改道 | `backend/app/engine/history.py:1-45,41-80,84+` |
| 决策抛出/结算 | `backend/app/engine/decisions.py:64,574` |
| 朝议/军事/忠诚 | `backend/app/engine/counsel.py`；`military.py`；`loyalty.py:1-90` |
| 分支/快照/事件/因果 model | `backend/app/models.py:488-522,585-654` |
| fork/因果链/分支对比/祖先链 | `backend/app/services.py:153-250,397-455,546-600` |
| 确定性 RNG 派生/精度档位 | `backend/app/engine/simulation.py:1-6,33-38,103-160,323,353` |

### 5.2 `clashvergence`（Python，**未声明许可**，仅读思路；守恒账本 + 确定性评测 + 编年史）

克隆：`repos/ext-civ/clashvergence`（commit `5824b7015f`，2026-12-15；7.5 MB；`src/` 58,624 行 Python，标准库核心 + 可选 LLM 叙事）。**注意：仓库根与文档均未找到 LICENSE/COPYING（`grep -ri license` 仅命中“Known Limitations”等无关文本）——按默认版权保留处理，本报告只记录其设计思想，不复用代码、常量或文本。**

**定位**：“模拟社会如何生长、竞争与分裂；每次运行产出一段可检视的区域与派系历史，包含迁移、贸易、政治变革与环境冲击；一回合=一年；优先历史模拟而非竞技平衡”（README）。可无头批量运行、可交互扮演一个派系、可本地观察者服务器；含评估契约 `EVAL_CONTRACT.md` 与确定性/守恒/不变量评测套件（`src/evaluation/*`）。

**回合结构**（`src/core/simulation.py:307-345`；`docs/architecture/execution.md`）：
1. **回合开始**：到期派系登场（`apply_due_faction_arrivals`）、贸易战压力（`advance_trade_warfare_state`）、长周期冲击刷新（`refresh_long_cycle_shocks`）、资源经济推进（仅此处 `advance_resources=True`）、冲击汇总、行政/军事/可见性刷新。
2. **工程（Projects）**：先推进既有承诺 `advance_projects`、完成到期工作并释放轨道，再让派系选新行动。
3. **派系行动**：`get_active_faction_names` → 可选打乱顺序 `random.shuffle`（`_build_turn_order`，`simulation.py:72-85`）→ 每个行动者刷新状态、解析 `ActionOption` 或自主选择、行动后刷新自身视图与共享状态。
4. **行动后相位** `_run_post_action_phase`（`simulation.py:235-258`）：重复刷新资源经济/行政/军事 → 解决动乱事件 `resolve_unrest_events` → 回合经济/粮食经济 → 粮食与疾病冲击 → 冲击人口损失 → 区域整合（`update_region_integration`）→ 科技扩散 → 贸易网络冲击 → 人口迁移 → 冲击汇总 → 军事刷新。注释强调“每次刷新看到前面的变更；只有回合开始才推进资源；保留审计过账顺序”（`execution.md`）。
5. **年末相位** `_run_year_end_phase`（`simulation.py:260-275`）：长期经济动态、宗教合法性、**王朝继承** `resolve_dynastic_succession`、区域人口/聚落等级、城市专业化、精英集团、意识形态、叛军状态、**游牧/定居社会形态** `update_nomadic_social_forms`、政体层级（`update_faction_polity_tiers`）、**文明周期** `update_civilization_cycle`、各派系常设命令 `choose_standing_orders`。
6. **外交更新** `_run_diplomatic_update_phase`（277-286）：刷新行政/军事 → 关系更新 → 贡赋流（基于财政快照）→ **语言接触借用** → 派系学说 → 可见性；最后记录观察（文化根、回合指标、区域历史、`world.turn += 1`）。

**机制要点**：
- **文明生命周期**：7 阶段 `pioneers → conquests → commerce → affluence → intellect → decadence → decline`；每阶段有社会能量平衡 `SOCIAL_ENERGY_EQUILIBRIUM`（0.85 递减到 0.12）、阶段基础概率 `PHASE_BASE_CHANCE`（0.07…0.09）与最短持续回合 `PHASE_MIN_TURNS`（8/12/18/20…）等（`src/politics/civilization_cycle.py:17-90`）。**借鉴**：08/22 若要“文明兴衰阶段”而不引入复杂新状态，可把阶段作为**派生标签**（由人口/财富/科技/动荡等指标用阈值+最短持续回合计算），只在变迁时写一个 `era/civilization_cycle` 事件；不必照搬其全部常数。
- **行动效用**：`_evaluate_action_utilities`（`src/factions/action_selection.py:423-616`）对 attack/expand/explore/develop 四个目标轨计算效用：由各目标评分分量归一化 → 乘学说 `doctrine.war_posture / expansion_posture / insularity` → 加/扣国库门限、过度扩张惩罚（`ATTACK_OVEREXTENSION_MAX_PENALTY`）、外交关系修正、季节战役修正、派系身份偏置、精英集团偏置（`bloc_biases`）、派系特质（`military_expansion`、`militarist_isolationist`、`militarist_pioneers`）等；`_select_single_action`/`_select_dual_track_actions`（617/640）做单轨/双轨选择；`choose_standing_orders`（900）在年末设置常设命令。**借鉴**：08 的 AI/议案系统可引用“效用=目标分×学说姿态+资源门限+过度扩张惩罚+关系修正+集团偏置”的可审计结构；尤其“过度扩张惩罚”对封建/帝国稳定度很自然。
- **派系学说/身份/内部政治**：`FactionDoctrineState/Profile`、`FactionIdentity`、`FactionAgenda`、`EliteBloc`、`FactionSuccessionState`、`FactionReligionState`、`FactionIdeologyState`、`LanguageProfile`、`Ethnicity`、`Religion`（`src/core/models.py:87-235`）；意识形态 9 类（customary_pluralism、imperial_universalism、civic_republicanism、legalism、sacred_kingship、merchant_constitutionalism、reform_movement、anti_tax_provincialism、military_frontierism，`src/politics/ideology.py:29-40`）；精英集团 8 类（行会、商行、军事精英、贵族、祭司、地方总督、部落宗族、城市平民，`ideology.py:9-19`）；社会形态 `social_forms.py:1-60` 处理 band ↔ 部落 ↔ 定居的迁移与分裂（`NOMADIC_TRIBE_FRAGMENTATION_THRESHOLD=0.62` 等）。
- **继承与 Dynasty**：`resolve_dynastic_succession` 用成年年龄、未成年继承人摄政 `SUCCESSION_REGENCY_TURNS`、继承危机 `SUCCESSION_CRISIS_TURNS` / 国库扣减 / 动乱压力、宣称者压力与区域人口门槛等一组常量（`src/politics/succession.py:11-40+`）；`politics/dynasties.py` 定义王朝形式与命名。
- **经济**：`economy/` 拆为 demand/distribution/food/foreign_trade/manufacturing/markets/monetization/production/resources/stockpiles/taxation/trade_routes/treasury/turn；市场价格 `_estimate_resource_price(demand, access, disruption_risk)`（`src/economy/markets.py:32-60`）用“需求-可得性缺口→涨价、盈余→降价、贸易中断风险→涨价”的公式并把价格夹在 `[0.45/0.55, 2.4]`；税率/维护费由 `get_region_taxable_value`、行政自主度、动乱系数等决定（`economy/taxation.py:1-40`）。**借鉴**：08 §2B 的 Q12 价格反馈可以对照其“缺口/盈余 + 中断风险”结构；但它用浮点，我们只用其因子思想。
- **确定性评测**：`evaluation/determinism.py:1-60`——用**全新解释器**、固定 `PYTHONHASHSEED`（`DEFAULT_PYTHON_HASH_SEEDS=("11","22","33")`）运行声明的种子×配置，逐字节对比 `final_state.json`、`turn_digests.jsonl`（每回合摘要）、`results.txt`、`chronicle.txt`、叙事输入、HTML 等产物，并支持 `split_turn`（中途停后从快照续跑再比终态）。“不评质量分，只报所有不匹配”。**直接对应 14 章的确定性门禁**：本项目已有 L1 门禁与双实例哈希；可补“多进程隔离 + 每回合摘要 + 中途续跑等价”的测试族写法。
- **不变量/守恒**：`evaluation/invariants.py:35-120` 定义 `population-ledger`、`territory-partition`、`resource-endowment-integrity`、`local-food-ledger`、`faction-stockpile-ledger`、`trade-pairing` 等不变量，以**整数毫单位**把每回合开/闭快照对账，所有变动必须带声明原因（`audit.py` 的 `*_CAUSES`）。**直接对应 08 的 I2 库存=`custody` 汇总、I14 税收全走 custody/Treasury 可对账、以及 12/14 的守恒测试**：本项目应把“人口/粮食/商品/国库/领土归属”的回合开闭守恒写成可测试的不变量，且所有 delta 带原因码。
- **编年史与叙事**：`reporting/chronicle.py:24-120` 定义 `MAJOR_EVENT_TYPES`（约 23 类）、`EVENT_TYPE_BASE_WEIGHTS`（war_peace 6.0、unrest_secession 6.0、rebel_independence 5.5、succession_crisis 5.0、war_declared 4.5…develop 1.2）、`EVENT_PRIORITY` 与 `PHASE_LABELS=("Early","Mid","Late")`，用事件权重+阶段+重要性等级（LOW/MEDIUM/HIGH/VERY_HIGH）组装编年史与“centrepiece episodes”；`reporting/event_analysis.py:1-50` 还有 importance 权重表（ownership transfer 2.0、leader change 1.75、collapse 1.5、elimination 2.5、late decisive swing 1.25、phase early/mid/late 0.35/0.7/0.85）。**与 22 章对照**：22 章的 `ImportanceScore` 0–100 与 `StoryPattern→StoryThread→StoryCard` 比它更系统；可取的是“按阶段加权 + 同类事件去重惩罚 + 高光集（centerpiece）”。
- **叙事与事实对账**：`narrative/` 的 `story_seeds.py` 只从已记录事件中选“有据可查的种子”，提示词要求“把事件当证据，只补充不矛盾的小尺度连接组织；不要提国库总额/区域数/分数等游戏机制量”（`src/narrative/story_seeds.py:40-60`）；`evaluation/narrative_accounting.py` 记录每次生成尝试的 token 价格/用量/时延/输出哈希，无重试。AI 解释默认关闭（`CLASHVERGENCE_ENABLE_AI_INTERPRETATION` 默认 0，`interpretation.py:38-42`）。**直接支持 I-05/I-07/I-08 的“LLM 默认关、只读事件、可审计”**；与本项目 24 章 `effects_enabled=false`、`NarrativeLog` 不入 `world_hash` 一致。
- **可见性**：派系视图按可见性裁剪（`refresh_faction_visibility`/`refresh_all_faction_visibility`），观察者模式与派系受限玩家模式分离（ROADMAP 明言保持全知观察者与受限玩家两种模式），对应 I-05 只读导演与 11 章图层/迷雾（CE-32）。

**可借鉴**：守恒账本与不变量（CE-26）；进程隔离确定性评测与续跑（CE-27）；文明七阶段派生标签（CE-24）；效用+学说+集团偏置+过度扩张（CE-17/CE-24）；编年史权重/阶段/去重（并入 CE-08）；叙事只读事件+对账+默认关（CE-32）；可见性分离（CE-32）；语言接触借用与语言根（CE-29）；精英集团/意识形态/社会形态（CE-29）。
**不可借鉴**：Python 浮点与 `random` 全局/打乱回合序（`random.shuffle(turn_order)` 引入顺序随机性，本项目需固定顺序或可重放记录）；事件与区域历史以 JSON/dict 存（无定长段表）；58k 行体量与大量可选 AI 依赖；**未声明许可，任何代码/常量/文本都不得复制**。

**code anchors（clashvergence，仅作阅读索引）**

| 主题 | 锚点 |
|---|---|
| 回合相位编排 | `src/core/simulation.py:72-85,235-345` |
| 派系行动效用/选择/常设命令 | `src/factions/action_selection.py:423-616,617-660,900` |
| 文明生命周期七阶段 | `src/politics/civilization_cycle.py:17-90` |
| 继承/危机/摄政/宣称者 | `src/politics/succession.py:11-60+`；`politics/dynasties.py` |
| 意识形态 9 类/精英集团 8 类 | `src/politics/ideology.py:9-40`；`src/politics/internal_politics.py` |
| 社会形态（band↔定居↔游牧） | `src/society/social_forms.py:1-60+` |
| 市场定价/税收 | `src/economy/markets.py:32-60`；`economy/taxation.py:1-40` |
| 编年史权重/阶段/事件类型 | `src/reporting/chronicle.py:24-120`；`reporting/event_analysis.py:1-50` |
| 确定性评测（隔离进程/哈希种子/续跑） | `src/evaluation/determinism.py:1-60,39,52` |
| 守恒不变量 | `src/evaluation/invariants.py:35-120` |
| 叙事种子/会计/默认关 | `src/narrative/story_seeds.py:40-60`；`evaluation/narrative_accounting.py:1-60`；`narrative/interpretation.py:38-42` |
| 模型/事件/世界状态 | `src/core/models.py:87-235,679-750,807-830` |
| 回合/相位说明文档 | `docs/architecture/execution.md`；`docs/architecture/systems.md` |

---

## 6. 横向综合：机制矩阵与可采纳清单（CE-01…CE-36）

### 6.1 机制矩阵

记号：●＝有完整实现且可作直接先例；◐＝部分/简化实现；○＝无；★＝有专门测试或校验。列为 6 个克隆项目（T=thehumanbox、M=Minerva、W=world-engine、S=sugarscape、B=worldbranch、C=Clashvergence）。

| 机制 | T | M | W | S | B | C | 说明（本项目落点） |
|---|---|---|---|---|---|---|---|
| 周期错峰调度/多频相位 | ●★ | ◐（年步） | ●（季/年） | ○ | ◐（月） | ●★（相位/年） | 08 `FREQ_TABLE` / 13（CE-01） |
| 政体类型+法律/政策开关 | ●★ | ○ | ◐（治理轴+制度） | ○ | ◐（唐廷官职） | ◐（政体层级/形式） | 08 §5.3/§5.5（CE-02/03） |
| 政体选择/制度继承 | ●★ | ○ | ◐（制度漂移） | ○ | ○ | ◐（继承政治形态） | 08 §5.3（CE-03） |
| 战争理由（CasusBelli）评分 | ●★ | ◐（WarScheme） | ●（宣称/恩怨） | ○ | ◐（决策卡） | ●（关系/紧张） | 08 §7/§8.3（CE-04） |
| 战争结局矩阵/割让/吸收 | ●★ | ◐（胜者占领地） | ●（征服转移） | ◐（战斗夺资源） | ◐（战果→政权） | ◐（攻击/占领区域） | 08 §8.3/§8.4（CE-05） |
| 关系记忆衰减+意见 | ●★ | ◐（关系值） | ◐（关系/恩怨） | ○ | ◐（关系值） | ●（关系状态） | 08 §6 I6（CE-06） |
| 条约类型/到期/态度 | ●★ | ◐（联盟） | ●（联盟/贡赋） | ○ | ◐（藩镇关系） | ◐（联盟/朝贡） | 08 §6（CE-07） |
| 编年史分层/裁剪/权重 | ●★（展示环） | ◐（事件库） | ◐（事件列表） | ○ | ◐（事件链） | ●★（权重/阶段） | 22（CE-08/09） |
| 事实 vs 叙事分离 | ◐ | ○ | ◐（Event） | ○ | ●（改道/原因） | ●★（story seeds/对账） | 22/I-05（CE-32） |
| 历史记录/神话动作 | ●（约90动作） | ○ | ○ | ○ | ○ | ◐（叙事） | 22/24/I-05 D-lite（CE-10） |
| 不平等→动乱→起义 | ●（基尼/请愿/起义） | ◐（领地叛乱） | ◐（精英压力/叛乱） | ◐（财富分布） | ◐（民变） | ●（动乱/叛乱） | 08 §5.5（CE-11） |
| 税收/国库/财政周期 | ●★（汇总取整/两段） | ◐（领地税） | ●（税×效率×制度） | ◐（再分配） | ●（财政/合法性） | ●★（守恒账本） | 08 §2D T3（CE-12） |
| 市场/价格反馈 | ●（±1 档） | ○ | ●（引力贸易） | ●（MRS 交易） | ●（粮价弹性） | ●（缺口定价） | 08 §2B T1（CE-13） |
| 迁徙/饥荒判据 | ● | ◐（领地） | ●（推拉） | ●（迁移） | ◐（流民） | ●（迁移/难民） | 08 §1.3（CE-14） |
| 王朝/统治者/声索/联姻 | ●★（哈希骰） | ●（继承/家族） | ◐ | ○ | ●（人物/忠诚） | ●（继承危机） | 08 §5.3/§5.6（CE-15） |
| 科技 DAG/时代/分支 | ●★（表序=骰序） | ○ | ●（能力图） | ○ | ○ | ●（科技扩散） | 08 §3（CE-16） |
| 科技失传/实践者阈值 | ○ | ○ | ●（min_practitioners/health） | ○ | ○ | ◐ | 08 §3（CE-21） |
| 精英过度生产 | ○ | ○ | ●（Turchin） | ◐ | ○ | ◐ | 08 §5.5/22（CE-20） |
| 文化向量/有界信任/文化标签 | ◐（习俗/词汇） | ○ | ●（Deffuant v2） | ●（标签位串） | ○ | ◐（语言根/族群） | 08 §4.1（CE-22/CE-30） |
| 宗教实体/分裂/合法性 | ●（创立/分裂） | ○ | ◐ | ○ | ○ | ●（宗教合法性） | 08 §4.2（CE-29） |
| 效用/倾向 AI + 加权选择 | ◐（Q 学习） | ●★（Proclivity/top3） | ◐（政策/派系） | ◐（效用格） | ○ | ●★（效用/学说） | 08 议案/AI（CE-17） |
| 权谋/密谋状态机 | ○ | ●★（联盟/战争/政变） | ○ | ○ | ◐（决策） | ◐（叛军） | 08 §5.7（CE-18） |
| 文明生命周期阶段 | ◐（45 时代） | ○ | ◐（sec 周期） | ○ | ◐（结局评级） | ●★（七阶段） | 08/22（CE-24） |
| 合法性/凝聚力/制度三库存 | ○ | ○ | ●★ | ○ | ◐（威望） | ◐（合法性） | 08 §5.5（CE-20） |
| 忠诚（功高震主） | ◐（领袖影响） | ◐（意见） | ◐ | ○ | ●★ | ◐（动乱） | 08 §5.4（CE-23） |
| 分支/快照/因果链 | ○ | ○ | ◐（snapshot） | ○ | ●★ | ◐（续跑） | 22/I-06（CE-28/36） |
| 确定性 RNG 纪律/派生流 | ●★ | ○ | ◐（seed+tick） | ○ | ●★（seed:tick:step） | ●★（hash seed） | 12/14（CE-25） |
| 守恒账本/不变量测试 | ◐（test） | ○ | ◐（test） | ◐ | ◐ | ●★ | 08/12/14（CE-26） |
| 进程隔离确定性评测 | ○ | ○ | ○ | ○ | ○ | ●★ | 14/16（CE-27） |
| 校准常数集中+置信度 | ◐（常量） | ○ | ●★（CAL1–3/置信度） | ◐（config） | ◐（常量） | ◐（config） | evidence-ledger（CE-31） |
| 史实条件句/改道/世界包 | ○ | ○ | ○ | ○ | ●★（4 JSON 包） | ○ | 22/I-07（CE-28） |
| 可见性/观察者分层 | ◐（LOD/观察） | ◐（viz） | ○ | ○ | ○ | ●★（faction visibility） | 11/I-05（CE-32） |
| 实验即配置（JSON 预设） | ○ | ◐（samples） | ●（scenario） | ●★（29 例） | ◐（seed 客户端） | ●（eval cases） | 14/16（CE-30） |

### 6.2 可采纳机制（CE-01…CE-36）

优先级：**P0**＝可写入 08/22/12/14 的不变量或数据模型级建议，成本低、与现有契约兼容；**P1**＝建议纳入 R2 或 M12+ 扩展；**P2**＝可选/先原型验证/仅登记设想。每条给出源锚点、落点、验收提示。

| 编号 | 机制 | 来源锚点 | 落点 | 优先级 | 采纳要点（与本项目口径对齐） |
|---|---|---|---|---|---|
| CE-01 | **周期错峰调度 + 区间折叠计数** | T `crates/sim-core/src/sim/civ/civ_tick/mod.rs:59-160`、`beat.rs:26-45`；C `simulation.py:307-345`；B `simulation.py:33-38` | 08 §ScheduledEvent、13、22 | P0 | 保持 08 `FREQ_TABLE` 单源；借鉴 `beats(tick,period,phase)` 在行区间内返回触发次数的实现，用于 catch-up/40 tick 折叠时“不漏不重”；禁止把大步幅折叠与精确回放混为同一档（T 的 5000× 偏差表已证明代价） |
| CE-02 | **政体类型机 + 法律/政策即规则** | T `crates/sim-core/src/sim/civ/society/government.rs:5-235` | 08 §5.3、§5.5、`realm.ron`/政策表 | P1 | 政体类型带 `era_unlock/leader_count/default_tax_rate`；法律为枚举+颁布 tick，查询函数 `has_law()` 作为经济/教育/军事/税收的唯一规则源；`effective_tax_rate` 仅在税法已立时生效并 clamp 上界 |
| CE-03 | **政体选择查表 + 制度继承** | T `government.rs:181-220` | 08 §5.3、26 测试 | P1 | `pick_kind_for(era,pop,literacy)` 可用 4 条阈值链作 M12 最小版（做成 RON 阈值表而非硬编码）；政体转换保留法律/国库/税制，仅清理不存在的职位——写成不变量与测试 |
| CE-04 | **战争理由评分表 → 议案证据** | T `wars.rs:30-66,160-193` | 08 §7 议案 I5、§8.3、22 `cause_event_id` | P0 | 每条 CasusBelli 必须从可查询状态算出分值并选出最高分（带阈值），输出 `reason` 与“证据字段快照”；可直接映射 08 I5“议案每条起因指向真实 EventId”；7 类可裁剪首版（Land/Revenge/Claim/Faith/Independence） |
| CE-05 | **战争终局矩阵（理由×胜方→结局）+ 割让/吸收阈值** | T `wars.rs:683-780` | 08 §8.3/§8.4 | P1 | `outcome = f(reason, attacker_won, 兵力比)`；BorderChange→边界格/城镇割让；Absorption→残部≤阈值且无城镇则整族吸收；Tribute→附庸+朝贡条约；战争后写 `MemoryKind::LandTaken/Peace` 与和约到期时间 |
| CE-06 | **关系记忆衰减表 + 意见=存量+情绪** | T `society/relations.rs:8-75`、`wars.rs:156-158` | 08 §6 I6 | P0 | 每类记忆独立 `daily_keep` 与 `limit`（边界摩擦快衰减、背叛/失地近永久）；`opinion(a,b,mood)=clamp(standing(a,b)+MOOD_SHARE*mood,-1,1)`；所有变动记 `OpinionDelta{reason,evidence}`，可校验 `opinions == 初值+Σlog` |
| CE-07 | **条约类型/到期/态度加成** | T `warfare/treaties.rs:14-48` | 08 §6 | P1 | Alliance/Defensive/Trade/NonAggression/Vassalage 带固定态度加成（+0.4…−0.10）与 `signed_tick/expires_tick`；到期自动失效，需续签；条约集合入档并参与 `world_hash` |
| CE-08 | **展示型编年史缓冲 vs 权威账本** | T `crates/sim-core/src/sim/simulation/tribe_chronicle.rs:1-140`；C `reporting/chronicle.py:24-120` | 22 §3、§5、I-05 | P0 | 保留 22 章“`EventLog`/`Chronicle` 权威、append-only、入 hash”不变；另设只读展示缓冲（容量按族/按世界，如 40 条/族、64 族，最旧淘汰），**绝不让展示缓冲入档/入 hash**；22 的 Minor 裁剪可借用其环形容量与淘汰策略 |
| CE-09 | **事件日志 news/chatter 分区驱逐** | T `world_events/log.rs:1-50` | 22 事件裁剪、11 UI 推送 | P1 | 给 `EventKind` 标 `is_news` 位（22 章可由 importance 阈值/永久类型派生），日志满时先删最早半区的 chatter，再删最旧；与 22 的“裁剪只删 Minor，Permanent/Important 永不丢”一致 |
| CE-10 | **历史记录 / 神话化动作**（记录、佐证、抄写、伪造、夸大） | T `crates/sim-core/src/sim/actions/historical_record/`（约 40 文件）、`crates/sim-core/src/sim/actions/mythmaking/`（约 50 文件） | 22 叙事层、24 可选 LLM、I-05 D-lite | P2 | 把“记史/创世神话/传说/预言/夸大”做成**只写叙事层**的动作/模板（不动事实层、不入 `world_hash`），对应 I-05 D-lite“圣典化/纪念日/口传失真”；先原型验证，不新增主线 SystemId |
| CE-11 | **基尼→请愿→起义三级阈值 + 财政化解** | T `society/unrest.rs:1-75`、`inequality.rs:12` | 08 §5.5 稳定度、22 | P1 | 在稳定度之外增加派生量 `gini` 与“贫困人口占比”（由现有财富分布派生，不新增热层字段）；阈值 0.5 先触发可财政化解的请愿事件（成本=贫困人数×k），1.0 触发起义并把最富者财富再分配；每次触发写事件 |
| CE-12 | **税收两段式：汇总取整 + pending→remit；公共支出按法律开关** | T `society/economy_tick.rs:98-200,337+`、`government.rs:225-235` | 08 §2D T3、I14、12 | P0 | 工资/产出先汇总为税基再按 Q12 税率一次性取整扣缴（禁止逐人取整造成“税率放大”）；`tax_receipts_pending` 与 `Treasury` 可逐笔对账；公共支出（教育/医疗/社保/军役）按法律开关扣国库；全部经 `custody::transfer`/Treasury 账本 |
| CE-13 | **现货市场 ±1 档报价 + 市场半径** | T `economy_tick.rs:712-749` | 08 §2B T1 | P0/P1 | T1 的 Q12 供需反馈价已更完整；借鉴“每步价格变动限幅（±1 档）与市场可达半径（同族/跨族不同）”防止价格瞬跳与全图套利；作为 T1 回归夹具的对照边界（market_price 的 2× 阈值） |
| CE-14 | **迁徙原因枚举 + 饥荒判据** | T `society/migration.rs:45-105` | 08 §1.3 五类迁徙 | P1 | 08 已有五类迁徙；补“饥荒判据 = 人数≥阈值 ∧ 饥饿占比≥S ∧ 人均粮<F”作为 Famine 类触发条件，并要求迁徙记 `from/to/cause/成员`（与 08 名册一致） |
| CE-15 | **王朝/统治者/声索/联姻 + 哈希掷骰** | T `society/rulers.rs:37-180` | 08 §5.3/§5.6 | P1 | 统治者特质由个体 traits 阈值派生（Warlike/Peaceful/Diplomat/Builder/Pious，最多 k 个）；`Reign` 历史链、`Claim{holder,on,house,pressed}`、`RoyalMarriage{a,b,tick}`；局部随机用 `hash(seed,tick,a,b)%100` 与主 PRNG 流解耦，但必须可重放且入档 |
| CE-16 | **科技节点 + 时代阶梯 + 分支触发（表序=掷骰序）** | T `tech/tech_tree/mod.rs:1-45`、`progress/eras/mod.rs:53-60+`、`branches/mod.rs:6-25` | 08 §3、12/14 | P0 | 科技 `TechNode{era, prerequisites, unlocks, discovery_rate}`；表按时代拼接、**声明顺序即 RNG 抽取顺序**并写入确定性契约；时代门槛 = 发现集合 + 人口阈值；分支触发类型（地理/灾难/战争/信仰/贸易/孤立）可作 08 时代/文明特性表的可选扩展 |
| CE-17 | **效用 AI 管线：门限→倾向/效用→top-k 加权** | M `actions/base_types.py:34-420`、`selection_strategies.py:13-80`；C `factions/action_selection.py:423-660` | 08 议案/AI、22 | P1 | 三层：硬门限（资源/前置/冷却）→ 软效用（意见/性格/学说/集团偏置/过度扩张惩罚/关系修正）→ 加权随机 top-3（使用本项目 PRNG 并记录抽取序号）；所有分量可输出 `ActionDiagnostics` 供 22 因果叙述 |
| CE-18 | **权谋 Scheme 状态机（联盟/战争/政变）** | M `systems.py:1057-1389`、`actions.py:555-644` | 08 §5.7 密谋、22 | P1 | 每个 Scheme 是实体：发起人/目标/参与者列表/阶段/进度/被发现概率；每周期检查成员有效性；被发现时发不可撤销事件（`CoupSchemeDiscoveredEvent`）并进入稳定度/战争后果；动作带成本/冷却/标签 |
| CE-19 | **家族/王朝声望 5 档阈值** | M `characters/family_ranking_system.py:15-38` | 08 §5.3 | P2 | 声望积分→5 档（0/20/40/60/80），档变才发事件；比连续 prestige 更省事件、更易测试；可与 08 现有王朝等级合并 |
| CE-20 | **合法性/凝聚力/制度三库存 + 叛乱/分离阈值 + 精英过度生产** | W `models/polity.py:32-150`、`simulation/polity.py:1-45,78,587`、`models/demographics.py:100-120` | 08 §5.5 稳定度目标、22 崩溃 | P1 | 08 稳定度可保持单标量输出，但其**目标函数**吸收：粮食压力、合法性反馈（低合法→税效/生产率下降、外迁↑）、精英过度生产（精英数/职位数>~1.5 计压力）、文化距离；阈值出口：低合法+大派系→叛乱/分离；不新增每格字段，仅政权层几个 i16/Q12 |
| CE-21 | **能力 DAG + 实践者阈值 + 能力流失** | W `capabilities.py:31-318`、`simulation/technology.py:1-50` | 08 §3 | P1 | 科技/能力不只“解锁”还可“失传”：维护需实践者数量与投入，长期不足则 health 衰减、低于阈值丢失并回退解锁；能让 08 的科技 DAG 出现“黑暗时代”涌现（`[推断]` 需原型测平衡） |
| CE-22 | **有界信任文化 + 危机收窄 + 制度反转 + 先知/新意识形态** | W `simulation/culture_v2.py:1-90,440` | 08 §4.1 文化、22 | P2 | 08 已有文化对象向量与双缓冲；可选把“传播阈值随危机收窄（极化）、低合法时制度吸引子反转、罕见先知/新意识形态事件”作为文化更新的可选机制；先原型验证其对 1024² 成本与稳定性的影响 |
| CE-23 | **“功高震主”忠诚模型** | B `engine/loyalty.py:1-90` | 08 §5.4 忠诚、22 | P1 | 忠诚 = f(自然漂移, 权力占比超过阈值 0.22 的压迫, 统治者威望, 人物野心)；0.45 警告、0.18 且野心>0.5 叛离；纯规则可计算、可写因果链（08 已有 OpinionDelta/忠诚，补一个“权力占比”输入即可） |
| CE-24 | **文明生命周期七阶段（派生标签）+ 学说/身份/精英集团效用** | C `politics/civilization_cycle.py:17-90`、`factions/action_selection.py:423-660`、`politics/ideology.py:9-40` | 08/22（可选）、I-05 | P2 | 阶段（pioneers→…→decline）作为**只读派生标签**（由人口/财富/科技/动荡指标+最短持续回合算出，变迁时写一个事件）；学说/身份/精英集团偏置仅作为 AI 效用修正项，不新增权威状态；先原型验证 |
| CE-25 | **确定性 RNG 纪律 + 按 tick 派生流 + 显式顺序** | T `docs/ARCHITECTURE.md`（可复现规则）；W `simulation/tick.py:46`；B `simulation.py:323,353`；C `evaluation/determinism.py` | 12 §2、14 | P0 | 本项目 12 已定 SplitMix64 无状态流；采纳其纪律清单：禁 HashMap 迭代序、固定浮点/整数累加顺序、无墙钟/线程/全局可变状态、增删一次随机抽取须重录金样；`(seed, tick, step)` 派生仅用于**非裁决**的局部抖动或调试类随机，裁决流仍用 12 章唯一流 |
| CE-26 | **逐回合守恒账本与不变量测试** | C `evaluation/invariants.py:35-120`、`audit.py`；T `economy_tick.rs:175-200` | 08 I2/I14、12、14 | P0 | 为人口（开+出生+迁入−死亡−迁出−伤亡=闭）、粮食/商品（开+产−耗−腐−溢出=闭）、国库/税（逐笔可对账）、领土划分（每区域恰属一主或 UNOWNED）、贸易配对（转出=转入）写不变量测试；内部用 Q12/毫单位整数，所有 delta 带原因码；作为 L1 确定性门禁之外的**守恒门禁** |
| CE-27 | **进程隔离确定性评测 + 每回合摘要 + 中途续跑等价** | C `evaluation/determinism.py:1-60`、`split_turn` | 14、16 V 组 | P1 | 在已有双实例哈希门禁之外，补：① 多进程、固定种子环境变量（本项目为跨机一致不必靠 PYTHONHASHSEED，但须禁迭代序随机）；② 每 50/400 tick 摘要文件可比对；③ 中途保存→读档续跑→终态与不中断运行一致（对应 12 存档段/`StateHash@50`） |
| CE-28 | **史实条件句/改道/世界包 + 分支 fork/因果链** | B `engine/history.py:41-80,84+`、`services.py:153-250,397-455,546-600`、README（4 JSON 世界包） | 22 Genesis/事件模板、I-05、I-06、I-07 | P1 | 22 的 Genesis/历史模板可表达为“条件（区域归属/人物存活/…）→ 到期触发/改道+原因”；fork 语义=复制当前状态+此前事件、之后隔离、保留父链与因果边；可作为 I-06 时间机器/分支原型与 I-07 世界模板（数据包）参考；**改道只写叙事/调试记录，不回写事实** |
| CE-29 | **文化/语言/宗教/意识形态分离建模 + 语言接触借用** | C `society/language.py:1-50`、`core/models.py:205-235`、`politics/ideology.py:9-40`；T `culture.rs` | 08 §4.2/§4.3 | P2 | 08 已有 `Culture/Faith/Language/Meaning×NameBase`；可借鉴“接触边上有概率借用词根（同化/语音漂移）”以及“意识形态/精英集团作为派系派生标签”；注意 08 已定不做逐格文化场、总量守恒 |
| CE-30 | **经典社会 ABM 规则清单：文化标签位串+汉明距离、MRS 交易、借贷/信用、遗产、疾病、战斗；实验即 JSON 配置** | S `agent.py:274,374,432,501,557,602,1004,1170`；`examples/*.json`（29 例） | 08/06（可选）、14/16 | P2 | 文化可用 8–16 位标签+汉明距离做“同类偏好/异类冲突/翻转”的低成本实验（先原型对比 08 的双缓冲向量）；MRS/借贷仅作非货币互换的玩具对照（08 不做一般均衡）；`examples/*.json` 的做法对应本项目场景夹具矩阵 |
| CE-31 | **校准常数集中化 + 置信度/来源注记 + 解释性 `Event` 输出** | W `calibration.py:1-25`；T `docs/ARCHITECTURE.md`；C `audit.py` 原因码 | 08 参数表、`evidence-ledger.md`、21 | P0 | 所有文明层数值参数集中 RON/表，附 `UNIT / SOURCE / CONFIDENCE(HIGH/MED/LOW) / [待验证]`；每个周期函数可返回“因子解释”（如 W 的 `compute_legitimacy_factors`）供 22/24 只读消费；不把外部项目常数直接当本项目常数 |
| CE-32 | **只读观察者 vs 派系受限可见性 + 叙事只读事件/对账/默认关** | C `gameplay/visibility.py`、`narrative/story_seeds.py:40-60`、`evaluation/narrative_accounting.py:1-60`、`narrative/interpretation.py:38-42`；T `world_events/log.rs` | 11、I-05 B-lite、22、24、I-07/I-08 | P1 | 明确两种视图：全知只读观察者（导演/编年史/调试）与受限玩家视图（按可见性裁剪）；叙事/LLM 只读 `HistoryEvent` id，提示词要求“可核对、不编造机制数字”，每次调用记录模型/提示哈希/引用 id/成本，默认关；与本项目 24 章 `effects_enabled=false`、Narrative 不入 `world_hash` 完全一致 |
| CE-33 | **事件带时间戳 + 可序列化快照/分支接口** | W `models/world.py:33-55,173`、`scenario.py:109,350,443` | 22、12、I-06 | P1 | `Event` 统一带 `year/season`（本项目为 tick/日期）并纳入统一账本；`WorldState.snapshot()`/导出场景可序列化，用于分支/对比/调试；本项目快照需与 `world_hash`/存档段口径对齐（派生恢复不算事实） |
| CE-34 | **精度档位 `PRECISION_PROFILE`（历史细节密度档）** | B `backend/app/engine/simulation.py:33-38` | 13、16 验收档、22 | P2 | 低档只生成高严重度事件、不生成局部事件、少掷灾害骰；本项目仅允许降“展示/局部事件生成密度”，**不得降事实账本**（22 事实层永不丢）；作为无头验收的“口径档”可选设计 |
| CE-35 | **因果事件 id 由引擎自分配 + 批量落盘** | B `backend/app/engine/simulation.py:137-160`、`services.py:397-455` | 22、12 | P1 | 事件 id 由确定性计数器/段表分配（不依赖数据库自增），使 `cause_event_ids` 可在同一批内前向/后向引用；批量写入只影响存储性能，不影响事实顺序；与本项目 22 `EventLog` 段表一致 |
| CE-36 | **决策卡 + 朝臣按“角色/才略/忠诚/野心”进言** | B `backend/app/engine/decisions.py:64,574`、`counsel.py`、README | I-05 B-lite、08 §7、22 | P1 | 世界在岔路口主动抛“抉择（选项+代价）”；朝臣立场是**规则推导**（角色+才略+忠诚+野心+选项后果），非自由文本；对本项目：导演只读消费，决策/议案结算仍走 08 的 `Motion` 与证据链，导演不得改事件 |


---

## 7. 对本项目 08 / 16 / 22 / 23 / I-05 / I-07 / I-08 的建议

> 以下均为 `[设计]` 级建议，不改变 R0 v0.3.1 四表与已冻结口径；凡涉及新字段/新 `SystemId`/新存档段的，一律注明“需走 `[CONTRACT-CHANGE]`”。每条给出对应 CE 编号与建议优先级（P0 可直接改 R2 文本/测试；P1 需排期/原型；P2 登记待验证）。

### 7.1 对 08《文明经济与政权》

**P0（R2 可直接吸收，均为“写法/不变量/测试”级，无新热层字段）**
1. **CE-04 战争理由作议案证据**：把 08 §7 的议案“起因指向真实 `EventId`”与 §8.3 的战争目标衔接为“CasusBelli 评分表”：每条理由（Land/Revenge/Claim/Faith/Independence 等首版子集）从可查询状态计算分值，写入 `Motion` 的证据字段；建议在 08 §7/§8.3 增一小表列出“理由→输入量→阈值→证据锚点”，并在 26 章加 `motion_casus_has_evidence` 测试。
2. **CE-12 税收两段式与汇总取整**：08 §2D T3 明确“工资/产出汇总为税基→按 Q12 税率一次取整→`tax_receipts_pending`→remit 入 `Treasury`→按法律开关支出”；把“逐人取整会放大税率”的反例写进 §2D 的陷阱说明；26 章补 `tax_pool_rounds_once` 与 `tax_flows_through_custody`（已有 I14，可合并）。
3. **CE-06 关系记忆衰减表**：08 §6 的 `OpinionDelta` 增补“记忆类型 `keep` 因子/上限”的 RON 表（边界摩擦快消退、背叛/失地近乎永久），并把 `opinion = standing + mood_share × mood` 的可解释公式写入 I6 说明；26 章已有 `opinion_is_explainable`，补一项“衰减后仍可解释”的边界夹具。
4. **CE-08 展示型编年史缓冲边界**：08 §9.3 的 `ChronicleEntry` 权威账本保持不变；补充一句“任何展示型/UI 缓冲（如每族 40 条）不入档、不入 `world_hash`、读档可清空重算”，并作为 22 §3 的接口约定。
5. **CE-26 守恒账本不变量**：把 I2（库存=custody 汇总）、I14（税走 custody/Treasury）扩展为按 40/400 tick 的开闭快照对账：人口、粮食/商品、国库、领土归属各一条不变量（整数 Q12/毫单位），所有 delta 带原因码；落 26 章 L1/L2 测试族。
6. **CE-31 参数治理**：08 的税率/价格/稳定度/继承阈值等文明层常数，统一给出“名称/单位/范围/来源/置信度”，放进 `08-…fusion-notes.md` 的参数表并同步 `evidence-ledger.md` 的格式；外部先例常量**只作参照**，不得直抄（尤其 Clashvergence 无许可）。
7. **CE-16 科技 DAG 的确定性表序**：08 §3 的 `tech.ron` 若按表序遍历做发现掷骰，应写明“声明顺序即 RNG 顺序，任何重排都是 value-breaking，需重录金样”（与 12 章一致）。

**P1（M12+ 或需原型/小增量）**
8. **CE-02/CE-03 政体类型机 + 法律开关 + 制度继承**：在 08 §5.3 现有“王朝/等级/政体”中，补 `GovernmentKind` 的 `era_unlock/leader_count/default_tax_rate` 字段表与 `LawKind`（税法/教育/医保/社保/军役/信仰等首版 8–10 种）开关；政体转换保留法律/国库/税制。**注意**：08 已定“省份/联盟/党派首版不做”，法律开关是“政策 bitmask”而非新实体，建议以位图存政权层（不新增热层每格字段），需在 R0 段 16A 字段表确认。
9. **CE-05 战争终局矩阵**：08 §8.3 可把“理由×胜方→结局（BorderChange/Tribute/Absorption/Peace/Independence）”列为和谈默认规则表，并把“割让格数/城镇数/残部吸收阈值/战后和约到期”写成 RON 参数；与现有战争分数/和谈条款兼容，不改 `ArmyId/BattleId`。
10. **CE-07 条约类型与到期**：08 §6 现有 `TreatyId`；补 `TreatyKind` 五类（Alliance/Defensive/Trade/NonAggression/Vassalage）的 `expires_tick` 与态度加成，到期失效需续签；条约入段 16A。
11. **CE-11 基尼→请愿→起义 + CE-20 精英过度生产/合法性反馈**：08 §5.5 稳定度的目标函数补“粮食压力、精英压力、文化距离、不平等（基尼）”四项派生输入；0.5/1.0 三级阈值可选其一（先“请愿→起义”两段）；**成本估计** `[估算]` 基尼/精英比可按 400/4000 tick 从 `Derived` 重算（O(N)），不新增每 tick 开销；需原型验证其对 08 现有稳定度惯性 0.8/0.2 的影响。
12. **CE-23 功高震主忠诚模型**：08 §5.4 忠诚增补“权力占比（将领掌兵/总兵力）超过阈值→忠诚加速下降；低于 0.45 警告、低于 0.18 且野心高→叛离”；用 `OpinionDelta`/事件链表达，可做 26 章 `loyal_command_defects` 夹具。
13. **CE-13 ±1 档价格限幅 + 市场半径**：08 §2B T1 的 Q12 价格反馈公式建议写明“每 40 tick 价格变动限幅”（防跳价）与“同聚落/跨聚落市场半径”（防全图瞬时套利）；与现有供需反馈兼容。
14. **CE-15 王朝统治者特质/声索/联姻**：08 §5.3/§5.6 的 `Dynasty`/继承法已存在；可补“统治者 5 种特质由个体 traits 阈值派生、`Claim` 声索、`RoyalMarriage` 外交联姻”三个轻量数据对象（入 16A）；声明（不是首版必须）。
15. **CE-21 科技流失（实践者阈值）**：可选：08 §3 的 DAG 节点增加“维护条件（实践者/知识载体数量）”，不足则衰减并失传；建议先在 `prototype` 验证是否会让玩家挫败或增加不必要状态；`[待验证]`。
16. **CE-17/CE-18 权谋 Scheme 与 AI 效用管线（若 M12+ 赋权给文明级 AI）**：08 现有“议案”机制已接近效用选择；若未来给政权加“领袖 AI”，采用“硬门限→软效用（关系/性格/学说/过度扩张/集团偏置）→top-k 加权”结构，并把权力斗争表达为 `Scheme`（联盟/战争/政变）状态机（CE-18）。

**不建议/明确排除**
- 不引入一般均衡、央行、汇率、借贷/信用体系（08 §0 非目标；sugarscape 的 MRS/借贷仅作 P2 玩具对照，CE-30）。
- 不把浮点 `f32/f64` 带入价格/稳定度/意见（先例多为浮点，本项目遵守 08 I13 与 12）。
- 不把 `thehumanbox` 的 45 时代/5000 动作规模直接复制（内容项目另定；08 只借结构）。
- 不新增“每格文化/宗教场”（CE-22/29 仅限政权/聚落层或原型）。

### 7.2 对 16《里程碑路线图》与 14《测试与验证策略》的建议

1. **CE-27 确定性测试族补强**（P1）：在 16 的 V 组（V0–V4）与 14 的测试矩阵里，加入 Clashvergence 式三项（思路重写、不复制代码）：① 双实例 + 每 50/400 tick 摘要对比；② 中途存档→读档续跑→终态与不中断一致的 `split_turn` 等价测试；③ 环境隔离（不同进程、不同 `hash` 种子/迭代序设置）下产物逐字节一致。可与现有 L1 门禁并行，不替代。
2. **CE-26 守恒门禁**（P0）：在 14 章新增 `CONSERVATION_*` 测试族（人口/粮食/商品/国库/领土/贸易配对），用整数毫单位对账；把“所有 delta 带原因码”写入 08/07 的 trace 字段规范。
3. **CE-01 周期折叠的验收夹具**（P0）：为 08 的 40/100/120/400/4000 tick 周期与 `CatchUpBatcher` 写“区间折叠计数 == 逐 tick 触发总和”的测试（对照 `beats()` 思路）；同时写一条“大步幅 ≠ 精确逐步”的**已知偏差**登记，防止把 LOD 快进当精确回放。
4. **长程历史回归场景**（P1）：仿 `world-engine` 的 200 年/12 区域与 `thehumanbox` 的 headless sweep，设计 16 的 V 组“历史合理性烟雾”：200 年模拟中必须出现至少 N 次战争/叛乱/政体变化/灭国，且无“永久和平/永不改朝/人口爆炸/经济归零”的退化；指标只作回归基线，不作硬验收（`[设计]`）。
5. **实验即配置**（P2）：借 sugarscape `examples/*.json` 与 Clashvergence `DeterminismCase` 的做法，14/26 的场景夹具统一用 JSON/RON 配置 + 命令行覆盖，不写专门测试代码。

### 7.3 对 22《宏观历史与涌现叙事》

1. **CE-08 双轨与 22 §3 对齐**（P0）：在 22 的 `EventLog`/`Chronicle` 之外，明确“展示型缓冲（例如每族 40 条/最多 64 族，或每世界 600 条新闻流）是纯派生、不入档、不入 `world_hash`、读档后可由权威账本重建”；引用 `thehumanbox` 的 `TribeChronicle` 与 `world_events/log.rs` 作为先例。
2. **CE-09 news/chatter 驱逐策略**（P1）：22 的低重要度/非永久事件裁剪可引用“先清最早半区 chatter，再删最旧”的简单策略作为 `compact_chronicle` 的一种实现；但必须保持 22 现有规则“裁剪只删 Minor，Permanent/Important 永不丢”，且不改变 22 已有的 `importance` 0–100 与 `ImportanceScore`。
3. **编年史权重与阶段加权**（P1）：借 Clashvergence 的 `EVENT_TYPE_BASE_WEIGHTS` 思路（war_peace 6.0、unrest_secession 6.0、rebel_independence 5.5、succession_crisis 5.0、war_declared 4.5…develop 1.2）与阶段权重（Early/Mid/Late 0.35/0.7/0.85）、“重复事件惩罚/已决定惩罚”，作为 22 §5 `ImportanceScore` 的**参考权重档**（只作先例，最终 ± 分值由 22 定）；再加“高光集（centerpiece episodes）”输出给 11/24。
4. **CE-28 史实条件句与因果链**（P1）：22 §2 的因果链字段已有 `cause_event_id/cause_ids/parent_id`；可把 worldbranch 的“史实条件句（条件成立→按史触发；不成立→改道+原因）”用于 22 §7 Genesis：生成期历史/事件模板以“前提条件 + 到期 + 后果 + 改道说明”四项定义；`diverged` 只写调试/叙事记录，绝不回写事实账本；`compare_branches` 思路可用于 I-06 时间轴对比（派生视图）。
5. **CE-32 叙事只读事件与对账**（P1）：22 的叙事层（24 章 `NarrativeLog`）与 I-05 导演都必须**只读** `HistoryEvent` id；每条叙事记录 `cited_fact_ids ⊆ 输入事实 id`（22 已有）；参考 Clashvergence `story_seeds` 的提示词约束（“事件是证据；只补充不矛盾的小尺度连接；不得提机制分数/国库总额”）与 `narrative_accounting`（记录模型/提示哈希/用量/时延/输出哈希，无自动重试、失败可计费记录）；把“每次调用成本与哈希入 `NarrativeLog`”作为 24 的可选字段建议。
6. **CE-10 神话/口传失真原型**（P2）：I-05 D-lite 的“圣典化/纪念日/口传失真”可借 thehumanbox 的 `historical_record`/`mythmaking` 动作目录做原型（如「记录→抄写→翻译→夸大→神话」链）；但本项目必须把失真限制在叙事层/信念层，不改变事实层 `HistoryEvent` 与 `world_hash`；建议先写原型与 10 年回归，不进 R0。
7. **CE-20/CE-24 兴衰与崩溃事件**：22 §7 的“时代/纪元事件接口”可把 thehumanbox 的 `Milestone`（首火/首书写/首宗教/首战争/首条约…）、world-engine 的叛乱/分离/解体、Clashvergence 的七阶段变迁作为“世界级里程碑/文明阶段事件”的内容模板（`CONTENT_WORLD_LORE` 已收编年史模板，这里只补事件类型与权重）。

### 7.4 对 23《多人联机与 Mod 架构》

1. **规则包的数据边界**（P1）：6 个克隆里没有一个有完整联机/Mod 架构；唯一可借鉴的是 Unciv 的“规则 JSON 化 + Mod 目录覆盖”思路（`web_refs/ext-civ/pages/unciv_readme.md`，`[网页]`）与 worldbranch 的“世界包 = 4 个 JSON”（README）。对本项目：`realm.ron`/`tech.ron`/`tax.ron`/`faith.ron` 等新增数据表必须走 23 现有 overlay/`ModPin`/`content_hash` 机制，**不另造第二套 Mod**；本报告所有 CE 涉及的新表都只是内容数据，不进代码。
2. **确定性/回放与联机**（P1）：Clashvergence 的确定性评测思路（每回合摘要、split/续跑）与 23 的 lockstep/回放校验方向一致；多人下文明层事件（战争/条约/继承）必须走命令日志与固定顺序，不能使用“打乱回合顺序”（Clashvergence `random.shuffle(turn_order)` 是反例：它靠固定 seed 才可复现，但联机回放需显式记录顺序）。
3. **不采纳**：LLM 生成规则/事件判定（违反 23:449 数据 Mod 不含代码与 24 章 `effects_enabled=false`）；`world_hash` 写入叙事文本（违反 22/24）；服务器权威依赖外部数据库状态（worldbranch/Clashvergence 的 DB 仅作分析/存档导出，不作权威）。

### 7.5 对 I-05 活世界导演（D-lite）与 I-07 / I-08 的建议

**I-05（D-lite：只读导演 + 文化内生神话/信仰最小版）**
- **B-lite 只读导演**（P1）：借 worldbranch 的“决策卡 + 朝臣进言”（CE-36）与 Clashvergence 的“编年史高光集/阶段权重”（CE-08）：导演只读 `HistoryEvent`/`Chronicle`/`ImportanceScore`/`StoryCard`，输出“值得看的时刻/镜头建议/前瞻提示”，不写世界、不新增 `SystemId`、不入 `world_hash`；事件选择可用 22 的 `importance` + 阶段/稀缺性权重。
- **D-lite 神话/信仰**（P1–P2）：thehumanbox 的 `historical_record`/`mythmaking` 是“记录→传述→神话化”的现成动作清单（CE-10）；Clashvergence 的 `story_seeds` + `narrative_accounting` 给出“只读事实、引用 id、记录成本”的边界（CE-32）。建议 D-lite 原型包含：圣典化（关键事件→信仰教义模板）、纪念日/节日（由事件生成）、口传失真（叙事层“记错”而非事实层错误）、RUMOR 传播（稀疏、可存档段/R0 变更流程，如原裁决）。保留 I-05 裁决中的反对意见：避免过度脚本化/导演化。
- **可见性**（P2）：Clashvergence 把“全知观察者”与“派系受限可见”分开（CE-32）；导演用全知只读视图，玩家用 11 章图层/可见性视图，避免“导演泄露天机”。

**I-07 世界种子 DSL**
- worldbranch 的“通用引擎 + 世界包（4 JSON）+ 世界数据出处工具”可作 I-07 P1 世界模板/规则包的形态参考（CE-28）；其“史实条件句”可作“生成期历史/剧本模板”的数据形态；但 worldbranch 把数学硬编码在代码里、模板与引擎未解耦到 RON，本项目应以 03/22/23 的数据表为准，不照搬其文件格式。
- 世界包/种子卡的“来源与出处”思想（`data_provenance` 逐项说明）可写入 I-07 的种子卡/内容包元数据（来源、许可、版本），与 23 `ModPin/content_hash` 对齐。

**I-08 演化实验室**
- 6 个克隆均非生态/演化模拟（本报告不重复 `ext-research-ecosystem` 工作）；仅 `sugarscape` 的“29 个实验 JSON 配置 + determinism 配置”可作 I-08 `LabScenario`/挑战配置的形态先例（CE-30）；世界演化的 slow layer（thehumanbox `world_events/evolution.rs` 每 300 tick、洪水/淤泥上限 `MAX_FLOOD_TILES=8000`）可作 `EVO`/慢层的节奏参考。

### 7.6 建议的最小改动清单（按优先级）

| 优先级 | 章节/文件 | 改动（一行式） | 对应 CE |
|---|---|---|---|
| P0 | 08 §7/§8.3 | 增“CasusBelli 理由→输入量→阈值→证据锚点”小表，议案起因挂证据 | CE-04 |
| P0 | 08 §2D | 明确“税基先汇总、Q12 一次取整、pending→Treasury、按法律开关支出”与“逐人取整放大税率”反例 | CE-12 |
| P0 | 08 §6 | 记忆类型 `keep/limit` 衰减表 + `opinion=standing+mood_share×mood` 可解释公式 | CE-06 |
| P0 | 08 §9.3 / 22 §3 | 声明展示型编年史缓冲纯派生、不入档、不入 `world_hash` | CE-08 |
| P0 | 14/26 | 新增守恒门禁测试族（人口/粮食/商品/国库/领土/贸易配对，整数毫单位，delta 带原因码） | CE-26 |
| P0 | 08 参数表 + evidence-ledger | 文明层常数集中表：单位/范围/来源/置信度；外部常量只作参照 | CE-31 |
| P0 | 08 §3 / 12 | 科技表“声明顺序=RNG 顺序”的确定性契约与重录金样规则 | CE-16 |
| P0 | 13/14/26 | 周期折叠计数测试（`beats` 等价）+“大步幅≠精确逐步”偏差登记 | CE-01 |
| P1 | 08 §5.3/§5.5 | 政体类型机+法律开关+制度继承；稳定度目标函数补精英压力/基尼/文化距离/粮食压力 | CE-02/03/11/20 |
| P1 | 08 §8.3/§8.4 | 战争终局矩阵（理由×胜方→结局）+割让/吸收阈值+和约到期 | CE-05 |
| P1 | 08 §6 | 条约五类+到期+态度加成 | CE-07 |
| P1 | 08 §5.4 | 功高震主忠诚模型（权力占比阈值/警告/叛离） | CE-23 |
| P1 | 08 §5.6/§5.7 | 统治者特质派生/声索/联姻；Scheme 状态机（联盟/战争/政变） | CE-15/CE-18 |
| P1 | 08 §2B | Q12 价格每 40 tick 限幅 + 同/跨聚落市场半径 | CE-13 |
| P1 | 08 §1.3 | 饥荒判据公式（人数/饥饿占比/人均粮阈值） | CE-14 |
| P1 | 14/16 | 进程隔离/中途续跑/每回合摘要确定性测试族 | CE-27 |
| P1 | 22 §2/§7 | 因果链与 Genesis 的“史实条件句→改道+原因”；分支对比只读派生 | CE-28 |
| P1 | 22 §5 / 24 | 编年史权重档/阶段权重/高光集；叙事只读事件 id、引用/成本/哈希入 NarrativeLog | CE-08/09/CE-32 |
| P1 | 23 | 新表全部走 overlay/ModPin；联机回放记录顺序，禁随机打乱 | CE-07/CE-25 |
| P1 | I-05 | B-lite 只读导演接 DecisionCard/StoryCard/高光集；可见性分层 | CE-36/CE-32 |
| P1 | 08 §3 | 能力 DAG 实践者阈值与科技失传（先原型） | CE-21 |
| P2 | 08 §4 / I-05 | 文化有界信任 v2/危机收窄/先知、文化位串标签、语言接触借用、精英集团/意识形态 | CE-22/29/30 |
| P2 | I-05 | 神话/记录动作链原型（叙事层失真、不入 hash） | CE-10 |
| P2 | 08 | 文明生命周期七阶段派生标签（不新增权威状态） | CE-24 |
| P2 | 08 | 家族声望 5 档阈值；借贷/信用只作玩具对照 | CE-19/30 |

---

## 8. 开放问题（Q-CE）

- **Q-CE-01（法律/政策模型）**：08 首版只做“政体+稳定度”是否足够，还是需要 thehumanbox 式 `LawKind` 位图（税法先立、教育/医保/社保/军役开关）作为政权层可选字段？若做，需要 R0 段 16A 定义位图与生效时点；建议先确认“税法开关是否作为 T3 税率生效的前置”（`[设计]` 倾向：税法开关 P1 可选，不阻塞 T3）。
- **Q-CE-02（CasusBelli 首版子集）**：08 §7/§8.3 的首版理由集合取哪些（Land/Revenge/Claim/Faith/Independence/Tribute 五选？），每条理由的最小输入字段与阈值由谁 owner（08 §7 还是 §8.3）？是否要复刻 thehumanbox 的“理由短语”用于 22 编年史模板？
- **Q-CE-03（稳定度模型：单标量 vs 三库存）**：08 §5.5 保持“稳定度标量 + 惯性 0.8/0.2 + 软饱和”为主输出，还是引入 world-engine 的合法性/凝聚力/制度三库存（以及 asabiyyah 半衰期）？两套模型的事件判定（叛乱/分离/崩溃）阈值如何兼容？`[待验证]` 需原型对比 200 年模拟的政体更替频率。
- **Q-CE-04（精英过度生产与基尼的计算频率/成本）**：若在 1024² 上由 `Derived` 名册按 400/4000 tick 计算基尼与精英比，是否符合 13 的预算单源？还是只在聚落/政权层用摘要统计（避免 O(N) 全名册扫描）？`[待验证]`
- **Q-CE-05（战争：抽象终局 vs 逐场战斗）**：08 §8.2 已有最小版“抽象接触战→终版走 06 伤害入口”；thehumanbox 的“战争理由×胜方→结局矩阵+割让/吸收”能否作为 M12 最小版的终局规则直接采用，而不引入其“6–10 人前线战斗+盟友自动入战”的复杂度？
- **Q-CE-06（编年史权威与展示缓冲的入档边界）**：22 §3 的 `ChronicleEntry` 权威入档已定；展示型缓冲是否允许“按需重建”（从权威账本+事件流重算，不落盘）？重建的时间/哈希成本是否需要测试（`[待验证]`）？
- **Q-CE-07（叙事失真/神话的落层）**：I-05 D-lite 的“口传失真、圣典化、纪念日”是否全部作为叙事层模板/派生（不写世界状态），还是允许写入 `Faith` 的教义/节日字段（入 `world_hash`）？两种口径对 21 `FaithState` 与 22 事件模板的 owner 划分有何影响？
- **Q-CE-08（史实条件句/世界包的定位）**：worldbranch 的“条件句+改道+分支 fork”是作为 22 §7 Genesis 的事件模板 DSL（只用于生成期历史/剧本），还是作为 I-07 P1 世界包的数据形态？是否需要“改道原因”进入 `HistoryEvent` 的 `cause_ids`，还是仅进叙事层？
- **Q-CE-09（文化模型：对象向量 vs 位串标签 vs 有界信任）**：08 §4.1 已定文化对象向量+双缓冲；是否需要 P2 评估 sugarscape 式位串标签（省内存、可做汉明距离）或 world-engine 式危机收窄/先知事件来增加可观赏性？不应破坏“文化合并带人口权重、总权重守恒（I11）”。
- **Q-CE-10（Clashvergence 无许可的风险边界）**：本报告只记录了其不变量名称与设计思想；若后续有人建议“把它当参考代码”，必须先确认法律风险——建议在任何文档中标注“仅思想，不复制代码/常量/文本”。
- **Q-CE-11（可观赏的周期与崩溃）**：world-engine 的合法性/凝聚力循环与 Clashvergence 的七阶段，能否在 1024² 世界、数万条规则下形成“可观赏的兴衰周期”，而不需要很多脚本事件？需要原型与长程回归（V 组）。
- **Q-CE-12（联机/回放的顺序）**：是否禁止像 Clashvergence 那样打乱派系回合顺序，改为固定 `OrderKey` 或显式记录顺序？这与 12 章 `OrderKey` 与 23 章 lockstep 的关系需主进程确认。

---

## 9. 局限、未运行声明与复核提示

- **未运行任何被调研项目**：无法验证其实际运行时间、内存、存档兼容性；所有性能/规模均来自 README、文档或代码结构推断，已标 `[网页]`/`[推断]`；如需可复现实验，建议后续在 `prototype/` 另立最小对照（例如用本项目 Rust/整数口径复刻 CE-01/CE-12/CE-26 三个夹具），不要直接运行克隆仓库（GPL/无许可/依赖 Python 3.12/numpy/Flask/PostgreSQL 等）。
- **克隆局限**：`thehumanbox` 为满足 ≤30 MB 预算移除 `.git` 与 docs 美术资源（不影响源码锚点，但 `docs/ARCHITECTURE.md` 等 Markdown 保留）；`world-engine` 含多份 zip 快照（`world_engine_v0.1…v0.6.zip`）导致目录 13 MB，核心 `world_engine/` 代码未删；`clashvergence` 无许可文件仅阅读；`minerva` 已归档（2026-04）；`sugarscape` 为学术复刻而非工业级；`worldbranch` 是单世界切片（安史之乱）但引擎抽为 worldbranch-core。
- **证据口径**：源码行号以 2026-12-18 克隆快照为准（commit 见 §0.2）；若后续有人 `git pull`/重克隆，行号可能漂移，请按函数名/常量名复核（本报告已尽量同时给函数名与行号）。
- **与已有 ext 调研的关系**：不重复 `ext-research-worldsim-projects.md`（Sandboxels/OpenFront/DF/Songs of Syx 的宏观历史与确定性已覆盖）与 `ext-research-ecosystem`/I-08（生态演化）；本报告的新增主要是 thehumanbox（Rust 文明沙盒）、world-engine（学术宏观历史）、Minerva（王朝权谋）、worldbranch（史实条件句/分支）、Clashvergence（守恒/确定性评测）、sugarscape（经典社会 ABM 规则）。
- **与 R0/蓝图的冲突提示**：本报告所有 CE 均为扩展建议；凡涉及 `SystemId`/新存档段/新 crate/新热层字段的，必须走 R0 `[CONTRACT-CHANGE]`，不得直接改已冻结的四表；CE-20/CE-22/CE-24 等“派生量/可选模型”建议先以文档注释/原型验证，不改 08 的不变量与 22 的事实层边界。
- **复核清单**：① 用 `grep -n` 抽查本报告全部 `文件:行号` 锚点（抽样 20 条）；② 确认 `repos/ext-civ/thehumanbox` 无 `.git` 属有意裁剪并在 SOURCES.md 记录 commit；③ 确认 `repos/ext-civ/clashvergence` 未被写入任何代码/常量到本项目；④ 确认 6 个克隆仅只读、未运行构建/测试（本报告未执行 `cargo`/`python`/`npm` 于克隆目录）。
