//! time-machine-branch：I-06 世界时间机器原型（纯 std，零外部依赖）。
//!
//! 模块：
//! - `blake3`：自写标量 BLAKE3（与 save-bench 同源）
//! - `rng`：SplitMix64 / derive / fBm 噪声
//! - `world`：玩具世界 + 确定性最小模拟 + 增量累加器 + world_hash/base_state_hash/state_hash
//! - `snapshot`：WTS1 快照（平面 RLE + 头 + 尾部 BLAKE3）
//! - `timeline`：命令脚本、关键帧、每 tick StateHash、事件书签索引、scrub、顺序重放
//! - `branch`：If-世界分支（全量 A / 稀疏增量 B / 块级 COW B-cow）、恢复、diff
//! - `bench`：基准驱动与门控结论

#![forbid(unsafe_code)]

pub mod bench;
pub mod blake3;
pub mod branch;
pub mod rng;
pub mod snapshot;
pub mod timeline;
pub mod world;
