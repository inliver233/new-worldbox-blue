//! `economy-bench` 可执行入口：自检 → 价格微基准 → 4 个场景基准 → 汇总表。

use economy_bench::bench::*;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut only: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--only" => {
                if i + 1 < args.len() {
                    only = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "--help" | "-h" => {
                println!("用法: economy-bench [--only <scenario>]");
                println!("场景: s2_p200 | s4_p600 | s8_p1200 | s8_p2000");
                println!("默认运行：selftest + bench_price_200x8 + 全部 4 场景 + 汇总表");
                return;
            }
            other => {
                eprintln!("未知参数: {other}（--help 查看用法）");
                std::process::exit(2);
            }
        }
        i += 1;
    }

    print_header();

    println!();
    println!("== SELFTEST ==");
    let st_ok = selftest();
    println!("SELFTEST overall: {}", if st_ok { "PASS" } else { "FAIL" });

    let r8 = bench_price_micro(200, 8, 20_000);
    let r16 = bench_price_micro(200, 16, 20_000);
    print_price_micro(&r8, &r16);

    let mut results = Vec::new();
    for spec in SCENARIOS {
        if let Some(ref name) = only {
            if spec.name != name {
                continue;
            }
        }
        let res = run_scenario(spec, SEED);
        print_scenario(&res);
        results.push(res);
    }
    if !results.is_empty() {
        print_summary_table(&results, &r8);
    }
    if only.is_none() {
        let shock = run_shock(SEED);
        print_shock(&shock);
    }
    println!();
    println!("DONE selftest={} scenarios={}", st_ok, results.len());
}
