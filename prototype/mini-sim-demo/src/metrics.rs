//! 结果采集、统计（median/P95/P99）、内存估算与 JSON 输出（纯 std，手写 JSON）。

use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::time::Instant;

use crate::content::{BIOMES, SPECIES_COUNT};
use crate::schedule::{STAGE_COUNT, Stage};
use crate::sim::{HashEntry, Sim, TickCounters};
use crate::world::World;

pub const PROTOTYPE_VERSION: &str = "0.1.0";

pub fn host_info() -> String {
    let out = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $c = Get-CimInstance Win32_Processor | Select-Object -First 1; $cs = Get-CimInstance Win32_ComputerSystem; $os = Get-CimInstance Win32_OperatingSystem; \"CPU=\" + $c.Name.Trim() + \" | cores=\" + $c.NumberOfCores + \" | logical=\" + $c.NumberOfLogicalProcessors + \" | RAM_GiB=\" + [math]::Round($cs.TotalPhysicalMemory/1GB,1) + \" | OS=\" + $os.Caption + \" \" + $os.Version",
        ])
        .output();
    match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        _ => {
            let cpu = std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "unknown".into());
            let n = std::thread::available_parallelism()
                .map(|x| x.get())
                .unwrap_or(0);
            format!("CPU={cpu} | logical={n} | OS={}", std::env::consts::OS)
        }
    }
}

pub fn rustc_version() -> String {
    std::process::Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".into())
}

pub fn profile_name() -> &'static str {
    if cfg!(debug_assertions) {
        "debug"
    } else {
        "release(opt-level=3, lto=thin, codegen-units=1)"
    }
}

#[derive(Clone, Debug, Default)]
pub struct Collected {
    pub stage_samples: Vec<[u64; STAGE_COUNT]>,
    pub tick_samples: Vec<u64>,
    pub hash_flags: Vec<bool>,
    pub active_chunks: Vec<u32>,
    pub burns: Vec<u32>,
    pub pending: Vec<u32>,
    pub alive: Vec<u32>,
    pub counters: Vec<TickCounters>,
}

/// 推进模拟若干 tick 并采集每 tick 耗时/计数（计时仅用于指标，不进入模拟状态/哈希）。
pub fn collect_ticks(sim: &mut Sim, start_tick: u64, count: u64) -> Collected {
    let mut col = Collected::default();
    col.stage_samples.reserve(count as usize);
    col.tick_samples.reserve(count as usize);
    col.hash_flags.reserve(count as usize);
    col.active_chunks.reserve(count as usize);
    col.burns.reserve(count as usize);
    col.pending.reserve(count as usize);
    col.alive.reserve(count as usize);
    col.counters.reserve(count as usize);
    for k in 0..count {
        let tick = start_tick + k;
        let rep = sim.step(tick);
        col.stage_samples.push(rep.stage_ns);
        col.tick_samples.push(rep.total_ns);
        col.hash_flags.push(rep.counters.hash_computed > 0);
        col.active_chunks.push(rep.counters.active_chunks);
        col.burns.push(rep.counters.burns_active);
        col.pending.push(rep.counters.path_pending_end);
        col.alive.push(rep.counters.stats_alive);
        col.counters.push(rep.counters);
    }
    col
}

pub fn percentile_nearest_rank(sorted: &[u64], p: u32) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let n = sorted.len() as u64;
    let rank = ((p as u64) * n + 99) / 100; // ceil(p/100 * n)
    let idx = rank.saturating_sub(1).min(n - 1) as usize;
    sorted[idx]
}

pub fn median(ns: &[u64]) -> f64 {
    if ns.is_empty() {
        return 0.0;
    }
    let mut v = ns.to_vec();
    v.sort_unstable();
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2] as f64
    } else {
        (v[n / 2 - 1] as f64 + v[n / 2] as f64) / 2.0
    }
}

pub fn pct(ns: &[u64], p: u32) -> u64 {
    let mut v = ns.to_vec();
    v.sort_unstable();
    percentile_nearest_rank(&v, p)
}

pub fn min_max_mean(ns: &[u64]) -> (u64, u64, f64) {
    if ns.is_empty() {
        return (0, 0, 0.0);
    }
    let mut mn = u64::MAX;
    let mut mx = 0u64;
    let mut sum = 0u128;
    for &x in ns {
        mn = mn.min(x);
        mx = mx.max(x);
        sum += x as u128;
    }
    (mn, mx, sum as f64 / ns.len() as f64)
}

pub fn stage_avg_ms(col: &Collected, stage: usize) -> f64 {
    if col.stage_samples.is_empty() {
        return 0.0;
    }
    let sum: u128 = col.stage_samples.iter().map(|s| s[stage] as u128).sum();
    sum as f64 / col.stage_samples.len() as f64 / 1e6
}

pub fn stage_p95_ms(col: &Collected, stage: usize) -> f64 {
    let mut v: Vec<u64> = col.stage_samples.iter().map(|s| s[stage]).collect();
    v.sort_unstable();
    percentile_nearest_rank(&v, 95) as f64 / 1e6
}

pub fn fmt_ms(ns: f64) -> String {
    format!("{:.4}", ns / 1e6)
}

pub fn hash_hex(h: u64) -> String {
    format!("0x{h:016x}")
}

/// 确定性哈希序列的规范字节串（每行 `tick hash`，LF 换行，ASCII；用于逐字节比较）。
pub fn serialize_hashseq(log: &[HashEntry]) -> String {
    let mut s = String::new();
    for e in log {
        let _ = writeln!(s, "{} {}", e.tick, hash_hex(e.hash));
    }
    s
}

// ---------------------------------------------------------------------------
// 内存估算（C-04/MEM-* 口径近似）
// ---------------------------------------------------------------------------

pub struct MemoryEstimate {
    pub hot_bytes: usize,
    pub chunk_meta_bytes: usize,
    pub warm_eco_bytes: usize,
    pub burns_bytes: usize,
    pub entities_bytes: usize,
    pub spatial_csr_bytes: usize,
    pub astar_scratch_bytes: usize,
    pub occ_bytes: usize,
    pub queue_bytes: usize,
    pub jobs_bytes: usize,
    pub settlements_bytes: usize,
    pub active_meta_bytes: usize,
    pub hash_log_bytes: usize,
    pub total_bytes: usize,
}

pub fn memory_estimate(sim: &Sim) -> MemoryEstimate {
    let hot_bytes = sim.world.hot_bytes();
    let chunk_meta_bytes = sim.world.chunks.len() * 156; // C-04 热层块元数据口径 156 B/块
    let warm_eco_bytes = sim.world.warm_bytes();
    let burns_bytes = sim.world.burns.len() * 64; // BTreeMap 节点 + 条目粗估
    let entities_bytes = sim.ents.memory_bytes();
    let spatial_csr_bytes = sim.spatial.memory_bytes();
    let astar_scratch_bytes = sim.astar.memory_bytes();
    let occ_bytes = sim.occ.capacity() * std::mem::size_of::<i32>();
    let queue_bytes = sim.queue.memory_bytes();
    let jobs_bytes = sim.jobs.capacity() * std::mem::size_of::<crate::sim::Job>();
    let settlements_bytes =
        sim.settlements.capacity() * std::mem::size_of::<crate::sim::Settlement>();
    let active_meta_bytes = sim.world.active.capacity() * std::mem::size_of::<bool>()
        + sim.world.wake_until.capacity() * std::mem::size_of::<u64>()
        + sim.world.active_list.capacity() * std::mem::size_of::<u32>()
        + sim.world.water_chunks.capacity() * std::mem::size_of::<u32>()
        + sim.scripted.capacity() * std::mem::size_of::<crate::sim::ScriptedCommand>();
    let hash_log_bytes = sim.hash_log.capacity() * std::mem::size_of::<HashEntry>();
    let total_bytes = hot_bytes
        + chunk_meta_bytes
        + warm_eco_bytes
        + burns_bytes
        + entities_bytes
        + spatial_csr_bytes
        + astar_scratch_bytes
        + occ_bytes
        + queue_bytes
        + jobs_bytes
        + settlements_bytes
        + active_meta_bytes
        + hash_log_bytes;
    MemoryEstimate {
        hot_bytes,
        chunk_meta_bytes,
        warm_eco_bytes,
        burns_bytes,
        entities_bytes,
        spatial_csr_bytes,
        astar_scratch_bytes,
        occ_bytes,
        queue_bytes,
        jobs_bytes,
        settlements_bytes,
        active_meta_bytes,
        hash_log_bytes,
        total_bytes,
    }
}

pub fn push_memory_json(out: &mut String, m: &MemoryEstimate) {
    let _ = write!(
        out,
        "{{\n    \"hot_layer_bytes\": {}, \"chunk_meta_bytes\": {}, \"warm_eco_bytes\": {}, \"burns_bytes\": {}, \"entities_bytes\": {}, \"spatial_csr_bytes\": {}, \"astar_scratch_bytes\": {}, \"occ_bytes\": {}, \"path_queue_bytes\": {}, \"jobs_bytes\": {}, \"settlements_bytes\": {}, \"active_meta_bytes\": {}, \"hash_log_bytes\": {},\n    \"total_bytes\": {}, \"total_mib\": {:.3}\n  }}",
        m.hot_bytes,
        m.chunk_meta_bytes,
        m.warm_eco_bytes,
        m.burns_bytes,
        m.entities_bytes,
        m.spatial_csr_bytes,
        m.astar_scratch_bytes,
        m.occ_bytes,
        m.queue_bytes,
        m.jobs_bytes,
        m.settlements_bytes,
        m.active_meta_bytes,
        m.hash_log_bytes,
        m.total_bytes,
        m.total_bytes as f64 / (1024.0 * 1024.0)
    );
}

// ---------------------------------------------------------------------------
// 运行统计辅助
// ---------------------------------------------------------------------------

pub fn tick_stats(col: &Collected) -> (f64, f64, f64, u64, u64, f64, u32, f64, f64, u64) {
    // 返回 (median_ms, p95_ms, p99_ms, min_ms, max_ms, mean_ms, hash_ticks, hash_avg_ms, hash_max_ms, non_hash_p95_ms)
    let ticks = &col.tick_samples;
    let (mn, mx, mean) = min_max_mean(ticks);
    let med = median(ticks) / 1e6;
    let p95 = pct(ticks, 95) as f64 / 1e6;
    let p99 = pct(ticks, 99) as f64 / 1e6;
    let hash_ticks: Vec<u64> = ticks
        .iter()
        .zip(col.hash_flags.iter())
        .filter(|(_, h)| **h)
        .map(|(&t, _)| t)
        .collect();
    let non_hash: Vec<u64> = ticks
        .iter()
        .zip(col.hash_flags.iter())
        .filter(|(_, h)| !**h)
        .map(|(&t, _)| t)
        .collect();
    let hash_avg = if hash_ticks.is_empty() {
        0.0
    } else {
        min_max_mean(&hash_ticks).2 / 1e6
    };
    let hash_max = if hash_ticks.is_empty() {
        0.0
    } else {
        min_max_mean(&hash_ticks).1 as f64 / 1e6
    };
    let nh_p95 = if non_hash.is_empty() {
        0
    } else {
        pct(&non_hash, 95)
    };
    (
        med,
        p95,
        p99,
        mn,
        mx,
        mean / 1e6,
        hash_ticks.len() as u32,
        hash_avg,
        hash_max,
        nh_p95,
    )
}

pub fn sum_counter<F: Fn(&TickCounters) -> u32>(col: &Collected, f: F) -> u64 {
    col.counters.iter().map(|c| f(c) as u64).sum()
}

pub fn vec_avg_u32(v: &[u32]) -> f64 {
    if v.is_empty() {
        0.0
    } else {
        v.iter().map(|&x| x as u64).sum::<u64>() as f64 / v.len() as f64
    }
}

pub fn vec_max_u32(v: &[u32]) -> u32 {
    v.iter().copied().max().unwrap_or(0)
}

// ---------------------------------------------------------------------------
// 默认 1000 tick 场景：运行 + JSON
// ---------------------------------------------------------------------------

pub struct RunResult {
    pub sim: Sim,
    pub col: Collected,
    pub init_ms: f64,
    pub hashseq_bytes: usize,
}

pub fn run_scenario(
    seed: u64,
    width: usize,
    height: usize,
    entities: usize,
    ticks: u64,
    enable_script: bool,
) -> RunResult {
    let t0 = Instant::now();
    let mut sim = Sim::new(seed, width, height, entities, enable_script);
    let init_ms = t0.elapsed().as_nanos() as f64 / 1e6;
    let col = collect_ticks(&mut sim, 1, ticks);
    let hashseq_bytes = serialize_hashseq(&sim.hash_log).len();
    RunResult {
        sim,
        col,
        init_ms,
        hashseq_bytes,
    }
}

pub fn write_hashseq_file(path: &Path, log: &[HashEntry]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(path, serialize_hashseq(log).as_bytes())
}

pub fn run_json(res: &RunResult) -> String {
    let sim = &res.sim;
    let col = &res.col;
    let (med, p95, p99, mn, mx, mean, hash_ticks, hash_avg, hash_max, non_hash_p95) =
        tick_stats(col);
    let pop = sim.ents.alive_by_species();
    let mem = memory_estimate(sim);
    let mut out = String::new();
    out.push_str("{\n");
    let _ = writeln!(out, "  \"meta\": {{");
    let _ = writeln!(
        out,
        "    \"prototype\": \"mini-sim-demo\", \"version\": \"{}\",",
        PROTOTYPE_VERSION
    );
    let _ = writeln!(
        out,
        "    \"seed\": {}, \"width\": {}, \"height\": {}, \"target_entities\": {}, \"ticks\": {},",
        sim.seed,
        sim.width,
        sim.height,
        sim.target_entities,
        col.tick_samples.len()
    );
    let _ = writeln!(
        out,
        "    \"profile\": \"{}\", \"rustc\": \"{}\",",
        profile_name(),
        escape(&rustc_version())
    );
    let _ = writeln!(out, "    \"host\": \"{}\",", escape(&host_info()));
    let _ = writeln!(
        out,
        "    \"note\": \"timing excluded from state hash; StateHash uses FNV-1a (demo-only, non-cryptographic)\""
    );
    let _ = writeln!(out, "  }},");

    // scenario
    let _ = writeln!(out, "  \"scenario\": {{");
    let _ = write!(out, "    \"scripted_commands\": [");
    for (i, c) in sim.scripted.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        match c.kind {
            crate::sim::CmdKind::Ignite { x, y } => {
                let _ = write!(
                    out,
                    "{{\"tick\": {}, \"seq\": {}, \"kind\": \"ignite\", \"x\": {}, \"y\": {}}}",
                    c.tick, c.seq, x, y
                );
            }
        }
    }
    out.push_str("],\n");
    let _ = write!(out, "    \"deer_clusters\": [");
    for (i, (x, y)) in sim.clusters.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(out, "[{}, {}]", x, y);
    }
    out.push_str("]\n  },\n");

    // generation
    let gs = &sim.gen_stats;
    let _ = writeln!(out, "  \"generation\": {{");
    let _ = writeln!(
        out,
        "    \"init_worldgen_setup_initial_hash_ms\": {:.3}, \"chunks\": {}, \"chunk_size\": 64,",
        res.init_ms, gs.chunks
    );
    let _ = writeln!(
        out,
        "    \"land_cells\": {}, \"water_cells\": {}, \"fresh_cells\": {}, \"water_chunks\": {},",
        gs.land_cells, gs.water_cells, gs.fresh_cells, gs.water_chunks
    );
    let _ = write!(out, "    \"biome_cells\": {{");
    for (i, b) in BIOMES.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(out, "\"{}\": {}", b.name, gs.biome_counts[i]);
    }
    out.push_str("}\n  },\n");

    // timing
    let _ = writeln!(out, "  \"timing\": {{");
    let _ = write!(out, "    \"stage_avg_ms\": {{");
    for (i, st) in Stage::ALL.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(out, "\"{}\": {:.4}", st.key(), stage_avg_ms(col, i));
    }
    out.push_str("},\n");
    let _ = write!(out, "    \"stage_p95_ms\": {{");
    for (i, st) in Stage::ALL.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(out, "\"{}\": {:.4}", st.key(), stage_p95_ms(col, i));
    }
    out.push_str("},\n");
    let _ = write!(out, "    \"stage_contract_budget_ms\": {{");
    for (i, st) in Stage::ALL.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(out, "\"{}\": {:.2}", st.key(), st.contract_budget_ms());
    }
    out.push_str("},\n");
    let _ = writeln!(
        out,
        "    \"tick_ms\": {{\"median\": {:.4}, \"p95\": {:.4}, \"p99\": {:.4}, \"min\": {:.4}, \"max\": {:.4}, \"mean\": {:.4}, \"hash_ticks\": {}, \"hash_tick_avg_ms\": {:.4}, \"hash_tick_max_ms\": {:.4}, \"non_hash_p95_ms\": {:.4}}}",
        med,
        p95,
        p99,
        mn as f64 / 1e6,
        mx as f64 / 1e6,
        mean,
        hash_ticks,
        hash_avg,
        hash_max,
        non_hash_p95 as f64 / 1e6
    );
    let _ = writeln!(out, "  }},");

    // population
    let st = &sim.stats;
    let _ = writeln!(out, "  \"population\": {{");
    let _ = writeln!(
        out,
        "    \"final_total\": {}, \"by_species\": {{\"deer\": {}, \"wolf\": {}, \"human\": {}}},",
        pop.iter().sum::<u32>(),
        pop[0],
        pop[1],
        pop[2]
    );
    let _ = writeln!(
        out,
        "    \"births_total\": {}, \"births_by_species\": {{\"deer\": {}, \"wolf\": {}, \"human\": {}}},",
        st.births_total, st.births_by_species[0], st.births_by_species[1], st.births_by_species[2]
    );
    let _ = writeln!(
        out,
        "    \"deaths_total\": {}, \"deaths_starvation\": {{\"deer\": {}, \"wolf\": {}, \"human\": {}}}, \"deaths_predation\": {{\"deer\": {}, \"wolf\": {}, \"human\": {}}},",
        st.deaths_total,
        st.deaths_starvation[0],
        st.deaths_starvation[1],
        st.deaths_starvation[2],
        st.deaths_predation[0],
        st.deaths_predation[1],
        st.deaths_predation[2]
    );
    let _ = writeln!(
        out,
        "    \"births_queued_sum\": {}, \"births_applied_sum\": {}, \"births_failed_sum\": {}",
        sum_counter(col, |c| c.births_queued),
        sum_counter(col, |c| c.births_applied),
        sum_counter(col, |c| c.births_failed)
    );
    let _ = writeln!(out, "  }},");

    // activity
    let _ = writeln!(out, "  \"activity\": {{");
    let _ = writeln!(
        out,
        "    \"active_chunks_avg\": {:.2}, \"active_chunks_max\": {}, \"active_chunks_final\": {},",
        vec_avg_u32(&col.active_chunks),
        vec_max_u32(&col.active_chunks),
        sim.world.active_count()
    );
    let _ = writeln!(
        out,
        "    \"burns_max\": {}, \"burns_final\": {}, \"path_pending_max\": {}, \"path_pending_final\": {},",
        vec_max_u32(&col.burns),
        sim.world.burns.len(),
        vec_max_u32(&col.pending),
        sim.queue.pending.len()
    );
    let _ = writeln!(
        out,
        "    \"path_enqueued\": {}, \"path_found\": {}, \"path_failed\": {}, \"path_budget_failed\": {}, \"path_stale\": {}, \"path_expansions\": {}, \"path_processed\": {}, \"path_dropped_full\": {},",
        sum_counter(col, |c| c.path_enqueued),
        sum_counter(col, |c| c.path_found),
        sum_counter(col, |c| c.path_failed),
        sum_counter(col, |c| c.path_budget_failed),
        sum_counter(col, |c| c.path_stale),
        sum_counter(col, |c| c.path_expansions),
        sum_counter(col, |c| c.path_processed),
        sum_counter(col, |c| c.path_dropped_full)
    );
    let _ = writeln!(
        out,
        "    \"moves\": {}, \"graze_events\": {}, \"attacks\": {}, \"kills_predation\": {}, \"kills_starvation\": {}, \"eat_events\": {}, \"food_eaten\": {},",
        sum_counter(col, |c| c.moves),
        sum_counter(col, |c| c.graze_events),
        sum_counter(col, |c| c.attacks),
        sum_counter(col, |c| c.kills_predation),
        sum_counter(col, |c| c.kills_starvation),
        sum_counter(col, |c| c.eat_events),
        st.food_eaten
    );
    let _ = writeln!(
        out,
        "    \"jobs_posted\": {}, \"jobs_claimed_events\": {}, \"jobs_completed\": {}, \"jobs_work_ticks\": {}, \"jobs_cancelled\": {}, \"jobs_reopened\": {}, \"jobs_timed_out\": {},",
        sum_counter(col, |c| c.jobs_posted),
        sum_counter(col, |c| c.job_claims),
        st.jobs_completed,
        sum_counter(col, |c| c.job_work_ticks),
        sum_counter(col, |c| c.jobs_cancelled),
        sum_counter(col, |c| c.jobs_reopened),
        sum_counter(col, |c| c.jobs_timed_out)
    );
    let _ = writeln!(
        out,
        "    \"fire_processed_cells\": {}, \"fire_new\": {}, \"fire_extinguished\": {}, \"veg_chunks_processed\": {}, \"veg_cells_grown\": {}, \"trees_grown\": {}, \"grazed_decayed\": {}, \"water_chunks_processed\": {}, \"water_cells_moved\": {}, \"world_ca_cell_visits\": {},",
        sum_counter(col, |c| c.ca.fire_processed),
        sum_counter(col, |c| c.ca.fire_new),
        sum_counter(col, |c| c.ca.fire_extinguished),
        sum_counter(col, |c| c.ca.veg_chunks),
        sum_counter(col, |c| c.ca.veg_cells_grown),
        sum_counter(col, |c| c.ca.trees_grown),
        sum_counter(col, |c| c.ca.grazed_decayed),
        sum_counter(col, |c| c.ca.water_chunks),
        sum_counter(col, |c| c.ca.water_cells_moved),
        sum_counter(col, |c| c.ca.cell_visits)
    );
    let _ = writeln!(
        out,
        "    \"season_changes\": {}, \"commands_applied\": {}, \"perception_queries\": {}, \"ai_decisions\": {}, \"eco_due\": {}",
        sum_counter(col, |c| c.season_changes),
        st.commands_applied,
        sum_counter(col, |c| c.perception_queries),
        sum_counter(col, |c| c.ai_decisions),
        sum_counter(col, |c| c.eco_due)
    );
    let _ = writeln!(out, "  }},");

    // settlements
    let _ = writeln!(out, "  \"settlements\": [");
    for (i, s) in sim.settlements.iter().enumerate() {
        if i > 0 {
            out.push_str(",\n");
        }
        let _ = write!(
            out,
            "    {{\"id\": {}, \"x\": {}, \"y\": {}, \"pop\": {}, \"stock_food\": {}, \"stock_wood\": {}, \"wealth\": {}, \"economy_periods\": {}, \"food_gathered\": {}, \"wood_gathered\": {}, \"food_eaten\": {}}}",
            s.id,
            s.x,
            s.y,
            s.pop,
            s.stock_food,
            s.stock_wood,
            s.wealth,
            s.periods,
            s.ledger_food_gathered,
            s.ledger_wood_gathered,
            s.ledger_food_eaten
        );
    }
    out.push_str("\n  ],\n");

    // world
    let scorched = sim
        .world
        .chunks
        .iter()
        .flat_map(|c| c.cells.iter())
        .filter(|c| c.fire() == 2)
        .count();
    let burning = sim
        .world
        .chunks
        .iter()
        .flat_map(|c| c.cells.iter())
        .filter(|c| c.fire() == 1)
        .count();
    let forest_or_veg = sim
        .world
        .chunks
        .iter()
        .flat_map(|c| c.cells.iter())
        .filter(|c| c.water == 0 && c.fire() == 0)
        .count();
    let _ = writeln!(
        out,
        "  \"world\": {{\"eco_chunks_allocated\": {}, \"burning_cells_final\": {}, \"scorched_cells_final\": {}, \"unburned_land_cells_final\": {}, \"season_final\": {}, \"water_cursor\": {}}},",
        sim.world.allocated_eco_chunks(),
        burning,
        scorched,
        forest_or_veg,
        sim.world.season,
        sim.world.water_cursor
    );

    // budgets
    let _ = writeln!(out, "  \"budgets\": {{");
    for (i, stg) in Stage::ALL.iter().enumerate() {
        let b = sim.budget_stats[i];
        if i > 0 {
            out.push_str(",\n");
        }
        let avg = if b.ticks > 0 {
            b.sum_used as f64 / b.ticks as f64
        } else {
            0.0
        };
        let _ = write!(
            out,
            "    \"{}\": {{\"limit\": {}, \"avg_used\": {:.1}, \"max_used\": {}, \"exhausted_ticks\": {}}}",
            stg.key(),
            b.limit,
            avg,
            b.max_used,
            b.exhausted_ticks
        );
    }
    out.push_str("\n  },\n");

    // memory
    out.push_str("  \"memory_estimate\": ");
    push_memory_json(&mut out, &mem);
    out.push_str(",\n");

    // hash sequence
    out.push_str("  \"hash_sequence\": [\n");
    for (i, e) in sim.hash_log.iter().enumerate() {
        if i > 0 {
            out.push_str(",\n");
        }
        let _ = write!(
            out,
            "    {{\"tick\": {}, \"hash\": \"{}\"}}",
            e.tick,
            hash_hex(e.hash)
        );
    }
    out.push_str("\n  ]\n}\n");
    out
}

fn escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' | '\r' | '\t' => o.push(' '),
            c => o.push(c),
        }
    }
    o
}

/// 便于在 README/测试中引用：世界生成统计的美化文本行。
pub fn gen_stats_line(world: &World) -> String {
    let mut s = String::new();
    let _ = write!(
        s,
        "{}x{} chunks={} water_chunks={}",
        world.width,
        world.height,
        world.chunks.len(),
        world.water_chunks.len()
    );
    let _ = SPECIES_COUNT;
    s
}
