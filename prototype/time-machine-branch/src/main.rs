//! time-machine-branch：I-06 时间轴/分支原型基准入口。
//!
//! 运行：
//!   cargo test --release   # 单测（tests/selftest.rs，>=20 项）
//!   cargo run --release    # 全量基准（stdout；3 次运行存 results/run{1,2,3}.txt）

#![forbid(unsafe_code)]

fn main() {
    time_machine_branch::bench::run_all();
}
