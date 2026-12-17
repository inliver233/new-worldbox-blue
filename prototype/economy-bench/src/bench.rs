//! 基准、自检与结果格式化。
//!
//! 口径：
//! - 每 tick 计时用 `Instant::now()` 包裹 `Sim::tick_timed`（含计时器自身约 30–60 ns 开销）；
//! - 经济周期（40 tick）单次耗时单独记录（市场结算+消费+贸易+规划+税/稳定度）；
//! - 价格指标在稳态窗口（跳过前 `warmup = planned_cycles/5` 个周期）采样；
//! - 报告层的 µs/ms 换算用 f64 只做显示，不进入模拟/裁决。

use std::time::{Duration, Instant};

use crate::goods::*;
use crate::market::*;
use crate::sim::*;
use crate::stats::*;

#[derive(Clone, Copy, Debug)]
pub struct ScenarioSpec {
    pub name: &'static str,
    pub settlements: usize,
    pub pop: u32,
    pub ticks: u32,
    pub time_cap_ms: u64,
}

pub const SCENARIOS: [ScenarioSpec; 4] = [
    ScenarioSpec {
        name: "s2_p200",
        settlements: 2,
        pop: 200,
        ticks: 100_000,
        time_cap_ms: 1000,
    },
    ScenarioSpec {
        name: "s4_p600",
        settlements: 4,
        pop: 600,
        ticks: 100_000,
        time_cap_ms: 1000,
    },
    ScenarioSpec {
        name: "s8_p1200",
        settlements: 8,
        pop: 1200,
        ticks: 100_000,
        time_cap_ms: 1000,
    },
    ScenarioSpec {
        name: "s8_p2000",
        settlements: 8,
        pop: 2000,
        ticks: 100_000,
        time_cap_ms: 1000,
    },
];

pub const SEED: u64 = 0x5EED_E0C0_0001_0001;

#[derive(Clone, Debug)]
pub struct DeterminismResult {
    pub ticks: u32,
    pub bytes: usize,
    pub hash_a: u64,
    pub hash_b: u64,
    pub identical: bool,
    pub different_seed_differs: bool,
    pub conservation_ok: bool,
}

#[derive(Clone, Debug)]
pub struct ScenarioResult {
    pub spec: ScenarioSpec,
    pub ticks_run: u32,
    pub wall_ms: f64,
    pub tick: TimingSummary,
    pub econ: TimingSummary,
    pub determinism: DeterminismResult,
    pub conservation_ok: bool,
    pub metrics: Metrics,
    pub trade_units: u64,
    pub trade_count: u64,
    pub trade_value_q12: i64,
    pub tax_assessed_q12: i64,
    pub tax_collected_q12: i64,
    pub tax_written_off_q12: i64,
    pub tax_entries: u64,
    pub final_state_hash: u64,
    pub final_bytes: usize,
    pub final_stock_ratio_permille: Vec<(String, i64)>, // (good, final total stock / total target)
}

/// 200 市场 × 8 活跃商品（蓝图 08 §2B `bench_price_200x8`，目标 < 0.08 ms）与 200×16 全商品。
#[derive(Clone, Debug)]
pub struct PriceMicroResult {
    pub markets: usize,
    pub goods: usize,
    pub sweeps: usize,
    pub total_ns: u128,
    pub per_sweep_ns: f64,
}

/// 冲击—恢复基准结果：歉收（结算 0 损失 80% 食物库存）后食物综合价格响应与收敛。
#[derive(Clone, Debug)]
pub struct ShockResult {
    pub settlement: usize,
    pub shock_pct_permille: i32,
    pub lost_units: i64,
    pub pre_ratio_permille: i64,
    pub peak_ratio_permille: i64,
    pub peak_cycle_offset: i64,
    pub recovery_cycles: i64,
    pub post_last50_ratio_permille: i64,
    pub stockout_cycles: i64,
    pub stockout_units: i64,
    pub food_stock_pre: i32,
    pub food_stock_min: i32,
    pub grain_peak_ratio_permille: i64,
    pub bread_peak_ratio_permille: i64,
    pub conservation_ok: bool,
    /// 冲击后抽样时间线：(周期偏移, 食物综合价格‰ of base)
    pub timeline: Vec<(u32, i64)>,
}

fn food_price_ratio_permille(sim: &Sim, sidx: usize) -> i64 {
    let m = &sim.settlements[sidx].market;
    let mut num = 0i64;
    let mut den = 0i64;
    for &(g, share) in &FOOD_GOODS {
        num += m.price[g] as i64 * 1000 * share as i64 / BASE_PRICE_Q12[g as usize] as i64;
        den += share as i64;
    }
    num / den
}

fn food_stock(sim: &Sim, sidx: usize) -> i32 {
    let m = &sim.settlements[sidx].market;
    FOOD_GOODS.iter().map(|&(g, _)| m.stock[g]).sum()
}

/// 冲击—恢复：4 聚落/600 人口，先稳态 500 周期，再对结算 0 歉收 80%（Grain/Bread/Fish/Meat），
/// 随后 500 周期记录食物综合价格（相对基准价，‰）与缺货。
pub fn run_shock(seed: u64) -> ShockResult {
    let pre_cycles = 500u32;
    let post_cycles = 500u32;
    let cfg = SimConfig::new(seed, 4, 600, (pre_cycles + post_cycles) * CYCLE_TICKS);
    let mut sim = Sim::new(cfg);
    for _ in 0..pre_cycles * CYCLE_TICKS {
        sim.tick();
    }
    let pre_ratio = food_price_ratio_permille(&sim, 0);
    let food_stock_pre = food_stock(&sim, 0);
    let lost = sim.shock_harvest(0, 800);
    // 疫病：前 100 个周期仅 20% 工人在岗，随后恢复全员
    sim.shock_workers(0, 200);
    let mut ratios: Vec<i64> = Vec::with_capacity(post_cycles as usize);
    let mut grain_ratios: Vec<i64> = Vec::with_capacity(post_cycles as usize);
    let mut bread_ratios: Vec<i64> = Vec::with_capacity(post_cycles as usize);
    let mut min_stock = food_stock(&sim, 0);
    let mut stockout_cycles = 0i64;
    let mut stockout_units = 0i64;
    let mut timeline: Vec<(u32, i64)> = Vec::new();
    let mut prev_unmet = sim.metrics.food_unmet_units;
    let mut prev_stockout = sim.metrics.stockout_cycles;
    for pc in 0..post_cycles {
        if pc == 100 {
            sim.shock_workers(0, 1000);
        }
        for _ in 0..CYCLE_TICKS {
            sim.tick();
        }
        ratios.push(food_price_ratio_permille(&sim, 0));
        let m = &sim.settlements[0].market;
        grain_ratios.push(m.price[GRAIN] as i64 * 1000 / BASE_PRICE_Q12[GRAIN as usize] as i64);
        bread_ratios.push(m.price[BREAD] as i64 * 1000 / BASE_PRICE_Q12[BREAD as usize] as i64);
        if matches!(
            pc,
            0 | 10 | 25 | 50 | 75 | 99 | 100 | 110 | 125 | 150 | 200 | 300 | 400 | 499
        ) {
            timeline.push((pc + 1, *ratios.last().unwrap()));
        }
        min_stock = min_stock.min(food_stock(&sim, 0));
        let du = sim.metrics.food_unmet_units - prev_unmet;
        prev_unmet = sim.metrics.food_unmet_units;
        stockout_units += du as i64;
        let ds = sim.metrics.stockout_cycles - prev_stockout;
        prev_stockout = sim.metrics.stockout_cycles;
        stockout_cycles += ds as i64;
    }
    let peak = ratios.iter().copied().max().unwrap_or(0);
    let peak_idx = ratios.iter().position(|&v| v == peak).unwrap_or(0) as i64;
    let grain_peak = grain_ratios.iter().copied().max().unwrap_or(0);
    let bread_peak = bread_ratios.iter().copied().max().unwrap_or(0);
    // 恢复：价格回到 pre ± 5% 且连续 5 个周期
    let mut recovery: i64 = -1;
    for i in 0..ratios.len() {
        let ok = (i..(i + 5).min(ratios.len())).all(|j| (ratios[j] - pre_ratio).abs() <= 50);
        if ok && i + 5 <= ratios.len() {
            recovery = (i + 1) as i64;
            break;
        }
    }
    let tail_n = 50.min(ratios.len());
    let tail = &ratios[ratios.len() - tail_n..];
    let post_last50 = tail.iter().sum::<i64>() / tail_n as i64;
    ShockResult {
        settlement: 0,
        shock_pct_permille: 800,
        lost_units: lost,
        pre_ratio_permille: pre_ratio,
        peak_ratio_permille: peak,
        peak_cycle_offset: peak_idx + 1,
        recovery_cycles: recovery,
        post_last50_ratio_permille: post_last50,
        stockout_cycles,
        stockout_units,
        food_stock_pre,
        food_stock_min: min_stock,
        grain_peak_ratio_permille: grain_peak,
        bread_peak_ratio_permille: bread_peak,
        conservation_ok: sim.check_conservation().is_ok(),
        timeline,
    }
}

pub fn print_shock(r: &ShockResult) {
    println!();
    println!(
        "== SHOCK 歉收+疫病—恢复（4 聚落/600 人口；结算 0 损失 80% 食物库存 + 前 100 周期仅 20% 工人在岗；前 500 周期稳态，后 500 周期观察） =="
    );
    println!(
        "lost_units={} food_stock: pre={} min={}  food_price_ratio(‰ of base): pre={} peak={} (+{} 周期) grain_peak={} bread_peak={} 恢复(±5%×5周期)={} 周期  post_last50={}",
        r.lost_units,
        r.food_stock_pre,
        r.food_stock_min,
        r.pre_ratio_permille,
        r.peak_ratio_permille,
        r.peak_cycle_offset,
        r.grain_peak_ratio_permille,
        r.bread_peak_ratio_permille,
        if r.recovery_cycles < 0 {
            -1
        } else {
            r.recovery_cycles
        },
        r.post_last50_ratio_permille
    );
    println!(
        "post-shock stockout_cycles={} stockout_units={} conservation={}",
        r.stockout_cycles, r.stockout_units, r.conservation_ok
    );
    let tl: Vec<String> = r
        .timeline
        .iter()
        .map(|(c, v)| format!("c{c}:{v}‰"))
        .collect();
    println!("timeline(食物综合价格‰ of base): {}", tl.join(" "));
}

pub fn bench_price_micro(markets: usize, goods: usize, sweeps: usize) -> PriceMicroResult {
    // 固定输入（无随机）：模拟 200 个市场的供需快照
    let mut price = vec![4096i32; markets * goods];
    let mut ema = vec![4096i32; markets * goods];
    let mut conf = vec![2048i32; markets * goods];
    let mut exp_pb = vec![2048u16; markets * goods];
    let mut supply = vec![0i64; markets * goods];
    let mut demand = vec![0i64; markets * goods];
    for m in 0..markets {
        for g in 0..goods {
            let idx = m * goods + g;
            supply[idx] = ((m * 37 + g * 13) % 200 + 50) as i64;
            demand[idx] = ((m * 53 + g * 29) % 200 + 50) as i64;
            price[idx] = 4096 + ((m * 11 + g * 7) % 1024) as i32;
        }
    }
    let mut acc: i64 = 0;
    let t0 = Instant::now();
    for _ in 0..sweeps {
        for idx in 0..markets * goods {
            let old = Price(price[idx]);
            let new = price_step(old, supply[idx], demand[idx]);
            let e = ema_step(Price(ema[idx]), new);
            let c = conf_step(conf[idx], old, new);
            let act = act_pb(supply[idx], demand[idx]);
            let nexp = new_exp_pb(supply[idx], demand[idx]);
            let ex = exp_pb_step(exp_pb[idx], nexp);
            price[idx] = new.0;
            ema[idx] = e.0;
            conf[idx] = c;
            exp_pb[idx] = ex;
            acc = acc.wrapping_add(new.0 as i64 + act as i64 + ex as i64);
        }
        // 轻微改变供需，避免编译器把整轮优化掉
        supply[0] = 50 + (supply[0] + 1) % 200;
        demand[0] = 50 + (demand[0] + 3) % 200;
    }
    let total = t0.elapsed().as_nanos();
    // 防止 acc 被优化掉：写入一个 volatile 读式黑盒（std 无 black_box，使用原子）
    std::hint::black_box(acc);
    std::hint::black_box(&price);
    PriceMicroResult {
        markets,
        goods,
        sweeps,
        total_ns: total,
        per_sweep_ns: total as f64 / sweeps as f64,
    }
}

/// 双实例确定性检查：同种子跑 `ticks` → 逐字节一致；异种子 → 不同。
pub fn determinism_check(seed: u64, settlements: usize, pop: u32, ticks: u32) -> DeterminismResult {
    let cfg = SimConfig::new(seed, settlements, pop, ticks);
    let mut a = Sim::new(cfg);
    let mut b = Sim::new(cfg);
    for _ in 0..ticks {
        a.tick();
        b.tick();
    }
    let ba = a.snapshot_bytes();
    let bb = b.snapshot_bytes();
    let identical = ba == bb;
    let hash_a = fnv1a64(&ba);
    let hash_b = fnv1a64(&bb);
    let conservation_ok = a.check_conservation().is_ok();
    let mut c = Sim::new(SimConfig::new(
        seed ^ 0xA5A5_5A5A_1234_5678,
        settlements,
        pop,
        ticks,
    ));
    for _ in 0..ticks {
        c.tick();
    }
    let different_seed_differs = c.snapshot_bytes() != ba;
    DeterminismResult {
        ticks,
        bytes: ba.len(),
        hash_a,
        hash_b,
        identical,
        different_seed_differs,
        conservation_ok,
    }
}

pub fn run_scenario(spec: ScenarioSpec, seed: u64) -> ScenarioResult {
    let cfg = SimConfig::new(seed, spec.settlements, spec.pop, spec.ticks);
    let mut sim = Sim::new(cfg);
    let mut tick_ns: Vec<u64> = Vec::with_capacity(spec.ticks as usize);
    let mut econ_ns: Vec<u64> = Vec::with_capacity((spec.ticks / CYCLE_TICKS + 2) as usize);
    let cap = Duration::from_millis(spec.time_cap_ms);
    let start = Instant::now();
    let mut ticks_run = 0u32;
    for _ in 0..spec.ticks {
        let t0 = Instant::now();
        sim.tick_timed(&mut econ_ns);
        tick_ns.push(t0.elapsed().as_nanos() as u64);
        ticks_run += 1;
        if ticks_run % 256 == 0 && start.elapsed() >= cap {
            break;
        }
    }
    let wall = start.elapsed();
    let tick = summarize_ns(&mut tick_ns);
    let econ = summarize_ns(&mut econ_ns);
    let conservation_ok = sim.check_conservation().is_ok();
    let final_bytes = sim.snapshot_bytes();
    let final_state_hash = fnv1a64(&final_bytes);
    let determinism = determinism_check(seed, spec.settlements, spec.pop, 10_000);

    let mut trade_units = 0u64;
    let mut trade_count = 0u64;
    let mut trade_value_q12 = 0i64;
    let mut tax_assessed_q12 = 0i64;
    let mut tax_collected_q12 = 0i64;
    let mut tax_written_off_q12 = 0i64;
    let mut tax_entries = 0u64;
    for s in &sim.settlements {
        trade_units += s.stats.trade_units;
        trade_count += s.stats.trade_count;
        trade_value_q12 += s.stats.trade_value_q12;
        tax_assessed_q12 += s.ledger.tax_assessed_q12;
        tax_collected_q12 += s.ledger.tax_collected_q12;
        tax_written_off_q12 += s.ledger.tax_written_off_q12;
        tax_entries += s.ledger.tax_entries;
    }
    let mut final_stock_ratio_permille = Vec::new();
    for g in 0..GOOD_COUNT {
        if !ACTIVE_GOOD[g] {
            continue;
        }
        let mut stock = 0i64;
        let mut target = 0i64;
        for s in &sim.settlements {
            stock += s.market.stock.as_array()[g] as i64;
            target += s.market.target.as_array()[g] as i64;
        }
        let ratio = if target > 0 { stock * 1000 / target } else { 0 };
        final_stock_ratio_permille.push((GOOD_NAMES[g].to_string(), ratio));
    }
    ScenarioResult {
        spec,
        ticks_run,
        wall_ms: wall.as_secs_f64() * 1000.0,
        tick,
        econ,
        determinism,
        conservation_ok,
        metrics: sim.metrics.clone(),
        trade_units,
        trade_count,
        trade_value_q12,
        tax_assessed_q12,
        tax_collected_q12,
        tax_written_off_q12,
        tax_entries,
        final_state_hash,
        final_bytes: final_bytes.len(),
        final_stock_ratio_permille,
    }
}

// ----------------------------------------------------------------------
// 自检（快速子集；完整单测见 `cargo test`）
// ----------------------------------------------------------------------

pub fn selftest() -> bool {
    let mut ok = true;
    // 1) 双实例确定性
    let det = determinism_check(SEED, 4, 600, 4_000);
    let pass = det.identical
        && det.hash_a == det.hash_b
        && det.different_seed_differs
        && det.conservation_ok;
    println!(
        "SELFTEST determinism: {} (ticks={} bytes={} hash={:016x} same_seed_identical={} diff_seed_differs={} conservation={})",
        if pass { "PASS" } else { "FAIL" },
        det.ticks,
        det.bytes,
        det.hash_a,
        det.identical,
        det.different_seed_differs,
        det.conservation_ok
    );
    ok &= pass;

    // 2) 守恒 + 无负库存 + 税账
    let mut sim = Sim::new(SimConfig::new(SEED, 4, 600, 8_000));
    let mut neg = false;
    for t in 0..8_000u32 {
        sim.tick();
        if t % 40 == 0 {
            for s in &sim.settlements {
                if s.market.stock.iter().any(|&v| v < 0) || s.wip_inputs.iter().any(|&v| v < 0) {
                    neg = true;
                }
            }
        }
    }
    let cons = sim.check_conservation();
    let pass = cons.is_ok() && !neg;
    println!(
        "SELFTEST conservation: {} (no_negative_stock={} detail={})",
        if pass { "PASS" } else { "FAIL" },
        !neg,
        cons.as_ref().err().map(|s| s.as_str()).unwrap_or("ok")
    );
    ok &= pass;

    // 3) 价格上下限 / 置信度 / 概率范围（稳态窗口 20k tick）
    let mut sim = Sim::new(SimConfig::new(SEED, 4, 600, 20_000));
    let mut bounds_ok = true;
    for _ in 0..20_000u32 {
        sim.tick();
    }
    for s in &sim.settlements {
        for g in 0..GOOD_COUNT {
            if !ACTIVE_GOOD[g] {
                continue;
            }
            let p = s.market.price.as_array()[g];
            if !(MIN_PRICE_Q12 as i32..=MAX_PRICE_Q12 as i32).contains(&p) {
                bounds_ok = false;
            }
            let c = s.market.confidence.as_array()[g];
            if !(1..=4096).contains(&c) {
                bounds_ok = false;
            }
            if s.market.exp_pb.as_array()[g] > 4096 || s.market.act_pb.as_array()[g] > 4096 {
                bounds_ok = false;
            }
        }
    }
    println!(
        "SELFTEST price_bounds: {} (prices_in_bounds={} confidence_in_1..4096={})",
        if bounds_ok { "PASS" } else { "FAIL" },
        bounds_ok,
        bounds_ok
    );
    ok &= bounds_ok;

    // 4) 稳态后价格有界（相对基准价）
    let m = &sim.metrics;
    let mean_rel = if m.all_samples > 0 {
        m.all_sum_rel_dev_permille / m.all_samples
    } else {
        u64::MAX
    };
    let steady_ok = m.all_samples > 0 && m.all_max_rel_dev_permille <= 900 && mean_rel <= 400;
    println!(
        "SELFTEST steady_state_price_bounded: {} (samples={} mean_rel_dev={}‰ max_rel_dev={}‰)",
        if steady_ok { "PASS" } else { "FAIL" },
        m.all_samples,
        mean_rel,
        m.all_max_rel_dev_permille
    );
    ok &= steady_ok;

    ok
}

// ----------------------------------------------------------------------
// 结果格式化
// ----------------------------------------------------------------------

fn fmt_q12_as_float(q12: i64) -> String {
    format!("{:.3}", q12 as f64 / 4096.0)
}

pub fn print_header() {
    let cpu = std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "unknown".to_string());
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    println!(
        "economy-bench — 《新世界盒》经济原型基准（T0+T1+T2-lite+T3-lite；std-only 零外部依赖）"
    );
    println!(
        "os={} arch={} cpu={} profile={} pkg_version={}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        cpu.trim(),
        profile,
        env!("CARGO_PKG_VERSION")
    );
    println!(
        "seed={:#018x}  tick=1 模拟步  经济周期=40 tick  年=400 tick  Q12: 4096=1.0",
        SEED
    );
    println!(
        "口径：每 tick 计时含 Instant 计时器开销（约 30–60 ns）；报告层 µs/ms 换算用 f64 仅作显示。"
    );
    println!("注：本原型实测数字为 [原型实测·开发机]，未迁移到游戏内核前引用须标 [原型未迁移]。");
}

pub fn print_price_micro(r8: &PriceMicroResult, r16: &PriceMicroResult) {
    println!();
    println!("== MICRO bench_price_200x8（蓝图 08 §2B 目标 < 0.08 ms） ==");
    println!(
        "200 markets × 8 goods  : {:.2} µs/sweep（{:.0} ns；{} sweeps，合计 {:.2} ms）",
        r8.per_sweep_ns / 1000.0,
        r8.per_sweep_ns,
        r8.sweeps,
        r8.total_ns as f64 / 1e6
    );
    println!(
        "200 markets × 16 goods : {:.2} µs/sweep（{:.0} ns；{} sweeps，合计 {:.2} ms）",
        r16.per_sweep_ns / 1000.0,
        r16.per_sweep_ns,
        r16.sweeps,
        r16.total_ns as f64 / 1e6
    );
    println!(
        "→ bench_price_200x8 预算判定: {:.2} µs vs 80 µs = {:.1}% 预算（余量 {:.1}×）",
        r8.per_sweep_ns / 1000.0,
        r8.per_sweep_ns / 1000.0 / 80.0 * 100.0,
        80.0 / (r8.per_sweep_ns / 1000.0)
    );
}

pub fn print_scenario(r: &ScenarioResult) {
    println!();
    println!(
        "== SCENARIO {}（聚落={} 人口={} 目标 tick={} 时间上限={} ms） ==",
        r.spec.name, r.spec.settlements, r.spec.pop, r.spec.ticks, r.spec.time_cap_ms
    );
    println!(
        "ticks_run={} wall={:.2} ms  per_tick: avg={:.3} µs p50={:.3} µs p95={:.3} µs p99={:.3} µs max={:.3} µs",
        r.ticks_run,
        r.wall_ms,
        r.tick.avg_us(),
        r.tick.p50_us(),
        r.tick.p95_us(),
        r.tick.p99_us(),
        r.tick.max_us()
    );
    println!(
        "econ_cycle(40t): n={} avg={:.2} µs p50={:.2} µs p95={:.2} µs max={:.2} µs  （占每 tick 均值 {:.3} µs）",
        r.econ.n,
        r.econ.avg_us(),
        r.econ.p50_us(),
        r.econ.p95_us(),
        r.econ.max_us(),
        r.econ.avg_us() / CYCLE_TICKS as f64
    );
    println!(
        "determinism: 双实例 {} tick 逐字节一致={} (bytes={} hash={:016x}) 异种子不同={} conservation={}",
        r.determinism.ticks,
        r.determinism.identical,
        r.determinism.bytes,
        r.determinism.hash_a,
        r.determinism.different_seed_differs,
        r.determinism.conservation_ok
    );
    let m = &r.metrics;
    let mean_rel = if m.all_samples > 0 {
        m.all_sum_rel_dev_permille / m.all_samples
    } else {
        0
    };
    let mean_step = if m.all_samples > 0 {
        m.all_sum_step_permille / m.all_samples
    } else {
        0
    };
    let first_avg = if m.all_first_half_n > 0 {
        m.all_first_half_sum_rel / m.all_first_half_n
    } else {
        0
    };
    let second_avg = if m.all_second_half_n > 0 {
        m.all_second_half_sum_rel / m.all_second_half_n
    } else {
        0
    };
    let div_permille = second_avg as i64 - first_avg as i64;
    let min_ratio = (0..GOOD_COUNT)
        .filter(|&g| ACTIVE_GOOD[g] && m.good[g].samples > 0)
        .map(|g| m.good[g].min_price as i64 * 1000 / BASE_PRICE_Q12[g] as i64)
        .min()
        .unwrap_or(0);
    let max_ratio = (0..GOOD_COUNT)
        .filter(|&g| ACTIVE_GOOD[g] && m.good[g].samples > 0)
        .map(|g| m.good[g].max_price as i64 * 1000 / BASE_PRICE_Q12[g] as i64)
        .max()
        .unwrap_or(0);
    let stockout_permille = if m.food_need_units > 0 {
        m.food_unmet_units * 1000 / m.food_need_units
    } else {
        0
    };
    let backlog_permille = if m.stock_samples > 0 {
        m.backlog_samples * 1000 / m.stock_samples
    } else {
        0
    };
    let severe_backlog_permille = if m.stock_samples > 0 {
        m.severe_backlog_samples * 1000 / m.stock_samples
    } else {
        0
    };
    println!(
        "price(steady, n={} samples, 每样本=聚落×商品×周期): mean_rel_dev={}‰ max_rel_dev={}‰ mean_step={}‰ max_step={}‰ 区间=[{}‰,{}‰]×基准 前后半均值差(后−前)={}‰",
        m.all_samples,
        mean_rel,
        m.all_max_rel_dev_permille,
        mean_step,
        m.all_max_step_permille,
        min_ratio,
        max_ratio,
        div_permille
    );
    println!(
        "stockout={}‰ (unmet={}/need={})  backlog(stock>target)={}‰  severe(stock>ceiling)={}‰  samples={}",
        stockout_permille,
        m.food_unmet_units,
        m.food_need_units,
        backlog_permille,
        severe_backlog_permille,
        m.stock_samples
    );
    let stab_mean = if m.stability_n > 0 {
        m.stability_sum as f64 / m.stability_n as f64
    } else {
        0.0
    };
    println!(
        "trade: count={} units={} value={} 粮当量  tax: entries={} assessed={} collected={} written_off={} 粮当量  stability: mean={:.1} min={} max={}",
        r.trade_count,
        r.trade_units,
        fmt_q12_as_float(r.trade_value_q12),
        r.tax_entries,
        fmt_q12_as_float(r.tax_assessed_q12),
        fmt_q12_as_float(r.tax_collected_q12),
        fmt_q12_as_float(r.tax_written_off_q12),
        stab_mean,
        if m.stability_n > 0 {
            m.stability_min
        } else {
            0
        },
        if m.stability_n > 0 {
            m.stability_max
        } else {
            0
        }
    );
    println!(
        "final: bytes={} fnv1a64={:016x} conservation={}",
        r.final_bytes, r.final_state_hash, r.conservation_ok
    );
    println!(
        "per-good（稳态）：good mean_q12(x基准) min max rel_dev‰ max_rel‰ step‰ max_step‰ stockout‰ final_stock/target‰"
    );
    for g in 0..GOOD_COUNT {
        if !ACTIVE_GOOD[g] {
            continue;
        }
        let gm = &m.good[g];
        if gm.samples == 0 {
            continue;
        }
        let base = BASE_PRICE_Q12[g] as i64;
        let mean_p = gm.sum_price / gm.samples as i64;
        let rel = gm.sum_rel_dev_permille / gm.samples;
        let step = gm.sum_step_permille / gm.samples;
        let stockout = if m.good_need[g] > 0 {
            m.good_unmet[g] * 1000 / m.good_need[g]
        } else {
            0
        };
        let final_ratio = r
            .final_stock_ratio_permille
            .iter()
            .find(|(name, _)| name == GOOD_NAMES[g])
            .map(|(_, v)| *v)
            .unwrap_or(0);
        println!(
            "  {:9} {:6} ({:.2}x) {:6} {:6} {:5} {:5} {:4} {:5} {:5} {}",
            GOOD_NAMES[g],
            mean_p,
            mean_p as f64 / base as f64,
            gm.min_price,
            gm.max_price,
            rel,
            gm.max_rel_dev_permille,
            step,
            gm.max_step_permille,
            stockout,
            final_ratio
        );
    }
}

pub fn print_summary_table(results: &[ScenarioResult], r8: &PriceMicroResult) {
    println!();
    println!("== SUMMARY TABLE ==");
    println!(
        "scenario  settlements pop ticks_run per_tick_avg_us per_tick_p50_us per_tick_p95_us econ_p95_us mean_rel_dev‰ max_rel_dev‰ mean_step‰ max_step‰ stockout‰ backlog‰ half_diff‰ trade_cnt stability"
    );
    for r in results {
        let m = &r.metrics;
        let mean_rel = if m.all_samples > 0 {
            m.all_sum_rel_dev_permille / m.all_samples
        } else {
            0
        };
        let mean_step = if m.all_samples > 0 {
            m.all_sum_step_permille / m.all_samples
        } else {
            0
        };
        let first_avg = if m.all_first_half_n > 0 {
            m.all_first_half_sum_rel / m.all_first_half_n
        } else {
            0
        };
        let second_avg = if m.all_second_half_n > 0 {
            m.all_second_half_sum_rel / m.all_second_half_n
        } else {
            0
        };
        let div = second_avg as i64 - first_avg as i64;
        let stockout = if m.food_need_units > 0 {
            m.food_unmet_units * 1000 / m.food_need_units
        } else {
            0
        };
        let backlog = if m.stock_samples > 0 {
            m.backlog_samples * 1000 / m.stock_samples
        } else {
            0
        };
        let stab = if m.stability_n > 0 {
            m.stability_sum as f64 / m.stability_n as f64
        } else {
            0.0
        };
        println!(
            "{} {} {} {} {:.3} {:.3} {:.3} {:.2} {} {} {} {} {} {} {} {} {:.1}",
            r.spec.name,
            r.spec.settlements,
            r.spec.pop,
            r.ticks_run,
            r.tick.avg_us(),
            r.tick.p50_us(),
            r.tick.p95_us(),
            r.econ.p95_us(),
            mean_rel,
            m.all_max_rel_dev_permille,
            mean_step,
            m.all_max_step_permille,
            stockout,
            backlog,
            div,
            r.trade_count,
            stab
        );
    }
    println!(
        "bench_price_200x8: {:.2} µs/sweep（{:.1}% of 0.08 ms budget）",
        r8.per_sweep_ns / 1000.0,
        r8.per_sweep_ns / 1000.0 / 80.0 * 100.0
    );
}
