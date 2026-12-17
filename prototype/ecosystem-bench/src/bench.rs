//! 基准、稳定性场景、确定性与自测（报告层；允许 f64，仅用于显示/统计）。

use std::time::Instant;

use crate::eco::{EcoConfig, EcoSim};
use crate::metrics::{self, StabilitySummary};
use crate::rng::fnv1a64;

pub fn env_header() -> String {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    let cpu = std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "unknown".to_string());
    let profile = if cfg!(debug_assertions) { "debug" } else { "release" };
    format!(
        "ecosystem-bench — 《新世界盒》生态与演化原型基准（D-07 三层：物种目录+表型变异 / 植被 PFT+NPP 慢层 / 离屏 Auto-Evo-lite 默认关；std-only 零外部依赖）\n\
         os={os} arch={arch} cpu={cpu} profile={profile} pkg_version={}\n\
         口径：每 tick 计时含 Instant 计时器开销（约 30–60 ns）；报告层 µs/ms/周期换算用 f64 仅作显示；模拟内无浮点、无 HashMap、无 unsafe。\n\
         注：本原型实测数字为 [原型实测·开发机]，未迁移到游戏内核前引用须标 [原型未迁移]。",
        env!("CARGO_PKG_VERSION")
    )
}

fn pct(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

pub struct TickStats {
    pub n: usize,
    pub avg_ns: f64,
    pub p50_ns: u64,
    pub p95_ns: u64,
    pub p99_ns: u64,
    pub max_ns: u64,
}

pub fn tick_stats(times: &[u64]) -> TickStats {
    let mut s = times.to_vec();
    s.sort_unstable();
    let sum: u128 = times.iter().map(|&x| x as u128).sum();
    TickStats {
        n: times.len(),
        avg_ns: sum as f64 / times.len().max(1) as f64,
        p50_ns: pct(&s, 0.50),
        p95_ns: pct(&s, 0.95),
        p99_ns: pct(&s, 0.99),
        max_ns: *s.last().unwrap_or(&0),
    }
}

fn fmt_us(ns: f64) -> String {
    if ns >= 1_000_000.0 {
        format!("{:.2} ms", ns / 1e6)
    } else if ns >= 1000.0 {
        format!("{:.1} µs", ns / 1e3)
    } else {
        format!("{:.0} ns", ns)
    }
}

// ---------------------------------------------------------------------------
// SELFTEST
// ---------------------------------------------------------------------------

pub fn selftest() -> bool {
    let mut ok = true;
    println!("\n== SELFTEST ==");

    // 1) 确定性：双实例 1500 tick 逐字节一致；异种子不同
    let cfg = EcoConfig::standard(135, 256, 24);
    let mut a = EcoSim::new(cfg.clone());
    let mut b = EcoSim::new(cfg.clone());
    let mut c = EcoSim::new(EcoConfig::standard(136, 256, 24));
    for _ in 0..1500 {
        a.step();
        b.step();
        c.step();
    }
    let ba = a.state_bytes();
    let bb = b.state_bytes();
    let same = ba == bb;
    let diff = ba != c.state_bytes();
    let h = fnv1a64(&ba);
    println!(
        "SELFTEST determinism: {} (ticks=1500 bytes={} hash={:016x} same_seed_identical={} diff_seed_differs={})",
        if same && diff { "PASS" } else { "FAIL" },
        ba.len(),
        h,
        same,
        diff
    );
    ok &= same && diff;

    // 2) NPP / 植被 / 种群边界
    let mut npp_ok = true;
    let mut veg_ok = true;
    for &v in a.world.npp.iter() {
        if v > crate::world::NPP_MAX {
            npp_ok = false;
        }
    }
    for i in 0..a.world.n * a.world.n {
        if a.world.veg[i] > 255 || a.world.tree[i] > 255 || a.world.moist[i] > 255 {
            veg_ok = false;
        }
    }
    let pops_ok = a.pop.iter().all(|&p| p < u32::MAX / 2);
    println!(
        "SELFTEST bounds: {} (npp_le_max={} veg_tree_moist_ok={} pops_ok={})",
        if npp_ok && veg_ok && pops_ok { "PASS" } else { "FAIL" },
        npp_ok,
        veg_ok,
        pops_ok
    );
    ok &= npp_ok && veg_ok && pops_ok;

    // 3) 守恒（能量流近似）：累计出生生物量 ≤ 累计采食（植物+猎物+碎屑）
    let mut sim = EcoSim::new(EcoConfig::standard(135, 256, 24));
    for _ in 0..2000 {
        sim.step();
    }
    let consumed = sim.flow_plant_consumed + sim.flow_prey_killed_q8 + sim.flow_detritus_consumed;
    let born = sim.flow_birth_biomass_q8;
    let cons_ok = born <= consumed;
    println!(
        "SELFTEST conservation: {} (birth_biomass_q8={} <= consumed_q8={} ratio={:.3})",
        if cons_ok { "PASS" } else { "FAIL" },
        born,
        consumed,
        born as f64 / consumed.max(1) as f64
    );
    ok &= cons_ok;

    // 4) Auto-Evo 默认关：不产生新物种、事件为 0；与「开启但周期极大」生态状态一致
    let mut off = EcoSim::new(EcoConfig::standard(135, 256, 24));
    let mut huge = EcoConfig::standard(135, 256, 24);
    huge.evo_enabled = true;
    huge.evo_period = u32::MAX / 2;
    let mut on_huge = EcoSim::new(huge);
    for _ in 0..1000 {
        off.step();
        on_huge.step();
    }
    let eq = off.eco_state_bytes() == on_huge.eco_state_bytes();
    let evo_ok =
        off.evo_events == 0 && off.evo_new_species == 0 && off.evo_culled == 0 && off.catalog.len() == 24 && eq;
    println!(
        "SELFTEST auto_evo_toggle: {} (disabled evo_events={} new={} culled={} species={} eco_state_equal_to_enabled_huge_period={})",
        if evo_ok { "PASS" } else { "FAIL" },
        off.evo_events,
        off.evo_new_species,
        off.evo_culled,
        off.catalog.len(),
        eq
    );
    ok &= evo_ok;

    // 5) 灭绝/禁区：全水区域（suit=0）中不应有种群
    let sim = EcoSim::new(EcoConfig::standard(135, 256, 24));
    let mut checked = 0usize;
    let max_sp = sim.cfg.max_species;
    for r in 0..sim.world.n_regions {
        if sim.world.reg_land[r] == 0 {
            for s in 0..sim.catalog.len() {
                if sim.catalog.species[s].is_animal() && sim.pop[r * max_sp + s] > 0 {
                    checked += 1;
                }
            }
        }
    }
    let zero_water = checked == 0;
    println!(
        "SELFTEST water_region_unsuitable: {} (water_regions_with_animals={})",
        if zero_water { "PASS" } else { "FAIL" },
        checked
    );
    ok &= zero_water;

    println!("SELFTEST overall: {}", if ok { "PASS" } else { "FAIL" });
    ok
}

// ---------------------------------------------------------------------------
// 稳定性场景
// ---------------------------------------------------------------------------

pub fn print_series(ser: &[crate::eco::YearSample]) {
    for y in ser {
        println!(
            "Y{:>3} alive={:>2} total={:>6} herb={:>6} pred={:>5} omni={:>5} dec={:>5} veg={:>5.1} tree={:>5.1} cover={:>5.1}% npp={:>8} ext_l={:>6} ext_g={:>2} dom={:.2}",
            y.year,
            y.alive_species,
            y.total_animals,
            y.herb,
            y.pred,
            y.omni,
            y.dec,
            y.veg_mean_q8 as f64 / 256.0,
            y.tree_mean_q8 as f64 / 256.0,
            y.veg_cover_permille as f64 / 10.0,
            y.npp_sum,
            y.extinctions_local,
            y.extinctions_global,
            y.dominant_share_q10 as f64 / 1024.0
        );
    }
}

pub fn run_stability_scenario(
    name: &str,
    cfg: EcoConfig,
    ticks: u32,
    skip_years: usize,
    print_yearly: bool,
) -> StabilitySummary {
    println!("\n== SCENARIO {name} ==");
    println!(
        "seed={} n={} species={} pft_slow={} herb_only={} evo_enabled={} evo_period={} migration={} ticks={} ({} years)",
        cfg.seed,
        cfg.n,
        cfg.n_species,
        cfg.pft_slow,
        cfg.herb_only,
        cfg.evo_enabled,
        cfg.evo_period,
        cfg.migration,
        ticks,
        ticks / 400
    );
    let mut sim = EcoSim::new(cfg);
    let t0 = Instant::now();
    for _ in 0..ticks {
        sim.step();
    }
    let wall = t0.elapsed();
    println!(
        "wall={:.1} ms  per_tick_avg={:.1} µs",
        wall.as_secs_f64() * 1000.0,
        wall.as_secs_f64() * 1e6 / ticks as f64
    );
    if print_yearly {
        print_series(&sim.series);
    }
    let s = metrics::summarize(&sim, skip_years);
    print!("{}", metrics::format_summary(&s));
    if !sim.evo_log.is_empty() {
        let mut created = 0usize;
        let mut culled = 0usize;
        for e in &sim.evo_log {
            if e.child == u16::MAX {
                culled += 1;
            } else {
                created += 1;
            }
        }
        println!(
            "evo_log: events={} created={} culled={} (first 12: {:?})",
            sim.evo_log.len(),
            created,
            culled,
            sim.evo_log
                .iter()
                .take(12)
                .map(|e| (
                    e.generation,
                    e.parent,
                    if e.child == u16::MAX { None } else { Some(e.child) },
                    e.fitness_q10
                ))
                .collect::<Vec<_>>()
        );
    }
    s
}

// ---------------------------------------------------------------------------
// 确定性
// ---------------------------------------------------------------------------

pub fn determinism_test() -> bool {
    println!("\n== DETERMINISM (two instances, 10,000 ticks, 256², 32 species, PFT slow on) ==");
    let cfg = EcoConfig::standard(135, 256, 32);
    let mut a = EcoSim::new(cfg.clone());
    let mut b = EcoSim::new(cfg);
    let mut mismatches = 0u32;
    let mut checkpoints = 0u32;
    let mut h_a: Vec<(u32, u64)> = Vec::new();
    for t in 1..=10_000u32 {
        a.step();
        b.step();
        if t % 1000 == 0 {
            checkpoints += 1;
            let ea = a.state_bytes();
            let eb = b.state_bytes();
            if ea != eb {
                mismatches += 1;
            }
            h_a.push((t, fnv1a64(&ea)));
        }
    }
    let mut c = EcoSim::new(EcoConfig::standard(136, 256, 32));
    for _ in 0..10_000 {
        c.step();
    }
    let differ = a.state_bytes() != c.state_bytes();
    let ok = mismatches == 0 && differ;
    println!(
        "DETERMINISM: {} (checkpoints={} mismatches={} final_hash_a={:016x} final_hash_b={:016x} diff_seed_differs={} bytes={})",
        if ok { "PASS" } else { "FAIL" },
        checkpoints,
        mismatches,
        h_a.last().map(|x| x.1).unwrap_or(0),
        fnv1a64(&b.state_bytes()),
        differ,
        a.state_bytes().len()
    );
    println!(
        "checkpoint_hashes: {}",
        h_a.iter().map(|(t, h)| format!("{t}:{h:016x}")).collect::<Vec<_>>().join(" ")
    );
    ok
}

// ---------------------------------------------------------------------------
// 基准矩阵：256²/512² × 物种 24/64 × 模式
// ---------------------------------------------------------------------------

pub fn apply_mode(cfg: &mut EcoConfig, mode: usize) {
    match mode {
        0 => {
            // 仅草食：只有食草 guild 活跃；无 PFT 慢层
            cfg.herb_only = true;
            cfg.pft_slow = false;
            cfg.evo_enabled = false;
        }
        1 => {
            // 全食物网（无 PFT 慢层）
            cfg.herb_only = false;
            cfg.pft_slow = false;
            cfg.evo_enabled = false;
        }
        2 => {
            // 全食物网 + PFT/NPP 慢层
            cfg.herb_only = false;
            cfg.pft_slow = true;
            cfg.evo_enabled = false;
        }
        3 => {
            // 全食物网 + PFT 慢层 + Auto-Evo-lite（4000 tick）
            cfg.herb_only = false;
            cfg.pft_slow = true;
            cfg.evo_enabled = true;
            cfg.evo_period = 4000;
        }
        _ => unreachable!(),
    }
}

pub const MODE_NAMES: [&str; 4] = ["herb_only", "full", "full_pft", "full_pft_evo"];

pub fn bench_matrix() {
    println!("\n== BENCH MATRIX (per-tick avg / p50 / p95 / p99 / max; warmup 400 ticks) ==");
    for &n in &[256usize, 512usize] {
        let ticks: u32 = if n == 256 { 3000 } else { 2000 };
        for &sp in &[24usize, 64usize] {
            for mode in 0..4 {
                let mut cfg = EcoConfig::standard(135, n, sp);
                apply_mode(&mut cfg, mode);
                let mut sim = EcoSim::new(cfg);
                for _ in 0..400 {
                    sim.step();
                }
                let mut times = Vec::with_capacity(ticks as usize);
                let t_all = Instant::now();
                for _ in 0..ticks {
                    let t0 = Instant::now();
                    sim.step();
                    times.push(t0.elapsed().as_nanos() as u64);
                }
                let wall = t_all.elapsed().as_secs_f64() * 1e3;
                let st = tick_stats(&times);
                let gs = sim.world.grid_stats();
                println!(
                    "BENCH n={} sp={} mode={:<13} ticks={} avg={} p50={} p95={} p99={} max={} wall_ms={:.1} | alive={} total={} veg={:.1} cover={:.1}%",
                    n,
                    sp,
                    MODE_NAMES[mode],
                    ticks,
                    fmt_us(st.avg_ns),
                    fmt_us(st.p50_ns as f64),
                    fmt_us(st.p95_ns as f64),
                    fmt_us(st.p99_ns as f64),
                    fmt_us(st.max_ns as f64),
                    wall,
                    sim.series.last().map(|y| y.alive_species).unwrap_or(0),
                    sim.series.last().map(|y| y.total_animals).unwrap_or(0),
                    gs.veg_mean_q8() as f64 / 256.0,
                    gs.veg_cover_permille() as f64 / 10.0
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 微基准：月度 NPP / 月度慢层 / 整图 ECOLOGY / 整图 VEGETATION / Auto-Evo 单次
// ---------------------------------------------------------------------------

fn median_ms(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

pub fn bench_micro() {
    println!("\n== MICRO (单次调用；多次重复中位) ==");
    for &n in &[256usize, 512usize] {
        let mut cfg = EcoConfig::standard(135, n, 32);
        cfg.pft_slow = true;
        let mut sim = EcoSim::new(cfg);
        for _ in 0..400 {
            sim.step();
        }
        let mut v = Vec::new();
        for _ in 0..15 {
            let t0 = Instant::now();
            sim.run_npp_only();
            v.push(t0.elapsed().as_secs_f64() * 1e3);
        }
        let npp_ms = median_ms(v);
        let mut v = Vec::new();
        for _ in 0..11 {
            let t0 = Instant::now();
            sim.run_monthly_slow_layer();
            v.push(t0.elapsed().as_secs_f64() * 1e3);
        }
        let monthly_ms = median_ms(v);
        println!(
            "MICRO npp_single n={} coarse={}x{}: {:.3} ms/call (amortized over 40 ticks = {:.2} µs/tick)",
            n, sim.world.cside, sim.world.cside, npp_ms, npp_ms * 1000.0 / 40.0
        );
        println!(
            "MICRO monthly_slow_layer n={}: {:.3} ms/call (climate+NPP+caps+PFT relax+region summaries+suitability; amortized = {:.1} µs/tick)",
            n, monthly_ms, monthly_ms * 1000.0 / 40.0
        );
        let mut v = Vec::new();
        for k in 0..7u32 {
            let t0 = Instant::now();
            sim.monthly(400 * (k as u32 + 2) + 40);
            v.push(t0.elapsed().as_secs_f64() * 1e3);
        }
        let full_ms = median_ms(v);
        println!(
            "MICRO monthly_full n={} sp=32 (slow layer + migration/recolonization): {:.3} ms/call (amortized = {:.1} µs/tick)",
            n, full_ms, full_ms * 1000.0 / 40.0
        );
    }
    for &n in &[256usize, 512usize] {
        for &sp in &[24usize, 64usize] {
            let mut cfg = EcoConfig::standard(135, n, sp);
            cfg.pft_slow = true;
            let mut sim = EcoSim::new(cfg);
            for _ in 0..400 {
                sim.step();
            }
            let mut v = Vec::new();
            for _ in 0..9 {
                let t0 = Instant::now();
                sim.run_ecology_all();
                v.push(t0.elapsed().as_secs_f64() * 1e3);
            }
            let eco_ms = median_ms(v);
            let mut v = Vec::new();
            for _ in 0..9 {
                let t0 = Instant::now();
                sim.run_vegetation_all();
                v.push(t0.elapsed().as_secs_f64() * 1e3);
            }
            let veg_ms = median_ms(v);
            println!(
                "MICRO ecology_all n={} sp={} regions={}: {:.3} ms/pass (amortized /4 = {:.1} µs/tick) | vegetation_all: {:.3} ms/pass (amortized /10 = {:.1} µs/tick)",
                n, sp, sim.world.n_regions, eco_ms, eco_ms * 1000.0 / 4.0, veg_ms, veg_ms * 1000.0 / 10.0
            );
        }
    }
    for &sp in &[24usize, 32usize, 64usize] {
        let mut cfg = EcoConfig::standard(135, 256, sp);
        cfg.evo_enabled = true;
        cfg.evo_period = 4000;
        let mut sim = EcoSim::new(cfg);
        let before = sim.catalog.len();
        let mut v = Vec::new();
        let mut first_created = 0u64;
        for i in 0..5u32 {
            // 每 4000 tick 正常步进（期间不让 step 触发 evo），再单独计时一次 evo_step（带完整饱腹统计与候选）
            sim.cfg.evo_period = 1_000_000_000;
            for _ in 0..4000 {
                sim.step();
            }
            sim.cfg.evo_period = 4000;
            let prev_new = sim.evo_new_species;
            let t0 = Instant::now();
            sim.evo_step(4000 * (i + 1));
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            if i == 0 {
                first_created = sim.evo_new_species - prev_new;
            }
            v.push(ms);
        }
        let ms = median_ms(v);
        println!(
            "MICRO evo_step_single sp={} species_before={} after={} evo_new={} (first_call_created={}) evo_culled={}: median {:.3} ms/call (amortized over 4000 ticks = {:.3} µs/tick)",
            sp, before, sim.catalog.len(), sim.evo_new_species, first_created, sim.evo_culled, ms, ms * 1000.0 / 4000.0
        );
    }
}

// ---------------------------------------------------------------------------
// 敏感性扫描（参数合理范围）
// ---------------------------------------------------------------------------

pub fn sensitivity_sweep() {
    println!("\n== SENSITIVITY SWEEP (256², 32 species, seed 135, 20,000 ticks = 50 years, pred_scale) ==");
    for &scale in &[0u16, 512, 1024, 1536, 2048] {
        let mut cfg = EcoConfig::standard(135, 256, 32);
        cfg.pred_scale_q10 = scale;
        let mut sim = EcoSim::new(cfg);
        let t0 = Instant::now();
        for _ in 0..20_000 {
            sim.step();
        }
        let wall = t0.elapsed().as_secs_f64() * 1e3;
        let s = metrics::summarize(&sim, 10);
        println!(
            "SWEEP pred_scale={:>4} ({:.1}x): wall={:.0} ms alive_end={:>2} persistent={:>2} ext_g={:>2} ext_l={:>6} herb_mean={:.0} (rel_amp {:.2}) pred_mean={:.0} (rel_amp {:.2}) veg={:.1} cover={:.1}% tree={:.1} dom_max={:.2}",
            scale,
            scale as f64 / 1024.0,
            wall,
            s.alive_end,
            s.persistent_species,
            s.global_extinctions.len(),
            s.extinctions_local,
            s.herb.mean,
            s.herb.rel_amplitude,
            s.pred.mean,
            s.pred.rel_amplitude,
            s.veg_mean_q8.mean / 256.0,
            s.veg_cover_permille.mean / 10.0,
            s.tree_mean_q8.mean / 256.0,
            s.dominant_share_max_q10 as f64 / 1024.0
        );
    }
}

// ---------------------------------------------------------------------------
// 全量入口
// ---------------------------------------------------------------------------

pub fn run_all(only: &str) {
    println!("{}", env_header());
    let do_all = only == "all" || only.is_empty();
    if do_all || only == "selftest" {
        selftest();
    }
    if do_all || only == "stability" {
        let mut cfg = EcoConfig::standard(135, 256, 32);
        cfg.evo_enabled = false;
        run_stability_scenario("S1_256_32_full_pft_100y", cfg, 40_000, 10, true);

        let mut cfg = EcoConfig::standard(135, 256, 32);
        cfg.herb_only = true;
        cfg.evo_enabled = false;
        run_stability_scenario("S2_256_32_herb_only_100y", cfg, 40_000, 10, true);

        let mut cfg = EcoConfig::standard(135, 256, 32);
        cfg.evo_enabled = true;
        cfg.evo_period = 4000;
        run_stability_scenario("S3_256_32_full_pft_evo4000_100y", cfg, 40_000, 10, true);

        let mut cfg = EcoConfig::standard(3271, 256, 32);
        cfg.evo_enabled = false;
        run_stability_scenario("S4_256_32_seed3271_100y", cfg, 40_000, 10, true);

        let mut cfg = EcoConfig::standard(135, 512, 32);
        cfg.evo_enabled = false;
        run_stability_scenario("S5_512_32_full_pft_50y", cfg, 20_000, 10, false);
    }
    if do_all || only == "determinism" {
        determinism_test();
    }
    if do_all || only == "bench" {
        bench_matrix();
    }
    if do_all || only == "micro" {
        bench_micro();
    }
    if do_all || only == "sweep" {
        sensitivity_sweep();
    }
    println!("\n== DONE ==");
}
