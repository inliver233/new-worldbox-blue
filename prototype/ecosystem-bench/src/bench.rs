//! 基准、稳定性场景与自测（占位，稍后填充）。

use crate::eco::{EcoConfig, EcoSim};
use crate::metrics;

pub fn quick_probe() {
    let cfg = EcoConfig::standard(135, 256, 32);
    let mut sim = EcoSim::new(cfg);
    println!("init: detritus_sum={} veg_q8_sum={} tree_q8_sum={}", sim.world.reg_detritus.iter().map(|&v| v as u64).sum::<u64>(), sim.world.reg_veg_q8.iter().map(|&v| v as u64).sum::<u64>(), sim.world.reg_tree_q8.iter().map(|&v| v as u64).sum::<u64>());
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
