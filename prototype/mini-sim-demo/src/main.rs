//! mini-sim-demo：最小可运行集成模拟原型（CLI）。
//!
//! 运行：
//!   cargo run --release -- run          # 默认场景 256x160 / 320 实体 / 1000 tick
//!   cargo run --release -- determinism  # 同种子跑两次 + 不同种子，验证 StateHash 序列逐字节一致
//!   cargo run --release -- bench        # 512² 与 1024² / 512 实体，3 次试验
//!   cargo run --release -- all          # 以上全部，写入 results/

#![forbid(unsafe_code)]
#![allow(dead_code)]

mod bench;
mod ca;
mod cell;
mod content;
mod entities;
mod metrics;
mod path;
mod rng;
mod schedule;
mod sim;
mod sim_ai;
mod sim_eco;
mod sim_move;
mod world;

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use metrics::{hash_hex, run_scenario, serialize_hashseq, write_hashseq_file};
use schedule::Stage;

const DEFAULT_RESULTS_DIR: &str = "results";

#[derive(Clone, Debug)]
struct Cli {
    seed: u64,
    width: usize,
    height: usize,
    entities: usize,
    ticks: u64,
    out: Option<PathBuf>,
    hashseq: Option<PathBuf>,
    sizes: Vec<usize>,
    warmup: u64,
    measure: u64,
    trials: usize,
    results_dir: PathBuf,
}

impl Default for Cli {
    fn default() -> Self {
        Self {
            seed: 135,
            width: 256,
            height: 160,
            entities: 320,
            ticks: 1000,
            out: None,
            hashseq: None,
            sizes: vec![512, 1024],
            warmup: 150,
            measure: 850,
            trials: 3,
            results_dir: PathBuf::from(DEFAULT_RESULTS_DIR),
        }
    }
}

fn parse_cli(args: &[String]) -> Result<(String, Cli), String> {
    if args.is_empty() {
        return Ok(("help".into(), Cli::default()));
    }
    let cmd = args[0].clone();
    let entities_set = args.iter().any(|a| a == "--entities");
    let mut cli = Cli::default();
    let mut i = 1;
    while i < args.len() {
        let k = args[i].as_str();
        let next = |i: &mut usize| -> Result<String, String> {
            *i += 1;
            args.get(*i)
                .cloned()
                .ok_or_else(|| format!("缺少参数值: {k}"))
        };
        match k {
            "--seed" => cli.seed = next(&mut i)?.parse().map_err(|_| "seed 非法".to_string())?,
            "--width" => {
                cli.width = next(&mut i)?
                    .parse()
                    .map_err(|_| "width 非法".to_string())?
            }
            "--height" => {
                cli.height = next(&mut i)?
                    .parse()
                    .map_err(|_| "height 非法".to_string())?
            }
            "--entities" => {
                cli.entities = next(&mut i)?
                    .parse()
                    .map_err(|_| "entities 非法".to_string())?
            }
            "--ticks" => {
                cli.ticks = next(&mut i)?
                    .parse()
                    .map_err(|_| "ticks 非法".to_string())?
            }
            "--out" => cli.out = Some(PathBuf::from(next(&mut i)?)),
            "--hashseq" => cli.hashseq = Some(PathBuf::from(next(&mut i)?)),
            "--trials" => {
                cli.trials = next(&mut i)?
                    .parse()
                    .map_err(|_| "trials 非法".to_string())?
            }
            "--warmup" => {
                cli.warmup = next(&mut i)?
                    .parse()
                    .map_err(|_| "warmup 非法".to_string())?
            }
            "--measure" => {
                cli.measure = next(&mut i)?
                    .parse()
                    .map_err(|_| "measure 非法".to_string())?
            }
            "--sizes" => {
                let s = next(&mut i)?;
                cli.sizes = s
                    .split(',')
                    .map(|x| {
                        x.trim()
                            .parse::<usize>()
                            .map_err(|_| format!("size 非法: {x}"))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
            }
            "--results-dir" => cli.results_dir = PathBuf::from(next(&mut i)?),
            "-h" | "--help" => return Ok(("help".into(), cli)),
            other => return Err(format!("未知参数: {other}")),
        }
        i += 1;
    }
    if cmd == "bench" && !entities_set {
        cli.entities = 512; // bench 默认 512 实体（run 默认 320）
    }
    Ok((cmd, cli))
}

fn print_help() {
    println!(
        "mini-sim-demo {} — 《新世界盒》最小可运行集成模拟原型\n\
\n\
用法: mini-sim-demo <run|determinism|bench|all> [选项]\n\
\n\
通用选项:\n\
  --seed <u64>        世界种子（默认 135）\n\
  --results-dir <dir> 输出目录（默认 results）\n\
\n\
run（默认 256x160 / 320 实体 / 1000 tick）:\n\
  --width <n> --height <n> --entities <n> --ticks <n>\n\
  --out <file.json>       指标 JSON 输出路径\n\
  --hashseq <file.txt>    另存 StateHash 序列（每行 `tick 0xhash`）\n\
\n\
determinism（同种子两次 + 不同种子，固定 1000 tick）:\n\
  --width --height --entities --ticks\n\
\n\
bench（默认 512²、1024² / 512 实体 / 3 次试验）:\n\
  --entities <n> --warmup <n> --measure <n> --trials <n> --sizes 512,1024\n",
        metrics::PROTOTYPE_VERSION
    );
}

fn ensure_parent(path: &Path) -> std::io::Result<()> {
    if let Some(p) = path.parent() {
        if !p.as_os_str().is_empty() {
            fs::create_dir_all(p)?;
        }
    }
    Ok(())
}

fn cmd_run(cli: &Cli) -> Result<(), String> {
    let res = run_scenario(
        cli.seed,
        cli.width,
        cli.height,
        cli.entities,
        cli.ticks,
        true,
    );
    let json = metrics::run_json(&res);
    let out = cli.out.clone().unwrap_or_else(|| {
        cli.results_dir.join(format!(
            "run_{}x{}_{}ticks_seed{}.json",
            cli.width, cli.height, cli.ticks, cli.seed
        ))
    });
    ensure_parent(&out).map_err(|e| format!("创建输出目录失败: {e}"))?;
    fs::write(&out, json.as_bytes()).map_err(|e| format!("写入 {} 失败: {e}", out.display()))?;
    if let Some(hs) = &cli.hashseq {
        write_hashseq_file(hs, &res.sim.hash_log)
            .map_err(|e| format!("写入 {} 失败: {e}", hs.display()))?;
        println!("hash sequence -> {}", hs.display());
    }
    let sim = &res.sim;
    let (med, p95, p99, _mn, _mx, mean, hash_ticks, hash_avg, hash_max, nh_p95) =
        metrics::tick_stats(&res.col);
    let pop = sim.ents.alive_by_species();
    println!(
        "=== mini-sim-demo run: {}x{}, target {} entities, {} ticks, seed {} ===",
        cli.width, cli.height, cli.entities, cli.ticks, cli.seed
    );
    println!(
        "  tick ms: median {:.4}, p95 {:.4}, p99 {:.4}, mean {:.4}, max {:.4}; non-hash p95 {:.4}; hash ticks {} avg {:.3} max {:.3}",
        med,
        p95,
        p99,
        mean,
        metrics::tick_stats(&res.col).4 as f64 / 1e6,
        nh_p95 as f64 / 1e6,
        hash_ticks,
        hash_avg,
        hash_max
    );
    let mut line = String::from("  stage avg ms:");
    for (i, st) in Stage::ALL.iter().enumerate() {
        let _ = write!(
            line,
            " {}={:.3}",
            st.key(),
            metrics::stage_avg_ms(&res.col, i)
        );
    }
    println!("{line}");
    println!(
        "  population: total {} (deer {}, wolf {}, human {}); births {}, deaths {} (starvation {:?}, predation {:?})",
        pop.iter().sum::<u32>(),
        pop[0],
        pop[1],
        pop[2],
        sim.stats.births_total,
        sim.stats.deaths_total,
        sim.stats.deaths_starvation,
        sim.stats.deaths_predation
    );
    println!(
        "  activity: active chunks avg {:.1} / max {}; burns max {}; path pending max {}; jobs posted {} / done {}; commands applied {}",
        metrics::vec_avg_u32(&res.col.active_chunks),
        metrics::vec_max_u32(&res.col.active_chunks),
        metrics::vec_max_u32(&res.col.burns),
        metrics::vec_max_u32(&res.col.pending),
        metrics::sum_counter(&res.col, |c| c.jobs_posted),
        sim.stats.jobs_completed,
        sim.stats.commands_applied
    );
    let mem = metrics::memory_estimate(sim);
    println!(
        "  memory estimate: {:.3} MiB (hot {:.3} MiB, astar scratch {:.3} MiB)",
        mem.total_bytes as f64 / 1048576.0,
        mem.hot_bytes as f64 / 1048576.0,
        mem.astar_scratch_bytes as f64 / 1048576.0
    );
    println!(
        "  hash sequence: {} entries; first tick {} = {}, last tick {} = {}",
        sim.hash_log.len(),
        sim.hash_log.first().map(|e| e.tick).unwrap_or(0),
        sim.hash_log
            .first()
            .map(|e| hash_hex(e.hash))
            .unwrap_or_default(),
        sim.hash_log.last().map(|e| e.tick).unwrap_or(0),
        sim.hash_log
            .last()
            .map(|e| hash_hex(e.hash))
            .unwrap_or_default()
    );
    println!("wrote {}", out.display());
    Ok(())
}

fn cmd_determinism(cli: &Cli) -> Result<(), String> {
    let out_dir = &cli.results_dir;
    fs::create_dir_all(out_dir).map_err(|e| format!("创建 {} 失败: {e}", out_dir.display()))?;
    println!(
        "=== mini-sim-demo determinism: {}x{}, {} entities, {} ticks, seed {} + seed {} ===",
        cli.width,
        cli.height,
        cli.entities,
        cli.ticks,
        cli.seed,
        cli.seed + 1
    );
    let a = run_scenario(
        cli.seed,
        cli.width,
        cli.height,
        cli.entities,
        cli.ticks,
        true,
    );
    let seq_a = serialize_hashseq(&a.sim.hash_log);
    let b = run_scenario(
        cli.seed,
        cli.width,
        cli.height,
        cli.entities,
        cli.ticks,
        true,
    );
    let seq_b = serialize_hashseq(&b.sim.hash_log);
    let other_seed = cli.seed + 1;
    let c = run_scenario(
        other_seed,
        cli.width,
        cli.height,
        cli.entities,
        cli.ticks,
        true,
    );
    let seq_c = serialize_hashseq(&c.sim.hash_log);

    let byte_identical = seq_a.as_bytes() == seq_b.as_bytes();
    let first_diff_ab = seq_a
        .as_bytes()
        .iter()
        .zip(seq_b.as_bytes())
        .position(|(x, y)| x != y);
    let differs_c = seq_a.as_bytes() != seq_c.as_bytes();
    let first_diff_ac = seq_a
        .as_bytes()
        .iter()
        .zip(seq_c.as_bytes())
        .position(|(x, y)| x != y);
    // 首个不同的哈希 tick（按 HashEntry 比较）
    let mut first_diff_tick: Option<(u64, u64, u64)> = None;
    for (ea, ec) in a.sim.hash_log.iter().zip(c.sim.hash_log.iter()) {
        if ea.hash != ec.hash {
            first_diff_tick = Some((ea.tick, ea.hash, ec.hash));
            break;
        }
    }
    let same_len = a.sim.hash_log.len() == c.sim.hash_log.len();
    let pop_a = a.sim.ents.alive_by_species();
    let pop_b = b.sim.ents.alive_by_species();
    let pop_c = c.sim.ents.alive_by_species();
    let pop_equal_ab = pop_a == pop_b;
    let pop_differ_ac = pop_a != pop_c;
    let stats_equal_ab = a.sim.stats.births_total == b.sim.stats.births_total
        && a.sim.stats.deaths_total == b.sim.stats.deaths_total
        && a.sim.stats.jobs_completed == b.sim.stats.jobs_completed;
    let job_ids_equal_ab = a.sim.jobs.len() == b.sim.jobs.len();

    let f1 = out_dir.join(format!("hashseq_seed{}_run1.txt", cli.seed));
    let f2 = out_dir.join(format!("hashseq_seed{}_run2.txt", cli.seed));
    let f3 = out_dir.join(format!("hashseq_seed{}_run1.txt", other_seed));
    write_hashseq_file(&f1, &a.sim.hash_log)
        .map_err(|e| format!("写 {} 失败: {e}", f1.display()))?;
    write_hashseq_file(&f2, &b.sim.hash_log)
        .map_err(|e| format!("写 {} 失败: {e}", f2.display()))?;
    write_hashseq_file(&f3, &c.sim.hash_log)
        .map_err(|e| format!("写 {} 失败: {e}", f3.display()))?;

    // 序列 JSON
    let seq_json = |log: &[sim::HashEntry]| -> String {
        let mut s = String::from("[");
        for (i, e) in log.iter().enumerate() {
            if i > 0 {
                s.push_str(", ");
            }
            let _ = write!(
                s,
                "{{\"tick\": {}, \"hash\": \"{}\"}}",
                e.tick,
                hash_hex(e.hash)
            );
        }
        s.push(']');
        s
    };
    let mut out = String::new();
    out.push_str("{\n");
    let _ = writeln!(
        out,
        "  \"meta\": {{\"prototype\": \"mini-sim-demo\", \"version\": \"{}\", \"width\": {}, \"height\": {}, \"entities_target\": {}, \"ticks\": {}, \"seed\": {}, \"other_seed\": {}, \"profile\": \"{}\", \"rustc\": \"{}\", \"host\": \"{}\"}},",
        metrics::PROTOTYPE_VERSION,
        cli.width,
        cli.height,
        cli.entities,
        cli.ticks,
        cli.seed,
        other_seed,
        metrics::profile_name(),
        metrics::rustc_version(),
        metrics::host_info()
    );
    let _ = writeln!(
        out,
        "  \"same_seed\": {{\"byte_identical\": {}, \"byte_len_run1\": {}, \"byte_len_run2\": {}, \"first_diff_byte_index\": {}, \"hash_entries_run1\": {}, \"hash_entries_run2\": {}, \"final_population_equal\": {}, \"final_population\": {{\"deer\": {}, \"wolf\": {}, \"human\": {}}}, \"births_run1\": {}, \"births_run2\": {}, \"deaths_run1\": {}, \"deaths_run2\": {}, \"jobs_completed_run1\": {}, \"jobs_completed_run2\": {}, \"jobs_len_equal\": {}, \"stats_equal\": {}}},",
        byte_identical,
        seq_a.len(),
        seq_b.len(),
        first_diff_ab.map(|x| x as i64).unwrap_or(-1),
        a.sim.hash_log.len(),
        b.sim.hash_log.len(),
        pop_equal_ab,
        pop_a[0],
        pop_a[1],
        pop_a[2],
        a.sim.stats.births_total,
        b.sim.stats.births_total,
        a.sim.stats.deaths_total,
        b.sim.stats.deaths_total,
        a.sim.stats.jobs_completed,
        b.sim.stats.jobs_completed,
        job_ids_equal_ab,
        stats_equal_ab
    );
    let slash = |p: &Path| p.display().to_string().replace('\\', "/");
    let _ = writeln!(
        out,
        "  \"different_seed\": {{\"other_seed\": {}, \"differs\": {}, \"same_length\": {}, \"first_diff_byte_index\": {}, \"first_diff_tick\": {}, \"hash_seed_run1\": \"{}\", \"hash_other_seed\": \"{}\", \"final_population_seed\": {{\"deer\": {}, \"wolf\": {}, \"human\": {}}}, \"final_population_other\": {{\"deer\": {}, \"wolf\": {}, \"human\": {}}}, \"population_differs\": {}}},",
        other_seed,
        differs_c,
        same_len,
        first_diff_ac.map(|x| x as i64).unwrap_or(-1),
        first_diff_tick.map(|x| x.0 as i64).unwrap_or(-1),
        first_diff_tick.map(|x| hash_hex(x.1)).unwrap_or_default(),
        first_diff_tick.map(|x| hash_hex(x.2)).unwrap_or_default(),
        pop_a[0],
        pop_a[1],
        pop_a[2],
        pop_c[0],
        pop_c[1],
        pop_c[2],
        pop_differ_ac
    );
    let _ = writeln!(
        out,
        "  \"files\": {{\"run1\": \"{}\", \"run2\": \"{}\", \"other_seed_run1\": \"{}\"}},",
        slash(&f1),
        slash(&f2),
        slash(&f3)
    );
    let _ = writeln!(
        out,
        "  \"hash_sequences\": {{\"seed_run1\": {}, \"other_seed\": {}}}",
        seq_json(&a.sim.hash_log),
        seq_json(&c.sim.hash_log)
    );
    out.push_str("}\n");
    let out_path = out_dir.join("determinism.json");
    fs::write(&out_path, out.as_bytes())
        .map_err(|e| format!("写 {} 失败: {e}", out_path.display()))?;
    println!(
        "  same seed byte-identical: {} (bytes {} vs {}, entries {} vs {})",
        byte_identical,
        seq_a.len(),
        seq_b.len(),
        a.sim.hash_log.len(),
        b.sim.hash_log.len()
    );
    println!(
        "  different seed differs: {} (first diff tick {:?}, pop seed={:?}, pop other={:?})",
        differs_c,
        first_diff_tick.map(|x| x.0),
        pop_a,
        pop_c
    );
    println!(
        "  files: {}, {}, {}",
        f1.display(),
        f2.display(),
        f3.display()
    );
    println!("wrote {}", out_path.display());
    if !byte_identical {
        return Err("确定性失败：同种子两次 StateHash 序列字节不一致".into());
    }
    if !differs_c {
        return Err("不同种子产生了相同 StateHash 序列".into());
    }
    Ok(())
}

fn cmd_bench(cli: &Cli) -> Result<(), String> {
    let cfg = bench::BenchCfg {
        seed: cli.seed,
        entities: cli.entities.max(8).min(4096), // run/bench 默认 entities 同为 320；bench 单独默认 512 由 all 传入
        warmup: cli.warmup,
        measure: cli.measure,
        trials: cli.trials,
        sizes: cli.sizes.clone(),
    };
    bench::run_bench(&cfg, &cli.results_dir).map_err(|e| format!("bench 失败: {e}"))
}

fn cmd_all(cli: &Cli) -> Result<(), String> {
    fs::create_dir_all(&cli.results_dir)
        .map_err(|e| format!("创建 {} 失败: {e}", cli.results_dir.display()))?;
    println!("########## 1/3 run (default 256x160 / 320 entities / 1000 ticks) ##########");
    cmd_run(cli)?;
    println!(
        "\n########## 2/3 determinism (1000 ticks x2 same seed + 1 different seed) ##########"
    );
    cmd_determinism(cli)?;
    println!(
        "\n########## 3/3 bench (512² & 1024² / 512 entities / 3 trials x 1000 ticks) ##########"
    );
    let bench_cli = Cli {
        entities: 512,
        ..cli.clone()
    };
    cmd_bench(&bench_cli)?;
    println!("\nALL DONE");
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (cmd, cli) = match parse_cli(&args) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("参数错误: {e}");
            print_help();
            std::process::exit(2);
        }
    };
    let res = match cmd.as_str() {
        "run" => cmd_run(&cli),
        "determinism" => cmd_determinism(&cli),
        "bench" => cmd_bench(&cli),
        "all" => cmd_all(&cli),
        "help" | "-h" | "--help" => {
            print_help();
            Ok(())
        }
        other => {
            eprintln!("未知子命令: {other}");
            print_help();
            std::process::exit(2);
        }
    };
    if let Err(e) = res {
        eprintln!("错误: {e}");
        std::process::exit(1);
    }
}
