//! ecosystem-bench：D-07 三层生态（物种目录+表型变异 / 植被 PFT+NPP 慢层 / 离屏 Auto-Evo-lite 默认关）
//! 最小可跑原型（std-only，零外部依赖，`#![forbid(unsafe_code)]`）。
//!
//! 模块：
//! - `rng`：SplitMix64 + 五参数 `hash`/`derive_seed` + FNV-1a 64 状态哈希；
//! - `species`：`SpeciesPrototype` 目录（32 基础：4 PFT + 4 分解者 + 12 食草 + 7 捕食 + 5 杂食）、`GenomeLite` 变异；
//! - `world`：网格气候/群系/植被、PFT 弛豫、粗格 NPP、区域汇总与适宜度；
//! - `eco`：区域 Lotka-Volterra 风格群落更新、放牧/捕食/分解耦合、迁移/灭绝、Auto-Evo-lite、状态哈希；
//! - `metrics`：时间序列统计（共存、振幅、周期、覆盖率）——报告层允许 f64；
//! - `bench`：selftest、稳定性场景、基准矩阵、NPP/演化微基准。

#![forbid(unsafe_code)]

pub mod bench;
pub mod eco;
pub mod metrics;
pub mod rng;
pub mod species;
pub mod world;
