//! 《新世界盒》脚本 VM 基准：同一 think 逻辑在 Rhai / wasmi / wasmtime 上的调用开销、批量模拟、实例化与限额。
//! 用法：cargo run --release [-- --only rhai|wasmi|wasmtime]

mod logic;
mod rhai_bench;
mod wasmi_bench;
mod wasmtime_bench;

use logic::*;
use std::time::Instant;

fn hardware() -> String {
    let script = r#"
$cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1);
$os = Get-CimInstance Win32_OperatingSystem;
Write-Output ("CPU=" + $cpu.Name.Trim() + " | Cores=" + $cpu.NumberOfCores + " | Logical=" + $cpu.NumberOfLogicalProcessors + " | L3=" + $cpu.L3CacheSize + " | RAM_GiB=" + [math]::Round($os.TotalVisibleMemorySize/1MB,1) + " | OS=" + $os.Caption + " " + $os.Version);
"#;
    match std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command", script])
        .output()
    {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        _ => "unknown".to_string(),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let only = args
        .iter()
        .position(|a| a == "--only")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let want = |name: &str| only.as_deref().is_none_or(|o| o == name);

    println!("=== script-bench: Rhai 1.27 vs wasmi 2.0.6 vs wasmtime 51.0.1 | 同一生物决策逻辑 | 2026-12-17 ===");
    println!("HW {}", hardware());
    println!(
        "ENV available_parallelism={:?}",
        std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0)
    );

    let t0 = Instant::now();
    let raw = gen_inputs(N_INPUTS);
    let enc: Vec<EncInput> = raw.iter().map(encode).collect();
    let mut ref_chk: i64 = 0;
    for x in &raw {
        ref_chk = ref_chk.wrapping_add(reference_think(x) as i64);
    }
    println!(
        "INPUTS n={} gen_ms={:.1} reference_checksum={}",
        N_INPUTS,
        t0.elapsed().as_nanos() as f64 / 1e6,
        ref_chk
    );

    if want("rhai") {
        println!("--- ENGINE rhai ---");
        rhai_bench::run(&raw, &enc);
    }
    if want("wasmi") {
        println!("--- ENGINE wasmi ---");
        wasmi_bench::run(&raw, &enc);
    }
    if want("wasmtime") {
        println!("--- ENGINE wasmtime ---");
        wasmtime_bench::run(&raw, &enc);
    }
    println!("=== done ===");
}
