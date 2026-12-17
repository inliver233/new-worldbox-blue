//! `economy-bench`：经济 T0+T1 原型库（std-only，零外部依赖）。
//!
//! 模块：
//! - `goods`：16 商品 `GoodId`/`GoodMap`/基准价/目标库存表；
//! - `rng`：`derive_seed(seed, sys, entity, tick, salt)` 风格整数随机；
//! - `market`：Q12 定点供需反馈价（`price_step`/`conf_step`/`ema_step`/概率）；
//! - `recipe`：`Recipe { inputs, outputs, labor_ticks }` 与 14 条样例配方；
//! - `sim`：T0 库存池+最低库存派单、T1 市场结算、T2-lite 价差商队、T3-lite 税-国库-稳定度；
//! - `stats`：分位数/计时汇总；
//! - `bench`：基准场景与自检（selftest）。

#![forbid(unsafe_code)]

pub mod bench;
pub mod goods;
pub mod market;
pub mod recipe;
pub mod rng;
pub mod sim;
pub mod stats;
