# Agent Note: 以市场—劳动力—价格—贸易路线闭环重写经济，并以 730 天预模拟求稳态

Status: implemented

## Problem

旧设计把经济描述成可全局规划的顺序计算（见 `docs/economy_design.md:1-78` 的顺序式设计），但大规模国家在 17000 省 × 数十商品的规模下既无法每日全量求解均衡，也无法解释价格为何震荡、工资为何失真。新目标：每天以有界计算量得到稳定的价格信号与就业变化，支持跨市场贸易路线、POP 分档劳动力市场，并在场景加载后让开局经济立刻处于合理稳态；同时保持确定性以通过双实例校验和测试。

## Decision

仓库实现了以 `market` / `local_market` 为节点、`trade_route` 为边、商品与劳动力各有价格状态的经济闭环，并按以下规则运行：

- **市场结构**：每个州对应一个 `market`（`src/gamestate/dcon_generated.txt:4891`）和一个 1:1 的 `local_market`（`:5334-5350`）；贸易路线是 `trade_route`（`:5353`），其 `volume` 是按 `commodity_id` 索引的 float 数组。路线量更新与消费结算在 `src/economy/economy_trade_routes.cpp:780-930`；市场间距离在 `src/economy/trade_network.cpp:95-200` 重算，海贸路线自动生成（`:294` 起）。
- **价格动力学**：`price_properties` 对商品、劳动力、服务分别给出 `speed_multiplier`、`additive_smoothing` 与快进倍率（`src/economy/price.hpp:59-99`：商品 0.02 / 0.0075、预模拟 200×；劳动力 smoothing 1、预模拟 100×）。`change()`（`price.hpp:18-51`）以 `p_sell=min(demand/supply,1)` 与 `p_buy=min(supply/demand,1)` 之差 `x` 计算 `delta = 1 + x*(0.5 + x/6)`，再按截断泰勒近似 `expm1`（`price.hpp:13-16`）并夹取到 `[1e-12, 1e12]`。同一函数通过 `src/economy/adaptive_ve.hpp:1-107` 的标量/向量双态模板既可用于标量也可用于 `ve::fp_vector`。
- **置信度与参考价**：每日更新 `price_confidence`（`src/economy/economy.cpp:5776-5787`）：`confidence = clamp(confidence * min(r, 1/r) + 1/365, 1e-4, 1)`，并维护 256 天价格史与 128 GDP 史、中位价（`economy.cpp:5891-5899`）与补贴 token（`:3072-3112`）；预期价格 = 价格 × 置信度 + 补贴，供投资与生产决策使用。
- **劳动力与就业**：劳动力分 5 档（`src/economy/economy_stats.hpp:12-19`：no/basic/high/guild/high_education_and_accepted + total），另有 10 类 `pop_labor`（`:27-43`）。`update_employment`（`src/economy/economy_production.cpp:2059` 起）按"期望利润梯度→雇佣变化"调整 RGO 与工厂就业；工厂生产与 RGO 生产分别在 `economy_production.cpp:1700` 与 `:1766`，输入/吞吐/产出乘数在 `:895,977,1048`。关键常数集中在 `src/economy/economy_production.hpp:51-59`（rgo 工资利润边界 0.8、工厂 2.0、无资格工人吞吐 0.075、次级就业加成 1/100000、工匠就业单位 10000、扩张触发 0.8）。
- **POP 消费**：`src/economy/economy_pops.cpp:525-810` 先算预算，再按品类每磅满意度优先级分配生活/日常/奢侈支出（`:185-198`），最后在省（服务）、市场（按 pop_type 的需求汇总）、国家（私人投资/存款）三层归并（`:670-740`）。
- **预模拟**：`economy::presimulate`（`src/economy/economy.cpp:1051-1070`）在场景加载时（`src/gamestate/system_state.cpp:3798`）按 `alice_economy_presim_days`（默认 730，`src/parsing/defines.hpp:773`）离线推进经济更新，用快进倍率把价格与就业推到稳态附近。
- **每日调度**：`economy::daily_update`（`economy.cpp:2923-5900`）在各阶段用 `set_profile_point` 打点，并由 `single_game_tick` 在固定位置调用（`system_state.cpp:5200`）。

## 贸易与损耗常数

- `merchant_cut_foreign = 0.05`、`merchant_cut_domestic = 0.001`、每公里损耗 `0.01 / 6000`（`src/economy/economy_constants.hpp:37-44`）。
- 相关旧设计文档已不反映现行实现：`docs/economy_design.md` 是早期顺序式方案，被本决定与市场/劳动力重构取代（见 [被否的旧经济设计](../../rejected/architecture/2026-12-17-sequential-victoria2-economy-design.md)）。

## Alternatives considered

- **每 tick 全局求解市场出清均衡（线性规划/迭代求解器）** — 理论上价格最准确、无滞后。否决原因：商品×市场×生产者的规模下每日求解成本不可接受，且解对参数突变会产生跳变；现行方案用平滑反馈环与置信度换取有界计算量与稳定轨迹（此条为基于 `price.hpp` 形态的[推理]）。
- **保留 `docs/economy_design.md` 的顺序式设计并小修** — 实现简单、与 Vic2 原始逻辑近。否决原因：无法表达多市场间贸易路线、分档劳动力市场与 POP 预算约束，且与"市场/劳动力/服务统一价格对象"的复用目标冲突。
- **直接使用外部经济/市场模拟库** — 可复用成熟求解器。否决原因（[推断]）：需要与 DataContainer 的 SoA 布局、确定性浮点与存档标签集成，外部求解器既不保证跨平台逐位一致，也难以序列化。

## Consequences

- **收益**：价格/工资/就业一日更新一次、计算量有界且可并行；预模拟把开局若干年的震荡抹平；商品、劳动力、服务共用价格模板与平滑机制减少重复代码；联机 checksum 可逐日验证经济确定性（`tests/determinism_tests.cpp` 的确定性测试体系）。
- **代价与已知上限**：参数高度敏感（速度倍率、平滑项、置信度增量、就业边界常数），调参需要无头仿真工具（`src/headless_run.hpp:62-116`）；日更函数体积巨大且用 `set_profile_point` 分段（`economy.cpp:2923-5900`），子阶段间通过隐式状态耦合；历史数组与全市场遍历带来固定内存与 CPU 开销。
- **重访信号**：若新增商品/劳动力类别导致日更耗时超出预算、或需要更真实的价格发现（拍卖/订单簿），应重开此决定；若出现"同一参数在不同平台结果不同"的 OOS 报告，需审计平滑与置信度里的浮点运算序与跨平台数学函数。

## Verification

- 价格公式、参数与置信度逻辑在 `src/economy/price.hpp:13-99`、`src/economy/economy.cpp:5687-5789`。
- 经济确定性由 `tests/determinism_tests.cpp:95-119`（双实例逐 tick checksum）与 `:278-344`（存读后继续 1826 天等价）验证；无头仿真可导出月度 `prices.csv`（`src/headless_run.hpp:30-75`）。
