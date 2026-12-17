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
        if year == 20 {
            let max_sp = sim.cfg.max_species;
            for key in ["pred_wolf","pred_fox","pred_lynx","pred_eagle","pred_owl","pred_snake"] {
                if let Some(si) = sim.catalog.species.iter().position(|x| x.key == key) {
                    let sp = sim.catalog.species[si].clone();
                    let mut regs=0; let mut sum_avail=0f64; let mut sum_dem=0f64; let mut zero=0; let mut sum_sat=0f64; let mut sum_pop=0f64;
                    for r in 0..sim.world.n_regions {
                        let base = r*max_sp; let n = sim.pop[base+si] as u64; if n==0 { continue; }
                        regs+=1; sum_pop += n as f64/256.0;
                        let mut avail=0u64;
                        for &(q,pref) in &sp.prey { let nq = sim.pop[base+q as usize] as u64; let def = sim.catalog.species[q as usize].defense_q10 as u64; let eff = (pref as u64)*(1024-def.min(1024))>>10; avail += (nq*eff)>>8; }
                        if avail==0 { zero+=1; }
                        let enc = avail*sp.attack_q10 as u64>>10;
                        let demand = n*sp.predation_q10 as u64>>10;
                        sum_avail += avail as f64/256.0; sum_dem += demand as f64/256.0;
                        sum_sat += if enc+demand>0 { enc as f64/(enc+demand) as f64 } else { 1.0 };
                    }
                    println!("  dbg {} regs={} mean_pop={:.2} mean_prey_equiv={:.2} mean_demand={:.3} mean_sat={:.2} zero_prey_regs={}", key, regs, sum_pop/regs.max(1) as f64, sum_avail/regs.max(1) as f64, sum_dem/regs.max(1) as f64, sum_sat/regs.max(1) as f64, zero);
                }
            }
        }
        if year == 20 {
            let max_sp = sim.cfg.max_species;
            let fox = sim.catalog.species.iter().position(|x| x.key == "pred_fox").unwrap();
            let hare = sim.catalog.species.iter().position(|x| x.key == "herb_hare").unwrap();
            let vole = sim.catalog.species.iter().position(|x| x.key == "herb_vole").unwrap();
            let mut fox_ok=0; let mut fox_ok_prey=0; let mut hare_regs=0; let mut hare_fox=0; let mut hare_fox_ok=0; let mut suit_sum=0u64;
            for r in 0..sim.world.n_regions {
                let base = r*max_sp;
                let suit = sim.world.reg_suit[base+fox] as u64;
                let fp = sim.pop[base+fox]; let hp = sim.pop[base+hare]; let vp = sim.pop[base+vole];
                if suit>=384 { fox_ok+=1; suit_sum+=suit; if hp>0||vp>0 { fox_ok_prey+=1; } }
                if hp>0 { hare_regs+=1; if fp>0 { hare_fox+=1; } if suit>=384 { hare_fox_ok+=1; } }
            }
            println!("  dbg fox: regions_suit>=384={} of_which_with_hare_or_vole={} mean_suit={:.2}; hare_regions={} hare_regions_with_fox={} hare_regions_with_fox_suit_ok={}", fox_ok, fox_ok_prey, suit_sum as f64/fox_ok.max(1) as f64/1024.0, hare_regs, hare_fox, hare_fox_ok);
            // hare region suit for fox distribution
            let mut hs=Vec::new();
            for r in 0..sim.world.n_regions { let base=r*max_sp; if sim.pop[base+hare]>0 { hs.push(sim.world.reg_suit[base+fox]); } }
            hs.sort_unstable(); if !hs.is_empty() { println!("  dbg hare-region fox suit: min={} p50={} max={}", hs[0], hs[hs.len()/2], hs[hs.len()-1]); }
        }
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
    let last = sim.series.last().unwrap();
    let mut v: Vec<(u32,String)> = Vec::new();
    for s in 0..sim.catalog.species.len() { if sim.catalog.species[s].is_animal() && last.species_pop[s] > 0 { v.push((last.species_pop[s], sim.catalog.species[s].key.clone())); } }
    v.sort_unstable_by(|a,b| b.0.cmp(&a.0));
    println!("final pops: {:?}", v);
}
