//! sim-core：《新世界盒》模拟内核微基准原型入口。
//! 运行：`cargo run --release`（全部）；或 `cargo run --release -- ca path`（只跑指定项：rng/ca/spatial/path/save/sched）。

#![allow(dead_code)]

mod ca;
mod path;
mod rng;
mod save;
mod sched;
mod spatial;
mod util;

use std::process::Command;
use std::time::Instant;

fn cmd_stdout(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn host_info() -> String {
    let ps = cmd_stdout(
        "powershell",
        &[
            "-NoProfile",
            "-Command",
            "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $c = Get-CimInstance Win32_Processor | Select-Object -First 1; $cs = Get-CimInstance Win32_ComputerSystem; $os = Get-CimInstance Win32_OperatingSystem; \"CPU=\" + $c.Name.Trim() + \" | cores=\" + $c.NumberOfCores + \" | logical=\" + $c.NumberOfLogicalProcessors + \" | RAM_GiB=\" + [math]::Round($cs.TotalPhysicalMemory/1GB,1) + \" | OS=\" + $os.Caption + \" \" + $os.Version",
        ],
    );
    match ps {
        Some(s) if !s.is_empty() => s,
        _ => {
            let cpu = std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "unknown".into());
            let logical = std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(0);
            format!("CPU={cpu} | logical={logical} | OS={}", std::env::consts::OS)
        }
    }
}

fn rustc_version() -> String {
    cmd_stdout("rustc", &["--version"]).unwrap_or_else(|| "unknown".into())
}

fn main() {
    let filter: Vec<String> = std::env::args().skip(1).collect();
    let want = |name: &str| filter.is_empty() || filter.iter().any(|f| f == name || f == "all");

    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release(opt-level=3, lto=thin, codegen-units=1)"
    };
    println!("=== sim-core 微基准（《新世界盒》模拟内核原型）===");
    println!("host: {}", host_info());
    println!(
        "toolchain: {} | profile={} | available_parallelism={}",
        rustc_version(),
        profile,
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(0)
    );
    if cfg!(debug_assertions) {
        println!("警告：当前为 debug 构建，数值不代表性能！请用 --release。");
    }

    let t_all = Instant::now();
    if want("rng") {
        println!("\n## 5. 确定性 RNG 与噪声");
        rng::run();
    }
    if want("ca") {
        println!("\n## 1+2. 网格 CA 吞吐与并行扩展");
        ca::run();
    }
    if want("spatial") {
        println!("\n## 3. 空间哈希 vs 朴素 O(N²)");
        spatial::run();
    }
    if want("path") {
        println!("\n## 4. 寻路：A* vs 流场 BFS");
        path::run();
    }
    if want("save") {
        println!("\n## 6. 存档往返");
        save::run();
    }
    if want("sched") {
        println!("\n## 7. 实体调度：分频哈希错峰");
        sched::run();
    }
    println!("\n=== 全部完成，总耗时 {:.2} s ===", t_all.elapsed().as_secs_f64());
}
