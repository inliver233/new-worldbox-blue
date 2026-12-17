//! 时间序列统计与稳定性摘要（报告层；允许 f64，仅用于显示与分析，不进入模拟状态或 world_hash）。

use crate::eco::EcoSim;
use crate::species::Guild;

#[derive(Clone, Debug, Default)]
pub struct SeriesStats {
    pub n: usize,
    pub mean: f64,
    pub min: f64,
    pub max: f64,
    pub std: f64,
    pub rel_amplitude: f64,
    pub period_years: Option<f64>,
    pub period_method: &'static str,
}

pub fn basic_stats(v: &[f64]) -> (f64, f64, f64, f64, f64) {
    if v.is_empty() {
        return (0.0, 0.0, 0.0, 0.0, 0.0);
    }
    let n = v.len() as f64;
    let mean = v.iter().sum::<f64>() / n;
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for &x in v {
        if x < min {
            min = x;
        }
        if x > max {
            max = x;
        }
    }
    let var = v.iter().map(|&x| (x - mean) * (x - mean)).sum::<f64>() / n;
    let std = var.sqrt();
    let rel_amp = if mean > 0.0 { (max - min) / mean } else { 0.0 };
    (mean, min, max, std, rel_amp)
}

/// 去均值后自相关第一个局部峰（lag ≥ 2）→ 周期（年）；无峰返回 None。
pub fn autocorr_period(v: &[f64], max_lag: usize) -> Option<f64> {
    let n = v.len();
    if n < 12 {
        return None;
    }
    let mean = v.iter().sum::<f64>() / n as f64;
    let d: Vec<f64> = v.iter().map(|&x| x - mean).collect();
    let var: f64 = d.iter().map(|&x| x * x).sum::<f64>();
    if var <= 1e-9 {
        return None;
    }
    let max_lag = max_lag.min(n / 2).max(3);
    let mut ac = Vec::with_capacity(max_lag + 1);
    for lag in 0..=max_lag {
        let mut s = 0.0;
        for i in 0..(n - lag) {
            s += d[i] * d[i + lag];
        }
        ac.push(s / var);
    }
    // 从 lag=1 开始找局部峰（ac[lag] > ac[lag-1] && ac[lag] >= ac[lag+1] && ac[lag] > 0.05）
    for lag in 2..max_lag {
        if ac[lag] > ac[lag - 1] && ac[lag] >= ac[lag + 1] && ac[lag] > 0.05 {
            // 抛物线插值细化
            let denom = ac[lag - 1] - 2.0 * ac[lag] + ac[lag + 1];
            let shift = if denom.abs() > 1e-9 {
                0.5 * (ac[lag - 1] - ac[lag + 1]) / denom
            } else {
                0.0
            };
            return Some(lag as f64 + shift.clamp(-0.5, 0.5));
        }
    }
    None
}

/// 去均值后过零（均值线穿越）间隔估计周期（年）。
pub fn zerocross_period(v: &[f64]) -> Option<f64> {
    let n = v.len();
    if n < 8 {
        return None;
    }
    let mean = v.iter().sum::<f64>() / n as f64;
    let mut crossings = 0usize;
    let mut prev = v[0] - mean;
    for &x in &v[1..] {
        let cur = x - mean;
        if (prev <= 0.0 && cur > 0.0) || (prev >= 0.0 && cur < 0.0) {
            crossings += 1;
        }
        prev = cur;
    }
    if crossings >= 2 {
        Some(2.0 * (n as f64 - 1.0) / crossings as f64)
    } else {
        None
    }
}

pub fn series_stats(v: &[f64]) -> SeriesStats {
    let (mean, min, max, std, rel_amplitude) = basic_stats(v);
    let ac = autocorr_period(v, 40);
    let (period_years, period_method) = if let Some(p) = ac {
        (Some(p), "autocorr")
    } else if let Some(p) = zerocross_period(v) {
        (Some(p), "zerocross")
    } else {
        (None, "none")
    };
    SeriesStats {
        n: v.len(),
        mean,
        min,
        max,
        std,
        rel_amplitude,
        period_years,
        period_method,
    }
}

#[derive(Clone, Debug)]
pub struct StabilitySummary {
    pub years: usize,
    pub skip_years: usize,
    pub alive_end: u16,
    pub alive_min: u16,
    pub alive_max: u16,
    pub alive_mean: f64,
    pub ever_alive_animals: usize,
    pub global_extinctions: Vec<(u32, String)>,
    pub extinctions_local: u64,
    pub recolonizations: u64,
    pub total: SeriesStats,
    pub herb: SeriesStats,
    pub pred: SeriesStats,
    pub omni: SeriesStats,
    pub dec: SeriesStats,
    pub veg_mean_q8: SeriesStats,
    pub tree_mean_q8: SeriesStats,
    pub veg_cover_permille: SeriesStats,
    pub npp_sum: SeriesStats,
    pub dominant_share_max_q10: u16,
    pub dominant_share_mean_q10: u16,
    pub persistent_species: usize,
    pub extinct_species_keys: Vec<String>,
    pub alive_species_keys: Vec<String>,
    pub per_species_mean: Vec<(String, Guild, f64)>,
    pub evo_events: u64,
    pub evo_new_species: u64,
    pub evo_culled: u64,
}

/// 对 `sim.series` 做稳态窗口（跳过前 `skip_years` 年）统计。
pub fn summarize(sim: &EcoSim, skip_years: usize) -> StabilitySummary {
    let ser = &sim.series;
    let years = ser.len();
    let skip = skip_years.min(years.saturating_sub(1));
    let win = &ser[skip..];
    let f = |v: Vec<u64>| -> Vec<f64> { v.into_iter().map(|x| x as f64).collect() };

    let alive: Vec<f64> = win.iter().map(|s| s.alive_species as f64).collect();
    let (alive_mean, _, _, _, _) = basic_stats(&alive);
    let alive_min = win.iter().map(|s| s.alive_species).min().unwrap_or(0);
    let alive_max = win.iter().map(|s| s.alive_species).max().unwrap_or(0);
    let alive_end = ser.last().map(|s| s.alive_species).unwrap_or(0);

    let n_sp = sim.catalog.species.len();
    let mut per_species_mean = Vec::new();
    let mut persistent_species = 0usize;
    let mut alive_species_keys = Vec::new();
    let mut extinct_species_keys = Vec::new();
    for s in 0..n_sp {
        let g = sim.catalog.species[s].guild;
        if !g.is_animal() {
            continue;
        }
        if !sim.ever_alive[s] {
            continue;
        }
        let pops: Vec<f64> = win.iter().map(|y| y.species_pop[s] as f64).collect();
        let (m, _, _, _, _) = basic_stats(&pops);
        per_species_mean.push((sim.catalog.species[s].key.clone(), g, m));
        let present = pops.iter().filter(|&&p| p > 0.0).count();
        if present * 5 >= pops.len() * 4 {
            persistent_species += 1;
        }
        let end_pop = ser.last().map(|y| y.species_pop[s]).unwrap_or(0);
        if end_pop > 0 {
            alive_species_keys.push(sim.catalog.species[s].key.clone());
        } else {
            extinct_species_keys.push(sim.catalog.species[s].key.clone());
        }
    }
    let ever_alive_animals = (0..n_sp)
        .filter(|&s| sim.catalog.species[s].guild.is_animal() && sim.ever_alive[s])
        .count();
    let global_extinctions: Vec<(u32, String)> = sim
        .year_extinct_global
        .iter()
        .map(|&(y, s)| {
            (
                y,
                sim.catalog
                    .species
                    .get(s as usize)
                    .map(|sp| sp.key.clone())
                    .unwrap_or_else(|| format!("sp{s}")),
            )
        })
        .collect();

    let total = series_stats(&f(win.iter().map(|s| s.total_animals).collect()));
    let herb = series_stats(&f(win.iter().map(|s| s.herb).collect()));
    let pred = series_stats(&f(win.iter().map(|s| s.pred).collect()));
    let omni = series_stats(&f(win.iter().map(|s| s.omni).collect()));
    let dec = series_stats(&f(win.iter().map(|s| s.dec).collect()));
    let veg_mean_q8 = series_stats(&f(win.iter().map(|s| s.veg_mean_q8).collect()));
    let tree_mean_q8 = series_stats(&f(win.iter().map(|s| s.tree_mean_q8).collect()));
    let veg_cover_permille = series_stats(&f(win.iter().map(|s| s.veg_cover_permille).collect()));
    let npp_sum = series_stats(&f(win.iter().map(|s| s.npp_sum).collect()));
    let dom_max = win.iter().map(|s| s.dominant_share_q10).max().unwrap_or(0);
    let dom_mean = if win.is_empty() {
        0
    } else {
        (win.iter().map(|s| s.dominant_share_q10 as u64).sum::<u64>() / win.len() as u64) as u16
    };

    StabilitySummary {
        years,
        skip_years: skip,
        alive_end,
        alive_min,
        alive_max,
        alive_mean,
        ever_alive_animals,
        global_extinctions,
        extinctions_local: sim.extinctions_local,
        recolonizations: sim.recolonizations,
        total,
        herb,
        pred,
        omni,
        dec,
        veg_mean_q8,
        tree_mean_q8,
        veg_cover_permille,
        npp_sum,
        dominant_share_max_q10: dom_max,
        dominant_share_mean_q10: dom_mean,
        persistent_species,
        extinct_species_keys,
        alive_species_keys,
        per_species_mean,
        evo_events: sim.evo_events,
        evo_new_species: sim.evo_new_species,
        evo_culled: sim.evo_culled,
    }
}

fn fmt_series(name: &str, s: &SeriesStats) -> String {
    let per = match s.period_years {
        Some(p) => format!("{:.1}y({})", p, s.period_method),
        None => "n/a".to_string(),
    };
    format!(
        "  {name:<10} mean={:.1} min={:.1} max={:.1} std={:.1} rel_amp={:.2} period={per}",
        s.mean, s.min, s.max, s.std, s.rel_amplitude
    )
}

pub fn format_summary(s: &StabilitySummary) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "years={} window_skip={} alive_end={} alive_min={} alive_max={} alive_mean={:.1} ever_alive_animals={} persistent_species={} (>=80% window)\n",
        s.years, s.skip_years, s.alive_end, s.alive_min, s.alive_max, s.alive_mean, s.ever_alive_animals, s.persistent_species
    ));
    out.push_str(&format!(
        "extinctions_local={} extinctions_global={} recolonizations={} dominant_share_max={:.2} dominant_share_mean={:.2}\n",
        s.extinctions_local,
        s.global_extinctions.len(),
        s.recolonizations,
        s.dominant_share_max_q10 as f64 / 1024.0,
        s.dominant_share_mean_q10 as f64 / 1024.0
    ));
    out.push_str(&format!(
        "alive_species_end=[{}]\n",
        s.alive_species_keys.join(",")
    ));
    out.push_str(&format!(
        "extinct_species=[{}]\n",
        s.extinct_species_keys.join(",")
    ));
    out.push_str(&format!(
        "evo: events={} new_species={} culled={}\n",
        s.evo_events, s.evo_new_species, s.evo_culled
    ));
    out.push_str(&fmt_series("total", &s.total));
    out.push('\n');
    out.push_str(&fmt_series("herb", &s.herb));
    out.push('\n');
    out.push_str(&fmt_series("pred", &s.pred));
    out.push('\n');
    out.push_str(&fmt_series("omni", &s.omni));
    out.push('\n');
    out.push_str(&fmt_series("decomp", &s.dec));
    out.push('\n');
    out.push_str(&fmt_series("veg_mean", &s.veg_mean_q8));
    out.push('\n');
    out.push_str(&fmt_series("tree_mean", &s.tree_mean_q8));
    out.push('\n');
    out.push_str(&fmt_series("veg_cover", &s.veg_cover_permille));
    out.push('\n');
    out.push_str(&fmt_series("npp_sum", &s.npp_sum));
    out.push('\n');
    out
}
