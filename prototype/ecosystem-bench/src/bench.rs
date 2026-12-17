//! 基准、稳定性场景与自测（占位，稍后填充）。

use crate::eco::{EcoConfig, EcoSim};
use crate::metrics;

pub fn quick_probe() {
    let mut cfg = EcoConfig::standard(135, 256, 32);
    cfg.evo_enabled = true;
    cfg.evo_period = 1_000_000_000;
    let mut sim = EcoSim::new(cfg);
    let keys = ["herb_vole","herb_hare","herb_gazelle","herb_sheep","herb_deer","herb_tapir","herb_bison","herb_elk","pred_wolf","pred_fox","pred_eagle","pred_lynx","pred_weasel","pred_owl","pred_snake","omni_boar","omni_bear","omni_badger","omni_raccoon","omni_crow","dec_bacteria","dec_fungi"];
    for year in 1..=50u32 {
        for _ in 0..400 { sim.step(); }
        if year <= 3 || year % 5 == 0 { if let Some(y) = sim.series.last() {
            println!("Y{:>2} alive={:>2} herb={:>6} pred={:>5} omni={:>5} dec={:>5} veg={:>5.1} cover={:>5.1}% tree={:>5.1} npp={}", y.year, y.alive_species, y.herb, y.pred, y.omni, y.dec, y.veg_mean_q8 as f64/256.0, y.veg_cover_permille as f64/10.0, y.tree_mean_q8 as f64/256.0, y.npp_sum);
        }
        for s in 0..sim.catalog.species.len() {
            if sim.catalog.species[s].is_animal() && sim.global_pop(s) > 0 && sim.sat_cnt[s] > 0 {
                let sat = sim.sat_sum[s] as f64 / sim.sat_cnt[s] as f64 / 10.24;
                if sat < 60.0 { print!(" [{}{:.0}%]", sim.catalog.species[s].key, sat); }
            }
        }
        println!();
        }
        for v in sim.sat_sum.iter_mut() { *v = 0; }
        for v in sim.sat_cnt.iter_mut() { *v = 0; }
        if false {
            println!("== year {} ==", year);
            for k in keys {
                if let Some(si) = sim.catalog.species.iter().position(|x| x.key == k) {
                    let max_sp = sim.cfg.max_species;
                    let mut regs=0; let mut sum_suit=0u64; let mut sum_k=0u64; let mut sum_pop=0u64; let mut sum_vegq=0u64;
                    for r in 0..sim.world.n_regions {
                        let b = r*max_sp; let p = sim.pop[b+si] as u64; if p==0 { continue; }
                        regs+=1; sum_pop+=p;
                        let suit = sim.world.reg_suit[b+si] as u64; sum_suit+=suit;
                        let k = (sim.world.reg_land[r] as u64 * sim.catalog.species[si].max_density_q8 as u64 * suit)>>10; sum_k+=k;
                        sum_vegq += sim.world.reg_veg_q8[r] as u64;
                    }
                    let sat = if sim.sat_cnt[si]>0 { sim.sat_sum[si] as f64 / sim.sat_cnt[si] as f64 / 10.24 } else { -1.0 };
                    println!("  {:<14} pop={:>5} regions={:>3} mean_suit={:.2} pop/K={:.2} sat={:.0}%", k, sim.global_pop(si), regs, if regs>0 {sum_suit as f64/regs as f64/1024.0} else {0.0}, if sum_k>0 {sum_pop as f64/sum_k as f64} else {0.0}, sat);
                }
            }
        }
    }
}
