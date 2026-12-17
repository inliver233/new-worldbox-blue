//! 基准：512² / 1024²、512 实体；3 次试验，每次 150 tick 预热 + 850 tick 实测（覆盖 1000 tick 整周期）。
//! 统计每 tick 中位数/P95/P99、每阶段平均/P95、哈希 tick 单独列出，并与 PERF_BUDGET/C-04 对照。

use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::Path;
use std::time::Instant;

use crate::content::SPECIES;
use crate::rng::WorldSeed;
use crate::schedule::{BudgetStat, STAGE_COUNT, Stage};
use crate::sim::Sim;
use crate::world::World;
use crate::{metrics, metrics::Collected};

#[derive(Clone, Debug)]
pub struct BenchCfg {
    pub seed: u64,
    pub entities: usize,
    pub warmup: u64,
    pub measure: u64,
    pub trials: usize,
    pub sizes: Vec<usize>,
}

impl Default for BenchCfg {
    fn default() -> Self {
        Self {
            seed: 135,
            entities: 512,
            warmup: 150,
            measure: 850,
            trials: 3,
            sizes: vec![512, 1024],
        }
    }
}

struct TrialResult {
    trial: usize,
    init_ms: f64,
    med_ms: f64,
    p95_ms: f64,
    p99_ms: f64,
    min_ms: f64,
    max_ms: f64,
    mean_ms: f64,
    non_hash_p95_ms: f64,
    hash_ticks: u32,
    hash_avg_ms: f64,
    hash_max_ms: f64,
    stage_avg_ms: [f64; STAGE_COUNT],
    stage_p95_ms: [f64; STAGE_COUNT],
    active_avg: f64,
    active_max: u32,
    burns_max: u32,
    pending_max: u32,
    alive_final: u32,
    births_total: u64,
    deaths_total: u64,
    pop: [u32; 3],
    jobs_posted: u64,
    jobs_completed: u64,
    path_enqueued: u64,
    path_expansions: u64,
    mem: metrics::MemoryEstimate,
    budgets: [BudgetStat; STAGE_COUNT],
    hash_entries: usize,
}

fn median_f64(v: &[f64]) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    let mut x = v.to_vec();
    x.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = x.len();
    if n % 2 == 1 {
        x[n / 2]
    } else {
        (x[n / 2 - 1] + x[n / 2]) / 2.0
    }
}

fn write_trial_json(out: &mut String, t: &TrialResult, indent: &str) {
    let _ = writeln!(out, "{indent}{{");
    let _ = writeln!(
        out,
        "{indent}  \"trial\": {}, \"init_ms\": {:.3},",
        t.trial, t.init_ms
    );
    let _ = writeln!(
        out,
        "{indent}  \"tick_ms\": {{\"median\": {:.4}, \"p95\": {:.4}, \"p99\": {:.4}, \"min\": {:.4}, \"max\": {:.4}, \"mean\": {:.4}, \"non_hash_p95\": {:.4}, \"hash_ticks\": {}, \"hash_tick_avg\": {:.4}, \"hash_tick_max\": {:.4}}},",
        t.med_ms,
        t.p95_ms,
        t.p99_ms,
        t.min_ms,
        t.max_ms,
        t.mean_ms,
        t.non_hash_p95_ms,
        t.hash_ticks,
        t.hash_avg_ms,
        t.hash_max_ms
    );
    let _ = write!(out, "{indent}  \"stage_avg_ms\": {{");
    for (i, st) in Stage::ALL.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(out, "\"{}\": {:.4}", st.key(), t.stage_avg_ms[i]);
    }
    out.push_str("},\n");
    let _ = write!(out, "{indent}  \"stage_p95_ms\": {{");
    for (i, st) in Stage::ALL.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(out, "\"{}\": {:.4}", st.key(), t.stage_p95_ms[i]);
    }
    out.push_str("},\n");
    let _ = writeln!(
        out,
        "{indent}  \"activity\": {{\"active_chunks_avg\": {:.2}, \"active_chunks_max\": {}, \"burns_max\": {}, \"path_pending_max\": {}, \"alive_final\": {}, \"hash_entries\": {}}},",
        t.active_avg, t.active_max, t.burns_max, t.pending_max, t.alive_final, t.hash_entries
    );
    let _ = writeln!(
        out,
        "{indent}  \"final\": {{\"pop_deer\": {}, \"pop_wolf\": {}, \"pop_human\": {}, \"births_total\": {}, \"deaths_total\": {}, \"jobs_posted\": {}, \"jobs_completed\": {}, \"path_enqueued\": {}, \"path_expansions\": {}}},",
        t.pop[0],
        t.pop[1],
        t.pop[2],
        t.births_total,
        t.deaths_total,
        t.jobs_posted,
        t.jobs_completed,
        t.path_enqueued,
        t.path_expansions
    );
    let _ = write!(out, "{indent}  \"budgets\": {{");
    for (i, st) in Stage::ALL.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let b = t.budgets[i];
        let avg = if b.ticks > 0 {
            b.sum_used as f64 / b.ticks as f64
        } else {
            0.0
        };
        let _ = write!(
            out,
            "\"{}\": {{\"limit\": {}, \"avg_used\": {:.1}, \"max_used\": {}, \"exhausted_ticks\": {}}}",
            st.key(),
            b.limit,
            avg,
            b.max_used,
            b.exhausted_ticks
        );
    }
    out.push_str("},\n");
    let _ = write!(out, "{indent}  \"memory_estimate\": ");
    metrics::push_memory_json(out, &t.mem);
    out.push('\n');
    let _ = writeln!(out, "{indent}}}");
}

fn bench_one_size(cfg: &BenchCfg, size: usize, host: &str, rustc: &str) -> (String, String) {
    let t0 = Instant::now();
    let (world, gs) = World::generate(WorldSeed(cfg.seed), size, size);
    let gen_ns = t0.elapsed().as_nanos() as u64;
    let gen_chunks = world.chunks.len();
    let gen_world_bytes = world.hot_bytes();
    drop(world);
    let gen_ms = gen_ns as f64 / 1e6;
    let land_fraction = gs.land_cells as f64 / (size as f64 * size as f64);

    let mut trial_results: Vec<TrialResult> = Vec::new();
    for trial in 0..cfg.trials {
        let ti = Instant::now();
        let mut sim = Sim::new(cfg.seed, size, size, cfg.entities, true);
        let init_ms = ti.elapsed().as_nanos() as f64 / 1e6;
        // 预热（不计入样本；清空预热期间的哈希日志，不影响状态）
        for k in 0..cfg.warmup {
            let _ = sim.step(1 + k);
        }
        sim.hash_log.clear();
        let start_tick = cfg.warmup + 1;
        let col: Collected = metrics::collect_ticks(&mut sim, start_tick, cfg.measure);
        let (med, p95, p99, mn, mx, mean, hash_ticks, hash_avg, hash_max, nh_p95) =
            metrics::tick_stats(&col);
        let mut stage_avg_ms = [0.0f64; STAGE_COUNT];
        let mut stage_p95_ms = [0.0f64; STAGE_COUNT];
        for i in 0..STAGE_COUNT {
            stage_avg_ms[i] = metrics::stage_avg_ms(&col, i);
            stage_p95_ms[i] = metrics::stage_p95_ms(&col, i);
        }
        let pop = sim.ents.alive_by_species();
        let mem = metrics::memory_estimate(&sim);
        let mut budgets = [BudgetStat::default(); STAGE_COUNT];
        budgets.copy_from_slice(&sim.budget_stats);
        let tr = TrialResult {
            trial: trial + 1,
            init_ms,
            med_ms: med,
            p95_ms: p95,
            p99_ms: p99,
            min_ms: mn as f64 / 1e6,
            max_ms: mx as f64 / 1e6,
            mean_ms: mean,
            non_hash_p95_ms: nh_p95 as f64 / 1e6,
            hash_ticks,
            hash_avg_ms: hash_avg,
            hash_max_ms: hash_max,
            stage_avg_ms,
            stage_p95_ms,
            active_avg: metrics::vec_avg_u32(&col.active_chunks),
            active_max: metrics::vec_max_u32(&col.active_chunks),
            burns_max: metrics::vec_max_u32(&col.burns),
            pending_max: metrics::vec_max_u32(&col.pending),
            alive_final: pop.iter().sum(),
            births_total: sim.stats.births_total,
            deaths_total: sim.stats.deaths_total,
            pop,
            jobs_posted: metrics::sum_counter(&col, |c| c.jobs_posted),
            jobs_completed: sim.stats.jobs_completed,
            path_enqueued: metrics::sum_counter(&col, |c| c.path_enqueued),
            path_expansions: metrics::sum_counter(&col, |c| c.path_expansions),
            mem,
            budgets,
            hash_entries: sim.hash_log.len(),
        };
        println!(
            "  trial {}/{}: median {:.3} ms, p95 {:.3} ms, p99 {:.3} ms, non-hash p95 {:.3} ms, hash avg {:.3} ms, alive {}, births {}, deaths {}",
            trial + 1,
            cfg.trials,
            tr.med_ms,
            tr.p95_ms,
            tr.p99_ms,
            tr.non_hash_p95_ms,
            tr.hash_avg_ms,
            tr.alive_final,
            tr.births_total,
            tr.deaths_total
        );
        trial_results.push(tr);
    }

    // 跨试验汇总
    let medians: Vec<f64> = trial_results.iter().map(|t| t.med_ms).collect();
    let p95s: Vec<f64> = trial_results.iter().map(|t| t.p95_ms).collect();
    let p99s: Vec<f64> = trial_results.iter().map(|t| t.p99_ms).collect();
    let nhs: Vec<f64> = trial_results.iter().map(|t| t.non_hash_p95_ms).collect();
    let havg: Vec<f64> = trial_results.iter().map(|t| t.hash_avg_ms).collect();
    let sum_med_ms = median_f64(&medians);
    let sum_p95_ms = median_f64(&p95s);
    let sum_p99_ms = median_f64(&p99s);
    let sum_nh_p95_ms = median_f64(&nhs);
    let sum_hash_avg_ms = median_f64(&havg);
    let hash_max_ms = trial_results
        .iter()
        .map(|t| t.hash_max_ms)
        .fold(0.0, f64::max);
    let mut sum_stage_avg = [0.0f64; STAGE_COUNT];
    let mut sum_stage_p95 = [0.0f64; STAGE_COUNT];
    for i in 0..STAGE_COUNT {
        let av: Vec<f64> = trial_results.iter().map(|t| t.stage_avg_ms[i]).collect();
        let pv: Vec<f64> = trial_results.iter().map(|t| t.stage_p95_ms[i]).collect();
        sum_stage_avg[i] = median_f64(&av);
        sum_stage_p95[i] = median_f64(&pv);
    }
    let active_avg = median_f64(
        &trial_results
            .iter()
            .map(|t| t.active_avg)
            .collect::<Vec<_>>(),
    );
    let active_max = trial_results
        .iter()
        .map(|t| t.active_max)
        .max()
        .unwrap_or(0);
    let pending_max = trial_results
        .iter()
        .map(|t| t.pending_max)
        .max()
        .unwrap_or(0);
    let burn_max = trial_results.iter().map(|t| t.burns_max).max().unwrap_or(0);
    let first = &trial_results[0];
    // 512² 档：单步 P95≤2ms、P99≤4ms；1024² 默认档：P95≤4ms、P99≤8ms（C-04/TIER、GATE-09）
    let (gate_p95, gate_p99) = if size <= 512 {
        (2.0, 4.0)
    } else if size <= 1024 {
        (4.0, 8.0)
    } else {
        (8.0, 16.0)
    };
    let p95_ok = sum_p95_ms <= gate_p95;
    // P99 与周期哈希：若样本中哈希 tick 落在最高 1% 内，则 P99 由哈希 tick 决定（诚实报告）
    let p99_ok = sum_p99_ms <= gate_p99;

    // 组装尺寸 JSON
    let mut out = String::new();
    out.push_str("{\n");
    let _ = writeln!(
        out,
        "  \"size\": {}, \"width\": {}, \"height\": {}, \"entities_target\": {}, \"seed\": {}, \"warmup_ticks\": {}, \"measured_ticks\": {}, \"trials\": {},",
        size, size, size, cfg.entities, cfg.seed, cfg.warmup, cfg.measure, cfg.trials
    );
    let _ = writeln!(
        out,
        "  \"host\": \"{}\", \"rustc\": \"{}\", \"profile\": \"{}\",",
        host,
        rustc,
        metrics::profile_name()
    );
    let _ = writeln!(
        out,
        "  \"generation\": {{\"worldgen_only_ms\": {:.3}, \"chunks\": {}, \"hot_bytes\": {}, \"land_cells\": {}, \"water_cells\": {}, \"fresh_cells\": {}, \"water_chunks\": {}, \"land_fraction\": {:.4}}},",
        gen_ms,
        gen_chunks,
        gen_world_bytes,
        gs.land_cells,
        gs.water_cells,
        gs.fresh_cells,
        gs.water_chunks,
        land_fraction
    );
    let _ = writeln!(out, "  \"summary\": {{");
    let _ = writeln!(
        out,
        "    \"tick_ms\": {{\"median_ms_median_of_trials\": {:.4}, \"p95_ms_median_of_trials\": {:.4}, \"p99_ms_median_of_trials\": {:.4}, \"non_hash_p95_ms\": {:.4}, \"hash_tick_avg_ms\": {:.4}, \"hash_tick_max_ms\": {:.4}, \"hash_ticks_per_trial\": {}}},",
        sum_med_ms,
        sum_p95_ms,
        sum_p99_ms,
        sum_nh_p95_ms,
        sum_hash_avg_ms,
        hash_max_ms,
        first.hash_ticks
    );
    let _ = write!(out, "    \"stage_avg_ms\": {{");
    for (i, st) in Stage::ALL.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(out, "\"{}\": {:.4}", st.key(), sum_stage_avg[i]);
    }
    out.push_str("},\n");
    let _ = write!(out, "    \"stage_p95_ms\": {{");
    for (i, st) in Stage::ALL.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(out, "\"{}\": {:.4}", st.key(), sum_stage_p95[i]);
    }
    out.push_str("},\n");
    let _ = write!(out, "    \"stage_contract_budget_ms_1024\": {{");
    for (i, st) in Stage::ALL.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(out, "\"{}\": {:.2}", st.key(), st.contract_budget_ms());
    }
    out.push_str("},\n");
    let _ = write!(out, "    \"stage_avg_over_contract_budget\": {{");
    for (i, st) in Stage::ALL.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(
            out,
            "\"{}\": {:.4}",
            st.key(),
            sum_stage_avg[i] / st.contract_budget_ms()
        );
    }
    out.push_str("},\n");
    let _ = writeln!(
        out,
        "    \"step_gate\": {{\"p95_gate_ms\": {:.1}, \"p99_gate_ms\": {:.1}, \"p95_pass\": {}, \"p99_pass\": {}, \"p95_margin_ms\": {:.4}, \"p99_margin_ms\": {:.4}, \"note\": \"p99 可能由每 50 tick 的全图 FNV-1a StateHash 决定；见 README 契约问题\"}},",
        gate_p95,
        gate_p99,
        p95_ok,
        p99_ok,
        gate_p95 - sum_p95_ms,
        gate_p99 - sum_p99_ms
    );
    let _ = writeln!(
        out,
        "    \"activity\": {{\"active_chunks_avg\": {:.2}, \"active_chunks_max\": {}, \"burns_max\": {}, \"path_pending_max\": {}, \"alive_final\": {}, \"pop_deer\": {}, \"pop_wolf\": {}, \"pop_human\": {}, \"births_total\": {}, \"deaths_total\": {}, \"jobs_posted\": {}, \"jobs_completed\": {}, \"path_enqueued\": {}, \"path_expansions\": {}}},",
        active_avg,
        active_max,
        burn_max,
        pending_max,
        first.alive_final,
        first.pop[0],
        first.pop[1],
        first.pop[2],
        first.births_total,
        first.deaths_total,
        first.jobs_posted,
        first.jobs_completed,
        first.path_enqueued,
        first.path_expansions
    );
    out.push_str("    \"memory_estimate\": ");
    metrics::push_memory_json(&mut out, &first.mem);
    out.push_str(",\n");
    let _ = write!(out, "    \"budgets\": {{");
    for (i, st) in Stage::ALL.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let b = first.budgets[i];
        let avg = if b.ticks > 0 {
            b.sum_used as f64 / b.ticks as f64
        } else {
            0.0
        };
        let _ = write!(
            out,
            "\"{}\": {{\"limit\": {}, \"avg_used\": {:.1}, \"max_used\": {}, \"exhausted_ticks\": {}}}",
            st.key(),
            b.limit,
            avg,
            b.max_used,
            b.exhausted_ticks
        );
    }
    out.push_str("}\n  },\n");
    out.push_str("  \"trial_results\": [\n");
    for (i, t) in trial_results.iter().enumerate() {
        if i > 0 {
            out.push_str(",\n");
        }
        write_trial_json(&mut out, t, "    ");
    }
    out.push_str("\n  ]\n}\n");

    // stdout 摘要
    let _ = SPECIES; // 保持导入一致性
    println!(
        "[{}x{} / {} entities] worldgen {:.1} ms | step median {:.3} ms, P95 {:.3} ms (gate {} ms: {}), P99 {:.3} ms (gate {} ms: {}), non-hash P95 {:.3} ms, hash avg {:.3} ms / max {:.3} ms",
        size,
        size,
        cfg.entities,
        gen_ms,
        sum_med_ms,
        sum_p95_ms,
        gate_p95,
        if p95_ok { "PASS" } else { "FAIL" },
        sum_p99_ms,
        gate_p99,
        if p99_ok { "PASS" } else { "FAIL" },
        sum_nh_p95_ms,
        sum_hash_avg_ms,
        hash_max_ms
    );
    let mut line = String::from("  stage avg ms:");
    for (i, st) in Stage::ALL.iter().enumerate() {
        let _ = write!(line, " {}={:.3}", st.key(), sum_stage_avg[i]);
    }
    println!("{line}");
    let mut memline = format!(
        "  memory est: {:.2} MiB (hot {:.2} + astar {:.2} + entities {:.2} + occ {:.2} + spatial {:.2} + warm {:.2} + jobs {:.2})",
        first.mem.total_bytes as f64 / 1048576.0,
        first.mem.hot_bytes as f64 / 1048576.0,
        first.mem.astar_scratch_bytes as f64 / 1048576.0,
        first.mem.entities_bytes as f64 / 1048576.0,
        first.mem.occ_bytes as f64 / 1048576.0,
        first.mem.spatial_csr_bytes as f64 / 1048576.0,
        first.mem.warm_eco_bytes as f64 / 1048576.0,
        first.mem.jobs_bytes as f64 / 1048576.0,
    );
    memline.push_str(&format!(
        "; active chunks avg {:.1}/max {}; alive {}; births {}; deaths {}",
        active_avg, active_max, first.alive_final, first.births_total, first.deaths_total
    ));
    println!("{memline}");
    (out, line)
}

pub fn run_bench(cfg: &BenchCfg, out_dir: &Path) -> io::Result<()> {
    fs::create_dir_all(out_dir)?;
    let host = metrics::host_info();
    let rustc = metrics::rustc_version();
    println!(
        "=== mini-sim-demo bench: sizes={:?}, entities={}, warmup={}, measure={}, trials={}, seed={} ===",
        cfg.sizes, cfg.entities, cfg.warmup, cfg.measure, cfg.trials, cfg.seed
    );
    println!(
        "host: {host} | rustc: {rustc} | profile: {}",
        metrics::profile_name()
    );
    let mut size_jsons: Vec<String> = Vec::new();
    for &size in &cfg.sizes {
        let (json, _line) = bench_one_size(cfg, size, &host, &rustc);
        let path = out_dir.join(format!("bench_{}x{}.json", size, size));
        fs::write(&path, json.as_bytes())?;
        println!("wrote {}", path.display());
        size_jsons.push(json);
    }
    let mut combined = String::new();
    combined.push_str("{\n  \"meta\": {");
    let _ = write!(
        combined,
        "\"prototype\": \"mini-sim-demo\", \"version\": \"{}\", \"seed\": {}, \"entities_target\": {}, \"warmup_ticks\": {}, \"measured_ticks\": {}, \"trials\": {}, \"sizes\": {:?}, \"host\": \"{}\", \"rustc\": \"{}\", \"profile\": \"{}\", \"note\": \"times measured with std::time::Instant on a shared developer machine; not entered into simulation state/hash\"",
        metrics::PROTOTYPE_VERSION,
        cfg.seed,
        cfg.entities,
        cfg.warmup,
        cfg.measure,
        cfg.trials,
        cfg.sizes,
        host,
        rustc,
        metrics::profile_name()
    );
    combined.push_str("},\n  \"results\": [\n");
    for (i, j) in size_jsons.iter().enumerate() {
        if i > 0 {
            combined.push_str(",\n");
        }
        combined.push_str(j);
    }
    combined.push_str("\n  ]\n}\n");
    let path = out_dir.join("bench.json");
    fs::write(&path, combined.as_bytes())?;
    println!("wrote {}", path.display());
    Ok(())
}
