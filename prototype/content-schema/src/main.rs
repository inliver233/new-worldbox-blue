//! content-schema CLI：
//!   cargo run --release                       校验 data/ 手写内容 + 规则匹配烟测
//!   cargo run --release -- --demo-errors      对 data/invalid/ 故意错误样本输出诊断
//!   cargo run --release -- --gen 500 --rules 5000 --out data/generated/gen_500_5000
//!   cargo run --release -- --bench [--times 3] 生成并基准 500/5000 与 1000/20000 两个规模
//!   cargo run --release -- --data <dir>       指定数据目录（默认 data）

#[global_allocator]
static ALLOC: content_schema::alloc::CountingAlloc = content_schema::alloc::CountingAlloc;

use content_schema::alloc;
use content_schema::bench;
use content_schema::demo;
use content_schema::loader::{parse_registry, Diag, Level};
use content_schema::pipeline;
use content_schema::smoke;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn usage() {
    println!("content-schema：CreatureDef Schema + 规则 DSL 的最小校验原型");
    println!("用法:");
    println!("  content-schema [--data DIR]                      校验 data/ 并跑规则匹配烟测（默认）");
    println!("  content-schema --demo-errors [--data DIR]        对 data/invalid/ 故意错误样本输出诊断");
    println!("  content-schema --gen N [--rules M] [--out DIR] [--seed S]");
    println!("                                                   生成 N 生物 / M 规则压力数据集并校验");
    println!("  content-schema --bench [--times T] [--data DIR]  基准 500/5000 与 1000/20000 两个规模");
}

fn count_levels(diags: &[Diag]) -> (usize, usize) {
    let mut e = 0;
    let mut w = 0;
    for d in diags {
        match d.level {
            Level::Error => e += 1,
            Level::Warning => w += 1,
        }
    }
    (e, w)
}

fn cmd_validate(data_dir: &Path) -> i32 {
    let t = Instant::now();
    let parsed = match pipeline::read_and_parse_dir(data_dir) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("无法读取数据目录 {}: {e}", data_dir.display());
            return 2;
        }
    };
    let n_creature_files = parsed.n_creature_files;
    let n_rule_files = parsed.n_rule_files;
    let io_time = parsed.io_time;
    let parse_time = parsed.parse_time;
    let bytes = parsed.bytes;
    let loaded = pipeline::finish(parsed);
    let wall = t.elapsed();
    let (errors, warnings) = count_levels(&loaded.diags);
    let n_abstract = loaded.creatures.defs.iter().filter(|d| d.is_abstract).count();
    let n_variants = loaded.creatures.concrete.iter().filter(|d| d.variant_of.is_some()).count();
    let n_base_concrete = loaded.creatures.concrete.len() - n_variants;
    let idx = &loaded.index;

    println!("== content-schema validate: {} ==", data_dir.display());
    println!(
        "files: creature_files={} rule_files={} | bytes={} ({:.1} KiB)",
        n_creature_files,
        n_rule_files,
        bytes,
        bytes as f64 / 1024.0
    );
    println!(
        "timings: io={:.2}ms parse={:.2}ms resolve={:.2}ms validate={:.2}ms index={:.2}ms | wall={:.2}ms",
        io_time.as_secs_f64() * 1e3,
        parse_time.as_secs_f64() * 1e3,
        loaded.resolve_time.as_secs_f64() * 1e3,
        loaded.validate_time.as_secs_f64() * 1e3,
        loaded.index_time.as_secs_f64() * 1e3,
        wall.as_secs_f64() * 1e3
    );
    println!(
        "creatures: defs={} (abstract templates={}) | concrete={} (handwritten base={}, variant instances={})",
        loaded.creatures.defs.len(),
        n_abstract,
        loaded.creatures.concrete.len(),
        n_base_concrete,
        n_variants
    );
    println!(
        "rules: total={} | event={} tick={} other={} | ev_keys={} periodic_buckets={} tag_postings={}",
        loaded.rules.len(),
        idx.n_event_rules,
        idx.n_tick_rules,
        idx.n_other_rules,
        idx.ev_index.len(),
        idx.periodic.len(),
        idx.n_pair_postings
    );
    println!("diagnostics: errors={} warnings={}", errors, warnings);
    for d in &loaded.diags {
        println!("  {}", d.render());
    }
    if errors > 0 {
        return 1;
    }

    println!();
    println!("== 规则匹配烟测（给定事件上下文 → 候选筛选 + 排序 → 前 5 条） ==");
    for r in smoke::run_smoke(&loaded, 5) {
        println!("● {}", r.label);
        println!(
            "  ev_candidates={} tick_candidates={} after_bitset={} after_when={} matched={} → top{}",
            r.stats.ev_candidates,
            r.stats.tick_candidates,
            r.stats.after_bitset,
            r.stats.after_when,
            r.stats.matched_before_topk,
            r.top.len()
        );
        if r.top.is_empty() {
            println!("  （无命中）");
        }
        for (i, (id, prio, w, src)) in r.top.iter().enumerate() {
            println!("  {}. {:<28} priority={:<4} weight={:<6} source={}", i + 1, id, prio, w.to_string(), src);
        }
    }
    0
}

fn cmd_demo_errors(data_dir: &Path) -> i32 {
    let diags = demo::collect_invalid_diags(data_dir);
    let (e, w) = count_levels(&diags);
    println!("== content-schema demo-errors: {}/invalid ==", data_dir.display());
    println!("diagnostics: errors={} warnings={}（以下为全部诊断；用于验证 file:line:col / entry+path / hint）", e, w);
    for d in &diags {
        println!("{}", d.render());
    }
    0
}

fn cmd_gen(data_dir: &Path, n: usize, m: usize, out: &Path, seed: u64) -> i32 {
    let reg_path = data_dir.join("registry.ron");
    let reg_text = match std::fs::read_to_string(&reg_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("无法读取 {}: {e}", reg_path.display());
            return 2;
        }
    };
    let mut diags = Vec::new();
    let reg = match parse_registry("registry.ron", &reg_text, &mut diags) {
        Some(r) => r,
        None => {
            for d in &diags {
                eprintln!("{}", d.render());
            }
            return 2;
        }
    };
    let t = Instant::now();
    let (_out, bytes) = match bench::materialize(out, &reg, n, m, seed) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("写盘失败 {}: {e}", out.display());
            return 2;
        }
    };
    let gen_ms = t.elapsed().as_secs_f64() * 1e3;
    println!("== content-schema gen: creatures={} rules={} seed={} → {} ==", n, m, seed, out.display());
    println!("generate+write: {:.1}ms | disk bytes={} ({:.2} MiB)", gen_ms, bytes, bytes as f64 / (1024.0 * 1024.0));
    let parsed = match pipeline::read_and_parse_dir(out) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("重新读取失败: {e}");
            return 2;
        }
    };
    let loaded = pipeline::finish(parsed);
    let (errors, warnings) = count_levels(&loaded.diags);
    println!(
        "validate(generated): defs={} concrete={} rules={} errors={} warnings={}",
        loaded.creatures.defs.len(),
        loaded.creatures.concrete.len(),
        loaded.rules.len(),
        errors,
        warnings
    );
    for d in loaded.diags.iter().take(20) {
        println!("  {}", d.render());
    }
    if errors > 0 {
        1
    } else {
        0
    }
}

fn print_run(tag: &str, r: &bench::RunResult) {
    println!("[{}]", tag);
    println!(
        "  files: creature_files={} rule_files={} disk={} B ({:.2} MiB)",
        r.n_creature_files,
        r.n_rule_files,
        r.disk_bytes,
        r.disk_bytes as f64 / (1024.0 * 1024.0)
    );
    println!(
        "  parse pipeline: io={:.2}ms parse={:.2}ms resolve={:.2}ms validate={:.2}ms index={:.2}ms | total_load={:.2}ms",
        r.io_ms, r.parse_ms, r.resolve_ms, r.validate_ms, r.index_ms, r.total_load_ms
    );
    println!(
        "  data: defs={} concrete={} rules={} (event={} tick={} other={}) | diag errors={} warnings={}",
        r.n_defs, r.n_concrete, r.n_rules, r.n_event_rules, r.n_tick_rules, r.n_other_rules, r.diag_errors, r.diag_warnings
    );
    println!(
        "  index: ev_keys={} ev_index_total={} ev_index_max={} periodic_buckets={} periodic_total={} tag_postings={} struct_est={} KiB",
        r.ev_keys,
        r.ev_index_total,
        r.ev_index_max,
        r.periodic_buckets,
        r.periodic_total,
        r.tag_postings,
        r.idx_struct_est_bytes as f64 / 1024.0
    );
    println!(
        "  query({}): median={:.2}us mean={:.2}us p95={:.2}us max={:.2}us total={:.3}ms",
        r.n_queries, r.query_median_us, r.query_mean_us, r.query_p95_us, r.query_max_us, r.query_total_ms
    );
    println!(
        "  per-query candidates: ev={:.1} tick={:.1} after_bitset={:.1} after_when={:.1} matched={:.1}",
        r.avg_ev_candidates, r.avg_tick_candidates, r.avg_after_bitset, r.avg_after_when, r.avg_matched
    );
    println!(
        "  memory(heap): live={:.2} MiB ({}) peak={:.2} MiB ({}) parse_peak={:.2} MiB leak_after_drop={} B",
        bench::mb(r.live_bytes),
        r.live_bytes,
        bench::mb(r.peak_bytes),
        r.peak_bytes,
        bench::mb(r.parse_peak_bytes),
        r.leak_bytes
    );
    println!("  smoke: {}", r.top_label);
}

fn cmd_bench(data_dir: &Path, times: usize, scales: &[(usize, usize)]) -> i32 {
    let reg_path = data_dir.join("registry.ron");
    let reg_text = match std::fs::read_to_string(&reg_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("无法读取 {}: {e}", reg_path.display());
            return 2;
        }
    };
    let mut diags = Vec::new();
    let reg = match parse_registry("registry.ron", &reg_text, &mut diags) {
        Some(r) => r,
        None => {
            for d in &diags {
                eprintln!("{}", d.render());
            }
            return 2;
        }
    };
    println!("== content-schema bench ==");
    println!(
        "env: os={} arch={} logical_cpus={} processor={}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0),
        std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "unknown".into())
    );
    println!("crate: content-schema {} | build: release (opt-level=3, lto=thin, codegen-units=1) | allocator: counting wrapper over System", env!("CARGO_PKG_VERSION"));
    println!("seed=20261217 | queries per run=100 (after 10 warmup, top_k=5) | runs per scale={}", times);
    let mut rc = 0;
    for &(n, m) in scales {
        let out_dir: PathBuf = data_dir.join("generated").join(format!("bench_{}_{}", n, m));
        let t = Instant::now();
        let (_g, bytes) = match bench::materialize(&out_dir, &reg, n, m, 20261217) {
            Ok(x) => x,
            Err(e) => {
                eprintln!("materialize {} failed: {e}", out_dir.display());
                return 2;
            }
        };
        let gen_ms = t.elapsed().as_secs_f64() * 1e3;
        println!();
        println!(
            "### scale: creatures={} rules={} | dir={} | generated+written in {:.1}ms | disk={} B ({:.2} MiB)",
            n,
            m,
            out_dir.display(),
            gen_ms,
            bytes,
            bytes as f64 / (1024.0 * 1024.0)
        );
        let mut runs = Vec::new();
        for run in 0..times {
            match bench::run_once(&out_dir, 100, 20261217 + (run as u64) * 1009) {
                Ok(r) => {
                    print_run(&format!("creatures={} rules={} · run {}/{}", n, m, run + 1, times), &r);
                    runs.push(r);
                }
                Err(e) => {
                    eprintln!("run failed: {e}");
                    rc = 1;
                }
            }
        }
        if !runs.is_empty() {
            let med = |f: &dyn Fn(&bench::RunResult) -> f64| bench::median(&runs.iter().map(f).collect::<Vec<_>>());
            println!("[median of {} runs · creatures={} rules={}]", runs.len(), n, m);
            println!(
                "  io={:.2}ms parse={:.2}ms resolve={:.2}ms validate={:.2}ms index={:.2}ms total_load={:.2}ms",
                med(&|r| r.io_ms),
                med(&|r| r.parse_ms),
                med(&|r| r.resolve_ms),
                med(&|r| r.validate_ms),
                med(&|r| r.index_ms),
                med(&|r| r.total_load_ms)
            );
            println!(
                "  query: median={:.2}us mean={:.2}us p95={:.2}us max={:.2}us",
                med(&|r| r.query_median_us),
                med(&|r| r.query_mean_us),
                med(&|r| r.query_p95_us),
                med(&|r| r.query_max_us)
            );
            println!(
                "  memory(heap): live={:.2} MiB peak={:.2} MiB parse_peak={:.2} MiB | rules_total={} concrete={}",
                bench::med_f64(&runs.iter().map(|r| bench::mb(r.live_bytes)).collect::<Vec<_>>()),
                bench::med_f64(&runs.iter().map(|r| bench::mb(r.peak_bytes)).collect::<Vec<_>>()),
                bench::med_f64(&runs.iter().map(|r| bench::mb(r.parse_peak_bytes)).collect::<Vec<_>>()),
                med(&|r| r.n_rules as f64),
                med(&|r| r.n_concrete as f64)
            );
            let errs: usize = runs.iter().map(|r| r.diag_errors).sum();
            let leaks: usize = runs.iter().map(|r| r.leak_bytes).sum();
            println!("  checks: diag_errors_sum={} leak_after_drop_sum={} B", errs, leaks);
        }
    }
    rc
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut data_dir = PathBuf::from("data");
    let mut mode = String::new();
    let mut gen_n: Option<usize> = None;
    let mut gen_m: usize = 5000;
    let mut out: Option<PathBuf> = None;
    let mut seed: u64 = 20261217;
    let mut times: usize = 3;
    let mut scales: Vec<(usize, usize)> = vec![(500, 5000), (1000, 20000)];
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                usage();
                return;
            }
            "--data" => {
                i += 1;
                data_dir = PathBuf::from(args.get(i).cloned().unwrap_or_else(|| "data".into()));
            }
            "--demo-errors" => mode = "demo".into(),
            "--bench" => mode = "bench".into(),
            "--gen" => {
                mode = "gen".into();
                i += 1;
                gen_n = args.get(i).and_then(|s| s.parse().ok());
            }
            "--rules" => {
                i += 1;
                gen_m = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(5000);
            }
            "--out" => {
                i += 1;
                out = args.get(i).map(PathBuf::from);
            }
            "--seed" => {
                i += 1;
                seed = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(seed);
            }
            "--times" => {
                i += 1;
                times = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(3);
            }
            "--scales" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    let parsed: Vec<(usize, usize)> = s
                        .split(',')
                        .filter_map(|p| {
                            let (a, b) = p.split_once(':')?;
                            Some((a.parse().ok()?, b.parse().ok()?))
                        })
                        .collect();
                    if !parsed.is_empty() {
                        scales = parsed;
                    }
                }
            }
            other => {
                eprintln!("未知参数: {other}");
                usage();
                std::process::exit(2);
            }
        }
        i += 1;
    }

    let code = match mode.as_str() {
        "demo" => cmd_demo_errors(&data_dir),
        "bench" => cmd_bench(&data_dir, times, &scales),
        "gen" => {
            let n = gen_n.unwrap_or(500);
            let out_dir = out.unwrap_or_else(|| data_dir.join("generated").join(format!("gen_{}_{}", n, gen_m)));
            cmd_gen(&data_dir, n, gen_m, &out_dir, seed)
        }
        _ => cmd_validate(&data_dir),
    };
    let _ = alloc::live();
    std::process::exit(code);
}
