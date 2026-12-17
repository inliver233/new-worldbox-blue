//! 基准入口：`cargo run --release` → stdout（重定向到 `results/run{1,2,3}.txt`）。

use multiscale_pyramid::bench;

fn main() {
    let seed = 0x5EED_1234_ABCD_0001u64;
    println!(
        "=== multiscale-pyramid（多尺度摘要金字塔 / ZoomLadder / DetailProvider / CatchUpBatcher 原型；纯 std；整数/定点）==="
    );
    println!(
        "host: os={} arch={} logical={} | rustc 1.100.1 | profile=release(opt3,lto=thin,cgu=1)",
        std::env::consts::OS,
        std::env::consts::ARCH,
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(0)
    );
    println!(
        "consts: CHUNK=32 L1_CELL=32 LEVEL_FACTOR=4 VIEW=640x360 MACRO_CELL=512 WEIGHT_MOD=64 Summary=40B Cell=16B seed=0x{:016X}",
        seed
    );
    println!(
        "口径: [原型实测·开发机] [原型未迁移]；数字为原型量级，非验收阈值（验收只认 wb_headless bench 3 次中位）。"
    );
    let (lines, kn) = bench::run_all(seed);
    for l in &lines {
        println!("{l}");
    }
    for l in bench::extrapolation_lines(&kn) {
        println!("{l}");
    }
    println!("=== done ===");
}
