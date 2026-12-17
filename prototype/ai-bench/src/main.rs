//! ai-bench：《新世界盒》AI 决策/调度微基准原型入口（纯 std，零外部依赖）。
//! 运行：`cargo run --release`（全部）；或 `cargo run --release -- agent rules jobs wheel life det`（只跑指定项）。
//! 对应蓝图 05/06 章、research-sim-ai-pathfinding-perf.md（R-SA）与 CONTRACTS-R0 v0.2 §2.1/§2.2/§2.3/§4.2。

#![forbid(unsafe_code)]
#![allow(dead_code)]

mod agent;
mod jobs;
mod life;
mod rng;
mod rules;
mod util;
mod wheel;
mod world;

#[cfg(test)]
mod tests;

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
            format!(
                "CPU={cpu} | logical={logical} | OS={}",
                std::env::consts::OS
            )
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
    println!("=== ai-bench AI 决策/调度微基准（《新世界盒》05/06/13 原型）===");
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
    if want("agent") {
        println!();
        agent::run();
    }
    if want("rules") {
        println!();
        rules::run();
    }
    if want("jobs") {
        println!();
        jobs::run();
    }
    if want("wheel") {
        println!();
        wheel::run();
    }
    if want("life") {
        println!();
        life::run();
    }
    if want("det") {
        println!();
        world::run();
    }
    println!(
        "\n=== 全部完成，总耗时 {:.2} s ===",
        t_all.elapsed().as_secs_f64()
    );
}
