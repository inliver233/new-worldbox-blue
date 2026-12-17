//! 性能基准（µs 级；3 次完整运行由外部 `results/run{1,2,3}.txt` 取中位；内部每项多次重复取中位/分位）。

use std::time::Instant;

use crate::integrate::{BG_PERIOD, INTEGRATE_PERIOD, catch_up, catch_up_exact, integrate_block, phase_for};
use crate::model::{Group, SimMode, init_world, step_active};
use crate::zone::{HysteresisResult, hysteresis_bench};

pub fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() as f64 * p).ceil() as usize).saturating_sub(1).min(sorted.len() - 1);
    sorted[idx]
}

pub fn median(sorted: &[f64]) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[sorted.len() / 2]
}

#[derive(Clone, Debug)]
pub struct ActiveBench {
    pub groups: usize,
    pub ticks: usize,
    pub median_us: f64,
    pub p95_us: f64,
    pub mean_us: f64,
    pub ns_per_group: f64,
}

/// ① Active 全量精算每 tick 耗时：N 个 group，每个 tick 调 `step_active`。
pub fn bench_active(groups: usize, ticks: usize, repeats: usize, seed: u64) -> ActiveBench {
    let mut samples = Vec::with_capacity(ticks * repeats);
    for r in 0..repeats {
        let mut gs = init_world(groups, seed.wrapping_add(r as u64 * 7919));
        // 预热 32 tick（不计时）
        for t in 1..=32u64 {
            for g in gs.iter_mut() {
                step_active(g, t, seed);
                g.last_tick = t;
            }
        }
        for t in 33..(33 + ticks as u64) {
            let start = Instant::now();
            for g in gs.iter_mut() {
                step_active(g, t, seed);
                g.last_tick = t;
            }
            let us = start.elapsed().as_secs_f64() * 1e6;
            samples.push(us);
        }
    }
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mean = samples.iter().sum::<f64>() / samples.len() as f64;
    let med = median(&samples);
    ActiveBench {
        groups,
        ticks,
        median_us: med,
        p95_us: percentile(&samples, 0.95),
        mean_us: mean,
        ns_per_group: med * 1000.0 / groups as f64,
    }
}

#[derive(Clone, Debug)]
pub struct BgSweepBench {
    pub groups: usize,
    pub n: u64,
    pub median_us: f64,
    pub p95_us: f64,
    pub ns_per_group: f64,
}

/// ②a Background 闭式积分「全量单 tick 扫一遍」最坏情形：N 个 group 全部 `apply_f_n(n)`。
pub fn bench_bg_full_sweep(groups: usize, n: u64, repeats: usize, seed: u64) -> BgSweepBench {
    let mut gs: Vec<Group> = init_world(groups, seed);
    for g in gs.iter_mut() {
        g.mode = SimMode::Background;
    }
    // 预热
    for g in gs.iter_mut() {
        crate::integrate::apply_f_n(g, n, seed);
    }
    let mut samples = Vec::with_capacity(repeats);
    for _ in 0..repeats {
        let start = Instant::now();
        for g in gs.iter_mut() {
            crate::integrate::apply_f_n(g, n, seed);
        }
        samples.push(start.elapsed().as_secs_f64() * 1e6);
    }
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let med = median(&samples);
    BgSweepBench { groups, n, median_us: med, p95_us: percentile(&samples, 0.95), ns_per_group: med * 1000.0 / groups as f64 }
}

#[derive(Clone, Debug)]
pub struct BgStaggeredBench {
    pub groups: usize,
    pub period: u64,
    pub ticks: usize,
    pub units_per_tick: usize,
    pub median_us: f64,
    pub p95_us: f64,
    pub mean_us: f64,
    pub ns_per_unit: f64,
    pub total_integrations: u64,
}

/// ②b Background 错相推进（相位分组存储）：每 tick 只处理 `(tick + phase(id, period)) % period == 0` 的 1/period 单位，
/// 用 `integrate_block(..., period)`（含到期离散事件）。测得每 tick 摊销成本。
pub fn bench_bg_staggered(groups: usize, period: u64, ticks: usize, repeats: usize, seed: u64) -> BgStaggeredBench {
    let mut samples = Vec::with_capacity(ticks * repeats);
    let mut total_integrations = 0u64;
    let mut units_per_tick = 0usize;
    for r in 0..repeats {
        let mut gs = init_world(groups, seed.wrapping_add(r as u64 * 104729));
        for g in gs.iter_mut() {
            g.mode = SimMode::Background;
        }
        // 相位分桶（一次性构建，不计入 per-tick）
        let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); period as usize];
        for (i, g) in gs.iter().enumerate() {
            buckets[phase_for(g.id, period) as usize].push(i);
        }
        let mut tick: u64 = 1;
        // 预热 40 tick
        for _ in 0..40 {
            // 到期条件：(tick + phase) % period == 0 ⇔ phase == (period - tick%period) % period
            let phase_idx = ((period - (tick % period)) % period) as usize;
            for &i in &buckets[phase_idx] {
                integrate_block(&mut gs[i], tick, seed, period);
            }
            tick += 1;
        }
        for _ in 0..ticks {
            let phase_idx = ((period - (tick % period)) % period) as usize;
            let start = Instant::now();
            let mut count = 0usize;
            for &i in &buckets[phase_idx] {
                integrate_block(&mut gs[i], tick, seed, period);
                count += 1;
            }
            let us = start.elapsed().as_secs_f64() * 1e6;
            samples.push(us);
            units_per_tick = count;
            total_integrations += count as u64;
            tick += 1;
        }
    }
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let med = median(&samples);
    let mean = samples.iter().sum::<f64>() / samples.len() as f64;
    BgStaggeredBench {
        groups,
        period,
        ticks,
        units_per_tick,
        median_us: med,
        p95_us: percentile(&samples, 0.95),
        mean_us: mean,
        ns_per_unit: if units_per_tick > 0 { med * 1000.0 / units_per_tick as f64 } else { 0.0 },
        total_integrations,
    }
}

#[derive(Clone, Debug)]
pub struct CatchUpBench {
    pub groups: usize,
    pub n: u64,
    pub repeats: usize,
    pub median_us_total: f64,
    pub us_per_group: f64,
    pub intervals_per_group: f64,
    pub events_per_group: f64,
    pub exact_median_us_total: Option<f64>,
    /// Background 折叠分段（period=40）的 catch_up 耗时对照。
    pub period40_median_us_total: Option<f64>,
}

/// ③ catch_up 1,000 单位从 Background 切回 Loaded 的耗时（integrated=true 闭式 F_n；可选对照 exact）。
pub fn bench_catchup(groups: usize, n: u64, repeats: usize, with_exact: bool, seed: u64) -> CatchUpBench {
    let mut samples = Vec::with_capacity(repeats);
    let mut intervals_sum = 0u64;
    let mut events_sum = 0u64;
    for r in 0..repeats {
        let mut gs = init_world(groups, seed.wrapping_add(r as u64 * 15485863));
        for g in gs.iter_mut() {
            g.mode = SimMode::Background;
            g.last_tick = 0;
        }
        let start = Instant::now();
        for g in gs.iter_mut() {
            if let Some(rec) = catch_up(g, n, seed) {
                intervals_sum += rec.intervals as u64;
                events_sum += rec.events as u64;
            }
        }
        samples.push(start.elapsed().as_secs_f64() * 1e6);
    }
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let med = median(&samples);
    let exact_median = if with_exact {
        let mut s2 = Vec::with_capacity(repeats);
        for r in 0..repeats {
            let mut gs = init_world(groups, seed.wrapping_add(r as u64 * 32452843));
            for g in gs.iter_mut() {
                g.mode = SimMode::Background;
                g.last_tick = 0;
            }
            let start = Instant::now();
            for g in gs.iter_mut() {
                let _ = catch_up_exact(g, n, seed);
            }
            s2.push(start.elapsed().as_secs_f64() * 1e6);
        }
        s2.sort_by(|a, b| a.partial_cmp(b).unwrap());
        Some(median(&s2))
    } else {
        None
    };
    let period40_median = if n >= BG_PERIOD {
        let mut s3 = Vec::with_capacity(repeats);
        for r in 0..repeats {
            let mut gs = init_world(groups, seed.wrapping_add(r as u64 * 49979687));
            for g in gs.iter_mut() {
                g.mode = SimMode::Background;
                g.last_tick = 0;
            }
            let start = Instant::now();
            for g in gs.iter_mut() {
                integrate_block(g, n, seed, BG_PERIOD);
            }
            s3.push(start.elapsed().as_secs_f64() * 1e6);
        }
        s3.sort_by(|a, b| a.partial_cmp(b).unwrap());
        Some(median(&s3))
    } else {
        None
    };
    let denom = (groups * repeats) as f64;
    CatchUpBench {
        groups,
        n,
        repeats,
        median_us_total: med,
        us_per_group: med / groups as f64,
        intervals_per_group: intervals_sum as f64 / denom,
        events_per_group: events_sum as f64 / denom,
        exact_median_us_total: exact_median,
        period40_median_us_total: period40_median,
    }
}

/// ④ 迟滞防抖：固定 1,000 单位、10,000 tick、检查周期 8，扫描不同噪声翻转周期。
pub fn bench_hysteresis_suite(groups: usize, ticks: u64, check_period: u64) -> Vec<HysteresisResult> {
    let mut out = Vec::new();
    for &tp in &[8u64, 16, 32, 64] {
        out.push(hysteresis_bench(groups, ticks, tp, check_period));
    }
    out
}

pub fn consts_summary() -> String {
    format!(
        "INTEGRATE_PERIOD={} BG_PERIOD={} SETTLED_PERIOD={} size_of::<Group>()={}B",
        INTEGRATE_PERIOD,
        BG_PERIOD,
        crate::integrate::SETTLED_PERIOD,
        std::mem::size_of::<Group>()
    )
}
