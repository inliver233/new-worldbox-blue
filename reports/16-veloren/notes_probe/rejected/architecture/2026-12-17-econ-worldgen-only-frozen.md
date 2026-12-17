# Agent Note: 站点经济只作为 worldgen 离线历史模拟、运行期冻结——对"活世界"目标是错误路线

Status: rejected — 运行期价格/库存/人口不随时间演化，不满足 WorldBox-like "城市兴衰与物价波动"的需求

## Problem

Veloren 的 `world/src/site/economy/` 实现了一套完整的 Lange-Lerner 式站点经济（价值迭代、劳动力再配置、以物易物贸易），但它在 `World::generate` 的 `sim2::simulate → simulate_economy` 中被调用一次后就不再运行：`Economy::tick` 全仓唯一调用点是 `world/src/site/economy/context.rs:211`（`simulate_return` 循环 2000 步）。运行期服务器只读快照（`get_available_stock`、`get_site_prices`），因此玩家行为、NPC 死亡/迁移、战争、资源枯竭都不会改变物价或城市人口。对于目标为"离屏世界持续演化"的 WorldBox-like，这个模式是必须否决的。

## Proposal

（记录被否路线，供反例参考）保持"worldgen 跑 500 年历史 → 运行期只读快照"：经济只负责给新世界一个合理初始状态（站点人口、商品价格、商人库存来源），运行期通过商人 loadout 的 `unconsumed_stock` 与玩家交易 UI 的 `SitePrices` 暴露给玩家；不做运行期经济 tick。

## Alternatives considered

- **运行期低频 tick 经济（被采纳方向）** — 最强理由是"活世界"必须让 玩家/事件/战争 改变生产与价格：在 rtsim 的 `OnTick` 中按站点错峰每 N 个游戏小时调 `economy.tick(dt)`，用 `dt` 折算（现有 `tick` 已支持任意 `dt`：人口项 `dt/DAYS_PER_YEAR`、衰减 `decay_rate`、恢复 `replenish(dt)`）。注意 `plan_trade_for_site` 依赖 `INTER_SITE_TRADE=true` 的三步撮合（`context.rs:197-236`），运行期要么共享全局 `Index.trade` 中转站（像 worldgen 一样按步派发 `orders/deliveries`），要么按站顺序同步结算；并行时 `par_iter_mut` 只用于单站 `tick`，跨站 `orders/deliveries` 仍在串行阶段合并（`context.rs:209-232`）。
- **保留冻结快照、只用"事件驱动补丁"改 stock**（如玩家买走货物 → 减 `unconsumed_stock`） — 最强理由是改动最小、性能零成本。被否：价格 `values` 不再重算，地区差价 FIXME（`economy/mod.rs:147-160`）与人口增长（`surplus[Food]>0`）永远不会变化；多个玩家/多城镇需求无法反馈。
- **用 `world/src/civ/econ.rs` 的 `SellOrder/Belief/buy_units` 模型替换** — 模块头 `#![expect(dead_code)]`（`world/src/civ/econ.rs:1`），`world/src/civ/mod.rs:4` 私有 `mod econ;` 无调用者，只有 `Belief` 价格更新与按价排序的 `buy_units` 原型，未实现生产/人口/资源；不能直接用。

## Consequences

若照抄"冻结快照"方案：**收益**是 worldgen 阶段集中计算（站点 `par_iter_mut` 并行、2000 步×90 天步长）、运行期零 CPU、存档只需保存最终状态；**代价**是玩家无法通过种田/采矿/贸易/战争改变任何站点价格与人口，商人库存靠 `server/src/rtsim/tick.rs:57-105` 的硬编码补丁拍平（食物最低 10000、原料 ×10 万、整体 ×0.1），"世界历史在开局后停止"。重访信号：只要需求包含"城市会因资源/战争/贸易而兴衰"，就必须把经济接入运行期规则层（建议先修 `surplus` 重复计入库存的公式，`economy/mod.rs:828-852`，再按站点分频 tick）。

## Verification

- `world/src/lib.rs:155-156`；`world/src/sim2.rs:4-7`；`world/src/site/economy/context.rs:37-38,155-176,197-236`
- `world/src/site/economy/mod.rs:147-160,323-346,793-1169`
- `server/src/rtsim/tick.rs:40-141`（trader_loadout 与硬编码补丁）；`server/src/events/trade.rs:35-51`（SitePrices 消费）
- `world/src/civ/econ.rs:1-81`；`world/src/civ/mod.rs:4`
