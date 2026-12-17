//! 多尺度摘要金字塔 / 连续缩放 / 按需细节 / 批量补结 最小可跑原型。
//!
//! 对应：I-04 裁决（路线 D′：连续缩放 + 全景概览、派生摘要金字塔、观察一致性测试族；
//! 4096² 延后附实测门控）与 `ext-research-multiscale-world-zoom.md`（MS-01…37）。
//!
//! 口径：`[原型实测·开发机]` `[原型未迁移]`；全部整数/定点、确定性、std-only。
//! 三层真实性契约（见 `detail` 模块与 README）：
//! - 事实层：`world::World` 的格级字段（本原型中作为摘要与补结的“真值”源）；
//! - 派生层：`pyramid::SummaryPyramid`（只读派生、可重建、不入档/不入 world_hash）；
//! - 可重建层：`detail::DetailProvider` 的 `hash(seed, tag, x, y)` 细节 + 稀疏 `ChunkDelta`。

#![forbid(unsafe_code)]

pub mod bench;
pub mod catchup;
pub mod detail;
pub mod minimap;
pub mod pyramid;
pub mod rng;
pub mod world;
pub mod zoom;

#[cfg(test)]
mod tests;
