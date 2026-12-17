# Agent Note: 站点经济：只在世界生成期跑完的 Lange-Lerner 规划式模拟

Status: implemented

## Problem

Veloren 的站点（聚落、矿镇、海盗港等）需要一套自洽的经济：价格、工资、劳动力分布、人口增长、站间贸易都要由同一组规则推导出来，而不是给每个站点写死"产什么、产多少"。同时，这套计算涉及站点数 × 24 种商品 × 职业数，如果在线每 tick 或每分钟跑，服务器成本不可接受；而且玩家在游戏内看到的价格需要稳定，不应该随一次访问剧烈波动。

## Decision

经济模拟被实现为 `world` crate 内的一次性历史计算：在 `World::generate` 末尾调用 `sim2::simulate`（`world/src/lib.rs:156`、`world/src/sim2.rs:4`），之后在线阶段不再 tick。

- **结构**：`Economy` 持有 `pop`、`stocks`、`surplus`、`marginal_surplus`、`unconsumed_stock`、`values`、`last_exports`、`active_exports`、`labor_values`、`material_costs`、`labors`、`yields`、`productivity`、`limited_by`、`natural_resources`、`neighbors`、`orders`、`deliveries`（`world/src/site/economy/mod.rs:69-112`）。`GoodMap<V>` 是 `[V; 24]` 的定长数组（`world/src/site/economy/map_types.rs:25-56`），职业来自 RON 配置的 `default_professions`（`world/src/site/economy/map_types.rs:285`）。
- **时间尺度**：`TICK_PERIOD = 3 * DAYS_PER_MONTH`（每步 3 个月）、`HISTORY_DAYS = 500 * DAYS_PER_YEAR`（共 2000 步，`world/src/site/economy/context.rs:37-38`），由 `context::tick` 驱动（`world/src/site/economy/context.rs:197`）。
- **价格与劳动力**：每步 `Economy::tick`（`world/src/site/economy/mod.rs:793`）先汇总需求/供给，算 `surplus`，再按 `val = 2^(1 - old_surplus / demand)` 得到目标价值并以 0.8 的 EMA 平滑（`world/src/site/economy/mod.rs:899-900`），越界置 `None`；劳动力占比按"价值 × 生产率"的 EMA 调整，并设 `sum/1000` 下限防行业死锁（`world/src/site/economy/mod.rs:946-952`）；商品生产率取各投入品满足率的最小值，产出按投入消耗计算。
- **站间贸易**：`trade_at_site` 处理邻站订单（`world/src/site/economy/mod.rs:576`），订单列表上限 100 条（`world/src/site/economy/mod.rs:546`），`orders/deliveries` 经 `TradeInformation` 挂到 `Index.trade` 跨站点传递（`world/src/site/economy/context.rs:197` 起）。
- **人口**：食物剩余为正时按年 0.05 出生、0.005 死亡（`world/src/site/economy/mod.rs:1125-1141`）。
- **在线状态**：经济结果写入 `Site.economy`，在线时 `World::tick` 为空（`world/src/lib.rs:169-171`），没有任何每 tick 经济调用；只有聚落类站点参与模拟（`world/src/site/mod.rs:231`）。

## Alternatives considered

- **在线周期性地跑经济 tick（例如每个游戏日）** — 最强的理由是玩家行为（买卖、战争、资源被挖）能即时影响价格与人口，世界更"活"。被否的原因是成本与站点数 × 商品数 × 职业数成正比，且价格需要稳定；当前代码只把经济当历史生成器，在线路径没有 tick 经济的调用点（`world/src/lib.rs:169-171`）。
- **静态配方表**（每类站点写死产出/消耗/价格）— 最强的理由是简单、可手调、可预测。被否的原因是无法响应人口、资源丰度与贸易中断；Lange-Lerner 用剩余/需求自动调价，并用劳动力再配置响应价格。
- **简单供需定价（线性或拍卖式）** — 最强的理由是直观、易解释。被否的原因是 Veloren 想要的是规划式经济的稳定价格与多商品投入产出闭环；`2^(1-surplus/demand)` 在剩余趋近 0 时价格趋近 2、剩余等于需求时价格趋近 1、供过于求时趋近 0，天然有界且单调。

## Consequences

- **收益**：500 年、2000 步的历史一次算完，在线零成本；价格、劳动力、人口、贸易用同一套方程推导，站点差异来自地理位置、资源与邻站，而非手工配表；导出 CSV 的开关默认关闭（`world/src/site/economy/mod.rs:30`）。
- **代价与已知上限**：玩家在线行为不会改变价格与人口（经济是"历史快照"）；`values` 为 `None` 的商品在贸易中需要特殊处理；EMA 系数 0.8、出生/死亡率 0.05/0.005、`MINIMUM_PRICE=0.1`、`STARTING_COIN=1000` 都是硬编码（`world/src/site/economy/mod.rs:161-162,1125-1126`）；`neighbors` 只在世界生成时构建，在线新增站点不会进入经济网络。当需求变成"玩家交易影响价格"时需重访。

## Verification

- 入口与时间尺度：`world/src/lib.rs:156`；`world/src/sim2.rs:4`；`world/src/site/economy/context.rs:37-38,197`。
- 方程：`world/src/site/economy/mod.rs:793,899-900,946-952,1125-1141`。
- 数据与商品：`world/src/site/economy/mod.rs:69-112`；`world/src/site/economy/map_types.rs:25-56,285`。
