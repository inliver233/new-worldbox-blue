//! 基准、稳定性场景与自测（占位，稍后填充）。

use crate::eco::{EcoConfig, EcoSim};
use crate::metrics;

pub fn quick_probe() {
    let mut cfg = EcoConfig::standard(135, 256, 32);
    cfg.evo_enabled = true;
    cfg.evo_period = 1_000_000_000;
    let mut sim = EcoSim::new(cfg);
    println!("init: detritus_sum={} veg_q8_sum={} tree_q8_sum={}", sim.world.reg_detritus.iter().map(|&v| v as u64).sum::<u64>(), sim.world.reg_veg_q8.iter().map(|&v| v as u64).sum::<u64>(), sim.world.reg_tree_q8.iter().map(|&v| v as u64).sum::<u64>());
    {
        let mut sim2 = EcoSim::new(EcoConfig::standard(135, 256, 32));
        for v in sim2.pop.iter_mut() { *v = 0; }
        let t0 = sim2.world.grid_stats().tree_mean_q8() as f64 / 256.0;
        for _ in 0..400 { sim2.step(); }
        let t1 = sim2.world.grid_stats().tree_mean_q8() as f64 / 256.0;
        for _ in 0..400 { sim2.step(); }
        let t2 = sim2.world.grid_stats().tree_mean_q8() as f64 / 256.0;
        for _ in 0..400 { sim2.step(); }
        let t3 = sim2.world.grid_stats().tree_mean_q8() as f64 / 256.0;
        println!("no-animal tree mean: init={:.1} y1={:.1} y2={:.1} y3={:.1} veg: {:.1}", t0, t1, t2, t3, sim2.world.grid_stats().veg_mean_q8() as f64/256.0);
    }
    let gs = sim.world.grid_stats();
    println!("biomes: {:?}", gs.biome_cnt);
    for b in 0..10usize {
        let mut tc=0i64; let mut mc=0i64; let mut vc=0i64; let mut capv=0i64; let mut capt=0i64; let mut cnt=0i64;
        for i in 0..sim.world.n*sim.world.n { if sim.world.biome[i] as usize==b { tc+=sim.world.base_temp[i] as i64; mc+=sim.world.moist[i] as i64; vc+=sim.world.veg[i] as i64; capv+=sim.world.veg_cap[i] as i64; capt+=sim.world.tree_cap[i] as i64; cnt+=1; } }
        if cnt>0 { println!("  biome {:>9} n={:>6} temp={:.1} moist={:.0} veg={:.0} veg_cap={:.0} tree_cap={:.0}", crate::world::BIOME_NAMES[b], cnt, tc as f64/cnt as f64, mc as f64/cnt as f64, vc as f64/cnt as f64, capv as f64/cnt as f64, capt as f64/cnt as f64); }
    }
    let mut cold=0; let mut dry_hot=0; let mut warm=0; let mut landc=0;
    for i in 0..sim.world.n*sim.world.n { if sim.world.biome[i]!=0 { landc+=1; let t=sim.world.base_temp[i] as i32; let m=sim.world.base_moist[i] as i32; if t < -2 {cold+=1;} if t > 13 && m < 70 {dry_hot+=1;} if t>20 {warm+=1;} } }
    println!("land={} cold(<-2)={} dry_hot(t>13,m<70)={} warm(>20)={}", landc, cold, dry_hot, warm);
    let mut nppv: Vec<u16> = sim.world.npp.clone(); nppv.sort_unstable();
    println!("npp: min={} p50={} p90={} max={} sum={}", nppv[0], nppv[nppv.len()/2], nppv[nppv.len()*9/10], nppv[nppv.len()-1], sim.world.total_npp_sum);
    for s in 0..sim.catalog.species.len() {
        if sim.catalog.species[s].is_animal() {
            println!("  init {:>18} {:?} pop={} alive={}", sim.catalog.species[s].key, sim.catalog.species[s].guild, sim.global_pop(s), sim.catalog.species[s].alive);
        }
    }
    for year in 1..=6u32 {
        for _ in 0..400 {
            sim.step();
        }
        let det: u64 = sim.world.reg_detritus.iter().map(|&v| v as u64).sum();
        let veg: u64 = sim.world.reg_veg_q8.iter().map(|&v| v as u64).sum::<u64>() >> 8;
        let tree: u64 = sim.world.reg_tree_q8.iter().map(|&v| v as u64).sum::<u64>() >> 8;
        println!("year {year}: det_q8={det} ({:.0} mass) veg_units={veg} tree_units={tree} flow_plant={} flow_prey_q8={} flow_det={} birth_biom={} death_biom={} ext_l={} recol={}",
            det as f64/256.0, sim.flow_plant_consumed, sim.flow_prey_killed_q8, sim.flow_detritus_consumed, sim.flow_birth_biomass_q8, sim.flow_death_biomass_q8, sim.extinctions_local, sim.recolonizations);
        let mut parts = Vec::new();
        for s in 0..sim.catalog.species.len() {
            if sim.catalog.species[s].is_animal() {
                let p = sim.global_pop(s);
                if p > 0 || sim.catalog.species[s].alive {
                    parts.push(format!("{}={}", sim.catalog.species[s].key, p));
                }
            }
        }
        println!("  {}", parts.join(" "));
        let mut vc=0u64; let mut gz=0u64; let mut lc2=0u64;
        for i in 0..sim.world.n*sim.world.n { if sim.world.biome[i]!=0 { lc2+=1; vc += sim.world.veg_cap[i] as u64; gz += sim.world.grazed[i] as u64; } }
        println!("  regen_total={} graze_applied={} mean_veg_cap={:.1} mean_grazed={:.1}", sim.veg_regen_total, sim.veg_graze_applied, vc as f64/lc2 as f64, gz as f64/lc2 as f64);
        let mut ps = Vec::new();
        for s in 0..sim.catalog.species.len() {
            if sim.catalog.species[s].is_animal() {
                let p = sim.global_pop(s);
                if p > 0 {
                    let satm = if sim.sat_cnt[s] > 0 { (sim.sat_sum[s] / sim.sat_cnt[s]) as f64 / 10.24 } else { -1.0 };
                    ps.push(format!("{}:{}@{:.0}%", sim.catalog.species[s].key, p, satm));
                }
            }
        }
        println!("  sat: {}", ps.join(" "));
        if year == 3 {
            for key in ["pred_wolf", "pred_eagle", "pred_fox"] {
                if let Some(si) = sim.catalog.species.iter().position(|x| x.key == key) {
                    let max_sp = sim.cfg.max_species;
                    let mut regs = 0; let mut popsum = 0u64; let mut availsum = 0u64; let mut su_avail = 0u64; let mut no_prey = 0;
                    for r in 0..sim.world.n_regions {
                        let base = r*max_sp;
                        let n = sim.pop[base+si] as u64;
                        if n == 0 { continue; }
                        regs += 1; popsum += n;
                        let sp = &sim.catalog.species[si];
                        let mut avail = 0u64;
                        for &(q, pref) in &sp.prey {
                            let nq = sim.pop[base+q as usize] as u64;
                            let def = sim.catalog.species[q as usize].defense_q10 as u64;
                            let eff = (pref as u64)*(1024-def.min(1024))>>10;
                            avail += (nq*eff)>>8;
                        }
                        availsum += avail;
                        if avail == 0 { no_prey += 1; }
                        let suit = sim.world.reg_suit[base+si] as u64;
                        su_avail += suit;
                    }
                    println!("  {} regions={} mean_pop={:.1} mean_avail_q8={:.1} (={:.2} prey) no_prey_regions={} mean_suit={:.2}", key, regs, popsum as f64/regs.max(1) as f64/256.0, availsum as f64/regs.max(1) as f64, availsum as f64/regs.max(1) as f64/256.0, no_prey, su_avail as f64/regs.max(1) as f64/1024.0);
                }
            }
        }
        if year == 6 {
            for b in 0..10usize {
                let mut v=0u64; let mut cap=0u64; let mut g=0u64; let mut atcap=0u64; let mut cnt=0u64; let mut tcap=0u64; let mut tr=0u64;
                for i in 0..sim.world.n*sim.world.n { if sim.world.biome[i] as usize==b { cnt+=1; v+=sim.world.veg[i] as u64; cap+=sim.world.veg_cap[i] as u64; g+=sim.world.grazed[i] as u64; tcap+=sim.world.tree_cap[i] as u64; tr+=sim.world.tree[i] as u64; if sim.world.veg[i]>=sim.world.veg_cap[i] { atcap+=1; } } }
                if cnt>0 { println!("  biome {:>9} n={:>6} veg={:.1} veg_cap={:.1} atcap={:.0}% grazed={:.0} tree={:.1} tree_cap={:.1}", crate::world::BIOME_NAMES[b], cnt, v as f64/cnt as f64, cap as f64/cnt as f64, atcap as f64*100.0/cnt as f64, g as f64/cnt as f64, tr as f64/cnt as f64, tcap as f64/cnt as f64); }
            }
        }
        // PFT means
        let mut pf=[0u64;4]; let mut lc=0u64;
        for i in 0..sim.world.n*sim.world.n { if sim.world.biome[i]!=0 { lc+=1; let q=sim.world.pft_q[i]; for k in 0..4 { pf[k]+= (q[k]>>8) as u64; } } }
        println!("  pft: grass={} shrub={} forest={} wet={} land={}", pf[0]/lc, pf[1]/lc, pf[2]/lc, pf[3]/lc, lc);
    }
    let t0 = std::time::Instant::now();
    for _ in 0..20000 {
        sim.step();
    }
    let el = t0.elapsed();
    println!("quick_probe: 20000 ticks in {:.2} ms ({:.1} us/tick)", el.as_secs_f64() * 1000.0, el.as_secs_f64() * 1e6 / 20000.0);
    for y in sim.series.iter().step_by(2) {
        println!("year {:>3} alive={:>2} total={:>7} herb={:>7} pred={:>6} omni={:>6} dec={:>6} veg={:.1} cover={:.1}% npp={} ext_l={}",
            y.year, y.alive_species, y.total_animals, y.herb, y.pred, y.omni, y.dec, y.veg_mean_q8 as f64 / 256.0, y.veg_cover_permille as f64 / 10.0, y.npp_sum, y.extinctions_local);
    }
    let s = metrics::summarize(&sim, 10);
    print!("{}", metrics::format_summary(&s));
    let last = sim.series.last().unwrap();
    let mut v: Vec<(u64,String)> = Vec::new();
    for s in 0..sim.catalog.species.len() { if sim.catalog.species[s].is_animal() && last.species_pop[s] > 0 { v.push((last.species_pop[s] as u64, sim.catalog.species[s].key.clone())); } }
    v.sort_unstable_by(|a,b| b.0.cmp(&a.0));
    println!("final pops: {:?}", v);
    let gs2 = sim.world.grid_stats();
    println!("final veg_mean={:.1} tree_mean={:.1} cover={:.1}%", gs2.veg_mean_q8() as f64/256.0, gs2.tree_mean_q8() as f64/256.0, gs2.veg_cover_permille() as f64/10.0);
    let mut pf=[0u64;4]; let mut lc=0u64;
    for i in 0..sim.world.n*sim.world.n { if sim.world.biome[i]!=0 { lc+=1; let q=sim.world.pft_q[i]; for k in 0..4 { pf[k]+= (q[k]>>8) as u64; } } }
    println!("final pft: grass={} shrub={} forest={} wet={}", pf[0]/lc, pf[1]/lc, pf[2]/lc, pf[3]/lc);
    for b in 0..10usize {
        let mut v=0u64; let mut cap=0u64; let mut g=0u64; let mut atcap=0u64; let mut cnt=0u64; let mut tcap=0u64; let mut tr=0u64;
        for i in 0..sim.world.n*sim.world.n { if sim.world.biome[i] as usize==b { cnt+=1; v+=sim.world.veg[i] as u64; cap+=sim.world.veg_cap[i] as u64; g+=sim.world.grazed[i] as u64; tcap+=sim.world.tree_cap[i] as u64; tr+=sim.world.tree[i] as u64; if sim.world.veg[i]>=sim.world.veg_cap[i] { atcap+=1; } } }
        if cnt>0 { println!("  final biome {:>9} n={:>6} veg={:.1} veg_cap={:.1} atcap={:.0}% grazed={:.0} tree={:.1} tree_cap={:.1}", crate::world::BIOME_NAMES[b], cnt, v as f64/cnt as f64, cap as f64/cnt as f64, atcap as f64*100.0/cnt as f64, g as f64/cnt as f64, tr as f64/cnt as f64, tcap as f64/cnt as f64); }
    }
    println!("final regen_total={} graze_applied={}", sim.veg_regen_total, sim.veg_graze_applied);
}
