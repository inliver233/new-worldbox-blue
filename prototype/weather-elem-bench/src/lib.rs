//! weather-elem-bench — 最小实测原型（std-only，零外部依赖）。
//!
//! 验证 `research-weather-disaster-powers.md`（R-WX）与 `research-worldgen-climate-gridphysics.md`（R-WG §4）
//! / `CONTRACTS-R0.md` v0.2（C-01/W-02、C-04/STG-2B、ENV-01/02/04）的预算假设：
//! - 稀疏元素层 `ElemChunk`（32×32 活跃块，4 B/格持久 + 0.125 B/格瞬态 moved 位图）
//! - 粗格空气/热场（CELL=4，3×3 核 / 梯度 / 平流简化，双缓冲语义）
//! - 天气 `WeatherState`（13 种）+ ≤24 `WeatherCell`（8 tick 平流）+ 区块级 moist/snow 效果
//! - 灾害稀疏 `Hazard` FSM（Pending→Warning→Active→Waning→Recover→Done，5 类参数化实现）
//! - 确定性：同种子双实例 N tick 逐字节一致；整数/定点为主，随机一律 `hash(seed, sys, cell, tick, salt)`
//!
//! 模块：
//! - [`rng`]      SplitMix64 与无状态整数哈希 / FNV-1a 状态哈希
//! - [`tiles`]    tile 层最小子集（moist/snow 可写；shadow/base_moist/water 只读）
//! - [`field`]    粗格空气/热场（CELL=4，读旧写新 scratch 双缓冲）
//! - [`elem`]     稀疏元素层（24 种 ElemKind、相变、反应表、移动、桥接桩）
//! - [`weather`]  天气全局态 + 局部天气体 + 区块级效果
//! - [`hazard`]   灾害 FSM + 稀疏 flood/lava 表 + 5 类触发
//! - [`sim`]      固定阶段顺序的整步 + 状态哈希
//! - [`bench`]    基准（网格物理 / 天气 / 灾害 / 确定性）

#![forbid(unsafe_code)]

pub mod bench;
pub mod elem;
pub mod field;
pub mod hazard;
pub mod rng;
pub mod sim;
pub mod tiles;
pub mod weather;
