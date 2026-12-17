//! net-loopback-bench：蓝图 23 章（P2 主机排序确定性合作锁步）+ 12 章（存档/回放/哈希口径）
//! 的最小可跑原型。纯 std、零外部依赖、`#![forbid(unsafe_code)]`；**不是生产 `wb_net`**。

#![forbid(unsafe_code)]

pub mod bench;
pub mod host;
pub mod net;
pub mod peer;
pub mod sim;
pub mod wbd;
pub mod wire;
pub mod world;
