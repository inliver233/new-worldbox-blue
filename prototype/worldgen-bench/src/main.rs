//! worldgen-bench — 17-step world generation prototype benchmark (std-only).
//! Usage:
//!   worldgen-bench                 full benchmark (default, 3 repeats)
//!   worldgen-bench --repeats N     repeats per (size × threads) cell
//!   worldgen-bench one --size 1024 --seed 3271 --style watershed [--threads 1]
#![forbid(unsafe_code)]

use std::time::Instant;
use worldgen_bench::hash::hex16;
use worldgen_bench::hot::BIOME_COUNT;
use worldgen_bench::pipeline::{
    rehydro_full, run_pipeline, GenParams, GenTiming, Style, STEP_COUNT, STEP_NAMES,
};
use worldgen_bench::biomes::BIOME_KEYS;
use worldgen_bench::validate;

fn median3(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    v[v.len() / 2]
}

fn mib(bytes: usize) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

fn print_env() {
    println!("worldgen-bench prototype (std-only) — 17-step worldgen pipeline");
    println!(
        "os={} arch={} threads_avail={} cpu={}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0),
        std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "unknown".into())
    );
    println!("gen_version=1 stage_slots=0..15 (StageSeeds 0..31) hot_cell=16 B");
}

fn print_wm_summary(wm: &worldgen_bench::pipeline::WorldMap) {
    let s = &wm.stats;
    let n = wm.n();
    let steady = s.hot_bytes + n * (2 + 1 + 1) + s.climate_bytes;
    let peak_total = s.hot_bytes + s.temp_peak_bytes + s.climate_bytes;
    println!(
        "  mem: hot={:.2} MiB (16 B/cell) temp_peak={:.2} MiB climate={:.2} MiB steady={:.2} MiB peak_total={:.2} MiB",
        mib(s.hot_bytes),
        mib(s.temp_peak_bytes),
        mib(s.climate_bytes),
        mib(steady),
        mib(peak_total)
    );
    println!(
        "  hash: content={} world={}",
        hex16(&wm.header.content_hash),
        hex16(&wm.world_hash)
    );
    println!(
        "  stats: land_dry={} land_surface={} ({}‰) sea={} fresh={} brackish={} lakes={} ponds={} rivers={} falls={} outlets={} trees={} ore={} fish={} max_elev={} min_elev={} gen_t={} violations={} repairs={} river_class_none={} prewarm_delta_milli={}",
        s.land_cells,
        s.land_surface_cells,
        s.land_permille,
        s.sea_cells,
        s.fresh_cells,
        s.brackish_cells,
        s.lake_cells,
        s.pond_cells,
        s.river_cells,
        s.falls_cells,
        s.lake_outlet_cells,
        s.tree_cells,
        s.ore_cells,
        s.fish_cells,
        s.max_elev,
        s.min_elev,
        wm.gen_t,
        s.violations_before_repair,
        s.repairs,
        s.river_cells_class_none,
        s.prewarm_mean_delta_milli
    );
    println!(
        "  mask: t={:.2} k={:.4} peak_dm={} sites={} regions={}",
        s.mask_t,
        s.mask_k,
        s.mask_peak_dm,
        wm.sites.len(),
        wm.regions.len()
    );
}

fn print_biomes(wm: &worldgen_bench::pipeline::WorldMap) {
    let mut parts: Vec<String> = Vec::new();
    for (i, &c) in wm.stats.biome_cells.iter().enumerate() {
        if c > 0 {
            parts.push(format!("{}={}", BIOME_KEYS[i], c));
        }
    }
    println!("  biomes({} kinds): {}", parts.len(), parts.join(" "));
    let _ = BIOME_COUNT;
}

fn print_step_table(t: &GenTiming) {
    println!("  step                              ms");
    for i in 0..STEP_COUNT {
        println!("  {:<30} {:>9.3}", STEP_NAMES[i], t.step_ms[i]);
    }
    println!("  {:<30} {:>9.3}", "TOTAL steps 0..16", t.steps_total_ms());
    println!("  {:<30} {:>9.3}", "prewarm (simplified)", t.prewarm_ms);
    println!("  {:<30} {:>9.3}", "validate/repair", t.validate_ms);
    println!("  {:<30} {:>9.3}", "TOTAL (all phases)", t.total_ms);
}

fn one_cmd(args: &[String]) {
    let mut p = GenParams::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--size" => {
                p.size = args[i + 1].parse().unwrap();
                i += 2;
            }
            "--seed" => {
                p.seed = args[i + 1].parse().unwrap();
                i += 2;
            }
            "--style" => {
                p.style = Style::from_name(&args[i + 1]).expect("style: continent|watershed|archipelago|atoll");
                i += 2;
            }
            "--threads" => {
                p.threads = args[i + 1].parse().unwrap();
                i += 2;
            }
            _ => i += 1,
        }
    }
    println!(
        "one: size={} style={} seed={} threads={}",
        p.size,
        p.style.name(),
        p.seed,
        p.threads
    );
    let wm = run_pipeline(&p);
    print_step_table(&wm.timing);
    print_wm_summary(&wm);
    print_biomes(&wm);
    let rep = validate::check(&wm);
    for c in &rep.checks {
        if c.violations > 0 {
            println!("  CHECK FAIL (after) {}: {}", c.name, c.violations);
        }
    }
    const CHECK_NAMES: [&str; 10] = ["biome_range","flow_dir_encoding","flags_fresh_brackish_exclusive","flags_water_required","state_reserved_codes","water_biome_consistency","deep_sea_depth","fresh_biome_flag","owner_zero_at_gen","no_orphan_water"];
    for (k, &v) in wm.stats.viol_breakdown.iter().enumerate() {
        if v > 0 { println!("  BEFORE-REPAIR {}: {}", CHECK_NAMES[k], v); }
    }
    if args.iter().any(|a| a == "--ascii") {
        let step = (wm.w / 48).max(1) as usize;
        let wu = wm.w as usize;
        for yy in (0..wm.h as usize).step_by(step) {
            let mut line = String::new();
            for xx in (0..wu).step_by(step) {
                let i = yy * wu + xx;
                let b = wm.biome[i];
                let c = match b {
                    0..=15 => '.',
                    16 => '~',
                    17 => ' ',
                    18 => 'R',
                    19 | 20 => 'r',
                    21 => 'f',
                    22 => 'p',
                    23 => 'L',
                    24 => 'I',
                    25 => 'w',
                    _ => '?',
                };
                line.push(c);
            }
            println!("  |{}|", line);
        }
    }
    if !wm.sites.is_empty() {
        let s = &wm.sites[0];
        println!(
            "  top site: cell=({},{}) score={} biome={} region={} name={}",
            s.x, s.y, s.score, BIOME_KEYS[s.biome as usize], s.region, wm.regions[s.region as usize].name
        );
    }
}

fn bench(args: &[String]) {
    let mut repeats: usize = 3;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--repeats" && i + 1 < args.len() {
            repeats = args[i + 1].parse().unwrap_or(3);
            i += 2;
        } else {
            i += 1;
        }
    }
    print_env();
    let cases: [(u32, Style, u64); 3] = [
        (512, Style::Continent, 135),
        (1024, Style::Watershed, 3271),
        (2048, Style::Continent, 8191),
    ];
    let thread_modes = [1usize, 8usize];
    let mut med_steps: Vec<((u32, usize), [f64; STEP_COUNT])> = Vec::new();
    let mut med_totals: Vec<((u32, usize), f64, f64, f64, f64, [u8; 16], usize, usize)> = Vec::new();

    println!("\n=== A. per-run timing ({} repeats, full step table) ===", repeats);
    for &(size, style, seed) in &cases {
        for &threads in &thread_modes {
            let mut runs: Vec<GenTiming> = Vec::new();
            let mut last_hash = [0u8; 16];
            let mut last_temp_peak = 0usize;
            let mut last_hot = 0usize;
            for r in 0..repeats {
                let p = GenParams {
                    size,
                    seed,
                    style,
                    threads,
                    enable_sites: true,
                    enable_prewarm: true,
                    ..GenParams::default()
                };
                let wm = run_pipeline(&p);
                println!(
                    "\n[run {}/{}] size={} style={} seed={} threads={}",
                    r + 1,
                    repeats,
                    size,
                    style.name(),
                    seed,
                    threads
                );
                print_step_table(&wm.timing);
                print_wm_summary(&wm);
                if r == 0 {
                    print_biomes(&wm);
                }
                last_hash = wm.header.content_hash;
                last_temp_peak = wm.stats.temp_peak_bytes;
                last_hot = wm.stats.hot_bytes;
                runs.push(wm.timing.clone());
            }
            let mut ms = [0.0f64; STEP_COUNT];
            for s in 0..STEP_COUNT {
                ms[s] = median3(runs.iter().map(|t| t.step_ms[s]).collect());
            }
            let steps_tot = median3(runs.iter().map(|t| t.steps_total_ms()).collect());
            let pre = median3(runs.iter().map(|t| t.prewarm_ms).collect());
            let val = median3(runs.iter().map(|t| t.validate_ms).collect());
            let tot = median3(runs.iter().map(|t| t.total_ms).collect());
            med_steps.push(((size, threads), ms));
            med_totals.push(((size, threads), tot, steps_tot, pre, val, last_hash, last_temp_peak, last_hot));
        }
    }

    println!("\n=== B. median of {} repeats ===", repeats);
    println!("size threads total_ms steps_ms prewarm_ms validate_ms hot_MiB temp_peak_MiB content_hash");
    for ((size, threads), tot, steps_tot, pre, val, hash, temp_peak, hot) in &med_totals {
        println!(
            "{} {} {:.3} {:.3} {:.3} {:.3} {:.2} {:.2} {}",
            size,
            threads,
            tot,
            steps_tot,
            pre,
            val,
            mib(*hot),
            mib(*temp_peak),
            hex16(hash)
        );
    }
    println!("\nstep medians (ms):");
    print!("{:<30}", "step");
    for ((size, threads), _) in &med_steps {
        print!(" {:>12}", format!("{}²/{}T", size, threads));
    }
    println!();
    for s in 0..STEP_COUNT {
        print!("{:<30}", STEP_NAMES[s]);
        for (_, ms) in &med_steps {
            print!(" {:>12.3}", ms[s]);
        }
        println!();
    }
    println!("\n=== B2. step median CSV ===");
    println!("size,threads,step,ms");
    for ((size, threads), ms) in &med_steps {
        for s in 0..STEP_COUNT {
            println!("{},{},{},{:.3}", size, threads, STEP_NAMES[s], ms[s]);
        }
    }

    // ---- C. determinism ----
    println!("\n=== C. determinism ===");
    let det_cases: [(u32, Style, u64); 2] = [(512, Style::Continent, 135), (1024, Style::Watershed, 3271)];
    for &(size, style, seed) in &det_cases {
        let p = GenParams { size, seed, style, threads: 1, ..GenParams::default() };
        let a = run_pipeline(&p);
        let b = run_pipeline(&p);
        let cols_eq = a.biome == b.biome
            && a.resource == b.resource
            && a.elev == b.elev
            && a.water == b.water
            && a.moist == b.moist
            && a.temp == b.temp
            && a.veg == b.veg
            && a.tree == b.tree
            && a.flags == b.flags
            && a.flow_dir == b.flow_dir
            && a.state == b.state
            && a.owner == b.owner;
        let cells_eq = a.to_cells() == b.to_cells();
        println!(
            "{}² {} seed={}: content_hash_eq={} world_hash_eq={} columns_byte_eq={} cells16_eq={} shadow_eq={} soil_eq={} hash={}",
            size,
            style.name(),
            seed,
            a.header.content_hash == b.header.content_hash,
            a.world_hash == b.world_hash,
            cols_eq,
            cells_eq,
            a.shadow == b.shadow,
            a.soil == b.soil,
            hex16(&a.header.content_hash)
        );
        assert!(cols_eq && cells_eq && a.header.content_hash == b.header.content_hash && a.world_hash == b.world_hash);
    }
    {
        let pa = GenParams { size: 1024, seed: 3271, style: Style::Watershed, threads: 1, ..GenParams::default() };
        let pb = GenParams { size: 1024, seed: 136, style: Style::Watershed, threads: 1, ..GenParams::default() };
        let a = run_pipeline(&pa);
        let b = run_pipeline(&pb);
        println!(
            "1024² watershed seed=3271 vs 136: content_hash_differs={} land_a={}‰ land_b={}‰ hash_b={}",
            a.header.content_hash != b.header.content_hash,
            a.stats.land_permille,
            b.stats.land_permille,
            hex16(&b.header.content_hash)
        );
        assert_ne!(a.header.content_hash, b.header.content_hash);
    }

    // ---- D. invariants on 10 fixed seeds ----
    println!("\n=== D. invariants on 10 fixed seeds ===");
    let inv: [(u32, Style, u64); 10] = [
        (512, Style::Continent, 0),
        (512, Style::Watershed, 7),
        (512, Style::Archipelago, 42),
        (512, Style::Atoll, 111),
        (512, Style::Continent, 135),
        (512, Style::Watershed, 136),
        (1024, Style::Watershed, 3271),
        (1024, Style::Archipelago, 4096),
        (2048, Style::Continent, 8191),
        (512, Style::Atoll, 12345),
    ];
    println!("size style        seed  land‰  sea‰ rivers lakes ponds kinds max_elev viol repairs content_hash");
    let mut all_ok = true;
    for &(size, style, seed) in &inv {
        let p = GenParams { size, seed, style, threads: 1, ..GenParams::default() };
        let wm = run_pipeline(&p);
        let rep = validate::check(&wm);
        let kinds = wm.stats.biome_cells.iter().filter(|&&c| c > 0).count();
        let ok = rep.ok() && wm.stats.repairs == 0 && wm.stats.violations_before_repair == 0;
        all_ok &= ok;
        println!(
            "{:<4} {:<10} {:>5} {:>6} {:>5} {:>6} {:>5} {:>5} {:>5} {:>8} {:>4} {:>7} {} {}",
            size,
            style.name(),
            seed,
            wm.stats.land_permille,
            wm.stats.sea_cells as u64 * 1000 / wm.n() as u64,
            wm.stats.river_cells,
            wm.stats.lake_cells,
            wm.stats.pond_cells,
            kinds,
            wm.stats.max_elev,
            rep.total_violations,
            wm.stats.repairs,
            hex16(&wm.header.content_hash),
            if ok { "PASS" } else { "FAIL" }
        );
        if !ok {
            for c in &rep.checks {
                if c.violations > 0 {
                    println!("    check {} violations={}", c.name, c.violations);
                }
            }
        }
    }
    println!("ALL INVARIANTS: {}", if all_ok { "PASS" } else { "FAIL" });
    assert!(all_ok);

    // ---- E. regression seeds (R-WG §6.3) ----
    println!("\n=== E. regression seeds (R-WG §6.3) ===");
    println!("label                    size style        seed  land‰ rivers lakes ponds kinds max_elev content_hash");
    let mut reg: Vec<(String, u32, Style, u64)> = Vec::new();
    for &style in &[Style::Continent, Style::Watershed, Style::Archipelago, Style::Atoll] {
        for &seed in &[0u64, 111, 3271] {
            reg.push((format!("{}-{}", style.name(), seed), 512, style, seed));
        }
    }
    reg.push(("3271-watershed-1024".into(), 1024, Style::Watershed, 3271));
    reg.push(("4096-archipelago-1024".into(), 1024, Style::Archipelago, 4096));
    reg.push(("8191-continent-2048".into(), 2048, Style::Continent, 8191));
    reg.push(("12345-atoll-512".into(), 512, Style::Atoll, 12345));
    reg.push(("7-watershed-512".into(), 512, Style::Watershed, 7));
    for (label, size, style, seed) in &reg {
        let p = GenParams { size: *size, seed: *seed, style: *style, threads: 1, ..GenParams::default() };
        let wm = run_pipeline(&p);
        let kinds = wm.stats.biome_cells.iter().filter(|&&c| c > 0).count();
        println!(
            "{:<24} {:<4} {:<10} {:>5} {:>6} {:>6} {:>5} {:>5} {:>5} {:>8} {}",
            label,
            size,
            style.name(),
            seed,
            wm.stats.land_permille,
            wm.stats.river_cells,
            wm.stats.lake_cells,
            wm.stats.pond_cells,
            kinds,
            wm.stats.max_elev,
            hex16(&wm.header.content_hash)
        );
    }

    // ---- F. rehydro_full: dam a Trunk+ river (3-cell cross-section) ----
    println!("\n=== F. rehydro_full (dam a Trunk+ river, 1024² watershed seed=3271) ===");
    {
        let p = GenParams { size: 1024, seed: 3271, style: Style::Watershed, threads: 1, ..GenParams::default() };
        let base = run_pipeline(&p);
        let w = base.w as usize;
        let h = base.h as usize;
        let mut site: Option<(usize, Vec<usize>)> = None;
        let mut probe;
        // candidate dam sites: Trunk+ fresh river cells, deepest first
        let mut cands: Vec<(u8, usize)> = Vec::new();
        for i in 0..base.n() {
            if base.water[i] > 0
                && base.flags[i] & worldgen_bench::hot::FLAG_FRESH != 0
                && worldgen_bench::hot::river_class(base.flow_dir[i], base.gen_t)
                    >= worldgen_bench::hot::RiverClass::Trunk
            {
                cands.push((base.water[i], i));
            }
        }
        cands.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        'outer: for &(_depth, i) in cands.iter().take(400) {
            let (dx, dy) = worldgen_bench::hot::DIR8[(base.flow_dir[i] >> 5) as usize];
            let (px, py) = (-dy, dx);
            let x = (i % w) as i32;
            let y = (i / w) as i32;
            let mut cells = vec![i];
            for k in [-1i32, 1] {
                let nx = x + px * k;
                let ny = y + py * k;
                if nx >= 0 && ny >= 0 && nx < w as i32 && ny < h as i32 {
                    cells.push(ny as usize * w + nx as usize);
                }
            }
            if cells.len() < 3 {
                continue;
            }
            probe = base.clone();
            for &c in &cells {
                probe.rock[c] += 80;
            }
            let _ = rehydro_full(&mut probe, 1);
            let grew = probe.stats.fresh_cells > base.stats.fresh_cells
                || probe.stats.lake_cells > base.stats.lake_cells
                || probe.stats.pond_cells > base.stats.pond_cells;
            if grew {
                site = Some((i, cells));
                break 'outer;
            }
        }
        let (dam, cells) = site.expect("no dam site formed pond/lake");
        let x = dam as u32 % base.w;
        let y = dam as u32 / base.w;
        let mut times: Vec<f64> = Vec::new();
        let mut restored_eq = false;
        let mut fresh_after = 0;
        let mut lake_after = 0;
        let mut pond_after = 0;
        for _ in 0..3 {
            let mut wm = base.clone();
            for &c in &cells {
                wm.rock[c] += 80;
            }
            let ms = rehydro_full(&mut wm, 1);
            times.push(ms);
            fresh_after = wm.stats.fresh_cells;
            lake_after = wm.stats.lake_cells;
            pond_after = wm.stats.pond_cells;
            for &c in &cells {
                wm.rock[c] -= 80;
            }
            let _ = rehydro_full(&mut wm, 1);
            restored_eq = wm.water == base.water
                && wm.flow_dir == base.flow_dir
                && wm.flags == base.flags
                && wm.elev == base.elev
                && wm.biome == base.biome
                && wm.header.content_hash == base.header.content_hash;
        }
        println!(
            "dam cross-section at ({},{}) +80dm x{} cells: fresh {} -> {}, lakes {} -> {}, ponds {} -> {}, restored_byte_equal={}, rehydro_full_ms(median3)={:.3}",
            x, y, cells.len(), base.stats.fresh_cells, fresh_after, base.stats.lake_cells, lake_after, base.stats.pond_cells, pond_after, restored_eq, median3(times)
        );
    }
    println!("\nRUN_DONE");
    let _ = Instant::now();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(|s| s.as_str()) == Some("one") {
        one_cmd(&args[1..]);
    } else {
        bench(&args);
    }
}
