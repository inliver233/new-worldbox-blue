# 专题 09：经济、贸易、市场与生产链

> 专题定位：为上帝模拟提供「看得懂、算得动、能被玩家搅动」的经济底座——从库存补货到价格反馈、商队路线、工资税收的分级路线与数据结构 | 核心相关项目：17-project-alice、13-widelands、16-veloren、12-mindustry、09-goblin-camp、07-keeperrl、01-ashfolk、27-neighborly、08-dwarfcorp、10-project-porcupine、25-fantasy-map-generator、19-citybound、04-songs-of-foss、06-rim-rs | 置信度：高（机制与常量有源码级证据；对自研的 T0–T3 分级与数值适配属综合推断，已标 `[综合推断]`）

## 一句话结论

先做 T0「聚落库存池 + 数据配方 + 最低库存派单」，再按 40 tick 周期叠加 T1 每聚落市场与供需反馈价格、T2 价差商队与 Coin、T3 税—国库—稳定度；不做一般均衡。

## 执行摘要（≤600 字）

项目群的经济可归为四档：**T0 库存阈值驱动**（09-goblin-camp 最低库存自动派单、13-widelands 的 Request/Supply/Transfer、10-project-porcupine 的工坊槽位）、**T1 区域市场与价格**（17-project-alice 的供需反馈价格环、04-songs-of-foss 的省本地价与价格扩散）、**T2 贸易路线**（alice 的 `trade_route.volume`、25-fantasy-map-generator 的订单簿与运输成本、16-veloren 的站间以物易物）、**T3 货币与财政**（alice 的税/关税/贷款、fmg 的 `StateFinance`、33-zhulu-rebuild 的国库与稳定度）。共识是：生产用**数据配方**（配方与建筑解耦：09 `Item::Presets`、12-mindustry `Consume` 组合效率、13 的 Lua 生产 DSL）；价格是**平滑反馈环**而非均衡解（alice `price.hpp` 的三次多项式近似 `e^x−1`、商品速度 0.02、平滑 0.0075，价格置信度另存）；市场出清用「期望购买概率/实际购买概率」双量，`actual=min(1, supply/demand)`、`expected` 做 0.1/0.9 平滑；物流默认走**任务式搬运 + 预留**，旗路网与传送带各自只适合特定形状。最大分歧（G17）在「可调价 vs 冻结价 vs 无价库存驱动」：裁决为**运行期按 40 tick 局部 tick、生成期可做离线预热**，冻结价只用于开局历史与世界生成。最大风险是照搬复杂系统：16-veloren 的站点经济只存在于世界生成期（运行期 `World::tick` 为空，已核验），且 `surplus = supply + stocks − demand` 重复计入库存；alice 的 `presimulate` 在 `#ifdef NDEBUG` 下反而跑 730 天、debug 只跑 2 天（与多份报告表述相反，已回读源码纠正）。对自研的首要行动：以《新世界盒》草稿 08 的「40 tick 经济周期、custody 保管、floor/target/ceiling」为基线，补 `RecipeDef`、`Market`（Good 定长数组）、价格 EMA+置信度、商队路线与 `TaxLedger`，全程整数定点 + 固定顺序。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 17-project-alice | 每日经济管线 40 阶段；价格反馈+置信度；市场出清双概率；POP 消费预算；就业梯度；贸易路线/物流；730 天预模拟 | 强 | `17-project-alice:src/economy/price.hpp:13-51`、`src/economy/economy.cpp:4338-4367`、`:5776-5787`、`src/economy/economy_production.cpp:2040-2055` | 动态价格=截断泰勒近似 + EMA 速度 + 置信度；需求看昨日价；`presimulate` 的 NDEBUG 分支与报告表述相反 |
| 13-widelands | 双经济旗路网；合并即时/分裂延迟；Request/Supply/Transfer；优先级公式；生产程序 DSL | 强 | `13-widelands:src/economy/economy.cc:1370-1389`、`src/economy/request.cc:282-323`、`src/logic/map_objects/tribes/production_program.cc:1231` | 经济是命令队列里的定时子状态机；优先级 `weight×max(1,wait)×max(1,30000−cost)` |
| 16-veloren | Lange-Lerner 站点经济：价值迭代、劳动力再配置、缺料限制、站间以物易物；世界生成期 2000 步×90 天 | 强 | `16-veloren:world/src/site/economy/mod.rs:886-910`、`:851-852`、`world/src/site/economy/context.rs:37-38,211`、`world/src/lib.rs:169-171` | 离线历史完整、在线冻结；`surplus` 重复计库存；全站同价 FIXME（Q10 已核验） |
| 12-mindustry | `Consume` 组合式消耗 + 两级效率取最小；`edelta()` 进度；建筑 1 秒空闲休眠；电力网络 | 强 | `12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950-2011`、`:1933-1935`、`:655-672` | 「什么算有投入」收拢为一个接口；效率=必需消费者最小值，仅效率>0 才扣料 |
| 09-goblin-camp | 最低库存自动派单（1Hz）；配方与建筑解耦；工坊队列、组件校验、前置搬运子作业；Stockpile 需求再平衡 | 强 | `09-goblin-camp:Source/Mechanism/StockManager.cpp:130-260`、`Source/Mechanism/Construction.cpp:317-474,795-866`、`Source/Entity/Item.cpp:469` | T0 范本：阈值→缺口→折算乘数→派单；但缺料直接 `pop_front` 丢单、组件校验只留最后一种 |
| 07-keeperrl | 工坊队列与「债务」：排队即记欠账、支付即扣资源；`prodMult=0.15`；AI 村庄同用 | 中 | `07-keeperrl:workshops.cpp:30-60,77,104-133`、`collective.cpp:1328-1343` | 队列可欠账、可退队退款；生产速度乘数硬编码，Mod 不可调 |
| 01-ashfolk | 部落共享库存；13 项工作权重抽取；`claimedPlants` 认领；配方/农田/科技时代 | 中强 | `01-ashfolk:src/simulation/society/work-planner.ts:38,216-250`、`society/decisions.ts:225-268` | 轻量 T0：权重随机 + 共享库存 + 小对象 Job；无个体职业持续性 |
| 27-neighborly | 职业/企业/招聘/晋升/裁员/继承；无货币与价格；月步进 | 中 | `27-neighborly:src/neighborly/systems.py:782-835`、`life_event.py:288-318`、`plugins/default_events.py:408-417` | 劳动力生命周期可参考；岗位 `requirements=[]` 硬编码致技能门槛失效（反例） |
| 08-dwarfcorp | 现金流工资 + 欠薪→想法→罢工/离职；库存 1 箱/32 资源；商队 `TradeEnvoy`；事件导演 | 中 | `08-dwarfcorp:DwarfCorp/Components/AI/DwarfAI.cs:458-528,609-622`、`World/Economy/Factions/TradeEnvoy.cs:16` | 「钱只在 Company.Funds 与 CreatureStats.Money」；经济是现金流不是资源换算 |
| 10-project-porcupine | 工坊输入槽→加工时间→输出槽；`Inventory` 120 秒 TTL 认领；电网集总平衡；10 桶慢更 | 中 | `10-project-porcupine:Assets/Scripts/Models/Buildable/Components/Workshop.cs:177-288`、`Models/Inventory/Inventory.cs:23,102-140`、`UtilityNetwork/Grid.cs:162-264` | 「槽位+时间」工坊最直观；`HaulConditions` 误用 `RunConditions` 可空引用（反例） |
| 25-fantasy-map-generator | 一日冻结经济：价格纯函数、订单簿、轮转生产、税收/国库、关税、市场腹地 | 强 | `25-fantasy-map-generator:src/model/economy/trade.ts:19-27`、`markets-generator.ts:13-17,344-355` | 无随机、可复现、可解释；价格 `list×((depth+demand)/(depth+supply))^2`、毛利上限 0.5 |
| 19-citybound | 家庭需求 top5 → 市场异步扇出报价 → `deal_usefulness` → 行程；8 种 kind；固定报价 | 中 | `19-citybound:cb_simulation/src/economy/market/mod.rs:10-34,55-76,148-233`、`households/mod.rs:321-456` | 无价格发现、无货币总量；5 种生产 kind 的 `EvaluationRequester` 为空（Q11 已核验） |
| 04-songs-of-foss | 省本地市场（production/consumption/storage/prices）；价格特征加权期望；价格信号常量与扩散；月度经度错峰 | 中 | `04-songs-of-foss:sote/game/economy/production-and-consumption.lua:102,135-138`、`sote/main.lua:97-99`、`sote/game/entities/world.lua:137-148` | 轻量价格信号（0.1/0.05/扩散 0.3）+ 仅已定居省月更 |
| 06-rim-rs | 工作优先级公式、giver 列表、预留（Reservation）、搬运/账单 | 中 | `06-rim-rs:crates/rimworld_sim/src/work.rs:129-173,534-656`、`reservation.rs:84-124` | 工作分配=优先级+距离+预留；无价格/贸易/宏观市场 |
| 02-gaia-maker | 6 能源×6 时代文明能源矩阵、按效率降序贪心、人均能耗 10→420 GJ | 中弱 | `02-gaia-maker:src/planet/civ_energy.rs:114`（`process_settlement_energy`） | 可作「能源账本」而非市场经济参考 |
| 33-zhulu-rebuild | 年度财政 `TreasuryManager`、`StabilityManager` 惯性 0.8/0.2、稳定度改税收/忠诚、腐败 | 中 | `33-zhulu-rebuild:Scripts/Domain/StabilityManager.cs:68` | T3 财政—稳定度耦合的最小可抄样本（年度粒度） |
| 29-phos | 经济复利而非市场；外交经济增量 clamp [-0.02, 0.03] | 弱 | `29-phos:backend/app/services/game_engine.py:580` | 无市场/价格；经济只是可被钳制的标量增量 |
| 11-porcupine-fork | 分叉版工坊与贸易（商船 `Trader`、`Currency`/`Wallet`） | 中弱 | `11-porcupine-fork:Assets/Scripts/Models/Buildable/Components/Workshop.cs:222`（转引 REPORT §4） | 功能更宽但缺陷密集（`Random.Range(0, Count-1)` 等），仅作旁证 |
| 03-worlds | 无经济/贸易系统；资源是生态层 | 反例 | `reports/03-worlds/REPORT.md`（经济未建模） | 宏微观分层但经济留白，说明模式可选模块化 |
| 05-stella-dei / 20-powder-toy / 21-sandspiel / 26-worldengine | 无经济/贸易/人口/国家 | 反例 | `reports/05-stella-dei/REPORT.md:290`、`reports/20-powder-toy/REPORT.md:457`、`reports/26-worldengine/REPORT.md:369` | 物理/生态/生成器项目不提供经济规则，只能作环境读入 |

## 共识与最佳实践

1. **T0 起步：库存阈值 + 数据配方 + 自动派单，而不是先写市场（T108 生产链 / T109 物流）** — 机制：每个生产建筑/工坊持有输入槽与输出槽，配方声明「输入物品×数量 → 加工时间（或进度 0–100）→ 输出物品×数量（可乘 `multiplier`）」，库存系统按 `difference = minimum − quantity` 生成采集/加工/搬运工作，并扣除在途/已排队作业数。代表：`09-goblin-camp:Source/Mechanism/StockManager.cpp:130-260`（缺口除 `multiplier`、至少 1、每工坊最多排 10 个、80% 概率扣减制造波动）、`construction.cpp:795-866`（缺料时 `jobList.pop_front()` 丢单是反例）、`10-project-porcupine:Assets/Scripts/Models/Buildable/Components/Workshop.cs:177-288`（输入槽满→消耗→累计 `deltaTime×efficiency`→输出槽空才产出）。为什么：玩家（上帝）和 AI 都只需要「设下限/设生产」，不需要理解价格；代码量小、可无头测试、天然可序列化。代价：玩家干预粒度粗，价格信号缺失导致「没人种粮但人人都要粮」时只能靠阈值硬兜；需要 `multiplier` 避免过产，但过产仍常见（09 的整除与 `max(1,…)` 会多排）。适用条件：所有规模的原型与首版；《新世界盒》草稿 08 §2 已有 `floor/target/ceiling` 与 `plan_restock`，可直接作为 T0 基线（`08-文明经济与政权.md:58-90`）。

2. **配方与建筑解耦、配方数据化，效率统一成一个接口（T108）** — 机制：配方是独立数据条目（物品包含 `constructedin/multiplier/components/fruits` 等字段，或 `RecipeDef{inputs, outputs, byproducts, facility, work_ticks, tech}`）；建筑只声明「需要哪些消费者」，效率由所有必需消费者取最小值，可选消费者只降 `optionalEfficiency`。代表：`09-goblin-camp:Source/Entity/Item.cpp:469`（`Item::LoadPresets` 把产物→工坊映射与副产物 `fruits` 自动绑定）、`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950-2011`（`efficiency = min(nonOptionalConsumers.efficiency)`，仅 `update && efficiency>0` 才 `cons.update`）、`13-widelands:src/logic/map_objects/tribes/production_program.cc:1231`（`ActConsume` 按组匹配、缺料记日志）。为什么：新增物品/工厂不动核心循环，效率语义集中（缺电/缺液/缺人统一变慢），Mod 与测试都受益。代价：`Consume` 式接口要求每类投入都实现 `efficiency/update/trigger`，初期类型少反而啰嗦；数据配方若缺加载期校验，字段拼写错会静默成「无输入也能产」（10 的字符串函数名契约与 09 的硬编码特例 `Bog iron/Water` 是反例）。适用条件：凡有「投入→加工→产出」的一切项目；DSL（13 的 `consume=/produce=/callworker=`）只在需要多步复杂程序（教学/科研/乘船）时再引入。

3. **价格是平滑反馈环，不是求解均衡；价格与「对价格的置信度」分离（T107）** — 机制：每市场×每商品保存 `price` 与 `price_confidence`；用截断泰勒 `expm1(x) ≈ (1+(1/2+x/6)x)x` 计算供需不平衡引起的相对变动，`delta = change(price, supply, demand)`，价格 `price + price*delta*speed`，`speed` 很小（商品 0.02、加性平滑 0.0075；劳动/服务平滑 1.0），并夹在 `[1e-12, 1e12]`；置信度按 `conf = clamp(conf*min(r,1/r) + 1/365, 1e-4, 1)` 每日回升（`r = old/new`），偏差越大掉得越快。代表：`17-project-alice:src/economy/price.hpp:13-51,59-88`、`src/economy/economy.cpp:5776-5787`；`04-songs-of-foss` 用更轻的同类思路：每省本地价 + `feature = exp(−√price/(1+max(storage+production−consumption,0)))` 做用途加权期望，全局信号 `PRICE_SIGNAL_PER_UNIT=0.1`、`PRICE_SIGNAL_PER_STOCKPILED_UNIT=0.05`、`PRICE_DIFFUSION=0.3`（`sote/game/economy/production-and-consumption.lua:135-138`、`sote/main.lua:97-99`）。为什么：价格不必「解出」也能稳定、平滑、可调参；置信度让一次性冲击不至于把价格打飞，同时保留「价格与先验偏离」的可观测性。代价：调参成本（速度太快震荡、太慢无感；alice 的 47 个阶段与上百 `alice_*` defines 就是代价）；浮点实现跨平台需分级确定性。适用条件：需要「囤货涨价/灾年粮贵」的 T1 及以上的世界；若只做 T0 则不需要。

4. **市场出清用「期望/实际购买概率」双量并做指数平滑，配给不靠排队靠概率（T107）** — 机制：`actual_pb = min(1, supply/demand)`、`actual_ps = min(1, demand/supply)`；`expected_pb = old*delay + new*(1−delay)`（alice `alice_sat_delay_factor=0.1`），`consumption = actual_pb * demand`；买不到的部分走退款/利润回补。代表：`17-project-alice:src/economy/economy.cpp:4338-4367`（`new_actual_probability_to_buy`、`new_expected_probability_to_buy` 用 `aggregated` 历史 +0.25 平滑）、`:4966,4983`（满意度 `sat = sat*0.999 + gain*0.001`）；`25-fantasy-map-generator:src/model/economy/trade.ts:19-27` 用纯函数价格 `list×((depth+demand)/(depth+supply))^2` 表达同一「供需比→价」关系。为什么：当价格变动慢于当日供需时，直接「按需求全额成交」会失真；双概率把「计划买多少」与「实际拿到多少」分开，满意度由后者驱动，形成自洽的 Gauss-Seidel 迭代。代价：多一组字段与平滑参数；平滑过大导致短缺反应迟钝，过小导致抖动；release 下断言消失后 NaN 会污染市场数组（alice `economy_stats.cpp` 的 `register_demand` 断言只在 debug，见 DEEP_DIVE §3.11）。适用条件：有任何跨周期库存与配给需求的 T1 市场。

5. **生产与就业由「期望利润梯度」驱动、正梯度受满意度门槛约束；更新顺序即语义（T107/T110）** — 机制：Alice 每日经济管线固定 40 个阶段：需求→市场出清→退款/利润→满意度→劳动供给（按 `wages²` 平滑）→就业梯度→生产→收入→税/关税→需求权重漂移→价格更新→中位价；价格在末尾更新，所以「今天的需求看到的是昨天的价格」；就业调整 `Δemp = (current*0.001+1) * gradient * mult`，`gradient>0` 时 `mult=max(0,(sat−0.7)/0.3)`，`sat<0.7` 时根本招不到人。代表：`17-project-alice:src/economy/economy_production.cpp:2040-2055,2059-2061`（按国并行、省不能并行）、`src/economy/economy.cpp:5700`（劳动价格 `0.0001` 逼近 + `min_wage`）。为什么：让 POP/岗位数自组织到「有利可图才扩、工人不满意就不干」，不用中央计划表；顺序写成注释/阶段标记后，调平衡只需改 `defines`。代价：强顺序依赖，挪动一步就会改变反馈环甚至发散；alice 约 3000 行 `daily_update` + 6913 行 `economy.cpp` 是复杂度的天花板。适用条件：有 POP 阶层与工资的 T1+；自研可先用「岗位需求=缺口÷产出率、工资=基准×（1+缺口系数）」的 3 行近似。

6. **物流默认「任务式搬运 + 显式预留」，区域网络只在需要时引入旗路网（T109）** — 机制：搬运是普通 Job（MOVE→TAKE→MOVE→PUTIN），物品/格/容器在作业期间被 `Reservation`/`Claim` 锁定（带 TTL），源/目标可达性在派工时判定；Widelands 的旗路网则把节点（Flag）连成图，建路**立即合并**经济、拆路**延迟分裂**（200 ms 后的 `balance` 用 A*/Dijkstra 懒判定），由 `Request/Supply/Transfer` 匹配，优先级 `weighting(priority) × max(1, waiting) × max(1, 30000−cost)`，货物边权加拥堵项，工人有 18 s 驱逐黑名单。代表：`13-widelands:src/economy/economy.cc:1370-1389,949-985,1162-1244,1284-1364`、`src/economy/request.cc:282-323`、`src/economy/flag.cc:282-316,443-473`；`10-project-porcupine:Assets/Scripts/Models/Inventory/Inventory.cs:23,102-140`（`ClaimDuration = 120` 秒）；`06-rim-rs:crates/rimworld_sim/src/reservation.rs:84-124`。为什么：任务式搬运与既有 Job 系统同构、可存档、易调试；旗路网的收益是「局部路由 + 增量平衡」，但复杂度与死锁面更大。代价：任务式搬运在数百搬运者时会产生抢物与抖动（靠预留与先匹配后移除避免）；旗路网在 131 个节点以内不核账；deferred split 窗口内可能把已断的旗当连通（最终一致）。适用条件：小地图/少搬运者用任务式；有长距离干线、仓库—工地反复运输且搬运者多时再上旗路网或抽象的「区域间运输路线」。

7. **贸易路线由「价差 > 运输+关税+风险」触发，货物流量温和调整；路线同时传播技术/文化/疫病** — 机制：两市场间路线保存每商品 `volume`（在途/周期量）、`distance_km`、`max_throughput`；Alice 用 `change = 0.01*(0.1+0.001*vol)*diff` 缓慢调量、按 `485` 行级的禁运/封锁/关税判定；FMG 用运输距离×地形作为 carriage，订单簿按价排序、市场毛利 `0.035×√(1+fee/35)` 上限 0.5；Veloren 用「余货支付 + 缺口买入」并以 `effort` 扣运输容量。代表：`17-project-alice:src/economy/economy_trade_routes.cpp:165-312`（`trade_route_compute_change_multiplier`）、`src/economy/economy.cpp:3121`（国家×国家贸易矩阵缓存，**O(nation²)**）、`25-fantasy-map-generator:src/model/economy/markets-generator.ts:13-17,344-355`、`16-veloren:world/src/site/economy/mod.rs:912-954`。为什么：价差驱动让贸易自然出现又自然消失，不需要单独「贸易 AI」；运输成本是地理与道路系统影响经济的接口；传播挂在「交付回执」上才不会凭空传染（草稿 08 §4 已定此规则）。代价：每条路线×商品是潜在 `O(R×G)` 存储；路线系统需处理封锁、劫掠、断供；纯价差模型对「战略物资」无感（需市场政策/禁运白名单）。适用条件：T2 且至少有两个聚落存在稳定价差；否则只保留抽象「贸易协议」即可。

8. **离线预热/预模拟只在开局做一次且必须与运行期同一确定性路径；预模拟的步数、种子、分支必须写进配置而非构建宏（T15）** — 机制：alice `presimulate` 先设 `control_ratio=0.5`，循环 `update_employment → daily_update(presimulation=true) → ai::update_budget` 共 730 步；Veloren 用 2000 步（每步 3 个月、共 500 年）离线历史生成初始价格/劳动力/人口；FMG 用「一日」冻结经济生成初始库存/价格/订单。代表：`17-project-alice:src/economy/economy.cpp:1051-1070`；`16-veloren:world/src/site/economy/context.rs:37-38,155-165`；`25-fantasy-map-generator:src/model/economy/markets-generator.ts`（转引 REPORT §5.6）。为什么：新开局的价格/就业/库存若从零冷启动，前几分钟必然剧烈震荡；预模拟是把「已经繁荣过」的稳态交给玩家。代价：开局耗时（Veloren 一次生成 2000 步是服务器启动耗时的一部分 `[推断]`）；预模拟路径若与运行期不同（加速分支、不同随机、不同步数）会制造「debug 能复现、release 不能」的幽灵。**已核验的反例**：alice `economy.cpp:1058-1062` 是 `#ifdef NDEBUG` 时 `steps = alice_economy_presim_days`（发布版 730），`#else` 才是 2（debug 版只跑 2 步）——两份报告写成「NDEBUG 下只跑 2 步」正好写反，引用时以源码为准。适用条件：有存档/回放要求且希望开局即稳态的 T1+；T0 不需要预模拟（库存由 `floor/target` 直接初始化即可）。

9. **「货币」最省事的形式是普通商品 Coin；税收/国库/稳定度是 T3 的加法层，不是经济内核** — 机制：Coin 作为 `Good` 之一参与库存、携带、运输、交易（Veloren `STARTING_COIN=1000`、`values[Coin]=2.0`；alice `money_rgo` 单独处理、关税/补贴/贷款围绕国库）；FMG 的 `StateFinance` 只有销售税/人头税/市场许可费/预算/国库/关税几个标量；33-zhulu 用 `TreasuryManager` 年度结算 + `StabilityManager` 惯性 `0.8*old+0.2*target` 并向 `ModifierPipeline` 写「稳定度税收乘算、忠诚加算」。代表：`16-veloren:world/src/site/economy/mod.rs:886-910`（Coin 与普通商品同一价值迭代）、`25-fantasy-map-generator`（转引 REPORT §5.3）、`33-zhulu-rebuild:Scripts/Domain/StabilityManager.cs:68`、`17-project-alice:src/economy/economy.cpp:5526-5529`（`market_tax` 从储蓄扣给市场投资池）。为什么：把货币当商品，就无需另写一套「货币总量/通胀/汇率」；财政只需记录「收多少、花到哪、对忠诚/稳定度的边际影响」。代价：没有货币总量与通胀模型，极端战争/掠夺会耗尽 Coin 导致通缩；工资用粮还是钱、税基如何计量需要显式规则。适用条件：T2 起引入 Coin；T3 做税种与国库；不做央行/汇率。

10. **经济必须挂到确定性调度上：固定阶段顺序、分频周期、错峰、按市场/聚落分区并行；热字段整数化** — 机制：alice 经济每日更新一次、按市场并行（`execute_parallel_over_market`）、POP 用 `execute_staggered_blocks` 按 `(day+offset)%days` 分摊、pop 量化字段（好战/觉醒 uint16、就业 uint8）、所有系数进 `defines`；04 把 5000 个省的月更按经度分散到 86,400 个 tick 槽；goblin 25 Hz 主循环里 `time % 25 == 0` 跑 1 Hz 库存、NPC 思考 5 Hz。代表：`17-project-alice:src/economy/demographics.cpp:2116`、`src/economy/economy_production.cpp:2059-2061`、`04-songs-of-foss:sote/game/entities/world.lua:137-148`、`09-goblin-camp:Source/Util/Game.cpp:1257`。为什么：经济天然是「日/月结算」的慢系统，把慢系统从每 tick 主循环剥离同时不引入线程，是确定性、性能与可调试三赢。代价：需要一张「周期—阶段—预算」注册表来防止周期打架（草稿 13 §5 已有 40/100/400 三层）；跨周期数据依赖（昨天价格/昨日库存）必须显式冻结，否则同一周期内先后顺序改变结果。适用条件：所有单机/多人世界；并行只在「市场之间互不共享可变状态」时安全。

## 分歧、冲突与裁决建议

> 回应 `CONFLICT_PRESCAN.md` G17（本专题主议题）及相邻的 G02/G10/G12/G14，并核验 Q10、Q11；另列出 3 组新发现的分歧/纠错。

### 冲突 1（G17）：价格随交易动态变化（alice/04）vs 生成期冻结价（veloren/fmg）vs 库存阈值无价（goblin/widelands/porcupine）

- **正方（动态价格）最强论据**：只有动态价格才能让玩家行为（屠杀、烧田、囤粮、开矿）反馈到经济；alice 用 `price.hpp` 的平滑反馈环 + 置信度把「价格—需求—就业—生产」闭成自洽迭代，且经 730 天预模拟抹平冷启动（`17-project-alice:src/economy/price.hpp:13-51`、`economy.cpp:5776-5787`、`04-songs-of-foss:sote/main.lua:97-99`）。`19-citybound` 也用「需求—报价—行程—成交」闭环，但**没有价格发现**（价格硬编码在各 kind 的 `Offer::new`，`reports/19-citybound/REPORT.md` §5.1；已核验 `mill/mod.rs:139-142` 的 `EvaluationRequester` 为空）。
- **反方（冻结/无价）最强论据**：veloren 的 2000 步 Lange-Lerner 离线历史在生成期就给出稳定价格、劳动力和人口，运行期只读快照；fmg 用无随机的一日轮转就能自洽出库存/价格/税收/订单（`16-veloren:world/src/site/economy/context.rs:37-38`；`25-fantasy-map-generator:src/model/economy/trade.ts:19-27`）；goblin 的阈值派单与 widelands 的 Request/Supply 匹配在没有任何价格的情况下撑起了完整殖民地/即时战略经济（`09-goblin-camp:Source/Mechanism/StockManager.cpp:130-260`、`13-widelands:src/economy/economy.cc:1370-1389`）。动态价格的代价是 6913 行 `economy.cpp`、47 个阶段、上百 `defines` 的调参债，且 alice 的并行/静态缓冲只有注释契约。
- **适用边界**：T0 适合「玩家只想看聚落兴衰、不关心物价」；冻结价适合「世界生成历史 + 玩家不直接交易」；只有当玩法包含「玩家/事件能改变供需并期待物价与迁移响应」时，动态价格才值得。
- **裁决建议（专题侧）**：**分层，不二选一**——T0 用无价库存；T1 在每聚落市场加「供需反馈价格 + 置信度 + 期望/实际概率」，但只用简化版（商品 speed 0.02/平滑 0.0075，价格与置信度各一个标量，需求看昨日价，每 40 tick 一次）；T2 才加价差商队与 Coin；生成期可选「离线历史（veloren 式）」。明确**不照抄** alice 的 40 阶段全管线与 veloren 的「运行期不 tick」（Q10 已核验：`Economy::tick` 只在 `context.rs:211` 被调用，`world/src/lib.rs:169-171` 的 `World::tick` 为空）。若自研要「玩家行为影响市场」，必须把经济 tick 接到 40 tick 周期或事件上并重做成本预算（转引 veloren DEEP_DIVE §4.6/§7.1 同一结论）。

### 冲突 2（G02/G10，经济侧）：经济放在生成期一次算完，还是运行期逐刻/每周期 tick？

- **正方（运行期 tick）**：alice 每日跑整条管线，04 把省月更错峰到整月 86,400 个 tick 槽（`04-songs-of-foss:sote/game/entities/world.lua:137-148`），goblin 以 1 Hz 跑 StockManager；经济必须是「活」的，玩家才能通过军事/神力/贸易改变它。
- **反方（生成期冻结）**：veloren 的站点经济是纯 worldgen 阶段（`world/src/sim2.rs:4` → `world/src/site/economy/context.rs:211`；`world/src/lib.rs:169-171` 空 tick），fmg 根本没有主循环；这样世界生成慢一点、运行期零开销。
- **适用边界**：veloren 的离线模型给出「500 年历史」的厚重感，但所有城市同价（`mod.rs:147-160` FIXME）且玩家挖矿/建城不影响任何价格；fmg 的冻结经济甚至不允许「时间流逝改变市场」。
- **裁决建议**：**双轨**——生成期可跑一次确定性离线历史（固定种子、固定步数、可跳过、带进度条，产物写进存档初始值），运行期经济必须由**40 tick 经济周期**驱动（草稿 08 §2 已定），仅在周期内用「昨日输入冻结」避免同周期顺序耦合；远区聚落可用「每 N 周期结算一次」的 LOD（如 1/4 频率）但不得停止。

### 冲突 3：市场/经济的空间与人口抽象粒度——省份 POP 市场（alice）vs 站点 GoodMap（veloren）vs 家庭代理（citybound）vs 省=市场（04）vs 村库存（goblin/draft）

- **正方（个体/家庭代理）**：citybound 让每个家庭按 `importance` 查表取 top5 缺口、向市场 `search` 扇出报价、按 `deal_usefulness = Σ(delta·graveness)/duration` 选成交，再生成 Trip（`19-citybound:cb_simulation/src/economy/households/mod.rs:321-456`、`market/mod.rs:148-233`），最贴近「每个小人都有自己的理由」。
- **反方（聚合 POP/固定数组）**：alice 每省一个劳动市场（5 档教育）与每州一个商品市场，POP 是 compactable 实体（30 万上限）按 `(province,culture,religion,pop_type)` 聚合；veloren 每站 `GoodMap<f32>`（24 项定长）与 `LaborMap`，无个体；04 的 `POP` 兼作 `Character`（`character_flag` 区分），只有已定居省份进入月度经济。
- **适用边界**：citybound 家庭代理能表达「上班族早晨买早餐、周末采购」，但 5 种生产 kind 是空实现、`AsyncCounter` 无超时、超卖靠回滚 hack（已核验 `mill/mod.rs:139-142`；REPORT §5.1/避坑），说明纯个体市场在完整经济上难落地；alice 的聚合在 30 万 POP 下可行但需要大量量化/缓冲工程。
- **裁决建议**：**市场单元 = 聚落（Settlement/City），而非每个体**；聚落内按「阶层/职业小数组（≤8 类）」聚合需求与劳动供给，与草稿 08 的「名册 + 派生」一致；个体只在「玩家近场/英雄/名册重点人物」展开为具名消费者，经 `transfer` 把口粮/日用品送到个人或直接记账。禁止为每个村民建一个市场参与者对象（`[综合推断]`；依据 citybound 的失败面与 alice 的规模教训）。

### 冲突 4：物流范式——旗—路—搬运工网络（widelands）vs 任务式搬运（goblin/porcupine/rim-rs）vs 传送带/插件式（mindustry/porcupine-fork）

- **正方（旗路网）**：widelands 的旗路网是唯一完整处理「长距离干线 + 动态拓扑 + 拥堵代价 + 双经济（货/工）」的样本：合并即时、分裂延迟、Request/Supply/Transfer、优先级老化、拥堵边权（`13-widelands:src/economy/economy.cc:1370-1389`、`flag.cc:282-316,443-473`）；结构文档化最好（DEEP_DIVE §1）。
- **反方（任务式搬运）**：goblin 的 Pickup 子作业前置链（`09-goblin-camp:Source/Mechanism/Construction.cpp:795-866`）、porcupine 的 `InventoryClaim` 120 秒 TTL（`10-project-porcupine:Assets/Scripts/Models/Inventory/Inventory.cs:23`）、rim-rs 的 `ReservationManager`（`06-rim-rs:crates/rimworld_sim/src/reservation.rs:84-124`）都与 Job 系统同构、代码量小。mindustry 的传送带/路由器把「物流」变成玩家可见的工厂布局玩法，是另一种品类核心。
- **适用边界**：旗路网适合「道路节点固定、运量大、需要拥堵反馈」的 RTS；任务式搬运适合「聚落内任意点对点、物品多样但量少」的殖民模拟；传送带适合「单格工厂」子玩法，不适合 4 m 瓦片上的上帝模拟主世界（否则每格物流状态爆预算）。
- **裁决建议**：主世界默认**任务式搬运 + 显式预留（Item/Cell/Slot/Tool/Pile + Destination，带 TTL）**；当出现「聚落间/仓库—工地固定干线」时，以**抽象运输路线（route + capacity + cost）**代替逐格旗路网；若未来做工厂子玩法，可局部引入 Consume+传送带，但不进主经济账本。

### 冲突 5：生产链建模路线——Lua 生产程序 DSL（widelands）vs 配方解耦（goblin）vs Consume 组合（mindustry）vs 槽位工坊（porcupine）vs 生产函数+就业梯度（alice）

- **正方（DSL 最灵活）**：widelands 的 `consume=/produce=/callworker=/return=` 能表达「需要工人、需要工具、概率副产物、条件返回、乘船/教学」等复杂程序（`13-widelands:src/logic/map_objects/tribes/production_program.cc:1231`），内容全在 Lua，Mod 无需改引擎。
- **反方（数据配方最可维护）**：09 的 `Item::Presets` 把产物→工坊映射、`multiplier`、`components`、`fruits` 做成表，建筑只读数据（`09-goblin-camp:Source/Entity/Item.cpp:469`）；mindustry 用 `Consume` 组合 + 效率取最小，把所有「投入判定」收拢到一个接口（`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950-2011`）；alice 的工厂/工匠/RGO 是「产出 = f(就业, 投入, 价格)」，没有可点开的配方。
- **适用边界/代价**：DSL 表达力强但热路径进脚本 VM 慢且难静态校验（widelands 把热点做在 C++ 解释器、Lua 只做定义）；数据配方易校验、易 UI 化，但遇到「多步骤/条件/教学」会演化出字段爆炸（09 有 `fruits/container/fitsin/constructedin` 等隐式语义）。
- **裁决建议**：**数据 `RecipeDef` 为主 + 统一 `efficiency = min(inputs)` + 输出槽/输入槽模型**；需要条件/概率/副产物用字段（`byproducts: [(Good, u16 prob_bp)]`、`requires_tool`、`requires_tech`），不引入脚本 DSL 进 40 tick 经济结算；脚本钩子只用于低频事件（如「节庆时加产」）。配方必须在加载期校验（设施、科技、物品 ID 存在；输入/输出非空；概率和 ≤ 10000 bp）。

### 冲突 6：劳动/工作分配——权重随机（ashfolk）vs 匈牙利（goblin）vs 优先级 giver+预留（rim-rs）vs 最低库存派单（goblin）vs 市场梯度（alice）

- **正方（全局最优匹配）**：goblin 每 tick 在每优先级/每类最多 20 个作业与全部空闲 NPC 上做 `10000−曼哈顿距离`（无工具 −2000）最大权匹配，`O(N³)` 匈牙利给「总距离最小」的派单（`09-goblin-camp:Source/Task/JobManager.cpp:376-431`）；但矩阵行数不设上限，150 空闲 NPC 就是 150×150×4 次/25 Hz（DEEP_DIVE §2.6）。
- **反方（局部贪心/权重）**：ashfolk 13 项 `WORK_OPTIONS` 按权重抽取（食物短缺时采集权重成倍上升，`01-ashfolk:src/simulation/society/work-planner.ts:38,216-250`），rim-rs 用 `naturalPriority + (4−priority)×100000` 排序后逐个 giver 试派 + 预留（`06-rim-rs:crates/rimworld_sim/src/work.rs:129-173,534-656`），alice 用就业梯度自组织。
- **裁决建议**：**先「优先级 → 距离/代价 → Top-K 候选 → 贪心派单 + 预留」，小规模（≤20×20）可选匈牙利；禁止行数无上限的方阵**；对经济侧岗位，T0 用「缺口÷产出率→岗位数」，T1 用「利润梯度」微调，不做每 tick 重算。优先级/代价必须写进数据（`WorkTypeDef.natural_priority` 式）而不是散落代码。

### 冲突 7：货币/财政是否进主线——无货币（goblin/widelands/fmg 无真实货币）vs Coin 即商品（veloren/alice/draft）vs 默认粮本位

- **正方（无货币）**：goblin、widelands、porcupine 的 T0 经济全部都无货币且完整；fmg 的 `Market` 只有 `{stock, price}` 无货币总量；货币会带来通胀、汇率、工资刚性等玩家难以理解的变量。
- **反方（需要货币）**：veloren 把 Coin 作为 24 种 `Good` 之一参与同一价值迭代（`16-veloren:world/src/site/economy/mod.rs:886-910`），alice 的税/关税/补贴/贷款/工资围绕国库与市场货币存量展开；dwarfcorp 用「现金流 + 欠薪→罢工」证明货币能制造强叙事压力（`08-dwarfcorp:DwarfCorp/Components/AI/DwarfAI.cs:458-528,609-622`）；33-zhulu 的 `TreasuryManager`+`StabilityManager` 显示财政—稳定度耦合是宏观玩法的重要来源。
- **适用边界**：若玩家主要体验是「造人与看部落成长」，Coin 只是多一种物品；若要做「王国/税收/军队/工程」的文明层，Coin、工资、国库几乎是必需。
- **裁决建议**：**Coin 进主线但降格为普通 `Good`**（不设货币总量目标、不做汇率、不做通胀指数），T2 引入；T3 再上税种（人头/土地/贸易/关税）→国库→预算→稳定度（惯性 0.8/0.2 + 软饱和，参考 33）；允许「粮本位/以物易物」作为无 Coin 的开局与缺钱兜底。

### 冲突 8（对报告/摘要的纠错，新增）：预模拟步数的 `NDEBUG` 分支被两份摘要写反

- 现象：`reports/17-project-alice/DEEP_DIVE_pop_economy_threads_SUMMARY.md` 第 10 条与 DEEP_DIVE §3.11 称「NDEBUG 下 presim 只跑 2 步而非 730 步」，而源码 `repos/17-project-alice/src/economy/economy.cpp:1058-1062` 是 `#ifdef NDEBUG steps = alice_economy_presim_days; #else steps = 2;`——即**发布版（NDEBUG 已定义）跑 730 步，debug 版只跑 2 步**。影响：任何「release 不预热、debug 才预热」的结论与平衡/复现假设都要反过来；也说明预模拟只在 release 生效，debug 下看到的开局冷启动才是非典型。已在 INBOX 登记纠正。
- 同类需注意：`reports/13-widelands` 的 `check_imports` 常量与 `request.cc` 溢出风险为 `[推断]`；`reports/19-citybound` 的 5 个生产 kind 空实现已由源码核验（Q11 从「推断」升为「已核验」）；`Q10` 已核验：veloren 运行期不 tick 经济，`Economy::tick` 只在 `context.rs:211` 调用，`World::tick` 为空（`world/src/lib.rs:169-171`）。

## 算法与数据结构速查

> 以下伪代码以《新世界盒》草稿 08 的 40 tick 经济周期与整数定点为前提，标注来源；参数表给出原始项目值与我方建议范围。所有公式的「单位、范围、稳定性」写在注释里。

### P1 市场价格更新（T1，来源 alice `price.hpp:13-51` + `economy.cpp:5776-5787`）

```text
// 输入：market m, good g, 昨日 supply/demand（已冻结）
// 常量（商品）：SPEED=0.02, SMOOTH=0.0075, MIN=1e-6, MAX=1e6
expm1_trunc(x):            // x ∈ [-1,1]，x 超出时先 clamp
    return (1 + (0.5 + x/6) * x) * x          // 误差 ~O(x^4)，x=1 时得 1.6667 vs 1.7182，误差约 3%
change(cur, supply, demand, SPEED, SMOOTH):
    s = supply + SMOOTH * 1.05                // 避免除零/奇点
    d = demand + SMOOTH
    p_sell = min(d / s, 1)                    // 卖方成交概率
    p_buy  = min(s / d, 1)
    delta  = expm1_trunc(p_sell - p_buy)      // 供>求 → 负 → 降价；供<求 → 正 → 涨价
    next   = cur + cur * delta * SPEED        // 相对变动；SPEED 小保证平滑
    return clamp(next, MIN, MAX)

// 每 40 tick（每协议周期），在需求/出清/就业/生产/收入之后、周期末尾：
for each market m, each good g:
    next = change(price[g], % supply, % demand)
    r = price[g] / next                        // 先算 ratio 再写，避免读到已更新的值
    conf[g] = clamp(conf[g] * min(r, 1/r) + 1/365, 1e-4, 1.0)
    price[g] = next
// 劳动/服务：SMOOTH=1.0 防除零；劳动价格可用 0.0001 速度逼近 min_wage 目标（alice :5700）
```

参数与稳定性：`SPEED=0.02`、`SMOOTH=0.0075`（商品）/`1.0`（劳动、服务）；价格夹 `[1e-6, 1e6]`（Q12 定点时对应 1..(1<<24) 量级）；`x=p_sell−p_buy∈[−1,1]` 恒成立，故三次近似不会爆炸，但 `x≈±1` 时误差约 3%，若要求严格可改查表 `expm1_lut[2048]`（`[综合推断]`）。定点化：`price` 用 `i64` Q12，`delta` 用 Q12，乘法后右移 12 并饱和。

### P2 市场出清：期望/实际购买概率（来源 alice `economy.cpp:4338-4367,4966,4983`）

```text
// 每商品（市场级）：
actual_pb   = min(1, supply == 0 ? 0 : supply / demand)   // 今日真实满足率
actual_ps   = min(1, demand == 0 ? 0 : demand / supply)
new_exp_pb  = min(1, (agg_supply + 0.25) / (agg_demand + 0.25))
exp_pb      = old_exp_pb * DELAY + new_exp_pb * (1 - DELAY)   // DELAY=0.1（alice_sat_delay_factor）
consumption = actual_pb * demand                                // 实际成交
// 需求方预算不足时：按层级 life → everyday → luxury 扣减；买不到的部分退回 savings
// 满意度：sat = sat * 0.999 + gain * 0.001（每周期），sat ∈ [0,3] 映射三段
// 本周期顺序（不可换）：需求 → 出清 → 退款/利润 → 满意度/literacy → 劳动供给 → 就业
//                    → 生产(扣投入/产出) → 收入 → 税/关税 → 需求权重漂移 → 价格(P1)
```

复杂度：每市场×每商品 O(1)，`M×G`；建议 G≤24（veloren `GoodIndex::VALUES` 定长 24 的先例），M 为聚落数。稳定性：`+0.25` 平滑项在 `demand=0` 时防 0/0；`DELAY` 必须 `(0,1)`，取 0.1 让供需变动约 1 个周期内被感知。

### P3 T0 最低库存自动派单（来源 goblin `StockManager.cpp:130-260`，简化）

```text
// 每 40 tick（或 1 Hz 的整周期）对每个 ItemType：
for t in Goods:                                  // 按枚举升序，确定
    diff = min_stock[t] - stock[t]               // >0 缺口；<=0 过剩
    if t in producible && min_stock[t] > 0 && diff > 0:
        diff = max(1, diff / recipe_multiplier[t])     // 按一次产出折算，至少 1
        if t in from_trees:  diff -= active_fell_jobs(t);  for each designated_tree: if diff<=0 break; spawn(fell(tree)); diff-=1
        elif t in from_earth: diff -= active_gather_jobs(t); spawn at rate max(1, |designated|/100)
        elif t == Water: diff -= active_water_jobs(t); if diff>0: spawn(fill_barrel)
        else:  // 工坊生产
            ws = workshops_of(t); if |ws| == 0: continue
            per_ws = min(max(1, diff / |ws|), 10)        // 每工坊限流 10
            for w in ws while diff > 0:
                queued = count_in_queue(w, t); diff -= queued
                for i in 0..(per_ws - queued):
                    w.add_job(t); if rand_below(10) < 8: diff -= 1   // 80% 概率扣减，保留 20% 过排
    if t in dumpable && diff < -(min_stock[t] <= 0 ? 100 : 2*min_stock[t]):
        if rand_below(60) == 0: spawn(dump(t))
```

注意：09 的 `fromTrees` 用**全部**伐木作业数抵扣每一种树产物（多产品树会互相抵扣，`StockManager.cpp:140`）；`designatedTrees` 的 erase 后 for 又自增会跳过下一棵（`:170-173`）——自研必须按 (物品, 树) 成对计数，并使用 `while`/索引不跳跃。`diff/multiplier` 向下取整 + `max(1,…)` 导致过产，是 09 的「兽人效率」来源（可保留 20% 随机不扣减作为风味，但需用确定性 PRNG）。

### P4 生产链 tick：Consume 式效率与进度（来源 mindustry `BuildingComp.java:1950-2011,1933-1935`）

```text
// 每个生产建筑每周期（或分频）：
fn update_consumption(b):
    if !b.enabled: b.efficiency = b.optional_eff = 0; return
    update = b.should_consume() && b.production_valid()
    min_eff = 1.0
    for c in b.non_optional_consumers:            // 输入物品、电力、工人、液体...
        e = c.efficiency(b); min_eff = min(min_eff, e)
    opt_eff = 1.0
    for c in b.optional_consumers: opt_eff = min(opt_eff, c.efficiency(b))
    b.efficiency = min_eff; b.optional_eff = min(opt_eff, min_eff)
    if !update || b.efficiency <= 0: b.efficiency = 0; return
    for c in b.update_consumers: c.update(b)      // 真正扣料（仅当效率>0）

fn tick_recipe(b, dt):
    b.progress += b.efficiency * dt / recipe.work_ticks   // mindustry: edelta()/craftTime
    if b.progress >= 1.0:
        if output_slot_has_room(recipe.outputs) && inputs_available():
            consume_inputs(); produce_outputs(recipe, b.efficiency)
            b.progress = 0
        // 输出槽满：进度保留（porcupine 把成品留在工坊内），不丢料
```

参数：mindustry `timeToSleep=60` 帧（1 秒无活动移出更新组，`:655-672`）、`ipt=1`、`maxInstructionScale=5`、`maxInstructionsPerTick=40`（逻辑块，旁证）；porcupine 5 Hz tick（0.2 s）、10 桶慢更、`InventoryClaim` TTL 120 s。复杂度：每建筑 × 消费者数 ≤6，O(B)；效率取最小即可在单次线性扫描内得到，不需要求解。

### P5 工作—工人匹配（T0/T1 微观，来源 goblin `JobManager.cpp:376-467` + rim-rs `work.rs:129-173`）

```text
// 候选压缩（先过滤，后矩阵；防 O(N^3) 爆炸）
fn assign_jobs(idle_workers, open_jobs):
    for priority in [VERYHIGH, HIGH, MED, LOW]:           // 数据化顺序
        jobs = take_first(open_jobs[priority], filter=ready && tool_ok, limit=20)   // 列上限 20
        if jobs.empty: continue
        workers = k_nearest(idle_workers, jobs.bounds, K=20)                     // 行也截断！09 只截了列
        score[i][j] = (workers[i] 有工具类 ? 0 : -2000) + (10000 - manhattan(worker.pos, job.first_task.target))
                      // 越界/无效 → 1；有工具惩罚不阻止取工具任务（goblin 原意）
        match = hungarian_max(score) if |workers|<=20 && |jobs|<=20 else greedy_by_score(score)
        for (i,j) in match: if j < |jobs|: job.assign(workers[i]); reserve(job.resources); start(job)
    // 失败/空缺每 tick 不会丢；下一次重算（09 的空位 NPC 留在等待队列）
```

复杂度：截断后最坏 8 组×20³≈6.4 万次/周期，远低于 09 的 150×150×4×25 Hz（约 3×10⁸/s `[推断]`）。`score` 用整数；`10000−manhattan` 要求地图尺度 <10000（09 地图远小），自研 1024²/2048² 可用 `10000 − dist` 或改 `100000 − dist`。工具惩罚 `-2000` 是经验值；车辆/船/电梯代价应作为独立项（dwarfcorp 把电梯队列计入寻路代价，`CREATUREMOVEMENT` 转引）。

### P6 物流请求优先级与旗路网平衡（来源 widelands `request.cc:282-323`、`economy.cc:1370-1389`，T2 可选）

```text
// 优先级（get_priority）：越大越先
if priority == VERYHIGH: return UINT64_MAX
if priority <= VERYLOW: return 0
return weight[priority] * max(1, now - required_time) * max(1, 30000 - cost)   // cost=估计到达毫秒
// weight: Low=1, Normal=64, High=4096（源码；自研用 i64 防 uint32 回绕[推断]）
// 匹配：priority_queue (priority, pairid) 排序；priority==0 仅当队头为 0 才出队（防插队/防饿死）
// 平衡六阶段（每 200 ms 节流，由命令队列触发）：check_splits → recalc_districts →
//   create_requested_workers → balance_requestsupply → handle_active_supplies → check_imports
// 分裂：拆路时只登记 split_checks_（OPtr 对），200 ms 后对每对 flag 跑 A* 判连通；断了则 split
// 进口替换：remaining_steps>12 且节省>max(10800 ms, old_cost/4) 才换本地供给（每请求每轮至多一次）
// 搬运工：路本身向经济发 Request(wwWORKER)，优先级 kNormal
```

参数：`kTryImportThreshold=8`（第一遍只找 ≤8 的近供给）、`kSupplyReplacementMinSaving=10800 ms`、`kSupplyReplacementRatio=4`、`Flag.ware_capacity=8`、`kMaxTransferPriority=16`、`kBlacklistDurationAfterEvict=18000 ms`、阈值硬编码待配置化（`economy.cc:1284-1296` TODO）。复杂度：`find_best_supply` 每请求扫描全部 supply（两遍），每 flag 去重；`balance` 每次只处理到队列空或 0 级，O(R log R)。

### P7 Lange-Lerner 价值迭代（来源 veloren `mod.rs:886-910`，用于开局历史/离线档；修正重复库存）

```text
// 单站：demand[g] = Σ_l orders[l][g]*labors[l]*pop + orders_everyone[g]*pop
//       supply[g] = production[g]                      // 已含本周期产出，不要再加 stocks
// 修正：surplus = supply + stocks_before - demand       // veloren 原文 supply 已含 stocks，导致 2*stocks
val      = 2 ^ (1 - surplus / max(demand, eps))         // demand→0 时 clamp
values[g] = 0.8 * old_value + 0.2 * val                 // 0.8 EMA；val ∉ (0.001,1000) → None
labor_ratio[l] = values[output_good] * productivity[l]
sum = max(0.01, Σ max(0.01, labor_ratio[l]))
labors[l] = 0.8*labors[l] + 0.2 * max(labor_ratio[l], sum/1000) / sum   // 每职业保底 1/1000
// 生产：labor_productivity = min(1, stocks_before[g]/demand[g]) over input goods（缺料限制）
// 人口：food surplus>0 时 birth=0.05，否则 0；death=0.005；pop += dt/360 * pop*(birth-death)
// 离线：TICK_PERIOD=90 天，HISTORY_DAYS=500 年=180000 天 → 2000 步，每步 sites.par_iter_mut()
```

注意：veloren 原文 `supply = stocks + Σ yield` 且 `surplus = supply + stocks - demand`（`mod.rs:828-852`），实际是 `2*stocks + production - demand`；若要照搬须明确这是否有意（用 2 倍库存稳定化），否则应改成 `production + stocks_before - demand`。全站同价 FIXME（`mod.rs:147-160`）；劳动力保底 1/1000 保证新商品出现时能转产，代价是冷门职业永远占 0.1%。

### P8 贸易路线与商队（T2，来源 alice `economy_trade_routes.cpp:165-312` + fmg `trade.ts:19-27`）

```text
// 每路线 r、每商品 g，每 40 tick：
diff = price_b[g] - price_a[g]
unit_cost = dist_km * terrain_mult * (1 + loss_per_km) + tariff_bp/10000 * price_b + risk_premium
if diff > unit_cost:                                // 价差覆盖运输+关税+风险，才增发
    target_vol = min(capacity_left, min(unconsumed_a, want_b))
    vol = vol + 0.01 * (0.1 + 0.001*vol) * (diff - unit_cost) / max(price_a, eps)   // 温和逼近
else:
    vol = vol * 0.95                                 // 价差消失则衰减（alice decay 0.99~1）
spawn_caravan(route, goods=vol)                      // 真实运输：走 custody/transfer，抵达才入账
on_delivery: 传播技术/文化/信仰/疫病（各一次判定，挂回执不挂路线存在）
// fmg 纯函数参考：price = list * ((depth + demand)/(depth + supply))^2
//   floor=0.02*list, ceil=5*list; market margin = min(0.5, 0.035*sqrt(1+fee/35))
```

复杂度：`R×G`；alice 的国家×国家贸易缓存是 O(nation²) 的 4 张 map（`economy.cpp:3121`），200 国约 4 万格；自研若聚落/王国上千必须用稀疏邻接表（每条商路只存存在者）。参数：`merchant_cut_domestic=0.001`、`merchant_cut_foreign=0.05`、`trade_transaction_soft_limit=1000`、`min_trade_expansion_multiplier=0.15`、`trade_demand_satisfaction_cutoff=0.7`（alic constants；转引 DEEP_DIVE §6.2）。

### P9 建议数据结构（Rust，可直接转代码；`[综合推断]`）

```rust
pub const GOOD_COUNT: usize = 16;           // v1 冻结 16 核心商品；扩展槽上限 24（M-07-1）
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Good { Grain, Flour, Bread, Meat, Fish, Hide, Wood, Plank, Stone, Ore, Ingot, Tool, Weapon, Cloth, Coin, Luxury }   // 不含 Potion（药水走 ext 槽）；与 08 章 GoodId / SHARED_CONTEXT M-07-1 一致

#[derive(Clone, Copy, Default)]
pub struct GoodMap<T>([T; GOOD_COUNT]);     // 定长数组，零堆分配、可 memcpy 存档

// Q12 定点价格；stock 用 i32（单位：0.01 件或整件，按总量上限）
#[derive(Clone, Copy)]
pub struct MarketGood { pub stock: i32, pub reserved: i32, pub price: i32, pub ema_price: i32,
                        pub confidence: u16, pub exp_pb: u16, pub act_pb: u16,
                        pub demand: i32, pub supply: i32 }        // ≈ 32 B ×16 = 512 B
pub struct Market { pub goods: GoodMap<MarketGood>, pub labor: [LaborBand; 5],
                    pub fee_paid: u32, pub tariff_in: u16, pub tariff_out: u16 }  // ≈ 0.8–1.0 KiB/聚落
pub struct RecipeDef { pub id: RecipeId, pub inputs: &'static [(Good, u32)],
                       pub outputs: &'static [(Good, u32)], pub byproducts: &'static [(Good, u32, u16)],
                       pub facility: Option<BuildId>, pub work_ticks: u32,
                       pub requires_tool: Option<Good>, pub requires_tech: Option<TechId>,
                       pub eff_rule: EffRule /*AllMin | Any*/ }
pub struct RecipeState { pub progress_q16: u32, pub efficiency_q16: u16, pub input_slot: [(Good,u16); 2],
                         pub output_full: bool }                  // 约 16 B/工坊
pub struct TradeRoute { pub a: SettlementId, pub b: SettlementId, pub dist_km: u16, pub terrain_mult_q8: u16,
                        pub capacity: u16, pub tariff_bp: u16, pub risk_q8: u16,
                        pub volume: GoodMap<u16>, pub last_profit_q12: GoodMap<i32> }  // ≈ 80–140 B/路线
pub struct TradeCaravan { pub route: RouteId, pub cargo: GoodMap<i32>, pub depart_tick: u64,
                          pub return_tick: u64, pub status: CaravanStatus }
pub struct TaxPolicy { pub poll: u16, pub land: u16, pub trade: u16, pub tariff: u16 } // 基点
pub struct Treasury { pub coin: i64, pub income_year: i64, pub spent_year: i64,
                      pub tax_base: i64, pub debt: i64, pub stability_q8: i32 }
```

内存预算：`Market` ≈ 1 KiB × 2,000 聚落 = 2 MiB；`RecipeState` 16 B × 50,000 建筑 = 0.8 MiB；`TradeRoute` 140 B × 10,000 路线 = 1.4 MiB；`TradeCaravan` 100 B × 2,000 在途 = 0.2 MiB。全部可进存档分区、可做 `world_hash`。热字段（价格/置信度/满足率）用定点 + `u16`，冷字段（文本/统计）另存。

### P10 参数表（来源原始值 vs 自研建议）

| 参数 | 原始值 / 来源 | 自研建议（`[综合推断]`） |
|---|---|---|
| 经济周期 | 40 tick（草稿 08 §2，阶段 7） | 保持 40 tick；价格/出清/就业/税每周期一次 |
| 商品价格速度 / 加性平滑 | 0.02 / 0.0075（alice `price.hpp:63-64`） | 0.02 / 0.0075；首次调参先动 speed |
| 劳动价格速度 / 平滑 | 0.02 / 1.0（`price.hpp:78-79`） | 0.02 / 1.0；工资另按岗位缺口线性近似（可不用市场） |
| 价格范围 | [1e-12, 1e12]（`price.hpp:60-61`） | Q12 夹 [1, 2^24] |
| 置信度 | +1/365 每周期，clamp [1e-4,1]（`economy.cpp:5776-5787`） | +1/365；预模拟加速 ×3；仅 UI/调试用，不参与价格硬门 |
| 期望概率平滑 `Delay` | 0.1（`alice_sat_delay_factor`，`economy.cpp:4351`） | 0.1；若周期变长可 0.2 |
| 消费预算层级 | life → everyday → luxury（`economy_pops.cpp:125-520`） | 仅 2 层：生存（粮/水/燃料）→ 发展（工具/奢侈品） |
| 就业梯度 | `(cur*0.001+1)*grad*mult`，`sat<0.7` 不扩招（`economy_production.cpp:2040-2055`） | 简化为 `Δ = clamp((profit−wage)/wage, −0.1, +0.1)*base`；门槛 0.7 保留 |
| 预模拟 | alice 730 天（`economy.cpp:1051-1070`，NDEBUG 才跑 730）；veloren 2000 步×90 天=500 年（`context.rs:37-38`） | 开局可选 200–800 步（每步=1 周期），纯配置、不依赖构建宏；`[综合推断]` 10–200 ms 预算 |
| 库存下限/上限 | 草稿 08 `floor/target/ceiling`（如 Grain 40/120/240） | 保留；另加 `reserved`（工单预留不计入 free） |
| 工坊排队上限 | 10 个/工坊（goblin `StockManager.cpp:223`） | 同；另加「每物品全局排队上限」防 100 个工坊同造 |
| 生产乘数 | goblin `multiplier`；keeperrl `prodMult=0.15` | `RecipeDef.outputs` 数量；速度倍率放定义而非 `static const` |
| 短缺折算 | `max(1, diff / multiplier)`（goblin） | 保留；过排概率用 20%/确定性 PRNG（非 `Random::Generate(9)` 全局） |
| 工作匹配上限 | 每优先级每类 20、行不限（goblin `JobManager.cpp:392-402`） | 行、列都 ≤20/32；贪心回退；预留 TTL 60–120 s（porcupine 120 s） |
| 路线触发阈值 | `diff > 运输+关税+风险`；`capacity`；`min_trade_expansion=0.15`（alice） | 保留；另设单路线每周期最大发车 1 次 |
| 关税/市场费 | fmg 5% 默认（Ally 0%、Suspicion 20%、Rival 30%、Enemy embargo）；alice 内外差价 0.001/0.05 | 基点 0–3000；关系态查表；市场费 0–35 日费 |
| 税率 / 稳定度 | 33 `stability=0.8*old+0.2*target`；税收乘 `1+(stab−50)*0.004` | 税率 0–30%；稳定度 0–100，惯性 0.8/0.2 或 0.9/0.1 |
| 饥饿/口粮 | 草稿 08 `disposable = held − reserved`；`quota = disposable/pop` | 保留；`short>0` 只推饥荒状态机，不直接扣人 |

## 选型决策树 / 决策矩阵

**决策树（按玩法规模选档）**

```text
需要经济吗？
├─ 否（纯物理/生态/生成器）── 不做（05/20/21/26 反例）
└─ 是：玩家能直接干预供需吗（神力杀生、烧田、封路、征兵）？
   ├─ 否 ── T0：聚落库存池 + floor/target/ceiling + 数据配方 + 最低库存派单（goblin/porcupine/draft 08）
   └─ 是：有多个聚落且彼此可达吗？
      ├─ 否 ── T0 + 聚落内“轻量价格提示”（04 式本地价特征，只读展示，不回写行为）
      └─ 是：需要“物价/工资/国库”进入玩法面板吗？
         ├─ 否 ── T1：每聚落 Market + 价格 EMA/置信度 + 期望/实际概率；商队只作“贸易协议”抽象
         └─ 是 ── T2：T1 + Coin（普通商品）+ 贸易路线（价差>成本）+ 工资；可选开局离线历史
                    └─ 需要税收、军费、工程、稳定度/叛乱？ ── T3：税种→国库→预算→稳定度（33）
```

**决策矩阵（按场景）**

| 维度 | 小规模原型（≤64² 或 1 聚落） | 中等单机（512²–1024²，≤200 聚落） | 大规模/多人（2048²，≤2000 聚落） | Web/GPU 原型 |
|---|---|---|---|---|
| 档位 | T0 | T0→T1（M2）→T2（M3） | T1 + LOD + 可选 T2/T3 | T0 |
| 价格 | 无（本地提示可选） | T1 每聚落，16 商品定长数组 | T1；远区 1/4 频率、只算活跃商品 | 无或 T1 简化 |
| 市场出清 | 库存直接扣 | 双概率 + `Delay=0.1` | 分区并行（市场互不共享）；错峰 | 同中 |
| 物流 | 任务式搬运 + 保留 | 任务式 + 抽象路线（T2） | 路线容量/关税/风险；远区抽象 | 任务式 |
| 生产 | 配方表 + 槽位 | 配方 + Consume 效率 + 队列 | 同 + 建筑休眠（mindustry 式） | 配方表 |
| 预模拟 | 无 | 可选 200–800 步 | 可选 2000 步离线历史（veloren 式，固定种子） | 无 |
| 货币/财政 | 无 | Coin 作为物品（T2） | Coin + 税/国库/稳定度（T3） | 无 |
| 参考项目 | 09/10/01 | 17/04/25/13 | 17/16/33 | 09/25 |

## 避坑清单

1. **预模拟的构建宏分支写反** — 现象：报告称「NDEBUG 下只跑 2 步」，源码 `#ifdef NDEBUG` 反而是 730 步、`#else` 是 2 步（`17-project-alice:src/economy/economy.cpp:1058-1062`）。后果：release 与 debug 开局经济初值不同，且「只在 release 出现」的数值问题成为常态。规避：步数/升温曲线/种子全部进配置，不依赖 `NDEBUG`；CI 用同一 release 配置跑固定种子对比。
2. **`surplus` 重复计入库存** — `16-veloren:world/src/site/economy/mod.rs:851-852` 的 `supply` 已含 `stocks`，`surplus = supply + stocks − demand` 实际为 `2*stocks + production − demand`，导致价值被库存主导。规避：统一约定 `supply = production`、`surplus = production + stocks_before − demand`，并写单测（库存 100、产出 0、需求 50 → surplus=50）。
3. **经济只在 worldgen 跑、运行期不 tick（Q10 已核验）** — `world/src/lib.rs:169-171` 空、`Economy::tick` 只在 `context.rs:211` 调用、全站同价 FIXME（`mod.rs:147-160`）。后果：玩家行为无法改变物价。规避：经济 tick 接入 40 tick 周期/事件；若要地区差价，用「到资源地距离 + 运输成本」修正，别照抄「所有城市同价」。
4. **冻结经济 + 无价格发现冒充动态市场** — `19-citybound` 价格硬编码在 `Offer::new`，5 种生产 kind 的 `EvaluationRequester` 为空（`household_kinds/mill/mod.rs:139-142` 已核验），`AsyncCounter` 无超时、超卖回滚 hack。规避：T1 起至少实现「需求→库存→价格→出清」最小环；任何异步扇出都带超时与计数兜底。
5. **无价阈值派单的隐性错账** — goblin `StockManager.cpp:140` 用全部伐木作业抵扣每种树产物；`:170-173` 的 erase+for 跳过下一棵树；`Construction.cpp:379-396` 的 `allComponentsFound` 只保留最后一种组件；`SpawnProductionJob` 缺料直接 `pop_front()` 丢单（`:817-826`）；`Stockpile::FindItemByCategory` 只看每格首个物品（`Stockpile.cpp:127-128`）。规避：按 (物品, 来源) 成对计数；组件校验累加不在循环内重置；缺料不丢单，改为挂起/退队并记事件；库存容器支持多物品。
6. **线程/并行污染与「注释契约」** — alice 的 `SPSCQueue` 在 `parallel_for` 内投递、20+ 静态 scratch buffer 仅靠注释、`sanity_check` 为空（`economy.cpp:132`）、`register_demand` 的 `assert(isfinite)` 仅 debug（`economy_stats.cpp:37-49`）。规避：并行只做纯计算 + buffer → 串行 apply；NAN/负值一律 clamp+计数（不靠 assert）；每个市场独立数据，不做跨市场并行写。
7. **把「优先级/工资」放在无类型标量里导致回绕或死锁** — widelands `Request::get_priority` 全 `uint32_t` 乘法可能回绕 `[推断]`（`request.cc:311-322`）；`handle_active_supplies` 找不到仓库时 `return` 而非 `continue`（`economy.cc:1222-1226`）；`std::map<Request*>`/`std::map<Economy*>` 按指针序迭代影响确定性 `[推断]`（`economy.cc:998,1052`）。规避：中间量用 i64/u64、clamp；循环内用 `continue`；任何排序键加稳定 tie-break（`pairid` 式）。
8. **工坊暂停/输出阻塞的语义坑** — porcupine `Workshop.cs:188-190` 的 HaulConditions 分支误用 `RunConditions.ParamConditions`（可空引用）；`PauseAll` 只移到 `pausedJobs` 未从 `jobQueue` 移除，断电期间任务仍可能被领（转引 porcupine-fork REPORT）；输出槽满时成品留在工坊内（正确）但断电后进度要明确保留/冻结。规避：效率为 0 时进度冻结不推进、不扣料；暂停从队列移除并记录原因；空值检查用单测钉住。
9. **Tech/Job 门槛字段未接线** — neighborly `DefaultJobRoleDef` 把 `requirements=[]` 硬编码，技能门槛/晋升失效（`defs/defaults.py:760`，转引 SUMMARY）；幸存企业/空串名等生命周期洞。规避：所有 `requirements` 字段必须有加载期校验 + 端到端测试（「低技能不能升高级岗」）；企业/岗位关闭与再开放走事件，不做「只写不读」字段。
10. **纯概率事件无冷却/互斥** — neighborly `GetDivorced/BreakUp` 恒 ≥0.5 每月候选、`StartDating` 对已有伴侣仅降权 0.05（`plugins/default_events.py:408-417,619-629,696-706`，部分已核验 408）。规避：经济/社会事件都带冷却、互斥与每角色每周期至多一次；只对 `p(≥阈值)` 做加权抽签而非「概率即触发」。
11. **全局随机替换与收敛陷阱** — FMG 首行 `Math.random = Alea(seed)`（`grid-generator.ts:32`），新增任一随机调用都会改变后续全部结果；09 用 `Random::Generate(9)` 全局抽签、`Tile::ResetType` 消耗全局随机 `[推断]`；neighborly/01 用显式流是正例。规避：只用 `hash(world_seed, SystemId::Economy, settlement_id, tick, salt)` 或入档 PRNG；禁止 `rand()`/`Math.random()`。
12. **「经济单位」与「保管单位」两套账** — 草稿 08 已定 `custody` 的 `held/reserved/free` 与 `plan_restock` 的 `trusted_inbound` 四条过滤（存活/未取消/已接受/终点）。若市场再有 `stock`/`goods.stock`，两边必须同源。规避：Market.stock 直接引用 custody 的汇总视图（或每周期回填并校验 `Σcustody.held == market.stock + transit`），否则会出现「市场有货、仓库没有」。
13. **`alice` 式的「期望/实际概率」写反更新顺序** — 源码在写 `expected/actual` 前先算 `price_ratio`（`economy.cpp:5776-5777`），并要求先算 ratio 再写；若先写再读会自污染。规避：周期内所有「旧值/新值」成对保存，计算完再统一 swap。
14. **把 Coin/价格当全局标量（忽略区域）** — FMG/veloren 全站同价、alice 的贸易矩阵 O(nation²)。规避：价格挂在市场（聚落）实体上；贸易网络用邻接表 + 距离/地形/关税；价格跨市场只通过商队与「价格扩散」（04 的 `PRICE_DIFFUSION=0.3` 是便宜的局部扩散，可做 T1 可选）。
15. **过产/短缺的整除与取整坑** — goblin `max(1, diff/multiplier)` 必然过产；市场需求除 0；porcupine `TypeQuantity/Minimum` 除零（`Game.cpp:1413-1414`，转引）→ NaN/inf 影响优先级。规避：整数除法前显式判 `denom>0`；缺口为 1 时要么产一批并记库存、要么用「按需分批」；与 `reserved` 相减后再判。
16. **把「性能优化」当成改变语义的许可** — 09 的 `sleep()`/`timeScale` 组合、12 的传送带休眠易漏醒（REPORT 避坑）；04 的 `-- TODO: rewrite to ffi` 未做导致 Lua 表热循环；alice 的 `median_price_slow` 每次新建 vector 排序（`economy_stats.cpp:287-300`，转引）。规避：休眠/唤醒统一 `is_idle()` 谓词；热循环复用缓冲；周期采样优先分桶而非全排序。

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

**Must（P0，M1–M2 首版必须）**

- **M1 以草稿 08 的 T0 为基线落 `StockPolicy` + `plan_restock` + `distribute_food`**：保留 `floor/target/ceiling`、`held/reserved/free`、四条 `trusted_inbound` 过滤、饥荒状态机（`08-文明经济与政权.md:52-129`）；预算 ≤0.10 ms/40 tick/聚落。参考：`09-goblin-camp:Source/Mechanism/StockManager.cpp:130-260`、`10-project-porcupine:Assets/Scripts/Models/Buildable/Components/Workshop.cs:177-288`。风险：低。
- **M2 建立 `RecipeDef` + `RecipeState` + `Consume` 式效率**：输入/输出/副产物/设施/科技/工具字段；`efficiency = min(必需输入)`；输出槽满则进度保留；加载期校验（物品/设施/科技存在、概率和≤10000 bp）。参考：`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950-2011`、`09-goblin-camp:Source/Entity/Item.cpp:469`。风险：低；工作量 1–2 人日（不含内容）。
- **M3 建立每聚落 `Market`（GoodMap 定长 16 商品）与「轻量价格」**：无需等 M2 完成即可加结构；首个版本只算 `stock`、`demand`、`price`（不用置信度）；`price` 用 Q12；每 40 tick 在阶段 7 更新，需求看昨日价。参考：`17-project-alice:src/economy/price.hpp:13-51`、`16-veloren:world/src/site/economy/map_types.rs:23-54`（转引）。风险：中（参数）；工作量 2–3 人日。
- **M4 工作分配边界与预留**：`Job` 候选按优先级/距离截断（≤20–32），预留（Item/Cell/Slot/Tool/Pile + TTL 60–120 s），先匹配后移除；工具惩罚与 `10000−dist` 用整数。参考：`09-goblin-camp:Source/Task/JobManager.cpp:376-431`、`10-project-porcupine:Assets/Scripts/Models/Inventory/Inventory.cs:23,102-140`、`06-rim-rs:crates/rimworld_sim/src/reservation.rs:84-124`。风险：中（抢物/死锁）。
- **M5 确定性纪律**：全部经济随机用 `hash(seed, Economy, settlement, tick, salt)`；周期输出与输入冻结；`wb_headless` 固定种子 2000 tick 两次哈希一致；经济字段纳入 `world_hash` 的显式清单（临时缓冲排除并注明）。参考：`17-project-alice:src/economy/economy.cpp:3121` 的缓存须可重建、`system_state.cpp:5592-5627`（转引）。风险：低—中。

**Should（P1，M3 前）**

- **S1 T1 市场出清与置信度**：加 `exp_pb/act_pb`、`DELAY=0.1`、`confidence`（+1/365，clamp [1e-4,1]）、满意度 2 层（生存/发展）而不是 3 层。参考：`economy.cpp:4338-4367,5776-5787`。工作量 2–3 人日，风险中。
- **S2 T2 贸易路线 + 商队**：`TradeRoute`（距离/地形/容量/关税/风险）+ 价差阈值 + 温和调量 + 在途 `TradeCaravan`（抵达才入账，挂在回执上做技术/文化/疫病传播）。参考：`economy_trade_routes.cpp:165-312`、`25-fantasy-map-generator:src/model/economy/trade.ts:19-27`、`08-文明经济与政权.md:176`。工作量 3–5 人日，风险中。
- **S3 Coin 作为普通商品 + 工资**：`Good::Coin` 进 GoodMap；工资按「岗位数 × 基准 wage × 物价指数」近似，无需完整劳动市场；欠薪可参照 dwarfcorp 的 Thought→罢工链做叙事反馈（`DwarfAI.cs:458-528,609-622`）。工作量 2 人日，风险低。
- **S4 开局预热（可选）**：固定种子、纯配置、200–800 步、只跑价格/出清/就业/生产（不跑建设与 AI）；进度条 + 可跳过；预算 ≤200 ms。参考：`economy.cpp:1051-1070`、`context.rs:37-38,155-165`。工作量 2 人日，风险中（平衡）。
- **S5 无头调参工具**：`wb_headless --years N --dump prices.csv,markets.csv`，走与主循环同一函数（alice `headless_run.hpp` 思想，转引 SUMMARY）。工作量 1–2 人日，风险低。

**Nice（P2 及以后）**

- **N1 T3 财政**：`TaxPolicy`（人头/土地/贸易/关税）→ `Treasury` → 预算（军费/工程/救济/祭祀）→ 稳定度（惯性 0.8/0.2 + 软饱和），税收乘 `1+(stab−50)*0.004`。参考：`33-zhulu-rebuild:Scripts/Domain/StabilityManager.cs:68`、alice 税/关税、fmg `StateFinance`。工作量 3–5 人日。
- **N2 旗路网/区域经济**：只在「仓库—工地干线」且搬运者 ≥50 时引入；合并即时、分裂延迟 200 ms、Request/Supply/Transfer。参考：`13-widelands:src/economy/economy.cc:1370-1389`、`request.cc:282-323`。工作量 5–8 人日，风险高（死锁/确定性）。
- **N3 地区差价与价格扩散**：给 `Market` 加 `region_price_mod`（到资源地/港口距离）；04 式 `price_diffusion` 每周期向邻聚落扩散 30%；不追求均衡。参考：`04-songs-of-foss:sote/main.lua:97-99`。工作量 2–3 人日。
- **N4 世界历史离线预演**：Veloren 式 2000 步 × 90 天生成初始人口/价格/站点历史（只写初始值，不写每步事件）；可选、可关闭、带固定种子。工作量 5+ 人日，风险中。
- **N5 生产程序 DSL / 脚本钩子**：仅在需要「教学、乘船、概率事件触发」等复杂生产时，加低频脚本钩子；不进 40 tick 热路径。参考：`13-widelands:src/logic/map_objects/tribes/production_program.cc:1231`。工作量高，暂缓。

## 证据锚点汇总

> 标 ✔ 的为本次已回读 `repos/<id>/` 对应行核验；其余转引自 `reports/<id>/REPORT.md`、`DEEP_DIVE_*.md` 或 `ESSENCE.md`（行号可能随版本略漂移，以符号名检索为准）。

| # | 锚点 | 符号 / 内容 |
|---|---|---|
| 1 | `17-project-alice:src/economy/price.hpp:13-16` ✔ | `exp_minus_one` 截断泰勒多项式 |
| 2 | `17-project-alice:src/economy/price.hpp:18-51` ✔ | `common::change`：`p_sell/p_buy → delta → cur*delta*speed` |
| 3 | `17-project-alice:src/economy/price.hpp:59-88` ✔ | 商品 speed 0.02/smoothing 0.0075；劳动 smoothing 1.0；fast ×200/×100 |
| 4 | `17-project-alice:src/economy/economy.cpp:1051-1070` ✔ | `presimulate`（730 步、`employment_gradient_mult`、`ai::update_budget`） |
| 5 | `17-project-alice:src/economy/economy.cpp:1058-1062` ✔ | `#ifdef NDEBUG → 730 步；#else → 2 步`（纠正报告写反） |
| 6 | `17-project-alice:src/economy/economy.cpp:5776-5787` ✔ | 价格置信度 `min(r,1/r)+1/365`，clamp [1e-4,1] |
| 7 | `17-project-alice:src/economy/economy.cpp:4338-4367` ✔ | 出清：actual/expected 概率、`DELAY`、`consumption=actual*demand` |
| 8 | `17-project-alice:src/economy/economy.cpp:4966,4983` ✔ | 满意度 `sat*0.999 + gain*0.001` |
| 9 | `17-project-alice:src/economy/economy.cpp:3121` ✔ | `trade_route_cached_values_out_of_date`（国家×国家矩阵 O(n²)） |
| 10 | `17-project-alice:src/economy/economy.cpp:5526-5529` ✔ | `market_tax` 从 savings 扣给 `pop_investments` |
| 11 | `17-project-alice:src/economy/economy.cpp:5892-5895` ✔ | `median_price_slow` 每 16 天中位价 |
| 12 | `17-project-alice:src/economy/economy.cpp:5700` ✔ | 劳动价格更新（按 labor 档 × 省并行） |
| 13 | `17-project-alice:src/economy/economy_production.cpp:2040-2055` ✔ | `gradient_to_employment_change`（正梯度受 sat 门槛约束） |
| 14 | `17-project-alice:src/economy/economy_production.cpp:2059-2061` ✔ | 注释「按国并行，不按省」 |
| 15 | `17-project-alice:src/economy/economy_trade_routes.cpp:165-312` ✔ | `trade_route_compute_change_multiplier` 等；`:260` `compute_next_volume` |
| 16 | `17-project-alice:src/economy/demographics.cpp:2116` ✔ | `execute_staggered_blocks`（按 `(day+offset)%days` 分摊） |
| 17 | `17-project-alice:src/economy/economy_pops.cpp:525` ✔ | `update_consumption`（预算层级 life→everyday→luxury） |
| 18 | `17-project-alice:src/gamestate/dcon_generated.txt:4891` ✔ | `name { market }` schema 对象 |
| 19 | `13-widelands:src/economy/economy.cc:1370-1389` ✔ | `Economy::balance` 六阶段（timerid 过滤合并） |
| 20 | `13-widelands:src/economy/economy.cc:127,156-214` ✔ | `check_merge` 即时合并 / `check_splits` 延迟分裂（OPtr 对） |
| 21 | `13-widelands:src/economy/economy.cc:723-733` ✔ | `start_request_timer`（200 ms 节流） |
| 22 | `13-widelands:src/economy/economy.cc:739-858` ✔ | `find_best_supply` 两遍扫描 + 本地/进口阈值（kTryImportThreshold=8） |
| 23 | `13-widelands:src/economy/economy.cc:949-985` ✔ | `balance_requestsupply`（priority 0 仅在队头为 0 时出队） |
| 24 | `13-widelands:src/economy/economy.cc:1162-1244` ✔ | `handle_active_supplies`（两阶段 gather→同步流） |
| 25 | `13-widelands:src/economy/economy.cc:1284-1364` ✔ | `check_imports`（12 步/10800 ms/1/4 阈值） |
| 26 | `13-widelands:src/economy/request.cc:282-323` ✔ | `get_priority`：weight×max(1,wait)×max(1,30000−cost) |
| 27 | `13-widelands:src/economy/request.cc:329-354` ✔ | `get_normalized_transfer_priority` → 0..16 |
| 28 | `13-widelands:src/economy/flag.cc:282-316` ✔ | `get_neighbours`（拥堵加权、wwWORKER 跳过水路） |
| 29 | `13-widelands:src/economy/flag.cc:443-473` ✔ | `add_ware`（priority、pending、ack 自增） |
| 30 | `13-widelands:src/logic/map_objects/tribes/production_program.cc:1231` ✔ | `ActConsume::execute`（生产 DSL 消耗） |
| 31 | `16-veloren:world/src/site/economy/mod.rs:793` ✔ | `Economy::tick`（12 步 Lange-Lerner） |
| 32 | `16-veloren:world/src/site/economy/mod.rs:851-852` ✔ | `surplus = supply + stocks − demand`（重复库存） |
| 33 | `16-veloren:world/src/site/economy/mod.rs:886-910` ✔ | `val=2^(1−surplus/demand)`，EMA 0.8，范围 (0.001,1000) |
| 34 | `16-veloren:world/src/site/economy/mod.rs:912-954` ✔ | 劳动力再配置（保底 sum/1000） |
| 35 | `16-veloren:world/src/site/economy/mod.rs:1023-1053` ✔ | 负库存 `NEG STOCK` 日志 + 按比例缩订单 |
| 36 | `16-veloren:world/src/site/economy/context.rs:37-38,155-165` ✔ | `TICK_PERIOD=90 天`、`HISTORY_DAYS=500 年`、2000 步循环 |
| 37 | `16-veloren:world/src/site/economy/context.rs:211` ✔ | 唯一 `Economy::tick` 调用点（worldgen） |
| 38 | `16-veloren:world/src/lib.rs:169-171` ✔ | `World::tick` 为空（运行期不驱动经济，Q10） |
| 39 | `16-veloren:world/src/sim2.rs:4` ✔ | `simulate(index, world)` 仅 worldgen 入口 |
| 40 | `12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950-2011` ✔ | `updateConsumption`：效率取最小、仅 >0 扣料 |
| 41 | `12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1933-1935` ✔ | `edelta() = efficiency * delta()` |
| 42 | `12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:655-672` ✔ | `sleep()` 1 秒空闲移出更新组 / `noSleep()` |
| 43 | `12-mindustry:core/src/mindustry/world/consumers/Consume.java:10-18` ✔ | 抽象 `Consume`（optional/booster/update/multiplier） |
| 44 | `09-goblin-camp:Source/Mechanism/StockManager.cpp:130-260` ✔ | `Update()`：缺口→折算→伐木/沼铁/水/工坊派单（10/工坊、80%） |
| 45 | `09-goblin-camp:Source/Task/JobManager.cpp:376-467` ✔ | `AssignJobs`：20 上限、`10000−Distance`、工具 −2000、空位 1 |
| 46 | `09-goblin-camp:Source/Mechanism/Construction.cpp:317-474` ✔ | `Use()` 生产（进度 100 完成、组件移除、fruits） |
| 47 | `09-goblin-camp:Source/Mechanism/Construction.cpp:379-396` ✔ | `allComponentsFound` 每轮重置 bug（只校验最后组件） |
| 48 | `09-goblin-camp:Source/Mechanism/Construction.cpp:795-866` ✔ | `SpawnProductionJob`（缺料 `pop_front`；pickup 子作业 + PreReqs） |
| 49 | `09-goblin-camp:Source/Mechanism/Stockpile.cpp:456` ✔ | `Stockpile::Full(itemType)`（容量/limits/扩容） |
| 50 | `09-goblin-camp:Source/Entity/Item.cpp:469` ✔ | `Item::LoadPresets`（`constructedin/multiplier/components/fruits`） |
| 51 | `09-goblin-camp:Source/Util/Game.cpp:1257` ✔ | `time % 25 == 0` 调 `StockManager::Update()`（1 Hz） |
| 52 | `07-keeperrl:workshops.cpp:53-60` ✔ | `updateState`：队列中可支付即扣资源 |
| 53 | `07-keeperrl:workshops.cpp:77` ✔ | `static const double prodMult = 0.15` |
| 54 | `07-keeperrl:workshops.cpp:104-133` ✔ | `addWork`（按技能 `canCraft`、前缀/符文） |
| 55 | `07-keeperrl:collective.cpp:1328` ✔ | `Collective::updateConstructions`（AI 与玩家共用） |
| 56 | `01-ashfolk:src/simulation/society/work-planner.ts:38,216-250` ✔ | `WORK_OPTIONS` 权重表 + `chooseWork` 加权抽取 |
| 57 | `01-ashfolk:src/simulation/society/decisions.ts:225` ✔ | `decideJob` 优先级链（生存>交付>…>劳动） |
| 58 | `27-neighborly:src/neighborly/systems.py:782-835` ✔ | `LifeEventSystem`（阈值 0.5、加权抽 1、dispatch） |
| 59 | `27-neighborly:src/neighborly/life_event.py:288` ✔ | `get_probability`（带否决算术平均） |
| 60 | `27-neighborly:src/neighborly/plugins/default_events.py:408` ✔ | `GetDivorced` 考虑项（缺冷却反例） |
| 61 | `08-dwarfcorp:DwarfCorp/Components/AI/DwarfAI.cs:458-528,609-622` ✔ | 心情满足/罢工/欠薪 `OnNotPaid` |
| 62 | `08-dwarfcorp:DwarfCorp/World/Economy/Factions/TradeEnvoy.cs:16` ✔ | `TradeEnvoy : Expedition`（商队/贡金） |
| 63 | `10-project-porcupine:Assets/Scripts/Models/Buildable/Components/Workshop.cs:177-288` ✔ | `CanFunction`/`FixedFrequencyUpdate` 输入槽→时间→输出槽 |
| 64 | `10-project-porcupine:Assets/Scripts/Models/Buildable/Components/Workshop.cs:188-190` ✔ | `HaulConditions` 分支误用 `RunConditions` |
| 65 | `10-project-porcupine:Assets/Scripts/Models/Inventory/Inventory.cs:23,102-140` ✔ | `ClaimDuration=120` 秒、`AvailableInventory`/`Claim` |
| 66 | `10-project-porcupine:Assets/Scripts/UtilityNetwork/Grid.cs:162` ✔ | 电网 `Tick()` 集总平衡（储能/可变效率） |
| 67 | `10-project-porcupine:Assets/Scripts/Models/Time/TimeManager.cs:175` ✔ | `Update` 5 相位 + 10 桶慢更 + 累计 dt |
| 68 | `25-fantasy-map-generator:src/model/economy/trade.ts:19-27` ✔ | `PRICE_CURVE=2`、floor 0.02×/ceil 5×、`MIN_STOCK=0.01` 等 |
| 69 | `25-fantasy-map-generator:src/model/economy/markets-generator.ts:13-17` ✔ | `MARKET_MARGIN=0.035`、`MARKET_FEE_DETERRENCE=35`、`MAX_MARKET_MARGIN=0.5` |
| 70 | `25-fantasy-map-generator:src/model/economy/markets-generator.ts:344-355` ✔ | `getMarginRate`：`min(MAX, round(0.035*sqrt(1+fee/35)))` |
| 71 | `19-citybound:cb_simulation/src/economy/market/mod.rs:10-34` ✔ | `Deal{duration, delta}` + `main_given` |
| 72 | `19-citybound:cb_simulation/src/economy/market/mod.rs:55-76` ✔ | `Market::search` 扇出 `evaluate` + `expect_n_results` |
| 73 | `19-citybound:cb_simulation/src/economy/market/mod.rs:148-233` ✔ | `TripCostEstimator`（10 m/s、行程并入 duration/营业时间） |
| 74 | `19-citybound:cb_simulation/src/economy/households/mod.rs:321-456` ✔ | 需求→市场→`deal_usefulness`→选择 |
| 75 | `19-citybound:cb_simulation/src/economy/households/household_kinds/mill/mod.rs:139-142` ✔ | 空 `EvaluationRequester`（Q11 核验：5 种生产 kind 均空） |
| 76 | `04-songs-of-foss:sote/game/economy/production-and-consumption.lua:102,135-138` ✔ | `pro.run`；`feature = exp(−√price/(1+max(storage+prod−cons,0)))` |
| 77 | `04-songs-of-foss:sote/main.lua:97-99` ✔ | `PRICE_SIGNAL_PER_UNIT=0.1`、`_PER_STOCKPILED_UNIT=0.05`、`PRICE_DIFFUSION=0.3` |
| 78 | `04-songs-of-foss:sote/game/entities/world.lua:137-148` ✔ | `set_settled_province` 经度错峰槽（86,400 tick/月） |
| 79 | `06-rim-rs:crates/rimworld_sim/src/work.rs:129-173` ✔ | `giver_lists`：`naturalPriority+(4−priority)*100000`、emergency 阈值 |
| 80 | `06-rim-rs:crates/rimworld_sim/src/work.rs:534-656` ✔ | `try_issue_job`（优先级 giver 顺序 + 预留式派工） |
| 81 | `06-rim-rs:crates/rimworld_sim/src/reservation.rs:84-124` ✔ | `can_reserve`（声明式互斥/站位） |
| 82 | `02-gaia-maker:src/planet/civ_energy.rs:114` ✔ | `process_settlement_energy`（6×6 能源矩阵） |
| 83 | `33-zhulu-rebuild:Scripts/Domain/StabilityManager.cs:68` ✔ | `TickKingdom`（稳定度惯性 0.8/0.2、税收/忠诚乘算） |
| 84 | `29-phos:backend/app/services/game_engine.py:580` ✔ | `apply_diplomatic_effects`（经济增量 clamp） |
| 85 | `11-porcupine-fork:Assets/Scripts/Models/Buildable/Components/Workshop.cs:222` ✔ | 分叉工坊（断电暂停/进度保留语义） |
| 86 | `reports/05-stella-dei/REPORT.md:290` | 无经济/贸易/人口/国家（反例） |
| 87 | `reports/20-powder-toy/REPORT.md:457` | 无宏观国家/经济/贸易（反例） |
| 88 | `reports/26-worldengine/REPORT.md:369` | 无文明/经济/贸易（反例） |
| 89 | `reports/18-cataclysm-dda/REPORT.md:221-223` | 只有 NPC 交易与物品价值，无全局市场/贸易网（反例） |
| 90 | `reports/19-citybound/REPORT.md` §5.1、`reports/13-widelands/DEEP_DIVE_economy_lua_network.md` §1 | 价格硬编码；旗路网六阶段/优先级/溢出风险细节（转引） |

## 覆盖缺口与置信度

- **整体置信度**：机制与常量「高」（alice/widelands/veloren/goblin/mindustry/fmg/citybound/04 的核心行已回读或由 DEEP_DIVE 逐行核验）；「对自研的 T0–T3 与参数建议」为「中」（综合推断，需原型标定）；「运行期性能与平衡」为「低」（未运行任何项目，无实测数字）。
- **未验证/仅转引**：17-project-alice 的 47 阶段完整顺序、`ai_campaign.cpp:91` 疑似恒假条件、并行 alt 路径等价性未运行；13-widelands 的 `Request::get_priority` 溢出、`handle_active_supplies` 的 `return` 是否遗留 bug、指针序 map 的确定性风险均为静态 `[推断]`；16-veloren 的 2000 步生成耗时与 `common.professions` 数值未读到（`[推断]`）；09-goblin-camp 的 `Construction::Use` 组件 bug 与 `StockManager` weak_ptr 风险为静态阅读；19-citybound 的 8 种 kind 只核验了 `Mill` 的空 `EvaluationRequester`（其余同构转引 REPORT/SUMMARY）；08-dwarfcorp 的工资/交易数值未逐行读。
- **覆盖缺口**：**货币总量/通胀/汇率** 在 42 份材料中没有任何项目实现（alice 是固定货币存量 + 贷款/税收，无央行模型）；**市场失效/套利/泡沫** 没有现成实现可参照；**运输方式（船运/铁路/商队）** 只在 alice（贸易路线 + 距离/吞吐）、widelands（船运独立经济）、fmg（carriage）有片段，缺完整运力调度；**工坊/生产 DSL 的运行期性能** 无实测；**POP 职业与需求** 与专题 06/08 有交叠，本专题只收敛到经济侧（需求层级、劳动 5 档、就业梯度），个体情绪/技能见专题 06。
- **跨专题接口**：与专题 05（40 tick 周期、阶段 6/7 顺序）、06（Job/预留/匹配）、12（存档分区/定点/checksum）、13（数据驱动 RecipeDef 校验）、08（财政—稳定度—外交）需要对齐；草稿 08 目前只有 T0（`08-文明经济与政权.md:52-129`），T1–T3 是本专题建议的增量，不是既有蓝图。
- **需要后续核验**：`04-songs-of-foss` 的 `get_local_price` 实现（价格具体如何由 `price_memory` 与 `PRICE_SIGNAL_*` 更新）；`16-veloren` 的 `common.professions` 与 `common.economy.trading_goods` 资产；`19-citybound` 的 `Bakery::decay` `+=` 笔误与 `AsyncCounter` 超时缺失的运行时后果；`13-widelands` 的 `find_best_supply` 距离单位与 `cost` 的时间换算。

## 详实附录索引

- 本专题主文档即上文各节；未拆分额外 part/appendix 文件（`synthesis/themes/EXTRA_INDEX.md` 无本专题新增条目）。
- 核心证据锚点与伪代码：见「算法与数据结构速查」P1–P10、「证据锚点汇总」#1–#90。
- 本专题引用的一手材料：`reports/17-project-alice/{REPORT.md,SUMMARY.md,ESSENCE.md,DEEP_DIVE_pop_economy_threads.md,DEEP_DIVE_pop_economy_threads_SUMMARY.md,APPENDIX.md,READING_LOG.md}`；`reports/13-widelands/{REPORT.md,SUMMARY.md,ESSENCE.md,DEEP_DIVE_economy_lua_network.md,DEEP_DIVE_economy_lua_network_part2.md,DEEP_DIVE_economy_lua_network_SUMMARY.md,APPENDIX.md,READING_LOG.md}`；`reports/16-veloren/{REPORT.md,SUMMARY.md,ESSENCE.md,DEEP_DIVE_rtsim_worldsim_economy.md,DEEP_DIVE_rtsim_worldsim_economy_SUMMARY.md,APPENDIX.md,READING_LOG.md}`；`reports/12-mindustry/{REPORT.md,SUMMARY.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`；`reports/09-goblin-camp/{REPORT.md,SUMMARY.md,ESSENCE.md,DEEP_DIVE_jobs_matching_economy.md,APPENDIX.md,READING_LOG.md}`；`reports/07-keeperrl/{REPORT.md,SUMMARY.md,ESSENCE.md,DEEP_DIVE_ai_ecology_squads.md,APPENDIX.md,READING_LOG.md}`；`reports/01-ashfolk/{REPORT.md,SUMMARY.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`；`reports/27-neighborly/{REPORT.md,SUMMARY.md,ESSENCE.md,DEEP_DIVE_social_events_story.md,DEEP_DIVE_code_review.md,APPENDIX.md,READING_LOG.md}`；`reports/08-dwarfcorp/{REPORT.md,SUMMARY.md,ESSENCE.md,DEEP_DIVE_voxel_plan_ai.md,APPENDIX.md,READING_LOG.md}`；`reports/10-project-porcupine/{REPORT.md,SUMMARY.md,ESSENCE.md,DEEP_DIVE_gas_temp_power_lua.md,DEEP_DIVE_JOBS_AND_AI.md,APPENDIX.md,BUG_CATALOG.md,READING_LOG.md}`；`reports/25-fantasy-map-generator/{REPORT.md,SUMMARY.md,ESSENCE.md,DEEP_DIVE_politics_culture_names.md,APPENDIX.md,READING_LOG.md}`；`reports/19-citybound/{REPORT.md,SUMMARY.md,ESSENCE.md,DEEP_DIVE_traffic_planning_actor.md,APPENDIX.md,READING_LOG.md}`；`reports/04-songs-of-foss/{REPORT.md,SUMMARY.md,ESSENCE.md,APPENDIX.md,READING_LOG.md}`；`reports/06-rim-rs/{REPORT.md,SUMMARY.md,ESSENCE.md,DEEP_DIVE_thinktrees_jobs_bevy.md,APPENDIX.md,READING_LOG.md}`；`reports/11-porcupine-fork/{REPORT.md,SUMMARY.md,ESSENCE.md}`；`reports/33-zhulu-rebuild/REPORT.md`；`reports/29-phos/REPORT.md`；`reports/02-gaia-maker/{REPORT.md,SUMMARY.md}`；`reports/03-worlds/{REPORT.md,SUMMARY.md}`；`reports/05-stella-dei/REPORT.md`；`reports/18-cataclysm-dda/REPORT.md`；`reports/20-powder-toy/REPORT.md`；`reports/21-sandspiel/REPORT.md`；`reports/26-worldengine/REPORT.md`；`synthesis/blueprint/research-humans-labor-civ-economy.md`（及 SUMMARY）；`synthesis/blueprint/research-humans-labor-civ-economy-SUMMARY.md`；草稿 `从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md`、`07-劳动建造与物流.md`、`13-性能工程与基准.md`。
- 配套 Agent Note：`synthesis/themes/notes/implemented/architecture/2026-12-17-theme-09-economy-trade-production.md`（write-notes-like-deepseek 格式；verify 通过）。
