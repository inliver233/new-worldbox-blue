# Agent Note: 专题 09 推荐技术路线：T0 库存补货起步，按 40 tick 周期叠加市场、商队与财政

Status: implemented

## Problem

《新世界盒》蓝图草稿 08 的经济只有 T0 层：`StockPolicy(floor/target/ceiling)`、`custody` 的 `held/reserved/free`、`plan_restock`、`distribute_food` 与饥荒状态机（`08-文明经济与政权.md:52-129`），没有价格、市场、商队、货币、工资、税收与国库；而 43 份项目材料显示经济实现从「最低库存阈值派单」一路到「40 阶段每日管线 + 6913 行 `economy.cpp`」跨越三四个数量级的复杂度（`CONFLICT_PRESCAN.md` G17）。若不裁决，自研只有两条坏路：要么永远停在无价经济，玩家行为无法影响物价与迁居；要么照搬 Project Alice 的完整一般均衡，把 4 ms 单步预算与维护成本直接击穿。必须给出可落地、可分级、可回放的路线与边界，并纠正材料中的关键事实错误。

## Decision

**首选路线：以 40 tick 经济周期（草稿 08 §2 阶段 7）为唯一节拍，T0 → T1 → T2 → T3 分层叠加，市场单元 = 聚落，价格为平滑反馈环而非均衡解，货币 Coin 降格为普通 `Good`，全程整数定点 + 固定顺序 + 位置哈希随机。**

1. **T0（必做）**：保留草稿 08 的库存/补货/口粮/饥荒基线，新增数据化 `RecipeDef`（输入、输出、副产物、设施、科技、工具、`work_ticks`）与 `RecipeState`（进度、效率、输入/输出槽）；效率统一为 `min(必需输入消费者)` 并只在效率 > 0 时扣料（`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950-2011`）；最低库存派单按 `diff = min_stock − stock → max(1, diff/multiplier) → 每工坊至多 10 个队列`（`09-goblin-camp:Source/Mechanism/StockManager.cpp:130-260`）。参考 `09`、`10-project-porcupine:Assets/Scripts/Models/Buildable/Components/Workshop.cs:177-288`。
2. **T1（M2–M3）**：每聚落一个 `Market`，`GoodMap<T>` 定长数组（16 商品，上限 24），字段 `stock/reserved/price/ema_price/confidence/exp_pb/act_pb/demand/supply`，Q12 定点价格（`16-veloren:world/src/site/economy/map_types.rs:23-54` 的定长思路）。价格更新用 alice 的截断泰勒平滑环（`17-project-alice:src/economy/price.hpp:13-51`：商品 speed 0.02、smoothing 0.0075、价格夹 [1e-6,1e6]）；置信度 `clamp(conf*min(r,1/r)+1/365, 1e-4, 1)`（`economy.cpp:5776-5787`）；出清用 `actual_pb=min(1,supply/demand)`、`expected_pb = old*0.1 + new*0.9`、`consumption = actual_pb*demand`（`economy.cpp:4338-4367`）。明确修正 veloren 的 `surplus = supply + stocks − demand` 重复计库存问题（`16-veloren:world/src/site/economy/mod.rs:851-852`），自研定为 `surplus = production + stocks_before − demand`。
3. **T2（M3）**：`Good::Coin` 进 GoodMap 作普通商品；`TradeRoute`（距离/地形/容量/关税/风险/每商品 volume）+ `TradeCaravan` 在途实体；触发条件 `价差 > 运输 + 关税 + 风险`，量温和逼近（alice `change = 0.01*(0.1+0.001*vol)*diff`）；商队**抵达回执**才入账并触发技术/文化/信仰/疫病传播；运输成本按 `distance × terrain × (1+loss/km)`。参考 `17-project-alice:src/economy/economy_trade_routes.cpp:165-312`、`25-fantasy-map-generator:src/model/economy/trade.ts:19-27`、草稿 08 §4。默认物流仍是任务式搬运 + 显式预留（`10-project-porcupine:Assets/Scripts/Models/Inventory/Inventory.cs:23,102-140`、`06-rim-rs:crates/rimworld_sim/src/reservation.rs:84-124`）；旗路网仅作 N2 可选。
4. **T3（P2）**：`TaxPolicy`（人头/土地/贸易/关税）→ `Treasury` → 预算（军费/工程/救济/祭祀）→ 稳定度 `0.8*old+0.2*target` 并向税收/忠诚写乘算（`33-zhulu-rebuild:Scripts/Domain/StabilityManager.cs:68`）。不做央行、汇率、通胀指数与完整一般均衡。
5. **调度与确定性**：经济只在每 40 tick 的阶段 7 执行；需求看昨日冻结的价格；按聚落/市场独立计算，可分区并行但不得共享可变市场；所有随机用 `hash(world_seed, SystemId::Economy, settlement_id, tick, salt)`；`Market`/`RecipeState`/`TradeRoute` 进入存档分区与 `world_hash` 显式清单。开局可选离线预热（200–800 步），步数/种子/升温曲线进配置，**禁止依赖 `NDEBUG`**。
6. **已核验并纠正的材料事实**：`17-project-alice:src/economy/economy.cpp:1058-1062` 是 `#ifdef NDEBUG → 730 步；#else → 2 步`（报告写成「NDEBUG 下只跑 2 步」正好相反）；Q10 已核验：Veloren 运行期不 tick 经济（`Economy::tick` 仅 `world/src/site/economy/context.rs:211` 调用，`world/src/lib.rs:169-171` 为空）；Q11 已核验：`19-citybound` 的 `Mill::EvaluationRequester` 是空实现（`household_kinds/mill/mod.rs:139-142`），且价格全部硬编码。

**适用边界**：适用于 512²–2048² 瓦片、≤2000 聚落、单机与「单权威主机」多人、要求确定性/回放/Mod 的《新世界盒》主世界；不适用于纯物理/生态沙盒（无需经济）与“完整城市级微观市场”（那是 Citybound 的品类，需百万级个体代理，本作只做聚落级聚合）。T0 在任何阶段都可单独成立，T1–T3 可按里程碑逐层关闭。

**与草稿 08 的接口**：`Market.stock` 不另起账本，直接取 `custody` 的 `held` 汇总（或每周期回填并校验 `Σcustody.held == market.stock + transit`）；工资/税收经 `custody::transfer` 走守恒；`RecipeDef` 校验放进 `wb_data::validate()`；经济周期与阶段 6（移动/保管）的截止点保持草稿 08 的「交付须在阶段 6 前落地」规则。

## Alternatives considered

**备选 1：只做 T0（无价库存 + 配方），永不引入价格与货币。**
最强论据：09-goblin-camp 的最低库存派单、10-project-porcupine 的槽位工坊、13-widelands 的 Request/Supply/Transfer 在完全无价格的情况下撑起了完整的殖民地/即时战略经济；constant 成本低、状态少、无调参债、天然确定性与可存档（`09-goblin-camp:Source/Mechanism/StockManager.cpp:130-260`、`13-widelands:src/economy/economy.cc:1370-1389`）。否定理由：① 玩家/神力/战争无法通过「物价—迁移—生产」反馈改变世界，只能靠直接杀人与建造，削弱上帝模拟的宏观涌现；② 「余粮区不卖、缺粮区不买」无法自然发生，贸易只能硬编码；③ 财富、工资、税收、国家预算这类《新世界盒》蓝图已列入面板/文明层的读法失去数据来源；④ T0 基线（草稿 08）保留不动即可，不需要把后续层永久排除——按里程碑逐层打开更稳。故 T0 保留为起点与降级档，不做唯一路线。

**备选 2：照搬 Project Alice 的每日经济全管线（47 阶段、POP 量化、5 档劳动市场、就业梯度、贸易路线、贷款/银行）。**
最强论据：它是材料中唯一把「价格—需求—就业—生产—收入—税—贸易」闭成自洽迭代并经 30 万 POP 规模验证的动态经济（`17-project-alice:src/economy/price.hpp:13-51`、`economy.cpp:4338-4367,5776-5787`、`economy_production.cpp:2040-2055`）；Alice 的 730 天预模拟、置信度、期望/实际概率、按日错峰等设计都是教科书级。否定理由：① 复杂度与文件量（`economy.cpp` 6913 行、`daily_update` 约 3000 行、47 个 profile 阶段）远超单步 4 ms、小团队维护的预算；② 大量并行/静态缓冲只有注释契约（`economy.cpp:1839,1922` 的 scratch buffer、`sanity_check` 为空 `economy.cpp:132`），且 `presimulate` 的 `NDEBUG` 分支与报告相反（`economy.cpp:1058-1062`）；③ 其「日」是大战略回合，本作是 40 tick=4 秒的周期，数值节奏需要整体重标定；④ 本作要的是「玩家能看懂的市场」，不是 Vic2 级配给制。故只取它的价格公式、置信度、双概率、就业梯度思想（去货币化、降到 16 商品/聚落级），不移植其管线与数据结构。

**备选 3：只做生成期冻结经济（Veloren 式 2000 步离线历史 / FMG 式一日冻结）。**
最强论据：Veloren 用 2000 步×90 天生成 500 年历史，站点并行、运行期零开销、初始价格/库存/人口/商人 loadout 全部自洽（`16-veloren:world/src/site/economy/context.rs:37-38,155-165`、`world/src/sim2.rs:4`）；FMG 的无随机一日轮转能在毫秒级得到库存/价格/税收/订单，且可复现可解释（`25-fantasy-map-generator:src/model/economy/trade.ts:19-27`）。否定理由：① Q10 已核验 Veloren 运行期不 tick（`world/src/lib.rs:169-171`），且全站同价 FIXME（`mod.rs:147-160`）、`surplus` 重复计库存（`mod.rs:851-852`），玩家行为无法改变物价；② 本作核心卖点是上帝干预与「点开看一生」，冻结经济会让「我烧了粮仓，为什么粮价不涨/人不迁徙」直接穿帮；③ FMG 的一日模型无货币、无贸易路线容量、无跨周期。故冻结/离线历史只保留为**开局预热选项**（N4）与「世界生成期初始值」，运行期必须可 tick。

**备选 4：家庭级微观市场（Citybound 式个体报价、行程成本、异步扇出）。**
最强论据：每个家庭按 `importance` 查表取 top5 缺口、向市场 `search` 扇出报价、以 `deal_usefulness=Σ(delta·graveness)/duration` 成交并生成 Trip（`19-citybound:cb_simulation/src/economy/households/mod.rs:321-456`、`market/mod.rs:148-233`），最贴合「每个小人都有自己的理由」的卖点，且能表现通勤与营业时间。否定理由：① 该项目本身未完成：5 种生产 kind 的 `EvaluationRequester` 为空（已核验 `mill/mod.rs:139-142`）、`AsyncCounter` 无超时、超卖靠回滚 hack、价格硬编码在 `Offer::new`、无货币总量；② 百万级个体是 Actor 的单线程瓶颈（SUMMARY 避坑 1）；③ 若直接照搬会让 1024² 世界的每户每月扇出报价，预算不可控。故只借它的「需求重要度查表 + 行程成本计入效用」思想，用于少数重点家庭/英雄或 UI 解释，不做主经济单元；主经济单元固定为聚落。

**备选 5：Widelands 旗—路—搬运工网络作为默认物流。**
最强论据：它是材料中唯一完整处理长距离干线、动态拓扑、拥堵代价与双经济（货/工）的样本：合并即时、分裂延迟 200 ms、Request/Supply/Transfer、优先级 `weight×max(1,wait)×max(1,30000−cost)`（`13-widelands:src/economy/economy.cc:1370-1389`、`request.cc:282-323`、`flag.cc:282-316`）。否定理由：① 它是为「节点固定、运量大、需要拥堵反馈」的 RTS 设计的，在主世界 4 m 瓦片上铺旗路每格一个节点会爆结构与存档；② 实现有实锤/推断缺陷：`handle_active_supplies` 找不到仓库 `return` 而非 `continue`（`economy.cc:1222-1226`）、`get_priority` 的 `uint32_t` 乘法可能回绕 `[推断]`（`request.cc:311-322`）、指针键 `std::map` 迭代序风险 `[推断]`（`economy.cc:998,1052`）；③ 任务式搬运 + 预留已与 Job 系统同构（`09-goblin-camp:Source/Mechanism/Construction.cpp:795-866`、`06-rim-rs:crates/rimworld_sim/src/reservation.rs:84-124`），更省事。故降为 N2 可选，仅在「仓库—工地固定干线 + 搬运者 ≥50」时局部引入。

## Consequences

**收益**
- 与已锁定约束一致：经济只在每 40 tick 一次，`Market` ≈ 1 KiB/聚落（2000 聚落约 2 MiB）、`RecipeState` 16 B/工坊、`TradeRoute` ≈ 140 B/路线，全部定长可 `memcpy` 进存档分区与 `world_hash`。
- 玩家干预可反馈：T1 起「烧粮仓→粮价涨→迁移/生产切换」可被玩家观察到；T2 商队让地理（距离/地形/关税）真正影响经济；T3 税收/稳定度给文明层提供面板数据。
- 不做一般均衡与央行：价格是平滑反馈环 + 置信度兜底，不会发散；异常值（NaN/负需求）用 clamp+计数处理，不靠仅 debug 的 assert。
- 可回放/可 headless 调参：位置哈希随机 + 昨日输入冻结 + 统一阶段顺序，固定种子 2000 tick 复跑哈希一致；`wb_headless --years N --dump` 走同一函数（参考 alice `headless_run.hpp` 思想）。
- 明确纠错并写进 INBOX：避免后续专题/分册重复「NDEBUG 下 presim 只跑 2 步」「veloren 在线经济会 tick」等错误结论。

**代价与已知上限**
- T1 的调参债：价格速度 0.02/smoothing 0.0075、`DELAY=0.1`、置信度 1/365 都是原项目在不同粒度下的值，搬到 40 tick=4 秒的周期必须重新标定（`[综合推断]`）；首批 16 商品的配方/需求曲线需要人工平衡，预计 2–4 轮无头回放调参。
- 聚落级市场丢个体差异：同一聚落内富人/穷人、粮农/铁匠只能靠 2 层需求（生存/发展）与 ≤8 类职业小数组近似，无法表达 Citybound 式「谁在哪家店买早餐」；重点人物需另走具名消费者路径。
- 无货币总量/通胀/汇率：Coin 只是商品，极端战争/掠夺可能把某聚落 Coin 抽干形成通缩，税收与工资需要显式兜底（以粮代币/以物易物）。
- 物流默认任务式搬运在搬运者很多时会抢物与抖动；必须在 M4 前完成预留协议与 TTL，否则会重复 10-project-porcupine/06-rim-rs 的坑（`JobQueue.GetJob` 先删后判、`claim` 过期）。
- 预热是可选项但易被误当默认：若开启 200–800 步离线预热，开局生成时间会上升（估算几十到几百 ms，未实测）；步数/种子/升温曲线必须与存档一起版本化，否则重访旧档时预热初值不可复现。
- 已知上限：2000 聚落 × 16 商品 × 每 40 tick 的全量出清 + 价格更新约 `2000×16×O(1)`，单线程估算 <0.5 ms/周期（`[综合推断]`，需 `wb_headless bench` 实测）；若聚落 >4000 或商品 >24，需分区并行（市场间互不共享可变状态）与活跃商品裁剪。

**触发重访的信号**
- `wb_headless bench` 显示 40 tick 经济周期 >0.6 ms（或占预算 >15%）→ 引入聚落分区并行、活跃商品位图、远区 1/4 频率 LOD，或把价格更新改为每 4 周期一次。
- 无头回放显示价格持续单调漂移/震荡（例如 2000 tick 内价格偏离初值 >10× 且不回归）→ 调低 speed、调高 smoothing、加价格硬夹/回归项，或核查 `surplus` 是否又重复计库存。
- 玩家反馈「物价没感觉/烧田不影响粮价」→ 检查商队是否被运输成本卡死、市场是否只覆盖 1 聚落、需求是否未按周期刷新；必要时提高 `PRICE_DIFFUSION` 或引入「本地短缺事件」。
- 需要「工资刚性/欠薪→罢工→迁徙」的强叙事 → 引入 T2 工资与 dwarfcorp 式 Thought→罢工链（`08-dwarfcorp:DwarfCorp/Components/AI/DwarfAI.cs:458-528,609-622`）；若出现「企业僵尸化/岗位门槛失效」类问题，按 27-neighborly 的反例加端到端测试。
- 需要跨聚落干线运输且任务式搬运的搬运者 >50 或寻路成本明显 → 启动 N2 旗路网/区域路线；若只做工厂子玩法则另立 Consume+传送带子世界，不并主账本。
- 内容/Mod 作者要求自定义多步生产（教学/乘船/条件副产物）→ 引入 N5 低频脚本钩子与 `RecipeDef` 版本号 + 迁移链，不把 DSL 放进 40 tick 热循环（而只在低频钩子中使用）。
