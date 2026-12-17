//! save-bench：存档/哈希/回放原型（纯 std，零外部依赖）。
//!
//! 运行：
//!   cargo test --release        # 单元测试（往返/损坏/版本/哈希/回放/边界/迁移）
//!   cargo run --release         # 基准（结果打印 stdout；3 次运行存 results/run{1,2,3}.txt）

#![forbid(unsafe_code)]

mod bench;
mod blake3;
mod replay;
mod rng;
mod save;
mod world;

fn main() {
    bench::run_all();
}
