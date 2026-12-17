//! 基准、稳定性场景与自测（占位，稍后填充）。

use crate::eco::{EcoConfig, EcoSim};
use crate::metrics;

pub fn quick_probe() {
    let cfg = EcoConfig::standard(135, 256, 32);
    let mut sim = EcoSim::new(cfg);
    let t0 = std::time::Instant::now();
    for _ in 0..20000 {
        sim.step();
    }
    let el = t0.elapsed();
    println!(
        "quick_probe: 20000 ticks in {:.2} ms ({:.1} us/tick)",
        el.as_secs_f64() * 1000.0,
        el.as_secs_f64() * 1e6 / 20000.0
    );
    for y in sim.series.iter().step_by(10) {
        println!(
            "year {:>3} alive={:>2} total={:>7} herb={:>7} pred={:>6} omni={:>6} dec={:>6} veg={:.1} cover={:.1}% npp={} ext_l={}",
            y.year,
            y.alive_species,
            y.total_animals,
            y.herb,
            y.pred,
            y.omni,
            y.dec,
            y.veg_mean_q8 as f64 / 256.0,
            y.veg_cover_permille as f64 / 10.0,
            y.npp_sum,
            y.extinctions_local
        );
    }
    let s = metrics::summarize(&sim, 10);
    print!("{}", metrics::format_summary(&s));
}
