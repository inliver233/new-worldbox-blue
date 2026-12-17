//! 基准、稳定性场景与自测（占位，稍后填充）。

use crate::eco::{EcoConfig, EcoSim};
use crate::metrics;

pub fn quick_probe() {
    let cfg = EcoConfig::standard(135, 256, 32);
    let mut sim = EcoSim::new(cfg);
    println!("init: detritus_sum={} veg_q8_sum={} tree_q8_sum={}", sim.world.reg_detritus.iter().map(|&v| v as u64).sum::<u64>(), sim.world.reg_veg_q8.iter().map(|&v| v as u64).sum::<u64>(), sim.world.reg_tree_q8.iter().map(|&v| v as u64).sum::<u64>());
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
    }
    let t0 = std::time::Instant::now();
    for _ in 0..20000 {
        sim.step();
    }
    let el = t0.elapsed();
    println!("quick_probe: 20000 ticks in {:.2} ms ({:.1} us/tick)", el.as_secs_f64() * 1000.0, el.as_secs_f64() * 1e6 / 20000.0);
    for y in sim.series.iter().step_by(10) {
        println!("year {:>3} alive={:>2} total={:>7} herb={:>7} pred={:>6} omni={:>6} dec={:>6} veg={:.1} cover={:.1}% npp={} ext_l={}",
            y.year, y.alive_species, y.total_animals, y.herb, y.pred, y.omni, y.dec, y.veg_mean_q8 as f64 / 256.0, y.veg_cover_permille as f64 / 10.0, y.npp_sum, y.extinctions_local);
    }
    let s = metrics::summarize(&sim, 10);
    print!("{}", metrics::format_summary(&s));
}
