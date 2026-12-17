# 专题 02：生态、生物群系与生态演替

> 专题定位：把「气候与地形 → 群系 → 植被功能型/演替 → 物种分布与承载力 → 捕食/火/疫病/蝗灾 → 文明反馈」做成可在 WorldBox-like 上帝沙盒中长期稳定运行、可存档、可回放的生态层 | 核心相关项目：04-songs-of-foss、26-worldengine、01-ashfolk、23-thrive、16-veloren、02-gaia-maker、05-stella-dei、25-fantasy-map-generator、03-worlds、10-project-porcupine、07-keeperrl、24-alien、21-sandspiel、06-rim-rs、09-goblin-camp、13-widelands、32-worldbox-mcp、37-procgen-links、w01-gleba-itch | 置信度：高（群系分类、植被功能型、火/演替、承载力有源码级证据；物种代际演化与疾病/蝗灾为低置信或空白，已逐项标注）

## 一句话结论

生态层采用**「生成期数据表群系 + 运行期功能型植被与顶极演替 + NPP/能量口径承载力 + 稀疏生态事件 + 确定性哈希随机 + 多速率活跃块 LOD」**，默认不跑 Auto-Evo 代际演化；顶极、承载量与事件概率均可推导、校验、入档。

## 执行摘要（≤600 字）

19 个项目的共同结论是：**群系是分类，演替是慢过程，承载力是账本，事件是稀疏异常**，四者绝不能混成「每 tick 全图重算」。群系分类统一走数据表（04 有序谓词表、26 Holdridge 7×8、25 温度×降水 5×26 矩阵、02 优先级迟滞、03 软混合），并按 D-07 采用「后者覆盖」语义（有序表从前往后匹配、最后匹配者胜出、不提前 break；`rocky-wasteland` 首位无条件兜底）、可达性测试（04 的 bog/marsh/swamp 因 `has_marsh` 恒 false 永不可达，且「先匹配者胜出」是误读——代码无 break、后匹配覆盖前者，已核验）。植被用四类功能型乘子（灌木/草/针叶/阔叶，基准 30000/40000/30000/50000，60000 软上限归一）在生成期算理想值，运行期只做月度/季度线性弛豫（04 的 0.005/月，e 折约 16.7 年）；扰动后演替用「哈希顶极 + 恢复预算 + 种子库」（01）或显式恢复状态机（草案 04）。承载力用 NPP/能量口径（04 的 `foragers_limit`、02 的生物量×温氧梯形、23 的 energy/individualCost），而不是拍脑袋常数。捕食/疾病/蝗灾证据稀疏但方向一致：02 的瘟疫是聚落级 lethality 状态机、24 用 10×10 食物链颜色矩阵、01/06 有群猎与捕食规则，**「蝗灾」全库零实现**。更新频率必须分层：每 tick 只算活跃火/热；每 10 tick 才动植被/水（活跃/半活跃块）；月/季/年做弛豫、恢复与账本；代际演化只在后台预算批跑。最大分歧是「Auto-Evo 代际适应度（23） vs 开放式能量竞争（24） vs 静态功能型（04/01/02）」——裁决为默认第三方，演化作为可选中期层且显式种子。对自研的首要行动：在 04 章草案上补「群系优先级/兜底、顶极演替、NPP→人口上限接口、疾病/蝗灾事件、多速率与确定性随机」五项，并把每格预算改为 CONTRACTS-R0 §C-01（A-01/D-01）冻结的 16 B 零填充 `TerrainBase`（`state` 为火/冰唯一权威）+ 64×64 块懒分配 `EcoDynamic`。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 04-songs-of-foss | 4 类植被功能型乘子、42 群系有序表、NPP/饮食广度→`foragers_limit`、月度 0.005 弛豫、经度错峰月结 | 强 | `04-songs-of-foss:sote/game/ecology/plant-simulation.lua:38-86`、`:438-500`；`sote/game/ecology/recalculate-biomes.lua:18-109`；`sote/game/economy/diet-breadth-model.lua:79-148`；`sote/game/entities/world.lua:412-415` | 生成期一次算理想植被，运行期仅定居省月度弛豫；群系「后匹配覆盖前者」；NPP 直接接省承载力与出生门槛 |
| 26-worldengine | 9 阶段离线管线、100 冻结子种子、Holdridge 7×8 查表、41 群系元类注册、海冰概率窗 | 强 | `26-worldengine:worldengine/generation.py:218-233`、`:236-268`；`worldengine/simulations/biome.py:10-116`；`worldengine/simulations/temperature.py:57-95`；`worldengine/biome.py:271-284` | 纯离线、无运行期演化；群系是温度带×湿度级二维查表；「bare rock」无注册类是可达性隐患 |
| 01-ashfolk | 顶极群落哈希 `climaxOf`、恢复预算 72 天、灌木/树 scorch、种子来源、火/风/坡度传热、5 种兽群/狼群捕食、砍树 Job | 强 | `01-ashfolk:src/simulation/nature/succession.ts:24-32`、`:72-124`、`:180-211`；`src/simulation/fauna/fauna.ts:786-830`；`src/simulation/nature/fire.ts:304-331`；`src/simulation/society/jobs/chop-job.ts:13-21,46-81` | 「顶极状态按格哈希重算、零存储」是极低内存的演替实现；火有上坡加速与下风 2 格；砍树走 Job 并计知识 |
| 02-gaia-maker | 肥力/生物量/碳—氧—埋碳闭环、优先级+平均转移时间的群系迟滞相变、动物存量 n∈0..1 Logistic + 5×5 拥挤核 + 扩散/演化、瘟疫状态机 | 强 | `02-gaia-maker:src/planet/biome.rs:43-130`、`:194-265`；`src/planet/animal.rs:20`、`:44-120`、`:189-235`；`src/planet/atmo.rs:89-105`；`src/planet/plague.rs:46-95` | 把「生态—气候—文明」做成守恒账本；群系切换带 80–200 周期时间常数；动物是生态位动力学而非个体 AI；动物每 5 周期才更新 |
| 05-stella-dei | 每点植被扩散 + 全局 CO₂/O₂ 交换、温室/反照率、兔子 FSM、测地 icosphere | 中（公式多量纲事故） | `05-stella-dei:src/simulation/planet.zig:1402-1453`、`:818-822` | 概念完整但温室量纲错 10⁹、O₂ 无消耗方；只可借「植被↔全局气体」接口，不可照抄数值 |
| 23-thrive | Miche 生态位树、选择压力权重 10/0.4/3/2.0、能量守恒人口 `energy/individualCost`、20 个候选/代突变剪枝、后台状态机 5–20ms/步 | 强（但非确定） | `23-thrive:src/auto-evo/Miche.cs:213-260`；`src/auto-evo/simulation/MichePopulation.cs:383-445`；`src/auto-evo/steps/CalculatePopulation.cs:69`；`src/auto-evo/AutoEvoRun.cs:78-88,639-668` | 最完整的「生态位→能量→人口→灭绝」闭环；`new XoShiRo256starstar()` 使 Auto-Evo 不可回放 |
| 25-fantasy-map-generator | 13 群系（含 habitability/development/cost）、5×26 温度×湿度矩阵、湿度=邻域降水+河流、特例（冰盖/热荒漠/湿地） | 强 | `25-fantasy-map-generator:src/model/physical/biomes-generator.ts:150-156`、`:176-193`、`:272-288` | 矩阵查表 + 特例前置；群系直接带人口适宜度与科技发展加减，可作文明接口 |
| 03-worlds | 群系 presence 归一化软混合、`Survivability/ForagingCapacity/Arability` 加权派生、400×200 经纬格 | 强 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:4528-4575`、`:4834-4885` | 群系不是单选而是权重向量，生物群系字段供文化/可耕性作连续派生 |
| 24-alien | 10 色×10×10 食物链颜色矩阵、能量四账本+外能池、开放式演化（无适应度）、随机不可复现 | 中 | `24-alien:source/Engine/Impl/Kernels/AttackerProcessor.cuh:59-118` | 「颜色作食物链类型」极简；无适应度难平衡、主机 `rand()` 不可回放 |
| 21-sandspiel | 4 B `Cell{species,ra,rb,clock}`、种子抽茎/开花/繁殖、木/油/植物 `rb` 燃烧倒计时、规则里用 `Math::random` | 强（局部规则） | `21-sandspiel:crate/src/species.rs:930-1044`、`:591-640`；`crate/src/lib.rs:28-36` | 单个寄存器即可表达植物生活史与燃烧链；但 `js_sys::Math::random()` 破坏确定性 |
| 06-rim-rs | 植物长 tick=`LONG_TICK=2000`，肥力/温度/光照三因子与休息时段；野生动物每 tick 生成器、每动物 15 tick 逻辑步长 | 强 | `06-rim-rs:crates/rimworld_sim/src/plant.rs:13-14,170-200`；`crates/rimworld_sim/src/sim/wildlife.rs:157` | 植物生长是典型「慢系统分频」；注释自承 blight/cold damage/drought 未建模 |
| 16-veloren | 生成期阈值链群系 `get_biome`、chunk 资源丰度因子 res∈0..1（挖走→按 max_res 折算）、`ReplenishResources` 约 1 小时回满、每 tick 8192 chunk 轮转 | 中 | `16-veloren:world/src/sim/mod.rs:2793-2824`；`rtsim/src/data/nature.rs:42-57`；`rtsim/src/rule/replenish_resources.rs:11-45` | 「资源丰度因子 + 轮转回补」是离屏生态资源极简模型；群系是阈值链而非物理 |
| 09-goblin-camp | 最低库存驱动自动砍树/采集作业、良性动物每 1/(25·60·2) 抽签且总数上限 20、火温度上限 800 | 中 | `09-goblin-camp:Source/Mechanism/StockManager.cpp:130-160`；`Source/Mechanism/Events.cpp:168-172` | 砍伐/采集由库存差驱动，验证「取用→退化」闭环；1/N 抽签不可复现 |
| 13-widelands | 地形静态亲和 `TerrainAffinity`（偏好温度/肥力/湿度+pickiness），造林选亲和度最高的 6 个候选按概率抽样；无气候/生态连续场 | 强（明确反例边界） | `13-widelands:src/logic/map_objects/tribes/worker_programs/plant.cc:56-116`；`src/logic/map_objects/terrain_affinity.h:32-60` | 静态地形属性+权重抽样即可支撑林业玩法；没有连续生态演化 |
| 10-project-porcupine | 房间级大气/温度、气体字典与内能守恒 | 弱（旁证） | `10-project-porcupine:Assets/Scripts/Models/Area/AtmosphereComponent.cs:92-211` | 房间生态（气/热）可作局部微环境参考；不覆盖群系/物种 |
| 07-keeperrl | 生态很薄：野怪固定上限刷新、移民按吸引力×需求、无食物链/繁殖/迁徙 | 反例 | `reports/07-keeperrl/REPORT.md:604`；`reports/07-keeperrl/DEEP_DIVE_ai_ecology_squads_SUMMARY.md` | 反证「没有能量/承载力模型时生态只是刷怪表」 |
| 32-worldbox-mcp | 第三方反编译：`WorldTile{main_type,top_type,Height,_units}`、`TileTypeBase.step_action/step_action_chance`、`Biome` 库不可见 | 中（非官方） | `reports/32-worldbox-mcp/REPORT.md`；`docs/game-api-notes.md:119-145` | WorldBox 把瓦片规则挂到资产上；内部生态算法不可见，只能借数据结构 |
| 37-procgen-links | Azgaar 100×10 群系矩阵与 22 群系、davidar 的 Lotka–Volterra 生态公式 | 中（二手转写） | `reports/37-procgen-links/REPORT.md:107-110` | 可作参数化公式参考，未独立验证 |
| w01-gleba-itch | 地转风+12 采样/年、基于植物的群系、土壤质地/深度/肥力/渗透率、可耕性与已开发农耕分图 | 中（闭源） | `reports/w01-gleba-itch/REPORT.md:51,124` | 「潜在可耕性 vs 已开发农耕」两图分离，文明落点只作概率加权 |

## 共识与最佳实践

1. **群系分类是生成期数据表，采用 D-07「后者覆盖」+ 首位兜底 + 可达性测试（T113 群系）**
   - 机制：温度/降水/湿度/海拔/坡度/土壤/植被等条件写成数据表规则；每格只保留一个 `biome u8`；规则按表序从前往后逐条匹配、匹配即覆盖当前 `biome`（无 `break`，最后匹配者胜出——即 D-07 裁决的「后者覆盖」）；`priority` 随表序单调不减（可省略为表序），第 0 条为无条件兜底（`rocky-wasteland`，04 `biomes-loader.lua:429-472` 首位）；启动期校验每条规则在固定种子样本集上的覆盖率 > 0。
   - 代表与锚点：`04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-472`（42 群系 `biomes_load_order`）、`04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109`（逐条范围检查、无 break）；`26-worldengine:worldengine/simulations/biome.py:10-116`（7 温度带 × 8 湿度级嵌套）；`25-fantasy-map-generator:src/model/physical/biomes-generator.ts:150-156,272-288`（5×26 矩阵 + 冰/热荒漠/湿地特例）；`02-gaia-maker:src/planet/biome.rs:194-265`（priority + 阈值 + 平均转移时间）；`03-worlds:Assets/Scripts/WorldEngine/World.cs:4528-4575`（presence 归一软混合）。
   - 为什么：新增群系不改算法、可 Mod、调参不用碰主循环；数据表让「为什么这里是沙漠」可解释、可写测试。
   - 代价：规则互相遮蔽的风险高（04 的 `bog/marsh/swamp` 依赖 `has_marsh`，而该字段全仓未被置真，三个群系永不可达；26 的 `"bare rock"` 没有注册类，极端输入会在序列化时抛错 `26-worldengine:worldengine/simulations/biome.py:111`、`worldengine/biome.py:271-284`）；矩阵需要外置阈值表并做单调性校验。规则数 × 格数是 O(42N)，04 在每格循环里重复做气候双线性插值 42 次，属于可避免的热点。
   - 适用条件：所有含群系的 2D/球面世界。若玩法要「群系过渡带」，不要把 `biome u8` 本身改成软值：保持单选，另用派生权重向量（03 式 presence）供觅食/可耕性使用。

2. **植被用功能型（PFT）乘子模型，生成期算理想值，运行期只做慢弛豫（T112 生态演替的一半）**
   - 机制：把植被分为灌木/草/针叶/阔叶（或我们的 3–4 个功能型），每类有 `base_growth` 与水、养分、光、土层深度、温度的「下限—上限」分段幂函数乘子，全部相乘后按软上限归一得到占比；运行期只做 `v += (ideal − v) × r` 的一阶弛豫，r 取月度 0.005 左右（e 折约 16.7 年），或按季度/年更慢。
   - 代表与锚点：`04-songs-of-foss:sote/game/ecology/plant-simulation.lua:38-86`（`permafrost_threshold=−20`、雨季差惩罚 `(low/high)^1.75`）、`:190-232`（灌木 30000、草 40000、针叶 30000、阔叶 50000 及各乘子）、`:438-500`（总量 >60000 时逐类软增长再归一）；`04-songs-of-foss:sote/main.lua:96`（`VEGETATION_GROWTH=0.005`）与 `sote/game/entities/world.lua:405-420`（仅 `settled_province` 的 tile 做月度弛豫）；`02-gaia-maker:src/planet/biome.rs:43-130`（肥力/生物量查表上限与 `0.01/0.06` 增减速度）；`01-ashfolk:src/simulation/nature/vegetation-growth.ts:12-22`（浆果生长按季节、再生访问预算）。
   - 为什么：乘子模型每个「floor/ceil」就是一个可读的生态位阈值，天然数据驱动，计算量 O(N×类型×5) 且只在生成期跑一次；弛豫把变化摊到月/季，不会每 tick 抖动。
   - 代价：参数多（4 类 × 5 维 × 下限/上限/指数），需要单调性与范围校验；04 已出现两处疑点——`plant-simulation.lua:155-156` 用 `if sand >= sand_max` 去算 `clay_aeration_loss`（应为 clay），以及 `shrub_soildepth_floor`/`conifer_soildepth_floor` 的默认值语义不一致（第 229、343 行）[已核验前者为静态事实，后果未运行]。运行期只更新「定居省」意味着未定居地区植被永远停在生成值——这是刻意的成本取舍，但对上帝沙盒要改成「活跃块 + 全局慢分频」。
   - 适用条件：1024² 以内 CPU 运行期；超过时把弛豫降到季度/年，或仅对 `Chunk.active` 与人类活动邻域更新。

3. **演替 = 顶极群落（可哈希推导）+ 扰动恢复状态（稀疏/懒分配），绝不在每格存整棵群落**
   - 机制：用 `hash(worldSeed, 用途=顶极, 代, 区域, 物种, 格坐标)`（D-07 统一派生口径）确定性推导每格的「顶极植被配置」（灌木列表 + 树列表，树间距 `TREE_SPACING`）；扰动（火/砍伐/踩踏/建造）只记 `disturbedDay` 或 `recover` 计数与 `grazed`；恢复期按「先灌木后树」、地表 scorch 阈值、种子来源（4 格内有已结实 ≥8 天的活树苗 → 0.25，否则 0.05）逐步补齐；超过 `LONGEST_RECOVERY_DAYS=72` 天视为完成。另一条路线是 02 的群系迟滞相变：仅在气候条件满足更高优先级且抽样过 `1/mean_transition_time`（80–200 周期）时切换，火/核爆事件强制概率 1.0。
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
   - 代表与锚点：`04-songs-of-foss:sote/game/entities/world.lua:137-148`（`set_settled_province` 按经度 `lon` 映射到 `ticks_per_month=86,400` 的槽）、`:772-773`（`ticks_per_hour=120`、`ticks_per_month=30×24×120`）；`01-ashfolk:src/simulation/nature/surface.ts:8-24`（地表每 tick 只处理 `ROWS_PER_TICK=32` 行、段内无变化跳过）；`06-rim-rs:crates/rimworld_sim/src/plant.rs:13-14`（`LONG_TICK=2000`）、`reports/06-rim-rs/REPORT.md:399`（动物 `default_update_rate=15`）；`02-gaia-maker:src/planet/animal.rs:20`（5 周期）；`16-veloren:rtsim/src/rule/replenish_resources.rs:11-45`（每 tick 8192 chunk 轮转、1 小时回满）；`23-thrive:src/auto-evo/AutoEvoRun.cs:639-668`（单步 5–20ms、`FullSpeed` 并发）。
   - 为什么：生态各过程的自然时间常数差 4–6 个数量级（火：秒–分；植被：月–年；群系：百年；演化：千代）；分频能让每帧开销近似恒定。
   - 代价：分频跳帧必须配累计 dt 或与 dt 无关的离散概率（16 的 `discrete_chance` 经验）；**LOD 档位不能由渲染相机临时决定**，否则同一存档换窗口/缩放继续跑会分叉（专题 06 已把此发现写入 INBOX：`06-rim-rs` 每帧按相机写回 `update_rate`，`camera.rs:30-42`）；错峰相位要用稳定 ID/坐标哈希，不要运行时 `rand()%N`。
   - 适用条件：所有 512² 以上世界；512² 以下可简化成「全员每月一次」。

9. **确定性：生态随机一律用 `hash(worldSeed, 用途, 代, 区域, 物种[, 格/实体ID, tick/时间桶])` 的无状态派生（D-07）；顺序抽签用入档 PRNG 子流；禁止全局 RNG**
   - 机制：位置/物种/事件相关的概率（火蔓延、种子发芽、扩散方向、群系迁移抽样）用无状态哈希（03-worlds 的 `hash(Seed, 格坐标, 日期, RngOffsets)`；26 的冻结子种子表；01 的 `#randomFor(kind, tick)`）；只有需要「一次抽签未命中、下次继续」的顺序状态（如突变候选、随机事件轮盘）才用显式 PRNG 子流并存入存档。每个物种带入 `(代, 区域, 物种)` 维度并保留独立用途域（D-07），才能做「关掉一条规则看存活率变化」的对照。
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
    - 代表与锚点：`14-space-station-14` 的 YAML Linter 思想（专题 13 资料）；`06-rim-rs:crates/rimworld_sim/src/plant.rs:13-14,170-200` 把植物参数读自 `PlantProperties`（`grow_days`、`min/max_growth_temperature`、`resting`）；`25-fantasy-map-generator:src/model/physical/biomes-generator.ts:222-254`（`add/remove/setCells` 校验，最多 255 群系、水域不可涂群系）；`26-worldengine:worldengine/biome.py:271-284`（排序索引稳定化，但 `"bare rock"` 漏注册）；`04-songs-of-foss` 反例：`RAWS` 顺序即优先级但无可达性检查，`plant-simulation.lua:155-156` 静态 bug 未测试。
    - 为什么：生态参数多、Mod 多，静默忽略/失败继续是最常见事故；可达性测试能提前发现「这个群系永远刷不出来」。
    - 代价：启动期校验多一点时间；测试需要一份「标准世界种子集」与覆盖率基线（04 无 CI、02 无测试）。
    - 适用条件：自研必做；原型期至少做「固定种子 + 黄金数据 + 群系可达性」。

12. **稀疏维护：`EcoDynamic` 懒分配、活跃集遍历、禁止每 tick 全图扫（与专题 01/03 裁决对齐）**
    - 机制：稳态每格只保留 `TerrainBase` 16 B（CONTRACTS-R0 §C-01 的 12 字段零填充：`biome, resource, elev, water, moist, temp, veg, tree, flags, flow_dir, state, owner`）；**`state` 是火/冰唯一权威**（位 0–1 火：0 无/1 燃烧/2 焦土；位 2–3 冰：0 无/1 薄冰/2 厚冰；位 4–7 演替阶段 `stage`），`flags` 不再承载火/冰位，`flow_dir` 高 3 位方向、低 5 位河流等级（level=0 无下游）；火/热/恢复/采食等稀疏或过程量放 `Burns`/`HeatSources` 稀疏表、`CellSet` 活跃集与独立 `EcoDynamic`（`grazed` + `recover`，2 B/格，按 64×64 块懒分配）；`state.fire==1` ⇔ `Burns` 有同格条目；`shadow`/`NPP`/`river_flow` 均为派生；植被再生只遍历活跃块/活跃集。
    - 代表与锚点：`01-ashfolk:src/world/cell-set.ts:1-87`（专题 03 已核）、`01-ashfolk:src/simulation/nature/surface.ts:8-24`（32 行/刻）；`01-ashfolk:src/simulation/nature/vegetation-growth.ts` 的 `visitBudget` 访问预算；`02-gaia-maker:src/planet/animal.rs:20`（5 周期）；`14-space-station-14` 活跃集+预算（专题 03 已核）；CONTRACTS-R0 §C-01（`〔R0:C-01/H-01..H-12〕`、`W-01`）与专题 01 的「16 B TerrainBase + 2 B EcoDynamic」裁决。
    - 为什么：生态状态大多是「静止的」——没有扰动就没有变化，全图扫描是纯浪费；懒分配让 99% 未扰动块零成本。
    - 代价：活跃集漏加一格即「世界静止」（03 已记录）；`EcoDynamic` 需要同步分块存档；多速率带来的累计 dt/离散概率必须仔细实现。
    - 适用条件：所有运行期生态；1024² 时可先做「每 10 tick 全图扫一次」验证玩法，再转为活跃块。

## 分歧、冲突与裁决建议

### 冲突 1（G18）：物种演化用 Auto-Evo 适应度/生态位、开放式能量竞争，还是植被功能型/群系弛豫？
- **正方（Auto-Evo 适应度/生态位）最强论据**：`23-thrive` 用 Miche 生态位树把「环境产能→硬约束→资源/天敌竞争→人口=能量/成本→灭绝」写成可组合对象；权重 10/0.3/2/0.03 级差让「活着」优先于「吃得好」（`23-thrive:src/auto-evo/AutoEvoGlobalCache.cs:48-109`）；插入用 `Score<=0` 剪枝 + `WeightedComparedScores`（`src/auto-evo/Miche.cs:213-260`）；每代只试 ~20 个定向突变并剪枝（`ModifyExistingSpecies.cs:30,361-400`）；后台单步 5–20ms 可中止（`AutoEvoRun.cs:78-88,639-668`）。这是全库唯一把演化做成「便宜、可组合、可中途查看」的工程样本。
- **反方（无适应度开放式能量竞争）最强论据**：`24-alien` 用能量四账本 + 空间竞争 + 基因组图/神经网络，涌现出捕食、共生、构造身体等行为，不需要人工适应度函数，长期多样性最强（`24-alien:source/Engine/Impl/Kernels/AttackerProcessor.cuh:59-118` 及其能量/食物链机制）。
- **中间派（植被功能型/群系弛豫）最强论据**：`04-songs-of-foss`、`01-ashfolk`、`02-gaia-maker` 表明上帝沙盒的 80% 生态叙事（哪里长林、哪里变秃、火烧后能否恢复、能养多少人）用「群系表 + 功能型 + 演替 + 承载量」就够了，且成本、可解释性、可存档性远好于代际演化；`02` 的群系迟滞相变 80–200 周期即可产生「长期变绿/荒漠化」的观感。
- **反方弱点**：24 的随机来自主机 `rand()`，文档承认两次运行不同；无适应度导致平衡困难；GPU/神经网维护成本高，且「一个 AI 文明」的世界里玩家很难看见物种的基因差异。23 的 Auto-Evo 本身也不是确定性的（`CalculatePopulation.cs:69` 用 `new XoShiRo256starstar()`；SUMMARY 自述「显式种子不保证整体结果一致」），直接进回放会失效；而且它面向微生物/细胞，器官与代谢系统与 WorldBox-like 的宏观物种不同构。
- **适用边界**：默认世界（512²–1024²，玩家关注文明/神迹/生态事件）——**不启用 23/24 级代际演化**；以 02/04 的功能型 + 承载量作为 MVP。若要做「物种演化」玩法（例如 DLC「进化时代」），把 23 模式裁成「每季/每年一次的后台批量评估」：环境产能 → 硬约束（温度/水/O₂）→ 食物/天敌竞争 → `population = energy / individualCost` → 灭绝阈值；**显式种子化 `CalculatePopulation` 的 PRNG 并保存状态**，或只在非回放/非联机模式允许非确定；突变只用定向策略（每代 10–20 候选）不要盲搜。**不做** 24 级「GPU 神经演化」作为主线（可作为独立实验模式）。
- **裁决建议**：**默认「功能型 + 演替 + 承载量」，演化是可选中期层且显式种子**。在 04 章里把「物种」分为 `SpeciesLifeHistory`（功能型/生境/食谱/承载量）与可选 `EvolutionPolicy`（是否参与代际评估），两者都用稳定 ID 引用；先完成「草→兔→狼」链和 `Ledger`，再考虑演化。

### 冲突 2：群系是单标签、软混合，还是迟滞相变的动态量？「first match」还是「last match（后者覆盖）」？
- **正方 A（单标签 + 生成期分类）最强论据**：26 的 Holdridge 7×8 表、25 的 5×26 矩阵都是生成期一次查表，结果可直接量化、存档、用于兼容性断言；04 的 42 群系有序谓词表允许叠加土壤/坡度/植被/冰盖多因子（26/25 只看温度×降水，表达力弱）。
- **正方 B（软混合）最强论据**：03 的 `GenerateTerrainBiomes` 把每格对每个 biome 的 presence 归一化（`03-worlds:Assets/Scripts/WorldEngine/World.cs:4528-4575`），再求 `Survivability/ForagingCapacity/BaseAccessibility` 的加权和；这能表达「林缘/草原过渡带」，避免单标签把边界打成锯齿，给文化和物种分布更连续的输入。
- **正方 C（迟滞相变）最强论据**：02 的群系随气候/肥力/生物量变化而按 `priority + mean_transition_time` 切换；这产生「短期看不到变化、几百年后荒漠化/变绿」的长期叙事，并且用强制概率 1.0 处理火/核爆（`02-gaia-maker:src/planet/biome.rs:194-265`）。
- **反方证据与隐患**：04 的 `recalculate-biomes.lua:18-109` 在循环里 `t.biome = b` 之后没有 `break`，实际是「列表靠后者覆盖前者」——与主报告「第一个匹配者胜出」相反（已回读源码确认，且 `biomes-loader.lua:429-472` 的 `rocky-wasteland` 排首位正说明它是默认兜底）；`bog/marsh/swamp` 依赖 `has_marsh`，而 `tile.lua:70` 只初始化为 false、全仓无置真，三个群系永不可达 [已核验调用点，尚未运行确认]。**D-07 已裁决：群系为「后者覆盖」——`songs-of-foss` 有序表最后匹配者生效，`rocky-wasteland` 必须首位；蓝图 04 草案的「第一匹配」写法须改**。03 的软混合循环要求 `totalBiomePresence > 0`，否则 NaN；26 的 `"bare rock"` 无注册类会在序列化抛错。
- **适用边界**：纯气候驱动的快速地图工具可用矩阵（25/26）；上帝沙盒的生成期用「有序谓词 + 后者覆盖（D-07）+ 首位兜底 + 显式 `priority` 单调不减」（不提前 break），因为后续要叠加土壤/植被/火/文明。运行期空间不重算群系（除非「显式重算作业」或气候慢漂移）；若要做「百年变绿/荒漠化」，用 02 的迟滞相变单独存 `target/biome` 状态或每年低概率抽样，不要每 tick 查表。
- **裁决建议**（对齐 D-07 与专题 01）：**生成期单标签、后者覆盖**——有序表从前往后逐条匹配、匹配即覆盖、最后匹配者胜出、**不提前 break**；表首 `rocky-wasteland` 为无条件兜底，`priority` 按表序单调不减（加载期断言）；补「每条群系在标准种子集覆盖率 > 0」可达性测试。运行期可选迟滞相变（默认关闭，留给「气候/神力大改」场景），软混合只作为派生权重不进 `biome u8`。03 的 presence 向量可作为 `ForagingCapacity` 的派生实现（不落盘）。04 的 `recalculate-biomes` 语义本就如此，只需显式化 `priority` 并修 `has_marsh` 导致的不可达群系。

### 冲突 3：演替用「零状态哈希顶极」还是「显式恢复状态机」，火后恢复靠留种还是靠外部补种？
- **正方（哈希顶极）最强论据**：01 把顶极写成 `climaxOf(world, cell)`（`succession.ts:72-124`）：只需 `biome + 行列哈希 + 温度/地表` 即可算出该格顶极的灌木/树列表，不存群落状态；扰动只记 `disturbedDay`，恢复用 `recovering` 活跃集 + 每帧预算，超过 72 天直接算完成；几乎零内存，且不会因长时间模拟而发散。
- **反方（显式恢复状态机）最强论据**：草案 04 §4.5/§6 的 `seed_bank` + `recover`（季度计数）能表达「针叶林烧尽后 60% 概率留种、5 年恢复；失败则退化为疏林且不自行回林」，而哈希顶极没有「失败」分支——只要顶极是林，最终总会长回林；对「烧毁后是否永久变成草原」这一核心玩法，必须显式状态（或至少一个 `seeded` 布尔/种子库位）。
- **火后恢复的实现争论**：01 用「4 格内有已结实 ≥8 天的活树苗 → 0.25 种子概率，否则 0.05」+ 每格 `scorch` 阈值（灌木 0.55、树 0.25），配合预算扫描；草案 04 用「6 格内有成熟同类林 → 每季度 10% 风媒/鸟媒补种」+ `recover` 从一半开始。两者都避免「留种失败后永远焦土」的死锁。
- **适用边界**：01 的哈希顶极适合「地形/群系基本稳定、扰动频繁」的沙盒；如果玩家能大范围改气候、改群系或引入新物种，顶极会随哈希输入即时改变，必须用 `disturbedDay`/`recover` 挡住「瞬间成林」。显式恢复状态更适合「森林是可耗尽资源」的经济玩法。
- **裁决建议**：**混合（与草案 04 融合）**：顶极用「群系 + 位置哈希 + 该群系允许的植物功能型」确定性推导（不落盘）；`EcoDynamic` 存 `recover u8` 与 `grazed u8`，另用 1 bit 的「已留种」或由 `recover` 初值编码（留种成功 `recover = 成熟季数×4`，失败 `recover=0` 且地表退化）；火后按「留种概率 → 恢复计数 → 周围成熟林补种」三段处理；`disturbedDay` 只在「气候/群系被魔法改变」时用来延迟顶极切换。**不采用「每格存群落列表」**。

### 冲突 4（G02/G10/G14 + 专题 06 发现）：生态时间是固定每 tick 全量、纯事件驱动/月步进，还是分层 LOD？LOD 由谁决定？
- **正方（固定 tick 全量）最强论据**：01/06/09 的生态都在固定 tick 下确定性运行，调试简单、可逐 tick 回放；06 把植物放在 `LONG_TICK=2000`、动物 15 tick，仍然全图遍历但周期不同，实现最简单。
- **反方（事件驱动/月步进/跳日期）最强论据**：03-worlds 用事件排程把更新跨度自适应到 5 年–~16 万年，支撑「1000 年/秒」；04 把省份按经度错峰到 86,400 个月槽；16 用 `(seed+tick)%10` 错峰 + 累计 dt；23 的 Auto-Evo 完全在后台 5–20ms/步；大的生态过程（演替、群系迁移、代际演化）本来就没有「每秒」的精度需求。
- **中间派（分频 + 活跃块）最强论据**：草案 04 §2.5 的活跃/半活跃/休眠三档 + 01 的 32 行/刻 + `CellSet` 活跃集，能把成本与「玩家是否看得见」对齐，同时保持固定 tick 的可回放性。`02` 的动物 5 周期、群系 80–200 周期、`04` 植被月弛豫也是同一思想。
- **新发现的冲突点（专题 06 联动）**：`06-rim-rs` 每帧按渲染相机窗口/缩放把每个 pawn 的 `update_rate` 写回模拟（`camera.rs:30-42`、`sim.rs:1356-1367`），同存档换窗口继续跑会得到不同结果；因此 **「LOD 档位若由相机决定，就把确定性打破了」**。16 的错峰并行还要配累计 dt 与 `discrete_chance`（`rtsim/src/rule/npc_ai/mod.rs:97-125`、`ai/mod.rs:89-96`），否则每秒事件率随卡顿变化。
- **适用边界**：玩家在场、需要逐刻反馈的（火、热、个体捕食、动物行为）走固定 tick 或「活跃块每 tick」；玩家不在场的（演替、恢复、群系迁移、代际评估、资源回补）走月/季/年或后台预算；宏观历史/文明可用事件驱动跳日期（专题 05）。
- **裁决建议**：**固定逻辑 tick + 分层频率表 + 活跃/半活跃/休眠块 + 错峰相位（哈希） + 预算上限**；LOD 档位只能由「逻辑状态（块是否活跃、是否在领地内、是否被标记）」推导**并随存档保存**，禁止渲染相机、窗口尺寸、帧率参与。所有跳帧逻辑使用「累计 dt」或「与 dt 无关的离散概率」，并把周期/相位登记在 `ecology.ron` 中。与专题 03（活跃集）、专题 05（多速率）、专题 06 的 INBOX 发现一致。

### 冲突 5：承载量/种群上限用「每格 habitat_score × per_cell」「NPP→foragers_limit」「能量/个体成本」，还是「生物量/肥力 × 温氧梯形」？
- **正方 A（每格乘积）最强论据**：草案 04 §7.2 用 5 因子（湿度/温度/植被/水深/群系匹配）乘积 × `per_cell` 再求和、按 `(Species, Region)` 缓存，实现简单，直接给出「某物种在某区域最多多少只」。
- **正方 B（NPP/觅食上限）最强论据**：04 的 `total_production → net_foraging_production → foragers_limit` 把「可采热量」分成 8 类资源，再直接映射到出生人口和浆果/谷物/木材/肉/鱼产量（`diet-breadth-model.lua:79-148,184-238`；`spawn-tribes.lua:52,134-148`）；生态与经济的接口自然，且能回答「为什么这里只能养 50 人」。
- **正方 C（能量/个体成本）最强论据**：23 的 `newPopulation = energy / individualCost`，能量由生态位（化合物云/块/光照）按适应度份额分配，低于最小可存活人口即灭绝（`MichePopulation.cs:383-445`）；能量守恒，适合「可演化物种」。
- **正方 D（生物量/肥力 × 温氧梯形）最强论据**：02 的 `cap = clamp(biomass/12.5,0,1)`（陆）或 `clamp(fertility/30,0,1)`（海）× 温度梯形（核心 ±5°C）× 体型 O₂ 梯形 × 定居点系数，把「碳/氧/温度/人类占用」直接耦合进动物存量（`animal.rs:189-235`）。
- **反方弱点**：04 的 `habitat_score` 是纯乘积，任一因子在范围外即 0，边界会「断崖式」；23 的能量模型依赖代谢/化合物系统，搬进宏观世界成本高；02 的系数极强地绑定它自己的 128×64 生态（`animal_cap_max_biomass=12.5`、`max_fertility=30`），脱离其碳循环不能直接套用；04 的 `foragers_limit` 是「可采热量总量」不是人口上限，换算系数（`carrying_capacity_weight`、`fecundity`、0.5）一旦写死就会漂移。
- **适用边界**：有聚落/经济的世界，用 NPP/觅食口径作为「承载力与产出」的单一来源；个体/物种分布用 habitat 权重（推荐梯形隶属 × 加性修正，或取乘积但每因子设下限 ε，使总和 > 0），作「空间分配权重」；若做演化层再引入能量/个体成本。
- **裁决建议**：**两层口径，不要混**：①**生产层**：`NPP_tile → 8 类觅食产出 → Region.foragers_limit`（04 思路，参数入表，保留 0.125/0.875 等原始系数并注明来源）；②**分布层**：`habitat_score ∈ [0,1]` 用梯形隶属（温度 ±5°C 坡、湿度/植被/水深同 02 `calc_cap_by_atmo_temp` 写法）或乘积加 ε 下限，乘 `per_cell` 得每格容量；③**校准**：每物种 `capacity.global_cap` 与灭绝阈值 `n<0.04`/最小可存活人口 `5`（23）；④**单位**：所有能量/热量系数写单位注释，`foragers_limit` 明确定义为「每季可采食热量」，人口上限 = `foragers_limit × 消费效率 / 人均需求`，写入 `diet-breadth-model` 同一张表。

### 冲突 6：随机与确定性——无状态哈希优先，还是把 PRNG 状态入档？
- **正方（无状态哈希）最强论据**：03-worlds 的 `hash(Seed, 格坐标, 日期, RngOffsets)` 让随机与遍历顺序/存读档无关；26 的 100 个子种子冻结；01 的 `#randomFor(kind, tick)` 与 `CLIMAX_SALT`；01/04 的并行分块都不需要同步 RNG 状态。确定性测试只需 seed + 版本。
- **反方（显式 PRNG）最强论据**：有些采样是顺序的（一次抽签决定是否分裂、突变候选轮盘、事件抽取）；无状态哈希难以表达「抽了 1 次没中、下次重抽不重复」的语义；20-powder-toy 把 RNG 状态放进快照（`SnapshotDelta.cpp:5-75`），17-project-alice 用 `hash(seed,key)` 的无状态随机但结构是「每次独立事件一个 key」。
- **实锤反例**：04 运行期混用 `love.math.random` 与 `world.rng`，存档不含 RNG 与版本；02 `Sim.rng` 不存档、并行闭包内每格建 RNG；23 Auto-Evo `new XoShiRo256starstar()`；24 随机来自主机 `rand()`；21 `js_sys::Math::random()`；07 全局 `RandomGen Random` 以 `time(nullptr)` 播种（`reports/07-keeperrl/SUMMARY.md`）；09 `Tile::ResetType` 用全局随机。这些项目没有一个是「因为用了 PRNG」坏掉的，坏在**没种子、没入档、没隔离**。
- **适用边界**：平时随机多、需要并行/分块的世界（通常）→ 哈希；需要顺序抽样的少数系统（突变、轮盘、事件洗牌）→ 单一 `RngStream` 子流，明确入档；联机/回放锁定二者都不依赖渲染/墙钟。
- **裁决建议**（对齐 D-07）：**主哈希、辅子流**——统一用 `hash(worldSeed, 用途, 代, 区域, 物种)` 派生（可再带 `cell`、`tick`/时间桶与用途域；生态内默认无状态）；仅「顺序抽样」用入档 PRNG 子流并在 `Save` 存状态；所有 `rand()`/`Math.random`/`time()` 在 CI 静态检查中列为禁用。每个物种带入 `(代, 区域, 物种)` 维度以支持「关一条规则」的对照实验（草案 04 §8.2 已要求）。**并配套 `Ledger`/`StateHash` 周期性校验**（专题 12）。

### 冲突 7：生态气候耦合做到多深——「静态群系 + 偶发事件」还是「全球碳—氧—温度闭环 / 行星改造」？
- **正方（碳—氧闭环）最强论据**：02 的碳四账本（大气 CO₂ ↔ 生物量 ↔ 埋碳 ↔ 化石燃烧）和 05 的「植被↔全局 CO₂/O₂ + 温室」能产生「低氧高 CO₂ 把碳封成煤/油」「高氧抑制生物量」「雪球—温室逃逸」这样只有长期模拟才有的涌现；`02-gaia-maker:src/planet/biome.rs:128-188`、`src/planet/atmo.rs:89-105`、`05-stella-dei:src/simulation/planet.zig:1402-1453`。
- **反方**：05 的温室项量纲错 10⁹（只约 2 W/m²）、热传导单 tick 比例 ~4×10⁻⁷、O₂ 无消耗方、植被在日/夜净衰减约 0.5%/tick 难自持（`reports/05-stella-dei/DEEP_DIVE_climate_grid_simd_SUMMARY.md` 第 3–7 条）；02 自述量纲级近似、无风带/洋流/季节，且有 RON 冗余键被 serde 静默忽略（`assets/planet.params.ron:126` 键 vs 124 字段 `[已核验摘要]`）。把全球碳循环放进 WorldBox-like 的默认世界，会让「气候不变」的基本盘变得不稳定，还会把每 tick 预算拖入粗格 PDE。
- **中间派**：04/26/25/03 都是「气候静态 + 群系静态」；w01 明确说是一次性生成管线；02 自己也需要 150 周期预热才自洽（`src/planet/new.rs:100-114`）。对上帝沙盒，「气候/生态的长期变化」可以由玩家神力（火、雨、火山、冰期）与慢漂移（群系迟滞）驱动，不需要全球热力学闭环。
- **裁决建议**：**MVP 不做全球碳—氧—气候闭环**，但保留「外部池 / 生态总量」接口：`AtmosphereLedger{CO2, O2, N}` 可为 0 权重（默认关闭），只有「行星改造」模式才开启；若开启，必须（a）固定步长、双缓冲、单位 SI 化并写守恒断言（02 的 `remove_carbon` 成功才允许增长）；（b）用粗格（≥128² 或 256²）算，不逐格；（c）把温室/反照率公式做量纲测试（避免 05 的 10⁹ 错）。生态主循环用「植被量/生物量」作为唯一权威，O₂/CO₂ 是可选派生。

### 对预扫描其他议题与 Q 项的回应（核验状态）
| 编号 | 预扫描表述 | 本专题核验 | 结论/备注 |
|---|---|---|---|
| G18 | Auto-Evo vs 开放式演化 vs 植被功能型 | 已回读 23/24/04/01/02 源码与报告 | 裁决见冲突 1；默认第三方，演化可选且显式种子 |
| G02/G10/G14 | 固定 tick vs 事件驱动；个体 vs 聚合；分频/预算 | 已回读 04 `world.lua:137-148,772-773`、02 `animal.rs:20`、01 `surface.ts:8-24`、06 `plant.rs:13-14` | 裁决见冲突 4；LOD 不得由相机决定（联动专题 06） |
| G06 | 科学模型 vs 程序化 | 本专题只涉生态侧；01 已裁决「轻物理 + 数据表」 | 同意；04/26 的科学叙事超卖（26 无雨影） |
| G12 | 种子+差分 vs 全量快照 | 04 植被/土壤是生成期结果，应入档或可重算；01 有生成指纹 | 生态动态字段（recover/grazed/存量/账本/RNG）必须全量分区快照，不可只存种子 |
| Q4 | 23 Auto-Evo 非确定度 | `CalculatePopulation.cs:69` 实锤 `new XoShiRo256starstar()` | 已核验：非确定；若进核心回放必须改造 |
| Q5 | 02 civ 缺陷/死配置 | 摘要与 REPORT 已列（`civ.rs:176-197`、`misc.rs:118-121`、`biome.rs:196` 冗余键） | 仍为静态核验，未运行复现 |
| Q6 | 04 疑似缺陷 | `recalculate-biomes.lua:18-109` 无 break 已回读；`plant-simulation.lua:155-156` 用 sand 判 clay 已回读（静态事实） | 已核验 2 项；其余（覆盖累加、条件错等）仍为静态推断 |
| Q14 | 26 雨影/死代码 | 26 `precipitation.py:31-109` 无 elevation/风向（专题 01 已核）；`"bare rock"` 无注册（`biome.py:111`） | 已核验；不得引用 26 为「雨影实现」 |
| Q18 | 06 RNG / 相机 LOD | 06 `camera.rs:30-42` + `sim.rs:1356-1367` 联动专题 06 已确认 | 已核验；自研 LOD 必须逻辑化 |
| C07 | 群系表加载顺序即优先级 | 04 实际是「后匹配覆盖前者」，列表顺序语义与注释相反 | 已核验；D-07 裁决为「后者覆盖」：表序即优先级、无 break、`rocky-wasteland` 首位兜底；04 草案「第一匹配」写法须改 |
| C23 | 演化放后台、小候选、剪枝 | 23/24 支持，代价是不可复现与成本 | 同意；仅作为可选层 |

## 算法与数据结构速查

### 0. 核心数据结构（可直接落成 Rust 类型）
```rust
// —— 热层 TerrainBase：CONTRACTS-R0 v0.1 §C-01（= A-01 / D-01）唯一权威；12 字段零填充 16 B ——
// 字段顺序与偏移固定；任何新增字段须先改 R0 注册表并递增版本（KiB 预算不接受运行时漂移）。
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TerrainBase {
    pub biome: u8,      // offset 0      BiomeId（生成期单标签；0..BIOME_COUNT）
    pub resource: u8,   // offset 1      高 4 位矿种/资源类型（0=无），低 4 位丰度 0..=15（C-01/H-02A）
    pub elev: i16,      // offset 2..3   床面高程，分米（dm）；海平面=0
    pub water: u8,      // offset 4      基准水深，分米；0=陆，>0=水体（淡水靠 flags.FRESH）
    pub moist: u8,      // offset 5      权威湿度 0..=255；不存季节瞬态（shadow 为派生，经 climate 写回）
    pub temp: i8,       // offset 6      基准温度 °C；有效温度=ClimateGrid 季节项+lapse+局部项，不回写
    pub veg: u8,        // offset 7      非树植被量 0..=255
    pub tree: u8,       // offset 8      树高（米，0=无树）
    pub flags: u8,      // offset 9      位域：0 FRESH /1 BRACKISH /2 SNOW /3 BRIDGE /4 SPARE4 /5 ROAD /6 LAKE_OUTLET /7 SPARE7；不再含火/冰位
    pub flow_dir: u8,   // offset 10     高 3 位=下游方向 D8(0..7)，低 5 位=河流等级 flow_level(0=无下游,1..31)；禁止 8<<5
    pub state: u8,      // offset 11     位 0-1 fire(0无/1燃烧/2焦土) | 位 2-3 ice(0无/1薄冰/2厚冰) | 位 4-7 stage(0稳定,1-7退化深度,8-15恢复阶段)
    pub owner: u32,     // offset 12..15 领土实际控制者 RealmId（0=无主）
}
const _: () = assert!(core::mem::size_of::<TerrainBase>() == 16);
const _: () = assert!(core::mem::align_of::<TerrainBase>() == 4);

// —— EcoDynamic：64×64=4096 格按块懒分配；基础 2 B/格（grazed + recover），可选第 3 字节 aux ——
pub struct EcoDynamic {
    pub grazed: [u8; 4096],   // 采食压力 0..=255，每 10 tick 衰减 1
    pub recover: [u8; 4096],  // 恢复剩余季度 0..=255（最大 5 年=20 季，100 tick/季）
}
// 派生层（不入热层、不入档、不入 world_hash）：shadow: Vec<i8>（1 B/格，读档/编辑后全图 sweep 重建，
// 编辑时用 new−old 差分并在 flush 前保留旧值）；NPP/承载力粗格 u16（或每 4×4 格）；river_flow 已删除，
// 由 flow_dir 等级 + RiverClass + gen_t 现场查表。Burns: BTreeMap<Cell, BurnState> 与 state.fire==1 一一对应。

// —— 群系规则表（数据驱动；按表序匹配、后者覆盖前者〔D-07〕；priority 单调不减，第 0 条为无条件兜底）——
pub struct BiomeRule {
    pub id: u8, pub name: String, pub priority: i16, // 加载期断言 priority 唯一且随表序单调不减
    pub min_temp: f32, pub max_temp: f32,
    pub min_rain: f32, pub max_rain: f32,
    pub min_elev: f32, pub max_elev: f32,
    pub min_slope: f32, pub max_slope: f32,
    pub min_soil: f32, pub max_soil: f32,
    pub min_veg: f32, pub max_veg: f32,
    pub base_moist: u8, pub fuel: u8, pub seed_bank: f32, pub regen: u8,
    pub degrade_to: Option<u8>, pub degrade_moist: u8, pub years_to_mature: u8,
    pub albedo: f32, pub habitability: f32, pub development: f32,
    pub transition_time_cycles: u32, // 0 = 不参与运行期相变
}

// —— 物种/功能型 ——
pub struct PlantFunctionalType { pub id: u8, pub base_growth: f32,
    pub water: (f32, f32), pub nutrient: (f32, f32), pub light: (f32, f32),
    pub depth: (f32, f32), pub temp: (f32, f32), /* floor..ceil + 段外指数 */ }
pub struct SpeciesDef { pub id: u16, pub kind: SpeciesKind,
    pub habitat: Vec<(u8, f32)>,        // (biome, weight)
    pub temp_fit: (f32, f32, f32),      // (min, opt_lo, opt_hi) 梯形
    pub moist_fit: (f32, f32, f32),
    pub diet: Vec<FoodItem>,            // Prey(SpeciesId) | Plant(PFT) | Detritus
    pub capacity: (f32, u32),           // per_cell, global_cap
    pub reproduce: (f32, f32, f32),     // gestation, litter, density_cap
    pub trophic: u8,                    // 加载期图计算校验
}
```

### 1. 群系分类：有序谓词 + 后者覆盖（D-07）+ 首位兜底（伪代码）
```text
fn classify_biome(cell_features, rules /* 表序=优先级，priority 单调不减；rules[0] 为无条件兜底（rocky-wasteland） */) -> BiomeId:
    // 先缓存一次该格的气候/坡度/土壤/植被特征，避免 04 式 42 次重复插值 [04 RESEARCH]
    let mut biome = rules[0].id          // 首位 fallback：不检查条件，先赋默认（滩岩荒野/裸岩）
    for rule in rules[1..]:             // 从前往后逐条；不写 break —— 后者覆盖前者（D-07 / songs-of-foss 语义）
        if rule.min_temp <= f.temp <= rule.max_temp
           and rule.min_rain <= f.rain <= rule.max_rain
           and rule.min_elev <= f.elev <= rule.max_elev
           and rule.min_slope <= f.slope <= rule.max_slope
           and rule.min_soil <= f.soil_depth <= rule.max_soil
           and rule.min_veg <= f.veg_cover <= rule.max_veg:
            biome = rule.id             // 最后匹配者生效（列表越靠后越特化）
    biome                               // 恒有定义：rules[0] 保证结果非空
```
- 参数/数据：`temp` ℃、`rain` mm/月、`elev` m、`slope` m/邻格、`soil_depth` 0..=10、`veg_cover ∈ [0,1]`。
- 稳定性：所有阈值用 `f32` 但比较前统一量化（避免 `NaN`，`NaN` 一律 fail）；`priority` 唯一且随表序单调不减（否则加载报错），`rules[0]` 必须为无条件兜底且可达；可选 `soft_presence` 另行计算（见 §6），不改 `biome u8`。
- 复杂度：O(N·R)，R≈30–42；在 1,004,672 格 × 42 规则约 4×10⁷ 次比较，生成期一次可接受；运行期只在「显式重算作业」时跑。

### 2. 植被功能型乘子 + 60000 软上限归一（04 式，参数化）
对每个陆地格（冰/极寒 kill 置 0）：
```text
Te_ann   = (janT + julT) / 2
seasonal = (min(janR, julR) / max(janR, julR)) ^ 1.75        // 仅针叶/阔叶乘
perm     = perm_from_texture(sand, silt, clay)               // 04: 2.5 基底，砂>0.15 扣≤2，粉砂>0.85 扣≤0.25，黏土>0.2 扣≤1.25，/2.5
water    = annual_rain * perm
nutrient = minerals * temp_soil_factor + soil_organics
soil_org = 0.015 * aeration * sunlight * (water/60) * temp_soil_factor * (depth/3)^0.75
for pft in [shrub, grass, conifer, broadleaf]:
    mult = f_water(pft, water) * f_nutrient(pft, nutrient) * f_light(pft, sun)
         * f_depth(pft, depth) * f_temp(pft, Te_ann - permafrost_threshold)
         * (pft in {conifer, broadleaf} ? seasonal : 1)
    value[pft] = base_growth[pft] * mult * kill[pft]     // base = 30000/40000/30000/50000
total = Σ value
if total > 60000:  for each pft with value > 60000: value += (value-60000) ^ sqrt(1 + 0.025*(value-60000)/60000)
share[pft] = (total < 60000) ? value/60000 : value/Σvalue; 若 Σshare>1 再按比例归一
runtime (每月/季/年): v[pft] += (share[pft] - v[pft]) * r    // r=0.005/月；r 必须来自数据表
```
- 单位/范围：`value` 为无量纲权重，`share ∈ [0,1]`；`soil_organics` 与 `minerals` 同尺度；`temp_soil_factor = clamp(Te_ann, −20, 30)/50`（04 的偏移写法）。
- 稳定性注意：`f_*` 在 `(0, floor)` 段用 `(x/floor)^k` 时 `x=0` 得 0（合理）；但 `floor` 为 0 会除零，加载期断言 `floor > 0`；`x > ceil` 用「封顶 × 幂衰减」避免无限增长。**必须显式检查 sand/silt/clay 三个通气分支各自用自己的变量**（04 的 `plant-simulation.lua:155-156` 误用 sand 判 clay，是实锤静态 bug）。
- 复杂度：O(N × 4 × 5) ≈ 2×10⁷ 次乘加，生成期一次；运行期仅活跃块。

### 3. 顶极群落 + 扰动恢复（哈希 + 状态位；融合 01 与草案 04）
```text
// 顶极：不落盘，按 biome + 位置哈希推导（01）
fn climax(cell, day) -> (shrubs: [PlantId], trees: [PlantId]):
    let biome = terrain.biome[cell]
    let rule = planting_rules[biome]                  // 该群系允许的植物槽
    for (k, slot) in rule.enumerate():
        let h = hash01(worldSeed, Purpose::Climax, gen, region, species=slot.id, CLIMAX_SALT + k*7, col(cell), row(cell))
        // slot 自带温度上下限、木/灌类型、间距；用 h 与温度过滤、按间距放置
        ...
    return (shrubs, trees)

// 状态（按 CONTRACTS-R0 §C-01/STATE、W-01）：
//   state.fire  = 位 0-1：0 无 / 1 燃烧（必须与 Burns 同格条目一一对应）/ 2 焦土
//   state.ice   = 位 2-3：0 无 / 1 薄冰 / 2 厚冰（唯一冰厚来源；flags.SNOW 只是雪盖）
//   state.stage = 位 4-7：0 稳定 / 1-7 退化链深度 / 8-15 恢复阶段（ECOLOGY 唯一写入）
//   EcoDynamic.recover = 剩余恢复季度 0..=20（≤5 年，100 tick/季）；EcoDynamic.grazed = 采食压力 0..=255
fn on_disturb(cell, cause):
    if cause ∈ {Fire, Lumber, Build, Magic}:
        if cause == Fire: state.fire = 2                 // 仅 FIRE 写 state.fire（焦土）；燃烧中=1 且同步 Burns；其他扰动只改 stage/recover
        let seeded = hash01(worldSeed, Purpose::SeedBank, gen, region, species, cell, season) < biome.seed_bank
        eco.recover = seeded ? min(biome.years_to_mature * 4, 20) : 0   // 剩余季度（上限 20，契约冻结）
        state.stage = seeded ? 8 : 1                     // 8-15 恢复阶段 / 1-7 退化深度
        // 0 且未留种：地表退化到 biome.degrade_to；若 >0 则按曲线长回
        mark_active(chunk(cell))
fn yearly_or_quarterly(cell):                            // 每季（100 tick，SEASON 边界）
    if eco.recover > 0:
        eco.recover -= 1
        state.stage = 8 + ((20 - eco.recover) * 7 / 20)  // 8..15 恢复阶段推进
        grow_veg(cell, progress = 1 - eco.recover / max(1, min(biome.years_to_mature * 4, 20)))
        if eco.recover == 0: state.stage = 0             // 回稳（体积/高度由 VEGETATION 补齐；焦土 state.fire 由 FIRE 达标后清 0）
    else if 6 格内有成熟同类林 && hash01(worldSeed, Purpose::WindSeed, gen, region, species, cell, season) < 0.10:
        eco.recover = min(biome.years_to_mature * 2, 20); state.stage = 8
    if state.stage in 1..=7 && 连续 2 季 moist < degrade_moist: biome = degrade_to       // 迟滞
    if 已退化 && 连续 2 季 moist >= degrade_moist + 20: biome = upgrade_to
```
- 参数：`seed_bank`（针叶 0.60、阔叶 0.45、雨林 0.35、草甸 1.0…草案 04 §4.1）、`LONGEST_RECOVERY_DAYS=72`（01 上限）、`SHRUB_SCORCH=0.55`、`TREE_SCORCH=0.25`、补种概率 0.10/季（草案）；`state` 2 bit 保留码 3 永不写入（C-01/STATE）。
- 稳定性：`recover` 是 u8 剩余季度，契约冻结上限 20 季（5 年），`years_to_mature` 先 clamp 再×4；`state` 按位分属写入者（火：FIRE、冰：CLIMATE、stage：ECOLOGY，C-01 §1.6）；`state.fire==1` ⇔ `Burns` 同格条目（读写事务内断言）；哈希用 `worldSeed` + `(代, 区域, 物种)` + `cell`，不要用 `tick` 以外的可变状态（否则读档后不同）；恢复扫描用 `recovering: CellSet`/活跃块 + 每帧 visit budget（01）。
- 复杂度：扰动时 O(1)；恢复期 O(#recovering × budget)。

### 4. 承载力：NPP → 觅食/能量 → 种群（04 + 23 + 02 混合口径）
```text
// 生产层（04；每 tile 生成期一次，运行期仅对变化格/月重算）
Te  = (18*T_warm - 10*T_cold) / (T_warm - T_cold + 8)
w   = 1 / (1 + exp(-0.2 * (Te - 10)))
pp  = w * (0.5*grass + 0.4*shrub + 0.3*broadleaf + 0.2*conifer)
wood= w * (0.3*conifer + 0.2*broadleaf + 0.1*shrub)
game= 0.125 * (pp + wood);  pp *= 0.875;  wood *= 0.875
fp  = 0.5 / (1 + exp(-10 * (shrub+broadleaf)/(flora_total) - 0.5))  // 注意括号与 04 一致
fruit = pp * (0.25 + fp);  seeds = pp * (0.75 - fp)
marine: shell/fish 由 w_mar = 0.75/(1+exp(-0.125*(Te-16))) 分配；fungi = net*0.125
Region.foragers_limit = Σ_net_pp
// 分布层（每物种每格容量）
cap_temp = trapezoid(sp.temp_fit.lo, sp.temp_fit.hi, 5.0, T)
cap_moist= trapezoid(sp.moist_fit.lo, sp.moist_fit.hi, 5.0, M)
cap_veg  = clamp(veg / sp.veg_max, 0, 1)
cap      = max(ε, cap_temp*cap_moist*cap_veg*biome_match) * sp.per_cell
// 能量层（可选，23 式）
newPop   = energy_share / individual_cost
if newPop < MIN_VIABLE_POP: newPop = 0
```
- 参数：`0.5/0.4/0.3/0.2`、`0.125`、`0.875`、`0.25/0.75`、`Te` 公式、`trapezoid` 核心 ±5°C 均来自 04/02；`MIN_VIABLE_POP=5`（23 `Constants.AUTO_EVO_MINIMUM_VIABLE_POPULATION`）、动物存量灭绝阈值 `0.04`、`growth_speed=0.01`、`growth_speed_max=0.2`、`animal_sim_interval=5`、`cap_max_biomass=12.5`、`cap_max_fertility=30`（02）。
- 单位/范围：`Te` ℃、`w ∈ (0,1)`、`pp/wood/game` 为「热量权重/季/格」；`foragers_limit` 与人口换算系数必须同表；`per_cell` 是「每格容量权重」，`per_cell × 格数` 必须 ≥ 1（草案 §10.4 校验）。
- 稳定性：`T_warm == T_cold` 时 `Te=(18W−10C)/8` 有定义；`flora_total=0` 时 `fp` 不计算（04 已保护）；`trapezoid` 避免硬 0（核心外给斜坡或 ε），防止乘积断崖。

### 5. 动物存量 Logistic + 拥挤分裂 + 灭绝（02 式；运行期每 5 周期）
```text
for each tile p, each size slot with Animal{id, n}:
    cap = (is_land ? clamp(biomass / 12.5, 0, 1) : clamp(fertility / 30, 0, 1))
        * cap_temp_trapezoid * cap_o2_trapezoid(size) * settlement_effect
    ratio = n / cap;  dn = clamp(g * ratio * (1 - ratio), -g_max, g_max)   // g=0.01, g_max=0.2
    n = min(1.0, n + dn);  if n < extinction_threshold(0.04): remove; continue
    cr = congestion_5x5(p, same=1.0, other_same_habitat=0.2)
    if hash01(worldSeed, Purpose::Fauna, gen, region, species=id, p.x, p.y, tick/5) < clamp(0.7*(0.6*n - cr), 0, 1):
        pick neighbor in 8 dirs with habitat match && can_override && cap>threshold
        n /= 2; place copy at target
    if hash01(worldSeed, Purpose::Fauna, gen, region, species, p.x, p.y, (tick/5) ^ KILL_SALT) < clamp(0.02*(cr - 0.65), 0, 1): remove
    // 迁移：以 animal_move_weight=0.2 选 8 邻，接受概率 clamp(cap_dest/(cap+ε),0,1)
```
- 复杂度：O(N × 尺寸槽 × 邻域) 每 5 周期；N=1024² 时每周期约 2×10⁵ 格，分摊到 5 周期可接受；若再多物种，改用「邻域增量」。
- 稳定性：`cr` 需读旧写新/双缓冲或串行局部格；`n` 用 `f32`，`cap=0` 时直接 `ratio` 置 0 并跳过；随机全部用 `hash(worldSeed, 用途, 代, 区域, 物种, ...)` 而非全局 RNG。

### 6. 火蔓延概率 + 熄灭 + 种子（草案 04 + 01 修正）
```text
// 每 tick，仅遍历 Burns 活跃集（按稳定顺序）
for cell in burns.sorted():
    for k, nb in neighbors8(cell):
        if !in_bounds(nb) || burns.contains(nb): continue
        if k >= 4 && !corner_passable(cell, nb): continue
        f = fuel(nb); if f == 0: continue
        w = wind_factor(cell, nb, wind_at(nb))            // downwind 3.0, cross 1.0, upwind 0.3, diag ×0.7
        slope = clamp(exp(1.5 * slope_influence * rise), 0.4, 3.0)   // 01 的上坡加速
        p = 0.08 * (f/255)^1.5 * w * slope * (1 - moist/255) * (1 - grazed/512)
        if hash01(worldSeed, Purpose::Fire, region, nb.x, nb.y, k, tick) < p: pending.push(nb, intensity)
    // 燃料消耗：left -= 1; veg -= burn_rate; tree 每 4 tick -= 1; 4 邻 heat += 4, moist -= 6
    if left == 0 || water(nb) > 0 || icy(nb): burn_out(cell)   // icy(nb) := state.ice != 0（读 state，不读 flags）
// burn_out: state.fire=2（焦土）; veg=0; tree=0; seeded = hash01(worldSeed, Purpose::SeedBank, gen, region, species, cell, season) < biome.seed_bank
//           state.stage = seeded ? 8 : 1; eco.recover = seeded ? min(years_to_mature*4, 20) : 0; 若失败则 biome = degrade_to
```
- 参数：`0.08` 基础概率、风向 3.0/1.0/0.3、斜角 0.7、上坡 `exp(1.5·slope)` clamp 0.4–3（01 `fire.ts:304-331`）；`HEAT_RETENTION=0.99`、`ignitionThreshold = 0.3*ignitionMultiplier*coldResistance*moistureResistance/flammability`（01 `fire.ts:386-401`）可作为 `left` 的替代实现；`rain_extinguish=0.5`、`moist += 40`（草案）。
- 稳定性：`pending` 合并后再写入，避免同 tick 顺序依赖；`hash01` 的 key 不含循环变量以外的可变状态；`burnMultiplier = (0.75 + 0.5*drought)/burnDuration`（01 `fire.ts:158`）应按 tick 时长缩放，避免倍速改变燃烧速率。
- 复杂度：O(B × 8)，B=活跃燃烧格数；休眠块不扫。

### 7. 疾病与蝗灾事件（自研模板；02 疫病 + 存量模型）
```text
// 疫病（聚落级，参考 02 plague.rs）
struct PlagueEvent { stage: u8, start_pos: Coords, target_pop: f32, cured_per_settlement: Map<SettlementId, bool> }
on_trigger(seed, tick, settlement):
    if roll < base_prob * density_factor * trade_factor * season_factor: start_plague(settlement)
each_tick_or_day:
    for settlement in infected:
        target = pop0 * (1 - lethality[stage])
        pop -= (pop - target/2) * speed[stage]
        if pop < target: cured[settlement] = true; pop = target/2
    if elapsed > infection_limit_cycles: end; choose next largest uninfected settlement (工业时代后) to seed stage+1
// 蝗灾（无参考实现，自研建议）
struct LocustSwarm { cell: Cell, n: f32, heading: Dir, remaining_days: u16 }
daily:
    for swarm: n *= (1 + growth * f(rain, temp, veg)); if n < 1: remove
        if n > threshold: split/move along wind to neighbor with max veg
        for cells within radius: veg -= bite*n; grazed += 96; if 农田: crop_loss += ...
        mortality = rain_kill(rain) + cold_kill(temp) + (if 天敌/药喷) → n -= ...
```
- 参数：02 的 `plague_list[i]` 阶段表（lethality、infection_limit_cycles、base_lethality_speed）；蝗灾的 growth/bite/迁移阈值全部放 RON；干旱因子 `drought` 可复用 01 的 `climate.drought`。
- 稳定性：蝗群数量用 `f32` 并 clamp；所有概率哈希化；事件入 `EventLog` 带 `event_id` 便于叙事与调试。

### 8. 物种账本与不变量（草案 04 §6 + 02/23 灭绝阈值）
```text
opening + births + released + immigrated = closing + harvested + predated + starved + aged
         + environment + culled + accident + emigrated
assert closing == census;  assert 每具尸体 initial == eaten + decayed
assert veg ≤ max_veg; assert bucket_overflow == 0; assert 群系可达覆盖 > 0
```
- 时机：每年切换、读档后、`wb_headless eco-check`；旧档缺账本走 `LedgerRebuilt` 而不覆盖原档；每个物种独立 salt，便于做「关闭某条规则」的对照实验。

## 选型决策树 / 决策矩阵

### 按场景推荐
| 场景 | 群系 | 演替/植被 | 承载力/物种 | 手态代演化 | 事件 | LOD/频率 |
|---|---|---|---|---|---|---|
| 小规模原型（512²、30 种、单机） | 有序谓词表 + 后者覆盖 + 首位兜底（D-07/04）+ 缓存特征 | 4 PFT 乘子 + 月度弛豫（04）；或 01 式哈希顶极 + 留种 | 每格 cap = habitat 梯形隶属 × per_cell（草案 04 修正）+ 区域聚合；NPP 只算一次 | 不做 | 火（草案 04/01）+ 聚落级疫病（02 模板） | 每 tick 活跃火/热；每 10 tick 植被/水（活跃+半活跃）；每年账本 |
| 中等单机（1024²、40+ 种、可 Mod） | 同上 + 可达性/单调性测试；软混合用于派生权重 | 哈希顶极 + `EcoDynamic{recover,grazed}`；退化迟滞 02 式（按季） | NPP → 8 类觅食 → `foragers_limit`（04）；区域缓存（物种×区域，版本失效） | 可选「Miche-lite」每季后台评估，显式种子 | + 蝗灾（自研）+ 火山/核爆（02）+ 火烧群系强制切换（02） | 多速率表入 `ecology.ron`；活跃块集合；错峰相位哈希；预算封顶 |
| 大规模/多人（2048²、流式、权威主机） | 群系存 `TerrainBase`；生成期按区块流式分类；锁定优先级表哈希 | 顶极哈希零存储；恢复只对激活块；植被弛豫季度 | 区域级聚合/离屏代理（16 `chunk_res` + 周转变换）；视野内个体提升 | 只对离屏「物种/斑块」做后台批量；不入回放主循环 | 事件只在离屏汇总层定期掷骰，进入视野时物化 | 服务器权威 + 事件增量；「过往区块」用趋势参数而非逐格模拟（18/16 式） |
| Web/GPU | 生成期 CPU 分类；渲染只读 | 同中等；GPU 只做视觉（植被/颜色），不跑规则 | 可 GPU 做大批量评分（24 式）但随机需种子化、结果需回读 | 不推荐在主循环 | 同中等 | 固定 tick 子集；Web Worker 内模拟（01 式）；活跃块 |

### 决策树（文字版）
1. 是否会在运行期改变气候/群系？**否**→ 生成期分类 + 静态表；**是**→ 生成期分类 + 显式「重算作业」或迟滞相变（`mean_transition_time` 80–200）。不要每 tick 重查 42 条规则。
2. 是否需要「森林被烧/砍后永远退化为草原」的失败分支？**是**→ 保留 `recover` + 留种位（草案/01 混合）；**否**→ 只要哈希顶极（零存储）。
3. 是否要「物种代际演化」玩法？**否**→ 功能型 + 存量 + 承载量；**是**→ 后台 Miche-lite + 显式种子，作为独立模式，不参与默认回放。
4. 世界 > 512²？**是**→ 活跃块 + 分频 + 错峰；**否**→ 可先全图 10 tick 一次。
5. 是否要生态驱动经济/人口？**是**→ 实现 `NPP → foragers_limit → 人口上限` 单向接口 + 定居点回压；**否**→ 至少把 `foragers_limit` 作为派生字段留给以后。

## 避坑清单

1. **群系「先匹配者胜出」的误读与遮蔽** — 04 `recalculate-biomes.lua:18-109` 无 `break`，实际「后匹配覆盖前者」，而 `biomes-loader.lua:429-472` 的载荷顺序让人误以为先匹配；改列表顺序会改变所有群系分布。代表：04（主报告 §3.7 曾写反）。规避：按 D-07 采用「后者覆盖」（表序从前往后、最后匹配者胜出、不提前 break），`rocky-wasteland` 恒为首位无条件兜底，加载期断言 `priority` 唯一且随表序单调不减 + 可达性测试（列出每群系在标准种子集的覆盖率）。
2. **不可达群系/未注册群系** — 04 的 `bog/marsh/swamp` 以 `has_marsh` 为条件，而该字段只初始化为 false；26 的 `"bare rock"` 无注册类，会在序列化/绘制时抛异常。规避：加载期枚举每个群系的统计学覆盖并 `panic!`；默认兜底必须注册。
3. **功能型乘子的「错列」bug 与默认值语义** — 04 `plant-simulation.lua:155-156` 在 `if sand >= sand_max` 分支里计算 `clay_aeration_loss`（应比较 clay），且 `shrub_soildepth_floor`/`conifer_soildepth_floor` 在超阈时被直接赋成乘子、缺省为 1，与阔叶写法不一致（`:229,:343` `[静态核验]`）。规避：每个乘子独立函数 + 表驱动 + 属性测试（clay 超阈必须使 clay 损失非零、sand 超阈不得影响 clay）；乘子默认 1 与「低于 floor 的幂函数」语义写进注释/测试。
4. **运行期未种子化随机** — 04 混用 `love.math.random` 与 `world.rng` 且存档无 RNG/版本；02 `Sim.rng` 不存档；23 `new XoShiRo256starstar()`；24 主机 `rand()`；21 `js_sys::Math::random()`；07 `time(nullptr)` 播种；09 `Tile::ResetType` 全局随机。后果：同种子不同结果、回放/联机失效。规避：CI 静态检查禁用 `rand()/Math.random/thread_rng/time()`；生态概率全部 `hash(worldSeed, 用途, 代, 区域, 物种, cell/id, tick)`（D-07）；顺序抽样用入档子流并测「同 seed 双实例逐 tick 哈希」。
5. **全图每 tick 扫描 / 每格建对象** — 01 作者自述 10Hz 下 40 万格全扫不可行；04 `recalculate-biomes` 每格 42 次气候插值；02 `sim_animal` 每 5 周期全图串行但靠 128×64 小图；06 每 tick 全表扫描亦可能成为瓶颈（`Sim::tick` 顺序写死）。规避：活跃集/活跃块 + 分频 + 错峰 + 预算；先缓存特征再匹配；用 SoA + 紧凑索引。
6. **并行写共享场/邻居** — 05 的 `newTemperature[邻居]`、`newWaterMass[target]` 读-改-写无同步导致写-写竞争；04/02 的 `par_iter_mut` 也对 `tile.biome` 等就地写。规避：`EcoDynamic` 按块独立、扩散/存量读旧写新 + 双缓冲、提交阶段串行；并行闭包内不建 RNG、不读全局可变状态。
7. **隐含阶段顺序** — 02 `update_civ_energy` 用上一周期环境，`sim_civs` 又读本周期生物量，形成半周期滞后；`advance` 的 12 句顺序是隐性契约。规避：把「生态→文明」输入写成显式上一期快照 + 版本号；系统阶段写成依赖表（专题 04/05）。
8. **把采样当「一次抽签」用到 dt** — 09 的 `1/(25·60·2)` 抽签、04 的月槽错峰在倍速/暂停下的时间语义要明确；16 错峰必须配累计 dt/离散概率。规避：倍速=每真实秒多跑 tick，不改 dt；跳帧用 `1 - (1-p)^dt` 或累计 dt；抽签使用逻辑 tick 计数。
9. **容量乘积断崖与单位混用** — 草案 04 的 5 因子乘积任一为 0 则 cap=0；04 `foragers_limit` 是热量总量而非人口；02 的 12.5/30 只适用于其自身量纲；26 的 world units 非物理单位。规避：梯形隶属 + ε 下限；表内写单位；对每个「上限/阈值」做量纲与单调性测试。
10. **NPP 系数漂移与冗余配置** — 04 的 0.5/0.4/0.3/0.2/0.125/0.875/÷60 与 02 的 RON 126 键 vs `SimParams` 124 字段（被 serde 静默忽略）；02 `ConstantDist` 区间笔误 `mean-d..=mean-d` 使阈值恒为常数（`misc.rs:118-121`）。规避：`deny_unknown_fields` + 表校验 + 单一数据源常量生成。
11. **火/燃烧时长随倍速漂移** — 01 以 `seconds` 驱动 `consumption = burnMultiplier × intensity × seconds`，但若在分频跳帧里直接用固定 tick 数会改变燃烧速度；06 的 `LONG_TICK` 是 2000 tick 长跳，必须按 `per_tick × LONG_TICK` 计算（`plant.rs:193-197` 正确示范）。规避：所有速率×dt 或×周期长度，显式写单位。
12. **植被弛豫只覆盖定居省** — 04 仅 `settled_province` 的 tile 做月度更新，未定居区永远停在生成值（`world.lua:405-420`）。对 WorldBox-like，玩家可在任何地方放火/种树/改地形。规避：改为「活跃/半活跃块 + 年度轮询」，或对扰动格标脏进入 `recovering`。
13. **病/灾「有规则无入口」** — 02 的 `cause_plague_random` 是空函数、`at_war_with` 无写入入口（T118 同型）；蝗灾全库零实现。规避：每个事件必须有唯一触发入口 + 调度/概率表 + 存档字段 + 可观测计数器（`PlagueStarted/Ended`、`LocustStarted/Ended`），并用端到端测试驱动一次。
14. **软混合的除零与 NaN** — 03 的 `GenerateTerrainBiomes` 若所有 biome presence 均 ≤0，`totalBiomePresence=0` 时 `absPresence/total` 会产生 NaN；02 用 `NaN` 当非海格哨兵（`heat_transfer.rs:141`）也是坏味道。规避：为每格保证至少一个兜底 biome（presence>0），用 `Option`/`bool` 代替 NaN 哨兵，对 `f32` 加 `is_finite` 断言。
15. **把「科学模型」的宣称当实现** — 26 README 宣称雨影而 `precipitation.py` 全文不读高程/风向；05 温室项量纲错 10⁹、热传导几乎无效；02 无风带/洋流/季节；04 的板块在无源码 DLL 内（仅 50 个参数可见）。规避：引用前回代码；蓝图只写「机制名 + 锚点 + 已知局限」，不写「真实物理」。
16. **水域连通/枯水期的被困爆量** — 草案 04 的连通分量与鱼群「被困一侧密度升高」若没有「季节最大水量」与「连通重建脏标记」，会在枯水期把整湖鱼算到一个小分量里；02 的 `water.rs` 海平面二分 + 融雪、16 的河流体积流量是参照。规避：连通分量变更时标脏重建、按分量容量分配、对「困鱼」给上限与恢复。
17. **演化/ Auto-Evo 进主回放** — 23 的 `new XoShiRo256starstar()` 与 24 的主机 `rand()` 不可复现；若把可选代际演化挂进默认 tick，回放/联机将静默漂移。规避：演化作为独立后台任务/模式，固定种子 + 存状态；不进入默认回放的状态哈希范围（在 `StateHash` 中显式声明排除字段）。

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

### Must（P0–P1，先做「一条可验证的生态链」）
| # | 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|---|
| M1 | 群系数据表 + 后者覆盖/首位兜底 + 可达性测试 | `biomes.ron`：每群系一条 `BiomeRule`（温度/降水/海拔/坡度/土壤/植被范围 + 表序 `priority` + `degrade_to` + `fuel/seed_bank/regen`）；按 D-07「后者覆盖」匹配（从前往后、最后匹配者胜出、不 break），表首 `rocky-wasteland` 为无条件兜底；加载期校验 priority 唯一且单调不减、兜底存在、`degrade_to` 无环；固定 12 个种子生成后统计每群系覆盖率并断言 >0 | `04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-472`、`sote/game/ecology/recalculate-biomes.lua:18-109`；`26-worldengine:worldengine/simulations/biome.py:10-116`；`25-fantasy-map-generator:src/model/physical/biomes-generator.ts:150-156,272-288` | 2–3 人日；风险：阈值需用真实气候分布校准（先跑热图，不要凭空写） |
| M2 | 植被功能型 + 月度弛豫 + 火后演替/留种 | `plant_types.ron` 定义 3–4 个 PFT（base_growth、5 维 floor/ceil、季节雨惩罚）；生成期算 `ideal_share`；运行时 `veg += (ideal−veg)×r`（r 入表）；`EcoDynamic{recover,grazed}` 懒分配；火后 `seed_bank` → `recover` → 周围成熟林补种；顶极可先用 01 哈希推导，不存列表 | `04-songs-of-foss:sote/game/ecology/plant-simulation.lua:38-86,190-232,438-500`、`sote/main.lua:96`、`sote/game/entities/world.lua:405-420`；`01-ashfolk:src/simulation/nature/succession.ts:24-32,72-124,180-211` | 4–6 人日；风险：04 式乘子参数多，先做 2 类（草/树）验证再扩 4 类；避免 04 的 aeration 错列与 default 1 语义 |
| M3 | 物种账本 + 承载力 NPP/栖息地双口径 + 灭绝阈值 | 先做「草→兔→狼」：`SpeciesDef`（栖息地梯形隶属、食谱、capacity、reproduce）；`NPP → 每类觅食产出 → Region.foragers_limit`；存量 n∈0..1 走 Logistic + 5×5 拥挤 + 每 5 周期；`Ledger` 每年 check；`n<0.04` 灭绝、再引入 1%/年 | `04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:79-148`、`sote/game/ecology/carrying-capacity.lua:14-23`；`02-gaia-maker:src/planet/animal.rs:20,44-120,189-235`、`assets/planet.params.ron:198-211`；`23-thrive:src/auto-evo/simulation/MichePopulation.cs:383-445` | 4–6 人日；风险：概率/单位校准；务必用 `hash` 不用全局 RNG |
| M4 | 多速率表 + 活跃/半活跃/休眠块 + 预算 | `ecology.ron` 声明每个过程的周期/相位/预算；`Chunk.active/last_tick`（专题 01 已定）；火/热每 tick 只走活跃集；植被/水每 10 tick（活跃/半活跃）；恢复/退化/群系迟滞每季/年；`recovering` 活跃集 + visit budget；错峰用 `hash(worldSeed, Purpose::Phase, chunk)` | `01-ashfolk:src/simulation/nature/surface.ts:8-24`、`src/simulation/nature/vegetation-growth.ts`；`04-songs-of-foss:sote/game/entities/world.lua:137-148,772-773`；`06-rim-rs:crates/rimworld_sim/src/plant.rs:13-14,170-200`；`16-veloren:rtsim/src/rule/replenish_resources.rs:11-45` | 3–4 人日；风险：跳帧语义（累计 dt/离散概率）与 LOD 不得由相机决定（联动专题 06） |
| M5 | 确定性随机 + 存档 schema | `hash(worldSeed, 用途, 代, 区域, 物种, x, y, tick)`（D-07）+ 少量入档 PRNG 子流；`EcoDynamic`/存量/账本/事件表/群系优先级表的 hash 进 `WorldGenSpec`；保存 `ecology.ron` 版本 + 群系表 hash；禁用 `rand()/time()` CI 检查 | `26-worldengine:worldengine/generation.py:218-233`；`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-991`；反例 `23-thrive:src/auto-evo/steps/CalculatePopulation.cs:69`、`02-gaia-maker:src/planet/sim.rs:97`、`04-songs-of-foss` 运行期随机 | 2–3 人日；风险：哈希跨平台（整数哈希、固定量化） |
| M6 | 生态→文明单向接口（滞后快照） | `RegionSnapshot{foragers_limit, habitability, carrying_capacity, forage_targets}` 每月/季冻结一次；文明只读快照；定居点/农田/砍伐写回植被与生物量上限；不在同 tick 双向读写 | `04-songs-of-foss:sote/game/world-gen/spawn-tribes.lua:52,134-148`、`sote/game/economy/diet-breadth-model.lua:184-238`；`02-gaia-maker:src/planet/biome.rs:284-325` 与 `reports/02-gaia-maker/REPORT.md:334-348`；`25-fantasy-map-generator:src/model/physical/biomes-generator.ts:23-147` | 2–3 人日；风险：02 式半周期隐式滞后，必须显式写入阶段依赖 |

### Should（P1–P2，生态从「能跑」到「有故事」）
| # | 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|---|
| S1 | 瘟疫 + 蝗灾事件 | 瘟疫：全球事件状态机（lethality 阶段、按周期压人口、向最大未感染聚落传播、可治愈）；蝗灾：`LocustSwarm{cell,n,heading,remaining}` 按降雨/温度/植被增长、顺风迁移、取食 `veg −= bite`、写 `grazed`、降雨/低温/天敌/药喷死亡 | `02-gaia-maker:src/planet/plague.rs:46-95`；`02-gaia-maker:src/planet/event.rs:72-145`（事件分派，REPORT 核）；蝗灾=自研（全库零实现，标注） | 3–5 人日；风险：事件入口与可观测性（勿出现 02 空函数） |
| S2 | 砍伐/狩猎/捕鱼/采集写回生态 | 每个取用动作用「产出 + 对植被/存量的扣减」同一事务；人类伐木 `tree → 0, veg −= 40`；狩猎扣猎物 `n` 并写 `harvested`；耕地接管植被；01 的 `ChopJob` 与 09 的库存驱动可作模板 | `01-ashfolk:src/simulation/society/jobs/chop-job.ts:13-21,46-81`；`09-goblin-camp:Source/Mechanism/StockManager.cpp:130-160`；`13-widelands:src/logic/map_objects/tribes/worker_programs/plant.cc:56-116` | 2–3 人日；风险：砍伐者/动物同时扣同一格要单写入口（预留/事务） |
| S3 | 群系迟滞相变（长期气候/神力变化） | 可选 `target_biome`：当相邻/更高 priority 群系条件满足且累计气候偏移超过阈值时，按 `1/mean_transition_time`（80–200 周期，入表）抽样切换；火/核爆/神力可给 `force=1`；默认关闭或只在「行星改造」模式开 | `02-gaia-maker:src/planet/biome.rs:194-265`、`assets/biomes/list.biomes.ron:1-140` | 2–3 人日；风险：与哈希顶极的「瞬间演替」冲突，需要 `recover` 阻挡 |
| S4 | 水域连通分量与枯水 | 按 `depth_class ≥ Shallow` 四邻并查集，季节切换/编辑/结冰标脏重建；鱼/虾/龟扩散限同分量；枯水断开时两侧各自算容量、密度高侧繁殖受抑（「被困鱼群」唯一来源）；薄冰可破裂 | 草案 04 §3.4；`09-goblin-camp` 共享 flow 场（专题 03）；`16-veloren` 河流体积流量 | 2–3 人日；风险：连通重建成本，需脏标记与预算 |
| S5 | 开发/调试工具：群系可达性、生态热图、账本与 Stats | F3 单点面板（温度/湿度/植被/物种存量/承载力/recover/群系规则命中）；年度 CSV（账本 + 每群系覆盖率 + `bucket_overflow`）；固定种子金值；`eco-check` 命令 | `05-stella-dei` 数据视图与 F3 面板（`src/states/play.zig:986-1046`）；`04-songs-of-foss` 地图模式；草案 04 §11 | 2–3 人日；风险：低；收益高（调试与体验双赢） |
| S6 | 「Miche-lite」可选代际演化 | 每季/年后台任务：环境产能 → 硬约束（温/水/O₂）→ 资源/天敌竞争 → `pop = energy/cost` → 灭绝；每代 10–20 个定向候选 + 剪枝；显式 `RngStream` 入档；结果合并到 `gameplayPopulations` 外账本；不进入默认回放状态哈希 | `23-thrive:src/auto-evo/Miche.cs:213-260`、`MichePopulation.cs:383-445`、`AutoEvoRun.cs:78-88,639-668`、`ModifyExistingSpecies.cs:30,361-400` | 1–2 周；风险高：平衡、确定性、与 40 物种表的关系；作为独立模式/原型评估 |

### Nice（P2+，探索性）
| # | 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|---|
| N1 | 全球碳—氧—气候粗格账本（可选模式） | 用 128²/256² 粗格做 `CO₂/O₂/生物量/埋碳` 四账本；`remove_carbon` 成功才增长；碳埋藏按 O₂/CO₂ 查表；只对「行星改造」模式开启；单位 SI + 守恒断言 + 量纲测试 | `02-gaia-maker:src/planet/biome.rs:128-188`、`src/planet/atmo.rs:89-105`、`05-stella-dei:src/simulation/planet.zig:1402-1453` | 1–2 周；风险：05 的量纲事故、02 的粗化近似；非默认 |
| N2 | 群体捕食/狼群/兽群行为 | 复用 01 的 herd/pack：`herd.goal` 随机换点、`huntingPartySize`、`fleeDistance`、`maximumHerdSize`；捕食者在视距内追猎、饥饿驱动；用 `fear` 衰减 | `01-ashfolk:src/content/animals.ts:3-143`、`src/simulation/fauna/fauna.ts:786-830`、`src/simulation/fauna/beast-instincts.ts` | 3–5 人日；风险：个体 AI 与存量模型的双轨统一 |
| N3 | 资源丰度因子 + 轮转回补 | 离屏区块 `res ∈ [0,1]`（玩家挖走按 `max_res` 折算）；`ReplenishResources` 每 tick 轮转 8192 chunk、1 小时回满（可配）；进入视野时按 `res` 概率保留资源方块 | `16-veloren:rtsim/src/data/nature.rs:42-57`、`rtsim/src/rule/replenish_resources.rs:11-45` | 1–3 人日；风险：低；可替代逐格资源再生 |
| N4 | 软混合派生权重（过渡带） | `presence[biome] = Π trapezoid(range)` 归一化，只用于 `foraging_capacity/arability` 派生，不写 `biome u8`；保持至少一个 presence>0（fallback） | `03-worlds:Assets/Scripts/WorldEngine/World.cs:4528-4575,4834-4885` | 1–2 人日；风险：NaN/除零；与单标签显示解耦 |

## 对《新世界盒》生态设计的融合修订（04 章草案）

> 原则：草案 04 的「纯函数气候 + 雨影扫描 + 火蔓延 + 账本 + 承载量」方向正确，本专题只在**证据更强或草案存在缺口**处修订；与专题 01 已裁决的每格预算、优先级语义、确定性分级保持一致。以下 §号均指 `从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md`。

| # | 草案位置/条款 | 证据与问题 | 建议修订（增/改） |
|---|---|---|---|
| R1 | §1.2 每格预算「再 +4 B 共 16 B 触顶」及 state/flags 写法 | 04 的 25 B/格叠加已被专题 01 否决；**CONTRACTS-R0 v0.1 §C-01（A-01/D-01）冻结热层 16 B 零填充 12 字段**：`biome, resource, elev, water, moist, temp, veg, tree, flags, flow_dir, state, owner`（`state` 位 0–1 火 / 位 2–3 冰 / 位 4–7 stage；`flags` 不再含火/冰位；无预留槽字段；`flow_dir` 高 3 位方向、低 5 位河流等级，level=0 无下游）；`EcoDynamic` 64×64 块懒分配（`grazed + recover` 2 B/格，可选 `aux` 3 B）；`shadow`/`river_flow`/`NPP` 为派生 | **改**：04 章按 `〔R0:C-01/H-01..H-12〕` 逐字段重写——火/冰唯一权威为 `state`（燃烧 `state.fire=1` ⇔ `Burns` 同格条目、焦土 `state.fire=2`、`state.stage` 记退化/恢复阶段），`flags` 只留 FRESH/BRACKISH/SNOW/BRIDGE/SPARE4/ROAD/LAKE_OUTLET/SPARE7，删除原预留槽与「state 与 flags 合并/另立」写法；`recover/grazed` 进 `EcoDynamic`；`shadow` 为 `Vec<i8>` 派生（1 B/格，不存档/不入 `world_hash`），`river_flow` 删除改由 `flow_dir` + `RiverClass` 查表；`resource` 保留在热层（R0 口径）；`biome` 匹配按 D-07「后者覆盖」 |
| R2 | §2.3 雨影算法「连续 8 格不变即收敛」 | 04/03/37 的轻物理雨影都证明可行（专题 01 已核）；但 26 的「宣称雨影未实现」与 05 的 10⁹ 量纲错是警示 | **保留**；补「风向与季节（若做 12 采样）变化时不得跳变」的说明；与专题 01 的 `wind.dir` 统一；`shadow` 作为可重放差分，编辑回调幂等 |
| R3 | §3.4 水体连通与 §5.2 鱼群被困 | 草案有连通分量与困鱼，但未规定「何时重建」与「容量上限」 | **增**：季节切换/编辑/结冰/解冻标脏，下一次 `cycles` 重建；按分量容量分配存量，困鱼密度高侧繁殖乘 `CC/foragers` 式衰减；与 S4 对齐 |
| R4 | §4.1 燃料表 & §4.5 留种恢复 | 01 的顶极哈希 + 恢复预算、02 的迟滞相变说明「只存 recover 仍不够」；01 还给出 `scorch`、种子来源半径 4 格/8 天、上坡加速与下风 2 格 | **增**：`EcoDynamic.recover` 为剩余恢复季度 0–20（≤5 年，100 tick/季，与 `〔R0:C-01/W-01〕` 一致）；留种失败置 0 并写 `state.stage` 1–7（退化深度），留种成功写 `state.stage` 8–15（恢复阶段）；补充「周围 6 格有成熟林则每季 10% 补种」；火烧后遇水/冰立即熄；`heat` 与 `burnRate` 按 `seconds` 缩放；火可对群系产生「强制降级」事件（比 02 的 Fire→priority 1.0 更温和） |
| R5 | §5.1 植被再生（单一 `veg` 标量） | 04 用 4 类功能型乘子、01 有灌木/树双覆盖，单标量无法表达「针叶林 vs 草甸」的火行为与演替 | **增**：保留 `veg u8` 作为总量（兼容渲染/火），新增派生 `share[4]`（由 PFT + 顶极推导，不落盘或按 8 位量化）；火燃料 = `biome.fuel × veg/255 × (1−moist×0.7/255) + tree_fuel_bonus` 保留；退化链加入「已留种/未留种」分支 |
| R6 | §5.2 取用表（草食/伐木/开垦/火） | 缺「狩猎/捕鱼」「采食压力对再生的反馈」「砍伐后是新柴还是永久退化」的规则 | **增**：取用方增加 狩猎/捕鱼/采集（对应 `harvested`）、蝗灾（`grazed += 96`，`veg −= bite`）；砍伐 `tree→0, veg−=40` 并标记 `disturbedDay`；再生乘 `(1 − grazed/255)`；农田开垦归文明系统但由生态事务落账 |
| R7 | §6 物种账本 | 账本正确，但缺「灭绝阈值/最小可存活种群/再引入」与「每个物种独立随机流」；02 的 `cause_plague_random` 空函数、`civ` 缺陷说明「字段不接线」的风险 | **增**：`species.ron` 增加 `min_viable_pop`（默认 5）与 `extinct_threshold`（存量 0.04）；分区灭绝后相邻连通区 1%/年再引入（草案 §8.2 已有，提到账本规则中）；每个物种 `salt = hash(speciesId)`；`Ledger` 增加 `reintroduced` 或并入 `released` 并注明 |
| R8 | §7.2 承载量（5 因子乘积 × `per_cell`） | 乘积易断崖；04 的 NPP/`foragers_limit` 证明「可采热量口径」才接得上经济；02 梯形隶属更稳 | **改**：承载量分两层——`habitat_score` 改「梯形隶属 × 加性修正 + ε」作为空间权重；增加 `region.foragers_limit`（NPP → 8 类觅食产出 → 人口上限与出生门槛）；`per_cell × 格数 ≥ 1` 校验保留；写清 `foragers_limit` 是「可采热量」不是人口 |
| R9 | §7.1 营养级 / §10.4 validate | 草案已很好（diet 引用、营养级无环、`degrade_to` 无环、参数范围） | **增**：① 每条群系规则可达性（标准种子集覆盖率>0）；② `priority` 唯一且随表序单调不减 + 表首无条件兜底（D-07「后者覆盖」）；③ 功能型 floor>0、表单调；④ 事件必须注册触发入口（禁止空函数）；⑤ `degrade_to`/`upgrade_to` 对「留种失败 vs 自然沙漠」分叉测试 |
| R10 | §8.2 扩散 / §9 物种清单（40 种） | 清单覆盖完整，但草案未给「先做哪条链」与「各层真实预算」；01 的 5 种动物与 02 的 20 种动物说明原型应更小 | **改**：实施顺序改为「草/树（PFT）→ 兔 → 狼 → 鱼/羊」，其余物种进数据表后再接入；§12 的步骤 1–6 保留，增加「M5 确定性随机」「M4 多速率」为步骤 0；物种清单保留为验收目标（≥30 种按 01 需求） |
| R11 | 04 章缺「疫病/蝗灾」与「生态 LOD/活跃块表」 | 02 有瘟疫状态机、01/06/16 有分频经验；预扫描 T118 专门点名「有规则无写入入口」 | **增** 两节：§4.6 疫病与蝗灾（状态机 + 触发入口 + 可观测）；§2.5 改为「多速率与活跃块表」（tick / 10 tick / 月 / 季 / 年 / 代，列明周期、相位、预算、LOD 归属），并写「LOD 档位入档、不得由相机决定」 |
| R12 | 04 章 §11 长跑测试 | 草案已有账本/不变量/场景，但缺「群系可达性」「同种子 threads 1 vs 8」「生态事件端到端」 | **增**：`eco-run` 增加 `biome_coverage.csv` 与 `event_log.csv`；不变量加「可达性」「bucket_overflow=0」「无 NaN/无未初始化 state」；场景加「疫病从 1 聚落扩散并自愈」「蝗灾在干旱草原暴发并被降雨终止」「旧档无账本 → LedgerRebuilt」 |

## 证据锚点汇总

> 以下锚点均于本轮回读 `repos/<id>` 源码或 `reports/<id>/REPORT.md` 对应位置；未能回读的 REPORT 级锚点已在括号注明「报告」。格式：`project_id:path:line` + 符号/要点。

**群系分类 / 气候驱动**
1. `04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-472` — `RAWS_MANAGER.biomes_load_order` 42 个群系顺序表（`rocky-wasteland` 首条兜底）。
2. `04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109` — 群系逐条范围匹配、无 `break`、`t.biome = b` 后继续（实际后匹配覆盖前者）。
3. `04-songs-of-foss:reports/04-songs-of-foss/REPORT.md:370-399` — 植被功能型/群系/承载力综述与「运行期不重算气候」。
4. `26-worldengine:worldengine/simulations/biome.py:10-116` — `BiomeSimulation`：7 温度带 × 8 湿度级嵌套分类。
5. `26-worldengine:worldengine/simulations/biome.py:111` — `"bare rock"` 分支（无注册类）。
6. `26-worldengine:worldengine/biome.py:271-284` — `biome_name_to_index` / `biome_index_to_name` 排序索引。
7. `26-worldengine:worldengine/generation.py:218-233` — 100 个冻结子种子与各 `Simulation` 槽位。
8. `26-worldengine:worldengine/generation.py:236-268` — 9 阶段固定执行顺序（Temperature→Precipitation→Erosion→Watermap→Irrigation→Humidity→Permeability→Biome→Icecap）。
9. `26-worldengine:worldengine/simulations/temperature.py:57-95` — `T=(lat*12+n)/13/d²`、海拔降 1/30 与 0.033 clamp。
10. `26-worldengine:worldengine/simulations/humidity.py:17-30` — 湿度 `(precip*1 − irrigation*3)/4` 与分位阈值。
11. `26-worldengine:worldengine/simulations/icecap.py:36-93` — 海冰 `max_freeze_percentage=0.60`、`freeze_chance_window=0.20`、邻域 ±0.5。
12. `25-fantasy-map-generator:src/model/physical/biomes-generator.ts:23-147` — 13 群系 `habitability/development/iconsDensity/cost`。
13. `25-fantasy-map-generator:src/model/physical/biomes-generator.ts:150-156` — `biomesMatrix[5][26]` 与 `moistureBand/temperatureBand`。
14. `25-fantasy-map-generator:src/model/physical/biomes-generator.ts:176-193` — `calculateMoisture`（邻域陆地降水+河流）与 `define()`。
15. `25-fantasy-map-generator:src/model/physical/biomes-generator.ts:272-288` — `getId` 特例：水/冰川/热荒漠/湿地。
16. `03-worlds:Assets/Scripts/WorldEngine/World.cs:4528-4575` — `GenerateTerrainBiomes`：presence 归一化 + `Survivability/ForagingCapacity/BaseAccessibility`。
17. `03-worlds:Assets/Scripts/WorldEngine/World.cs:4834-4885` — `CalculateBiomeWaterFactor` 等存在度因子。
18. `16-veloren:world/src/sim/mod.rs:2793-2824` — `SimChunk::get_biome` 阈值链（Ocean/Snowland/Mountain/Desert/Jungle/Savannah/Taiga/Forest/Grassland）。
19. `02-gaia-maker:src/planet/biome.rs:194-265` — `process_biome_transition`：priority + `1/mean_transition_time` + Fire/NuclearExplosion 强制 1.0。
20. `02-gaia-maker:assets/biomes/list.biomes.ron:1-140` — 群系 priority 1..25、`mean_transition_time` 80–200、阈值。
21. `37-procgen-links:reports/37-procgen-links/REPORT.md:107-110`（报告）— Azgaar 100×10 群系矩阵与地形降水。
22. `w01-gleba-itch:reports/w01-gleba-itch/REPORT.md:51,124`（报告）— 基于植物的群系、土壤质地/肥力/渗透率、可耕性两图。

**植被功能型 / 演替 / 恢复 / 取用**
23. `04-songs-of-foss:sote/game/ecology/plant-simulation.lua:38-86` — `gen.run` 起始、`permafrost_threshold=-20`、`seasonal_rain_extreme_factor=(low/high)^1.75`。
24. `04-songs-of-foss:sote/game/ecology/plant-simulation.lua:147-158` — 通气损失；`:155-156` 以 `sand >= sand_max` 判 `clay_aeration_loss`（静态缺陷）。
25. `04-songs-of-foss:sote/game/ecology/plant-simulation.lua:190-232` — 灌木 `base_growth=30000` 与乘子。
26. `04-songs-of-foss:sote/game/ecology/plant-simulation.lua:438-500` — 总量 60000 软上限、逐类 soft-excess 与归一。
27. `04-songs-of-foss:sote/main.lua:96` — `VEGETATION_GROWTH = 0.005`。
28. `04-songs-of-foss:sote/game/entities/world.lua:405-420` — 仅 `settled_province` 的 tile 月度线性弛豫。
29. `04-songs-of-foss:sote/game/entities/world.lua:137-148` — `set_settled_province` 按经度映射到月内 tick 槽。
30. `04-songs-of-foss:sote/game/entities/world.lua:772-773` — `ticks_per_hour=120`、`ticks_per_month=30*24*120`。
31. `01-ashfolk:src/simulation/nature/succession.ts:24-32` — `SHRUB_SCORCH=0.55`、`TREE_SCORCH=0.25`、`SHRUB_CHANCE=0.3`、`SEED_BEARING_DAYS=8`、`LONGEST_RECOVERY_DAYS=72`、`CLIMAX_SALT=61.7`。
32. `01-ashfolk:src/simulation/nature/succession.ts:72-124` — `climaxOf` 以 `PLANTING_SLOTS[biome]` + 位置哈希推导灌木/树顶极。
33. `01-ashfolk:src/simulation/nature/succession.ts:180-211` — 恢复天数、scorch/覆盖判定、种子来源（4 格内成熟苗 0.25）。
34. `01-ashfolk:src/content/plants.ts:32,286-360` — `TREE_SPACING=5` 与按群系 `PLANTING_RULES`。
35. `01-ashfolk:src/simulation/nature/vegetation-growth.ts:12-22` — `SNAG_LIFETIME_DAYS=4`、浆果更新与再生访问预算。
36. `01-ashfolk:src/simulation/nature/fire.ts:28-29,158,304-331,386-401` — 地面/树冠发射 0.75/0.1、`burnMultiplier` 按 `drought`、上坡 `exp(1.5·slope·rise)` clamp 0.4–3、湿度/雪抗点燃。
37. `01-ashfolk:src/simulation/nature/surface.ts:8-24` — `ROWS_PER_TICK=32` 分片地表更新。
38. `01-ashfolk:src/simulation/society/jobs/chop-job.ts:13-21,46-81` — 砍树 `CHOPPING_SECONDS=7`、`FELLING_YIELD=2`、`claimedPlants`、`removePlant`、`learn`。
39. `06-rim-rs:crates/rimworld_sim/src/plant.rs:13-14,170-200` — `LONG_TICK=2000`；生长 = `1/(60000·grow_days) × 肥力/温度/光照因子 × LONG_TICK`；`resting`/季节检查；bight/cold 未建模注释。
40. `13-widelands:src/logic/map_objects/tribes/worker_programs/plant.cc:56-116` — 造林按 `TerrainAffinity` 概率排序取前 6、加权 `logic_rand()`。
41. `13-widelands:src/logic/map_objects/terrain_affinity.h:32-60` — `preferred_temperature/fertility/humidity/pickiness` 与 `probability_to_grow`。
42. `21-sandspiel:crate/src/species.rs:930-1044` — `update_seed`：`ra>60` 抽茎、`ra>40` 花瓣、`rb` 燃烧倒计时、遇水繁殖。
43. `21-sandspiel:crate/src/species.rs:591-640` — `update_fire`：写风/密度、点燃 Gas/Dust、遇水熄灭。
44. `21-sandspiel:crate/src/lib.rs:28-36` — 4 字节 `Cell{species,ra,rb,clock}`。

**承载力 / 物种分布 / 捕食 / 食物链**
45. `04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:65-73` — `foraging_efficiency`：超载 `CC/foragers`，未超载 `2−exp(−0.7(CC−f)/CC)`。
46. `04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:79-113` — `total_production`：`Te=(18W−10C)/(W−C+8)`、温权 logistic、pp/wood 权重。
47. `04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:116-148` — `net_foraging_production`：猎物 0.125、果/种分配、海产贝/鱼、真菌 0.125。
48. `04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:151-238` — `accumulate_foraging_production` / `set_foraging_targets`：8 类觅食产出与 `province.foragers_limit = amounts.net_pp`。
49. `04-songs-of-foss:sote/game/ecology/carrying-capacity.lua:14-23` — `car.calculate()` 按省设 `foragers_limit`（水域为 0）。
50. `04-songs-of-foss:sote/game/world-gen/spawn-tribes.lua:52,134-148` — `pop_to_spawn = max(5, foragers_limit / weight × fecundity × 0.5)` 与 `ProvinceCheck`。
51. `02-gaia-maker:src/planet/animal.rs:20` — `if planet.cycles % params.sim.animal_sim_interval != 0 { return; }`（间隔 5）。
52. `02-gaia-maker:src/planet/animal.rs:44-120` — `process_each_animal`：Logistic `dn=g·ratio·(1−ratio)`、<0.04 灭绝、拥挤分裂、随机游走。
53. `02-gaia-maker:src/planet/animal.rs:189-235` — `calc_cap_by_atmo_temp` 梯形温度/O₂、`calc_cap` 生物量/肥力 × 定居点系数。
54. `02-gaia-maker:assets/planet.params.ron:198-211` — `animal_extinction_threshold=0.04`、`growth_speed=0.01`、`growth_speed_max=0.2`、`cap_max_biomass=12.5`、`cap_max_fertility=30`、`coef_fisson_a/b=0.7/0.6`、`animal_sim_interval=5`。
55. `01-ashfolk:src/content/animals.ts:3-143` — 5 种动物（deer/mammoth/ibex/wolf/hare）、`herdSizeRange`、`maximumHerdSize`、`huntingPartySize`、`breeding`。
56. `01-ashfolk:src/simulation/fauna/fauna.ts:786-830` — `#breed`：按繁殖季 + `days × perDay × animalBirthRate` 掷骰。
57. `24-alien:source/Engine/Impl/Kernels/AttackerProcessor.cuh:59-118` — 捕食可吸收能量按 `attackerFoodChainColorMatrix[attacker][prey]`，食物颜色随最大猎物。
58. `23-thrive:src/auto-evo/Miche.cs:213-260` — `InsertSpecies`：`Score<=0` 剪枝、叶占据、`WeightedComparedScores`。
59. `23-thrive:src/auto-evo/simulation/MichePopulation.cs:383-445` — 能量按分数份额分配、`newPopulation = energy/individualCost`、<最小可存活人口归零。
60. `23-thrive:src/auto-evo/AutoEvoGlobalCache.cs:48-109` — 压力权重：代谢稳定 10、能量消耗 0.4、环境耐受 3、捕食根 2.0。
61. `23-thrive:src/auto-evo/steps/ModifyExistingSpecies.cs:30,361-400` — `TotalMutationsToTry=20` 与 `PruneMutations`。
62. `23-thrive:src/auto-evo/steps/GenerateMiche.cs:43-89` — 每 Patch 建 Miche 树并 `InsertSpecies`。
63. `23-thrive:src/auto-evo/AutoEvoRun.cs:78-88,639-668` — `GatheringInfo→Stepping→Ended`、单步 5–20ms、`FullSpeed` 并发。
64. `23-thrive:src/auto-evo/steps/CalculatePopulation.cs:69` — `new XoShiRo256starstar()`（无种子，非确定）。
65. `24-alien:source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:114-130`（报告转引）— 主机 `rand()` + GPU 原子游标，两次运行不同。

**生态—气候—文明耦合 / 事件 / 资源**
66. `02-gaia-maker:src/planet/biome.rs:43-130` — 肥力上限（温/湿/氮查表）、邻格扩散、生物量增长/衰减与 O₂/CO₂/人口系数。
67. `02-gaia-maker:src/planet/atmo.rs:89-105` — `remove_carbon` 按 44/12 扣 CO₂、44/32 补 O₂；`release_carbon` 反向。
68. `02-gaia-maker:src/planet/plague.rs:46-95` — `sim_plague`：`target_pop = pop×(1−lethality)`、逐周期按 `plague_base_lethality_speed` 压低、选择最大未感染定居点作下一阶段。
69. `02-gaia-maker:src/planet/tile_event.rs:56-69` — 火格扣生物量、写气溶胶、低于阈值移除事件。
70. `02-gaia-maker:src/planet/mod.rs:135-151` — `advance` 12 阶段固定顺序（含 `sim_biome`、`sim_animal`、`sim_civs`）。
71. `05-stella-dei:src/simulation/planet.zig:1402-1453` — `simulateVegetation`：植被扩散、扣 CO₂ 补 O₂、`enoughCO2` 门控、高温衰减。
72. `05-stella-dei:src/simulation/planet.zig:818-822` — 温室项 `(h2o*4 + co2*40)*ln(E)*64000`（量纲缺陷，摘要已核）。
73. `16-veloren:rtsim/src/data/nature.rs:42-57` — chunk `res` 0..1 资源丰度因子及「非总量」说明。
74. `16-veloren:rtsim/src/rule/replenish_resources.rs:11-45` — `REPLENISH_TIME=3600s`、`REPLENISH_PER_TICK=8192`、按 tick 轮转分组回补。
75. `09-goblin-camp:Source/Mechanism/StockManager.cpp:130-160` — 库存差驱动砍树（`fromTrees`/`treeFellingJobs`）。
76. `09-goblin-camp:Source/Mechanism/Events.cpp:168-172` — `SpawnBenignFauna`：`PeacefulFaunaCount() < 20` 才生成。
77. `06-rim-rs:crates/rimworld_sim/src/sim/wildlife.rs:157` — `wild_animal_spawner_tick` 入口。
78. `32-worldbox-mcp:docs/game-api-notes.md:119-145`（报告转引，非官方）— WorldTile 双层类型与 `TileTypeBase.step_action/step_action_chance`。

**确定性 / 数据校验 / 每格预算**
79. `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-991`（专题 01 已核；文件位置）— `hash(Seed, 格坐标, 日期, RngOffsets)` 局部确定性 RNG。
80. `26-worldengine:worldengine/model/world.py:44-49`（报告转引）— `GenerationData` 只存 seed/n_plates/ocean_level/step，不存 temps/humids/gamma/offset。
81. `02-gaia-maker:src/planet/sim.rs:97`（报告转引）— `Sim.rng` 不入档、并行闭包每格建 RNG。
82. `01-ashfolk:src/world/cell-set.ts:1-87`（专题 03 已核）— 活跃集紧凑索引 + `retain` 原地压缩。
83. `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620-640`（专题 03 已核）— 3ms/帧预算 + 游标续跑；可作生态预算参考。
84. `synthesis/themes/01-worldgen-terrain.md:67-76,285-300` — 专题 01 已裁决「每格字段注册表：16 B TerrainBase + 2 B EcoDynamic」。
85. `synthesis/themes/01-worldgen-terrain.md:123-128` — 专题 01 对 04 群系「后匹配覆盖前者」的核验，与 D-07「后者覆盖 + 首位兜底」裁决。

> 计数：以上 85 条，其中 1–3、23–78、79–84 的源码/裁决锚点均在本轮通过 `Read`/`sed`/`grep` 回读确认；标注「报告转引」的条目来自对应 REPORT，未再回读其源码（已在覆盖缺口声明）。

## 覆盖缺口与置信度

- **已覆盖且置信度高**：04（功能型/群系顺序/承载力/月度弛豫/错峰）、26（Holdridge/子种子/温度/湿度/海冰）、01（顶极演替/恢复/火/动物群/砍伐）、02（肥力/生物量/碳氧/群系相变/动物存量/瘟疫）、25（群系矩阵与群系属性）、03（软混合派生）、23（Miche 生态位/能量人口/突变预算）。
- **中等/需注意**：05（气候/植被公式有量纲与并行缺陷，仅借接口）、16（`get_biome` 阈值链与资源因子是摘录，未逐行验证群系表全量）、06（植物 `tick_long` 已读，但 `wildlife.rs` 仅入口；其 `LIFE_TICK`/捕食规则未逐行）、24（食物链颜色矩阵已读，能量四账本与演化部分依据 REPORT/摘要）、21（植物/火规则已读，但 `update_mite`/`update_plant` 其余分支未逐行）、09（动物/砍树为报告与入口级证据）。
- **低置信/空白**：
  - **蝗灾（locust）**：42 份 SUMMARY 与 19 份核心 REPORT 检索无实现；本专题的蝗灾设计为 `[自研建议]`，需原型验证。
  - **04/02/23 的运行时后果**：均为静态阅读/源码回读，未运行游戏或测试；04 的疑似缺陷（除已回读的 `recalculate-biomes` 无 break、`plant-simulation.lua:155-156` 的 sand/clay 错列外）仍为 `[静态推断]`；02 的 `civ.rs:176-197`/`misc.rs:118-121`/`biome.rs:196` 与 05 的量纲错误沿用 REPORT/DEEP_DIVE 结论，未复跑。
  - **23 Auto-Evo 的确定性影响**：`CalculatePopulation.cs:69` 的 `new XoShiRo256starstar()` 已回读，但「显式种子是否足以让整局可复现」仍未运行验证（Q4 维持部分核验）。
  - **WorldBox 内部**：`32-worldbox-mcp` 为第三方反编译笔记（0.51.2，非官方）；WorldBox 的群系/植被/动物/生态演替算法不可见，本专题未据此下任何算法结论。
  - **w01-gleba-itch / 37-procgen-links**：闭源自述或二手文章，公式/参数未独立验证，仅作方向参考。
  - **04 的 100 万格性能与 23 的 5–20ms/步** 是代码结构/注释目标，不是实测；`ecology.ron` 的周期表与预算需在原型中实测后定稿。
- **后续需核验**：① 01 顶极哈希在「群系/地表被神力改变」后的表现（是否出现瞬间成林）；② 04 式 PFT 参数移植到自研尺度后各群系占比分布（80% 面积被森林/荒漠吞没？）；③ 02 的 5×5 拥挤核在 1024² 上的每 5 周期成本；④ `foragers_limit → 人口` 系数校准；⑤ NPP→经济产出的 8 类资源是否覆盖我们的食物/木材/药材设计。

## 详实附录索引

- 本报告「算法与数据结构速查」§0–§8：`TerrainBase`（CONTRACTS-R0 §C-01 16 B 零填充布局）/`EcoDynamic`/`BiomeRule`/`SpeciesDef` 类型定义、群系分类伪代码、PFT 乘子与 60000 软上限、哈希顶极 + 恢复状态机、NPP→承载力→种群公式、动物存量 Logistic/拥挤/灭绝、火蔓延概率、疫病/蝗灾状态机模板、物种账本与不变量。
- 本报告「证据锚点汇总」：85 条锚点（含 23 条源码回读、40+ 条跨项目核心锚点）。
- 本报告「对《新世界盒》生态设计的融合修订」R1–R12：对 `从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md` 的逐节修订表。
- 引用的项目级材料（均已回查相关章节）：`reports/04-songs-of-foss/REPORT.md`（§3.7–§3.8、§11）、`reports/04-songs-of-foss/DEEP_DIVE_geology_climate_pipeline.md`（§7 生态与群系、§11 迁移要点）、`reports/04-songs-of-foss/ESSENCE.md`、`reports/04-songs-of-foss/APPENDIX.md`、`reports/04-songs-of-foss/READING_LOG.md`；`reports/26-worldengine/REPORT.md`（§3.7–§3.8）、`reports/26-worldengine/DEEP_DIVE_climate_hydrology_biomes.md`（§3–§5）、`reports/26-worldengine/ESSENCE.md`、`reports/26-worldengine/APPENDIX.md`、`reports/26-worldengine/READING_LOG.md`；`reports/01-ashfolk/REPORT.md`（§3.4 火与生态演替）、`reports/01-ashfolk/ESSENCE.md`、`reports/01-ashfolk/APPENDIX.md`、`reports/01-ashfolk/READING_LOG.md`；`reports/02-gaia-maker/REPORT.md`（§3.6–§3.8、§4.2–§4.3）、`reports/02-gaia-maker/DEEP_DIVE_climate_civ_engine.md`（§1–§2）、`reports/02-gaia-maker/ESSENCE.md`、`reports/02-gaia-maker/APPENDIX.md`、`reports/02-gaia-maker/READING_LOG.md`；`reports/23-thrive/REPORT.md`（§5.1–§5.5）、`reports/23-thrive/DEEP_DIVE_autoevo_ecology.md`（§1–§3）、`reports/23-thrive/ESSENCE.md`、`reports/23-thrive/APPENDIX.md`；`reports/05-stella-dei/REPORT.md`（§3.4 植被、§3.2 温室）、`reports/05-stella-dei/DEEP_DIVE_climate_grid_simd.md`（§5）、`reports/05-stella-dei/DEEP_DIVE_climate_grid_simd_SUMMARY.md`；`reports/25-fantasy-map-generator/REPORT.md`（§3.7 生物群系）、`reports/25-fantasy-map-generator/ESSENCE.md`、`reports/25-fantasy-map-generator/APPENDIX.md`；`reports/03-worlds/REPORT.md`（§3.6、§4.1）、`reports/03-worlds/ESSENCE.md`、`reports/03-worlds/APPENDIX.md`；`reports/24-alien/REPORT.md`（§3.3–§3.4 生态能量链）、`reports/24-alien/DEEP_DIVE_gpu_kernels_evolution.md`；`reports/16-veloren/REPORT.md`（§3.3–§3.4）、`reports/16-veloren/DEEP_DIVE_rtsim_worldsim_economy.md`；`reports/06-rim-rs/REPORT.md`（§2 调度、子系统生态）、`reports/06-rim-rs/ESSENCE.md`、`reports/06-rim-rs/APPENDIX.md`；`reports/21-sandspiel/REPORT.md`（§3 规则表）、`reports/21-sandspiel/DEEP_DIVE_ELEMENTS.md`；`reports/09-goblin-camp/REPORT.md`（§2.1 事件、经济/刷怪）、`reports/07-keeperrl/REPORT.md`（§3.3 生成、§4 任务）、`reports/07-keeperrl/DEEP_DIVE_ai_ecology_squads.md`；`reports/13-widelands/REPORT.md`（§3 环境边界）、`reports/13-widelands/APPENDIX.md`；`reports/32-worldbox-mcp/REPORT.md` 与 `docs/game-api-notes.md`；`reports/37-procgen-links/REPORT.md`；`reports/w01-gleba-itch/REPORT.md`。
- 相关专题：`synthesis/themes/01-worldgen-terrain.md`（群系分类/每格预算/雨影/确定性分级）、`synthesis/themes/03-cellular-automata-grid-physics.md`（活跃集/元素层/火与热）、`synthesis/themes/06-agent-ai-jobs.md`（LOD 与相机解耦的 INBOX 发现）、`synthesis/TERMINOLOGY_GLOSSARY.md`（T07/T59/T112–T114/T118）。


