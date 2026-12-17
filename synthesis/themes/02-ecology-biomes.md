# 专题 02：生态、生物群系与生态演替

> 专题定位：把「气候与地形 → 群系 → 植被功能型/演替 → 物种分布与承载力 → 捕食/火/疫病/蝗灾 → 文明反馈」做成可在 WorldBox-like 上帝沙盒中长期稳定运行、可存档、可回放的生态层 | 核心相关项目：04-songs-of-foss、26-worldengine、01-ashfolk、23-thrive、16-veloren、02-gaia-maker、05-stella-dei、25-fantasy-map-generator、03-worlds、10-project-porcupine、07-keeperrl、24-alien、21-sandspiel、06-rim-rs、09-goblin-camp、13-widelands、32-worldbox-mcp、37-procgen-links、w01-gleba-itch | 置信度：高（群系分类、植被功能型、火/演替、承载力有源码级证据；物种代际演化与疾病/蝗灾为低置信或空白，已逐项标注）

## 一句话结论

生态层应采用**「生成期数据表群系 + 运行期功能型植被与顶极演替 + NPP/能量口径承载力 + 稀疏事件（火/疫病/蝗灾）+ 确定性哈希随机 + 多速率活跃块 LOD」**的组合，默认不跑 Auto-Evo 级代际演化；一切「顶极/承载量/事件概率」可推导、可校验、可入档。

## 执行摘要（≤600 字）

19 个项目的共同结论是：**群系是分类，演替是慢过程，承载力是账本，事件是稀疏异常**，四者绝不能混成「每 tick 全图重算」。群系分类统一走数据表（04 有序谓词表、26 Holdridge 7×8、25 温度×降水 5×26 矩阵、02 优先级迟滞、03 软混合），并显式规定唯一胜出、优先级、兜底与可达性测试（04 的 bog/marsh/swamp 因 `has_marsh` 恒 false 永不可达，且「先匹配者胜出」是误读——代码无 break、后匹配覆盖前者，已核验）。植被用四类功能型乘子（灌木/草/针叶/阔叶，基准 30000/40000/30000/50000，60000 软上限归一）在生成期算理想值，运行期只做月度/季度线性弛豫（04 的 0.005/月，e 折约 16.7 年）；扰动后演替用「哈希顶极 + 恢复预算 + 种子库」（01）或显式恢复状态机（草案 04）。承载力用 NPP/能量口径（04 的 `foragers_limit`、02 的生物量×温氧梯形、23 的 energy/individualCost），而不是拍脑袋常数。捕食/疾病/蝗灾证据稀疏但方向一致：02 的瘟疫是聚落级 lethality 状态机、24 用 10×10 食物链颜色矩阵、01/06 有群猎与捕食规则，**「蝗灾」全库零实现**。更新频率必须分层：每 tick 只算活跃火/热；每 10 tick 才动植被/水（活跃/半活跃块）；月/季/年做弛豫、恢复与账本；代际演化只在后台预算批跑。最大分歧是「Auto-Evo 代际适应度（23） vs 开放式能量竞争（24） vs 静态功能型（04/01/02）」——裁决为默认第三方，演化作为可选中期层且显式种子。对自研的首要行动：在 04 章草案上补「群系优先级/兜底、顶极演替、NPP→人口上限接口、疾病/蝗灾事件、多速率与确定性随机」五项，并把每格预算改为专题 01 已裁决的 16 B TerrainBase + 懒分配 EcoDynamic。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 04-songs-of-foss | 4 类植被功能型乘子、42 群系有序表、NPP/饮食广度→`foragers_limit`、月度 0.005 弛豫、经度错峰月结 | 强 | `04-songs-of-foss:sote/game/ecology/plant-simulation.lua:38-86`、`:438-500`；`sote/game/ecology/recalculate-biomes.lua:18-109`；`sote/game/economy/diet-breadth-model.lua:79-148`；`sote/game/entities/world.lua:412-415` | 生成期一次算理想植被，运行期仅定居省月度弛豫；群系「后匹配覆盖前者」；NPP 直接接省承载力与出生门槛 |
| 26-worldengine | 9 阶段离线管线、100 冻结子种子、Holdridge 7×8 查表、41 群系元类注册、海冰概率窗 | 强 | `26-worldengine:worldengine/generation.py:218-233`、`:236-268`；`worldengine/simulations/biome.py:10-116`；`worldengine/simulations/temperature.py:57-95`；`worldengine/biome.py:271-284` | 纯离线、无运行期演化；群系是温度带×湿度级二维查表；「bare rock」无注册类是可达性隐患 |
| 01-ashfolk | 顶极群落哈希 `climaxOf`、恢复预算 72 天、灌木/树 scorch、种子来源、火/风/坡度传热、5 种兽群/狼群捕食、砍树 Job | 强 | `01-ashfolk:src/simulation/nature/succession.ts:24-32`、`:72-124`、`:180-211`；`src/simulation/fauna/fauna.ts:786-830`；`src/simulation/nature/fire.ts:304-331`；`src/simulation/society/jobs/chop-job.ts:13-21,46-87` | 「顶极状态按格哈希重算、零存储」是极低内存的演替实现；火有上坡加速与下风 2 格；砍树走 Job 并计知识 |
| 02-gaia-maker | 肥力/生物量/碳—氧—埋碳闭环、优先级+平均转移时间的群系迟滞相变、动物存量 n∈0..1 Logistic + 5×5 拥挤核 + 扩散/演化、瘟疫状态机 | 强 | `02-gaia-maker:src/planet/biome.rs:43-130`、`:194-265`；`src/planet/animal.rs:20`、`:44-120`、`:189-235`；`src/planet/atmo.rs:89-105`；`src/planet/plague.rs:46-95` | 把「生态—气候—文明」做成守恒账本；群系切换带 80–200 周期时间常数；动物是生态位动力学而非个体 AI；动物每 5 周期才更新 |
| 05-stella-dei | 每点植被扩散 + 全局 CO₂/O₂ 交换、温室/反照率、兔子 FSM、测地 icosphere | 中（公式多量纲事故） | `05-stella-dei:src/simulation/planet.zig:1402-1453`、`:818-822` | 概念完整但温室量纲错 10⁹、O₂ 无消耗方；只可借「植被↔全局气体」接口，不可照抄数值 |
| 23-thrive | Miche 生态位树、选择压力权重 10/0.4/3/2.0、能量守恒人口 `energy/individualCost`、20 个候选/代突变剪枝、后台状态机 5–20ms/步 | 强（但非确定） | `23-thrive:src/auto-evo/Miche.cs:213-260`；`src/auto-evo/simulation/MichePopulation.cs:383-445`；`src/auto-evo/steps/CalculatePopulation.cs:69`；`src/auto-evo/AutoEvoRun.cs:78-88,639-668` | 最完整的「生态位→能量→人口→灭绝」闭环；`new XoShiRo256starstar()` 使 Auto-Evo 不可回放 |
| 25-fantasy-map-generator | 13 群系（含 habitability/development/cost）、5×26 温度×湿度矩阵、湿度=邻域降水+河流、特例（冰盖/热荒漠/湿地） | 强 | `25-fantasy-map-generator:src/model/physical/biomes-generator.ts:150-156`、`:176-193`、`:272-288` | 矩阵查表 + 特例前置；群系直接带人口适宜度与科技发展加减，可作文明接口 |
| 03-worlds | 群系 presence 归一化软混合、`Survivability/ForagingCapacity/Arability` 加权派生、400×200 经纬格 | 强 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:4528-4575`、`:4834-4885` | 群系不是单选而是权重向量，生物群系字段供文化/可耕性作连续派生 |
| 24-alien | 10 色×10×10 食物链颜色矩阵、能量四账本+外能池、开放式演化（无适应度）、随机不可复现 | 中 | `24-alien:source/Engine/Impl/Kernels/AttackerProcessor.cuh:59-118` | 「颜色作食物链类型」极简；无适应度难平衡、主机 `rand()` 不可回放 |
| 21-sandspiel | 4 B `Cell{species,ra,rb,clock}`、种子抽茎/开花/繁殖、木/油/植物 `rb` 燃烧倒计时、规则里用 `Math::random` | 强（局部规则） | `21-sandspiel:crate/src/species.rs:930-1044`、`:591-640`；`crate/src/lib.rs:28-36` | 单个寄存器即可表达植物生活史与燃烧链；但 `js_sys::Math::random()` 破坏确定性 |
| 06-rim-rs | 植物长 tick=`LONG_TICK=2000`，肥力/温度/光照三因子与休息时段；野生动物每 tick 生成器、每动物 15 tick 逻辑步长 | 强 | `06-rim-rs:crates/rimworld_sim/src/plant.rs:13-14,170-200`；`crates/rimworld_sim/src/sim/wildlife.rs:157` | 植物生长是典型「慢系统分频」；注释自承 blight/cold damage/drought 未建模 |
| 16-veloren | 生成期阈值链群系 `get_biome`、chunk 资源丰度因子 res∈0..1（挖走→按 max_res 折算）、`ReplenishResources` 约 1 小时回满、每 tick 8192 chunk 轮转 | 中 | `16-veloren:world/src/sim/mod.rs:2793-2824`；`rtsim/src/data/nature.rs:42-57`；`rtsim/src/rule/replenish_resources.rs:11-52` | 「资源丰度因子 + 轮转回补」是离屏生态资源极简模型；群系是阈值链而非物理 |
| 09-goblin-camp | 最低库存驱动自动砍树/采集作业、良性动物每 1/(25·60·2) 抽签且总数上限 20、火温度上限 800 | 中 | `09-goblin-camp:Source/Mechanism/StockManager.cpp:130-160`；`Source/Mechanism/Events.cpp:168-172` | 砍伐/采集由库存差驱动，验证「取用→退化」闭环；1/N 抽签不可复现 |
| 13-widelands | 地形静态亲和 `TerrainAffinity`（偏好温度/肥力/湿度+pickiness），造林选亲和度最高的 6 个候选按概率抽样；无气候/生态连续场 | 强（明确反例边界） | `13-widelands:src/logic/map_objects/tribes/worker_programs/plant.cc:56-116`；`src/logic/map_objects/terrain_affinity.h:32-60` | 静态地形属性+权重抽样即可支撑林业玩法；没有连续生态演化 |
| 10-project-porcupine | 房间级大气/温度、气体字典与内能守恒 | 弱（旁证） | `10-project-porcupine:Assets/Scripts/Models/Area/AtmosphereComponent.cs:92-211` | 房间生态（气/热）可作局部微环境参考；不覆盖群系/物种 |
| 07-keeperrl | 生态很薄：野怪固定上限刷新、移民按吸引力×需求、无食物链/繁殖/迁徙 | 反例 | `reports/07-keeperrl/REPORT.md:604`；`reports/07-keeperrl/DEEP_DIVE_ai_ecology_squads_SUMMARY.md` | 反证「没有能量/承载力模型时生态只是刷怪表」 |
| 32-worldbox-mcp | 第三方反编译：`WorldTile{main_type,top_type,Height,_units}`、`TileTypeBase.step_action/step_action_chance`、`Biome` 库不可见 | 中（非官方） | `reports/32-worldbox-mcp/REPORT.md`；`docs/game-api-notes.md:119-145` | WorldBox 把瓦片规则挂到资产上；内部生态算法不可见，只能借数据结构 |
| 37-procgen-links | Azgaar 100×10 群系矩阵与 22 群系、davidar 的 Lotka–Volterra 生态公式 | 中（二手转写） | `reports/37-procgen-links/REPORT.md:107-110` | 可作参数化公式参考，未独立验证 |
| w01-gleba-itch | 地转风+12 采样/年、基于植物的群系、土壤质地/深度/肥力/渗透率、可耕性与已开发农耕分图 | 中（闭源） | `reports/w01-gleba-itch/REPORT.md:51,124` | 「潜在可耕性 vs 已开发农耕」两图分离，文明落点只作概率加权 |

## 共识与最佳实践

1. **群系分类是生成期数据表，显式优先级 + 唯一胜出 + 兜底 + 可达性测试（T113 群系）**
   - 机制：温度/降水/湿度/海拔/坡度/土壤/植被等条件写成数据表规则；每格只保留一个 `biome u8`；规则带 `priority`，降序匹配、命中即 `break`，最后一条 `fallback` 无条件兜底；启动期校验每条规则可达（用固定种子样本集统计覆盖率）。
   - 代表与锚点：`04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-472`（42 群系 `biomes_load_order`）、`04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109`（逐条范围检查、无 break）；`26-worldengine:worldengine/simulations/biome.py:10-116`（7 温度带 × 8 湿度级嵌套）；`25-fantasy-map-generator:src/model/physical/biomes-generator.ts:150-156,272-288`（5×26 矩阵 + 冰/热荒漠/湿地特例）；`02-gaia-maker:src/planet/biome.rs:194-265`（priority + 阈值 + 平均转移时间）；`03-worlds:Assets/Scripts/WorldEngine/World.cs:4528-4575`（presence 归一软混合）。
   - 为什么：新增群系不改算法、可 Mod、调参不用碰主循环；数据表让「为什么这里是沙漠」可解释、可写测试。
   - 代价：规则互相遮蔽的风险高（04 的 `bog/marsh/swamp` 依赖 `has_marsh`，而该字段全仓未被置真，三个群系永不可达；26 的 `"bare rock"` 没有注册类，极端输入会在序列化时抛错 `26-worldengine:worldengine/simulations/biome.py:111`、`worldengine/biome.py:271-284`）；矩阵需要外置阈值表并做单调性校验。规则数 × 格数是 O(42N)，04 在每格循环里重复做气候双线性插值 42 次，属于可避免的热点。
   - 适用条件：所有含群系的 2D/球面世界。若玩法要「群系过渡带」，不要把 `biome u8` 本身改成软值：保持单选，另用派生权重向量（03 式 presence）供觅食/可耕性使用。

2. **植被用功能型（PFT）乘子模型，生成期算理想值，运行期只做慢弛豫（T112 生态演替的一半）**
   - 机制：把植被分为灌木/草/针叶/阔叶（或我们的 3–4 个功能型），每类有 `base_growth` 与水、养分、光、土层深度、温度的「下限—上限」分段幂函数乘子，全部相乘后按软上限归一得到占比；运行期只做 `v += (ideal − v) × r` 的一阶弛豫，r 取月度 0.005 左右（e 折约 16.7 年），或按季度/年更慢。
   - 代表与锚点：`04-songs-of-foss:sote/game/ecology/plant-simulation.lua:38-86`（`permafrost_threshold=−20`、雨季差惩罚 `(low/high)^1.75`）、`:190-232`（灌木 30000、草 40000、针叶 30000、阔叶 50000 及各乘子）、`:438-500`（总量 >60000 时逐类软增长再归一）；`04-songs-of-foss:sote/main.lua:96`（`VEGETATION_GROWTH=0.005`）与 `sote/game/entities/world.lua:405-420`（仅 `settled_province` 的 tile 做月度弛豫）；`02-gaia-maker:src/planet/biome.rs:43-130`（肥力/生物量查表上限与 `0.01/0.06` 增减速度）；`01-ashfolk:src/simulation/nature/vegetation-growth.ts:12-22`（浆果生长按季节、再生访问预算）。
   - 为什么：乘子模型每个「floor/ceil」就是一个可读的生态位阈值，天然数据驱动，计算量 O(N×类型×5) 且只在生成期跑一次；弛豫把变化摊到月/季，不会每 tick 抖动。
   - 代价：参数多（4 类 × 5 维 × 下限/上限/指数），需要单调性与范围校验；04 已出现两处疑点——`plant-simulation.lua:156` 用 `if sand >= sand_max` 去算 `clay_aeration_loss`（应为 clay），以及 `shrub_soildepth_floor`/`conifer_soildepth_floor` 的默认值语义不一致（第 229、343 行）[已核验前者为静态事实，后果未运行]。运行期只更新「定居省」意味着未定居地区植被永远停在生成值——这是刻意的成本取舍，但对上帝沙盒要改成「活跃块 + 全局慢分频」。
   - 适用条件：1024² 以内 CPU 运行期；超过时把弛豫降到季度/年，或仅对 `Chunk.active` 与人类活动邻域更新。

3. **演替 = 顶极群落（可哈希推导）+ 扰动恢复状态（稀疏/懒分配），绝不在每格存整棵群落**
   - 机制：用 `hash(seed, biome, column, row, salt)` 确定性推导每格的「顶极植被配置」（灌木列表 + 树列表，树间距 `TREE_SPACING`）；扰动（火/砍伐/踩踏/建造）只记 `disturbedDay` 或 `recover` 计数与 `grazed`；恢复期按「先灌木后树」、地表 scorch 阈值、种子来源（4 格内有已结实 ≥8 天的活树苗 → 0.25，否则 0.05）逐步补齐；超过 `LONGEST_RECOVERY_DAYS=72` 天视为完成。另一条路线是 02 的群系迟滞相变：仅在气候条件满足更高优先级且抽样过 `1/mean_transition_time`（80–200 周期）时切换，火/核爆事件强制概率 1.0。
   - 代表与锚点：`01-ashfolk:src/simulation/nature/succession.ts:24-32`（`SHRUB_SCORCH=0.55`、`TREE_SCORCH=0.25`、`SHRUB_CHANCE=0.3`、`SEED_BEARING_DAYS=8`、`LONGEST_RECOVERY_DAYS=72`、`CLIMAX_SALT=61.7`）、`:72-124`（`climaxOf` 从 `PLANTING_SLOTS[biome]` + 行/列哈希生成顶极配置）、`:180-211`（恢复判定与种子来源）；`01-ashfolk:src/content/plants.ts:32,286-360`（`TREE_SPACING=5`、按群系的 `PLANTING_RULES`）；`02-gaia-maker:src/planet/biome.rs:194-265`（`mean_transition_time` 与 Fire/NuclearExplosion 强制）；`02-gaia-maker:assets/biomes/list.biomes.ron:1-140`（priority 1/2/5/10/15/20/25，转移时间 80–200）。
   - 为什么：顶极不落盘，内存近零；任何格只需「当前覆盖 + 扰动日」即可重建，热更新群系/植物表也不会留下陈旧顶极；显式恢复状态则能表达「留种成功/失败→退化」的因果。
   - 代价：哈希顶极依赖生成参数与哈希稳定性（跨平台需固定哈希，不要用运行时 `Math.random`）；如果群系/气候被神力改变，顶极会即时改变，需要 `disturbedDay` 标记来防止「瞬间演替」。恢复预算需要做分片（01 用 `recovering` 活跃集 + 每帧 `visitBudget`），否则全图扫描。
   - 适用条件：大型世界默认用「哈希顶极 + 扰动恢复」；若群体/物种需要显式生活史（树龄、树种竞争、林窗），改用/叠加显式状态机。

4. **承载力 = 环境产能（NPP/能量）→ 可采食总量/能量预算；个体分布只是它的采样权重**
   - 机制：先用功能型占比与有效温度算 `primary_production` 与 `wood_production`（NPP 口径），再分成若干食物类别（果、种、木、猎物、菌、贝、鱼等）；省的 `foragers_limit = net_pp`，部落出生人口 `pop_to_spawn = max(5, foragers_limit / race.carrying_capacity_weight × fecundity × 0.5)`；或 23 的「生态位叶节点能量 ÷ 个体成本 = 新人口，<5 灭绝」；或 02 的「每格存量上限 cap = 生物量/12.5（陆）或肥力/30（海）× 温度梯形 × O₂ 梯形 × 定居点系数，`n < 0.04` 灭绝」。
   - 代表与锚点：`04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:79-113`（`effective_temperature=(18W−10C)/(W−C+8)`、`temperature_weighting=1/(1+e^(−0.2(Te−10)))`、pp = 0.5 草+0.4 灌木+0.3 阔叶+0.2 针叶、wood = 0.3 针叶+0.2 阔叶+0.1 灌木）、`:116-148`（猎物 0.125×(pp+wood)、果/种按群落比例分配、海产按温权分贝/鱼、真菌 0.125）、`:65-73`（`foraging_efficiency`：超载 `CC/foragers`，未超载 `2−e^(−0.7(CC−f)/CC)`）；`04-songs-of-foss:sote/game/ecology/carrying-capacity.lua:14-23`（按省汇总）与 `sote/game/world-gen/spawn-tribes.lua:52,134-148`（出生人口与 `ProvinceCheck` 门槛）；`02-gaia-maker:src/planet/animal.rs:189-235`（`calc_cap`/`calc_cap_by_atmo_temp` 梯形隶属）；`23-thrive:src/auto-evo/simulation/MichePopulation.cs:383-445`（能量份额→`newPopulation`→<最小可存活人口归零）。
   - 为什么：把「地理/气候」变成「人口/经济」的接口天然可解释；NPP 也给出伐木、狩猎、采集的产出（04 的 8 类觅食目标映射到浆果/谷物/树皮+木材/肉+皮/贝+海藻/鱼/蘑菇）。
   - 代价：NPP 公式里全是游戏化系数（0.5/0.4/…/0.125、0.875、÷60 等），必须写入数据表并附单位/校准说明；`foragers_limit` 是「可采热量总量」不是「人口上限」，换算系数（`carrying_capacity_weight`、`fecundity`、0.5）一旦分散就是配置漂移（02 的 RON 曾出现 Redis 冗余键被 serde 静默忽略）。乘法型 `habitat_score` 易被任一因子为 0 拉成 0，应保留最低吸引力或改用「梯形隶属 × 加性修正」。
   - 适用条件：所有需要「生态→文明」反馈的上帝模拟；纯沙盒阶段可先不做人口，但建议保留 `foragers_limit` 派生量以便后续接入。

5. **物种分布用「栖息地匹配 + 局部扩散/拥挤核 + 灭绝阈值」，不做全名册扫描**
   - 机制：每格每物种一个存量 n∈0..1（或每群一个 herd）；增长用 Logistic `dn = g·ratio·(1−ratio)`（ratio=n/cap）；扩散/分裂用 5×5 或 8 邻拥挤核计算 `cr`，概率 `clamp(a×(b·n − cr),0,1)`，成功后 `n/2` 复制到满足栖息地/承载力且 `cap>阈值` 的邻格；每 5 周期才跑一次；`n<0.04` 清空（灭绝）；散居物种用「4–16 步可达格评分 `food − 2×density − 3×danger`」选幼体落点（草案 04 §7.4）。01 的个体层动物则是 5 种（deer/mammoth/ibex/wolf/hare），以 herd 为单位、有繁殖季、huntingPartySize、favoriteBiomes。
   - 代表与锚点：`02-gaia-maker:src/planet/animal.rs:20`（`animal_sim_interval=5`）、`:44-120`（`ratio` Logistic、congestion 分裂、`animal_extinction_threshold=0.04`）、`assets/planet.params.ron:198-211`（`animal_growth_speed=0.01`、`growth_speed_max=0.2`、`animal_cap_max_biomass=12.5`、`animal_cap_max_fertility=30.0`、`coef_animal_fisson_a=0.7`、`b=0.6`、拥挤致死 0.02/0.65）；`01-ashfolk:src/content/animals.ts:3-42`（5 种定义、`herdSizeRange`、`maximumHerdSize`、`huntingPartySize`）与 `src/simulation/fauna/fauna.ts:786-830`（繁殖季 + 出生率 × `animalBirthRate`）；`04-songs-of-foss:sote/game/world-gen/spawn-tribes.lua:134-148`（出生条件：`foragers_limit`、非已有领土、河流/森林/温度/高程偏好）。
   - 为什么：存量模型不需要每只动物都有对象，天然可并行、可存档（只存 n 或 herd 聚合）；粗粒度足够支撑「这里猎物少了/狼群来了」的叙事，再由玩家视野内的个体层补充细节。
   - 代价：存量 n 丢失个体年龄/健康/谱系；扩散是「随机游走 + 承载力接受率」，不是寻路；拥挤核如果读邻居存量时又在写，并行会写-写竞争（05 的教训）——必须读旧写新或串行化局部格。
   - 适用条件：离屏/宏观层；玩家视野内/有名字的「英雄动物」另建个体对象，用稳定 ID 与存量互相换算。

6. **食物链与捕食：用有向数据图做设计/校验，用局部规则做运行（Trophic 仅用于 UI/校验）**
   - 机制：`species.ron` 里写 `diet: [Prey("deer"), Plant(veg), ...]`；启动期检查 `diet` 引用存在、天敌关系一致、从生产者出发的营养级无环（草案 04 §7.1、§10.4）；运行期捕食只看「同格/相邻格 + 在食谱内 + 饥饿/接触」的局部判定，捕食成功把猎物 `n` 转移一部分到捕食者并记 `predated`。颜色/阵营维度可用 24 的 10×10 矩阵（`attackerFoodChainColorMatrix[attacker][prey]` 缩放可吸收能量），或 23 的 `PredationEffectivenessPressure(targetSpecies, 8.0)` 把「能捕多少」交给生态位评分。
   - 代表与锚点：`24-alien:source/Engine/Impl/Kernels/AttackerProcessor.cuh:59-118`（被吃能量按食物链颜色矩阵乘系数、食物颜色随最大猎物）；`01-ashfolk:src/simulation/fauna/fauna.ts:786-830`（兽群繁殖与狼群捕猎在 `beast-instincts.ts`）；`23-thrive:src/auto-evo/AutoEvoGlobalCache.cs:48-109`（`PredatorRoot(2.0)`、对每个猎物挂 `PredationEffectivenessPressure(...)`）；`04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:116-148`（猎物类别从 pp+wood 分 12.5%）。
   - 为什么：数据图能在加载期发现「狼吃狼/环」这类设计错误；局部规则避免全局调度。
   - 代价：纯局部捕食会出现「静态食物链不收敛」（24 无适应度难平衡）；需要灭绝阈值、迁徙/再引入与捕食强度上限；营养级计算只在加载期/调试期做，不进热路径。
   - 适用条件：先做「草→兔→狼」一条链（草案铁律 6），再扩到 30+ 种。

7. **生态事件：火、疫病、蝗灾、火山/核爆都是「有来源、有概率、有状态机、有影响链」的稀疏事件**
   - 机制：每个事件有 `source`（神力/闪电/熔岩/恶龙/人为/随机）、`kind`、`startPos`、`remaining`、`cured/target` 等字段；用定时/条件触发（火：每 tick 活跃 `Burns`；瘟疫：全球唯一 `PlanetEvent::Plague` 状态机，按 `plague_list[i]` 阶段和 `lethality` 压低聚落人口并寻找下一个未感染的最大聚落；火山：`0.4%/周期`）；火灾改变地表/生物量/群系（02 火格在 `tile_event.rs` 扣 `biomass × fire_burn_ratio`、产气溶胶；群系切换对 Fire/NuclearExplosion 概率 1.0）。
   - 代表与锚点：`02-gaia-maker:src/planet/plague.rs:46-95`（疫病状态机：`target_pop = pop×(1−lethality)`、每周期 `pop −= (pop−target/2)×speed`、工业时代后向最大未感染聚落传播）、`:95-130`（治愈/结束判定，未逐行）；`src/planet/tile_event.rs:56-69`（火：烧掉生物量、气溶胶、熄灭阈值）；`src/planet/geological_event.rs:7-15,41-90`（火山概率与碳释放，锚点来自 REPORT）；`01-ashfolk:src/simulation/nature/fire.ts:28-29,304-331,386-401`（地面/树冠发射 0.75/0.1、上坡 `exp(1.5·slope·rise)` 0.4–3 倍、湿度/雪抗点燃、下风 2 格）；`09-goblin-camp:Source/Mechanism/Events.cpp:168-172`（良性动物上限 20、低频抽签）。
   - 「蝗灾」全库零实现（我们检索了 43 份 SUMMARY/REPORT 无 locust），只能自研：建议做成「气候干旱/暖冬 + 植被覆盖高 → 蝗群 `n` 在草原/农田格以 Logistic 指数增长 → 按风向/邻格迁移 → 取食 `veg −= bite` 并写 `grazed` → 降雨/降温/天敌或药喷概率致死」的轻量状态机，复用存量模型与 `grazed` 字段。疫病的「自动入口」在 02 是空函数（`cause_plague_random` 空实现），必须在自研里接入随机/贸易/事件，否则规则存在但永不触发。
   - 代价：事件状态若挂在全局稀疏表，必须入档并带版本；事件不写可观测记录就无法调参（参考 02 的 `PlanetEvent` 弱关联 `i`/`cured` 缺陷）。
   - 适用条件：所有玩家可见的灾害；离屏区域可用「年度概率表 + 汇总产出」近似，不必逐格模拟。

8. **多速率 LOD：生成期一次求解；运行期按「活跃/半活跃/休眠」分频，慢变量月/季/年结算（T07 分频、T59 LOD）**
   - 机制：生成期气候/水文/土壤/理想植被一次算完；运行期（a）每 tick：只遍历活跃块与 `Burns`/`HeatSources`，火/热/事件调度；（b）每 10 tick：活跃+半活跃块的植被再生、采食衰减、水位；（c）每月/季：恢复计数（`recover`）、退化迟滞、群系迟滞抽样、账本滚动；（d）每年/代：物种账本校验、Auto-Evo 类代际评估（后台 5–20ms/步，可挂起/中止）；（e）休眠块只做年度/季节轮询。时间可以错峰：04 把省份按经度塞进 86,400 个月内 tick 槽，每 tick 只结算 1/86,400 的省份。
   - 代表与锚点：`04-songs-of-foss:sote/game/entities/world.lua:137-148`（`set_settled_province` 按经度 `lon` 映射到 `ticks_per_month=86,400` 的槽）、`:772-773`（`ticks_per_hour=120`、`ticks_per_month=30×24×120`）；`01-ashfolk:src/simulation/nature/surface.ts:8-24`（地表每 tick 只处理 `ROWS_PER_TICK=32` 行、段内无变化跳过）；`06-rim-rs:crates/rimworld_sim/src/plant.rs:13-14`（`LONG_TICK=2000`）、`reports/06-rim-rs/REPORT.md:399`（动物 `default_update_rate=15`）；`02-gaia-maker:src/planet/animal.rs:20`（5 周期）；`16-veloren:rtsim/src/rule/replenish_resources.rs:11-52`（每 tick 8192 chunk 轮转、1 小时回满）；`23-thrive:src/auto-evo/AutoEvoRun.cs:639-668`（单步 5–20ms、`FullSpeed` 并发）。
   - 为什么：生态各过程的自然时间常数差 4–6 个数量级（火：秒–分；植被：月–年；群系：百年；演化：千代）；分频能让每帧开销近似恒定。
   - 代价：分频跳帧必须配累计 dt 或与 dt 无关的离散概率（16 的 `discrete_chance` 经验）；**LOD 档位不能由渲染相机临时决定**，否则同一存档换窗口/缩放继续跑会分叉（专题 06 已把此发现写入 INBOX：`06-rim-rs` 每帧按相机写回 `update_rate`，`camera.rs:30-42`）；错峰相位要用稳定 ID/坐标哈希，不要运行时 `rand()%N`。
   - 适用条件：所有 512² 以上世界；512² 以下可简化成「全员每月一次」。

9. **确定性：生态随机一律用 `hash(seed, 系统, 格/实体ID, tick/时间桶, salt)` 的无状态派生；顺序抽签用入档子流；禁止全局 RNG**
   - 机制：位置/物种/事件相关的概率（火蔓延、种子发芽、扩散方向、群系迁移抽样）用无状态哈希（03-worlds 的 `hash(Seed, 格坐标, 日期, RngOffsets)`；26 的冻结子种子表；01 的 `#randomFor(kind, tick)`）；只有需要「一次抽签未命中、下次继续」的顺序状态（如突变候选、随机事件轮盘）才用显式 PRNG 子流并存入存档。每个物种/群系独立 `salt`，才能做「关掉一条规则看存活率变化」的对照。
   - 代表与锚点：`26-worldengine:worldengine/generation.py:218-233`（`RandomState(seed).randint(0, int32.max, 100)` 子种子表，注释要求 0.19.0 后不换映射）；`01-ashfolk:src/simulation/nature/succession.ts:96`（`CLIMAX_SALT + ruleIndex*7`）；`01-ashfolk:src/simulation/fauna/fauna.ts` 用 `#randomFor(kind, tick)`；`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-991`（位置+日期 hash，专题 01 已核）；`23-thrive:src/auto-evo/steps/CalculatePopulation.cs:69`（反例：`new XoShiRo256starstar()` 无种子）；`02-gaia-maker:src/planet/sim.rs:97`（反例：`Sim.rng` 不存档）；`04-songs-of-foss` 运行期 `love.math.random`（反例）；`21-sandspiel:crate/src/species.rs:905,1024,1158`（反例：`js_sys::Math::random()`）。
   - 为什么：生态里有大量并行/错峰/分块计算，哈希随机与遍历顺序无关，可复现、可局部重算；02/04/23/24 的失败都源于把随机藏进全局单例或 `rand()`。
   - 代价：哈希 RNG 必须跨平台稳定（固定整数哈希、不用 `std::hash`/`GetHashCode`/浮点）；需要为每个用途分配独立 salt 并在文档登记，避免「新增一次抽签改变所有后续随机」。
   - 适用条件：从 P0 起；若做多人锁步，生态哈希随机与命令日志共同构成回放基础。

10. **生态→文明的反馈走「滞后单向接口」：NPP/觅食上限 → 人口上限与出生门槛；定居点 → 降低本格与邻格生物量/肥力；文明不掉头写回天气**
    - 机制：文明层只读上个月/季冻结的 `foragers_limit`/`habitability`/`carrying_capacity`，不读本 tick 正在改写的生态值；反向影响是显式写：定居点扣生物量上限（02 的 `max_biomass_pop_table`）、耕地改植被、砍伐减木、火/刀耕火种改群系。这样生态→文明→生态形成有延迟的闭环，避免同 tick 反馈震荡。
    - 代表与锚点：`04-songs-of-foss:sote/game/world-gen/spawn-tribes.lua:52,134-148`（`foragers_limit` 决定出生人口与部落能否落地）；`04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:184-238`（8 类觅食目标映射到产出品）；`02-gaia-maker:reports/02-gaia-maker/REPORT.md:334-348`（生物量上限受 O₂/湿度/人口压制，`max_biomass_pop_table`：pop 0→16、4000→8；定居点时代扣肥力）；`03-worlds:Assets/Scripts/WorldEngine/World.cs:4528-4575`（`Survivability/ForagingCapacity/BaseAccessibility` 由 biome presence 加权）；`25-fantasy-map-generator:src/model/physical/biomes-generator.ts:23-147`（群系 `habitability`/`development` 直接进入人口与科技）；`02-gaia-maker:src/planet/civ_energy.rs:114-303`（文明能源需求与生态冲击系数 `biomass_consumption`）。
    - 为什么：生态与文明时间尺度不同，强同步耦合会振荡；经过「月/季冻结值」与显式事件，既稳定又便于解释「今年歉收」。
    - 代价：02 的实测缺陷正是「隐式半周期滞后」——`update_civ_energy` 在周期最前端用上周期环境，`sim_civs` 末尾又读本周期生物量，阶段顺序成了隐含契约；自研应把依赖写成显式「上一期快照」并带版本号。
    - 适用条件：所有带聚落/文明的生态模拟；无文明的纯沙盒阶段可省略接口但保留派生量。

11. **数据驱动 + 加载期校验 + 稳定 ID + 可达性/单调性/守恒测试**
    - 机制：群系、植物功能型、物种、灾害、群系转移表全部 RON/JSON；启动期校验：`diet` 引用存在、营养级无环、`degrade_to` 无环、群系是否可达、`capacity.per_cell × 格数 ≥ 1`、表单调、参数范围；运行期用 `Ledger::check` 每年校验账本、`debug_assert` 校验尸体营养与植被上限；测试用固定种子的「金值」与覆盖率统计。
    - 代表与锚点：`14-space-station-14` 的 YAML Linter 思想（专题 13 资料）；`06-rim-rs:crates/rimworld_sim/src/plant.rs:13-14,170-200` 把植物参数读自 `PlantProperties`（`grow_days`、`min/max_growth_temperature`、`resting`）；`25-fantasy-map-generator:src/model/physical/biomes-generator.ts:222-254`（`add/remove/setCells` 校验，最多 255 群系、水域不可涂群系）；`26-worldengine:worldengine/biome.py:271-284`（排序索引稳定化，但 `"bare rock"` 漏注册）；`04-songs-of-foss` 反例：`RAWS` 顺序即优先级但无可达性检查，`plant-simulation.lua:156` 静态 bug 未测试。
    - 为什么：生态参数多、Mod 多，静默忽略/失败继续是最常见事故；可达性测试能提前发现「这个群系永远刷不出来」。
    - 代价：启动期校验多一点时间；测试需要一份「标准世界种子集」与覆盖率基线（04 无 CI、02 无测试）。
    - 适用条件：自研必做；原型期至少做「固定种子 + 黄金数据 + 群系可达性」。

12. **稀疏维护：`EcoDynamic` 懒分配、活跃集遍历、禁止每 tick 全图扫（与专题 01/03 裁决对齐）**
    - 机制：稳态每格只保留 `TerrainBase` 16 B（含 `biome/veg/tree/moist/temp/flags/flow_dir` 等）；火/热/恢复/采食等稀疏或过程量放独立 `EcoDynamic`（`recover u8, grazed u8`，按 64×64 块懒分配），火/冰的「有无」优先复用 `flags` 位；火/热用 `Burns`/`HeatSources` 稀疏表或 `CellSet` 活跃集；植被再生只遍历活跃块/活跃集。
    - 代表与锚点：`01-ashfolk:src/world/cell-set.ts:1-87`（专题 03 已核）、`01-ashfolk:src/simulation/nature/surface.ts:8-24`（32 行/刻）；`01-ashfolk:src/simulation/nature/vegetation-growth.ts` 的 `visitBudget` 访问预算；`02-gaia-maker:src/planet/animal.rs:20`（5 周期）；`14-space-station-14` 活跃集+预算（专题 03 已核）；专题 01 `synthesis/themes/01-worldgen-terrain.md` 的「16 B TerrainBase + 2 B EcoDynamic」裁决。
    - 为什么：生态状态大多是「静止的」——没有扰动就没有变化，全图扫描是纯浪费；懒分配让 99% 未扰动块零成本。
    - 代价：活跃集漏加一格即「世界静止」（03 已记录）；`EcoDynamic` 需要同步分块存档；多速率带来的累计 dt/离散概率必须仔细实现。
    - 适用条件：所有运行期生态；1024² 时可先做「每 10 tick 全图扫一次」验证玩法，再转为活跃块。

<!-- CONTINUE -->
