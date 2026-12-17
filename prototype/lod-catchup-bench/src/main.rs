//! lod-catchup-bench：LOD 远区积分 / `catch_up` 补结最小可跑原型（纯 std，整数/Q12 定点，纯确定性）。
//! 运行：`cargo run --release`（全部基准与一致性实验打印到 stdout；`results/run{1,2,3}.txt` 为 3 次完整运行）。

use std::process::Command;

use lod_catchup_bench::bench::{
    bench_active, bench_bg_full_sweep, bench_bg_staggered, bench_catchup, bench_hysteresis_suite,
    consts_summary,
};
use lod_catchup_bench::integrate::catch_up;
use lod_catchup_bench::model::{SimMode, init_world, world_checksum};
use lod_catchup_bench::zone::{
    ConsistencyResult, ZoneConfig, error_table, error_table_period, observer_experiment, zone_machine_experiment,
};

const SEED: u64 = 0x5EED_1234_ABCD_0001;

fn host_line() -> String {
    let rustc = Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "rustc unknown".to_string());
    let cpu = std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "cpu unknown".to_string());
    let logical = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0);
    format!(
        "host: os={} arch={} logical={} cpu={} | {} | profile=release(opt3,lto=thin,cgu=1)",
        std::env::consts::OS,
        std::env::consts::ARCH,
        logical,
        cpu,
        rustc
    )
}

fn print_consistency(tag: &str, r: &ConsistencyResult) {
    println!(
        "[{tag}] groups={} ticks={} warm={} cold={} cycles={} | agg_pop_rel={:.4}% agg_food_rel={:.4}% agg_mood_abs={:.2} | max_group_pop_rel={:.4}% p95={:.4}% mean={:.4}% | max_group_food_rel={:.4}% p95={:.4}% mean={:.4}% | max|dpop|={} max|dfood|={} | first_divergence_tick={:?} max_agg_seen(pop={:.4}%,food={:.4}%) | within_bounds={} | ctrl_checksum={:016x} exp_checksum={:016x}",
        r.groups,
        r.ticks,
        r.warm_len,
        r.cold_len,
        r.cycles,
        r.agg_pop_rel * 100.0,
        r.agg_food_rel * 100.0,
        r.agg_mood_abs,
        r.max_group_pop_rel * 100.0,
        r.p95_group_pop_rel * 100.0,
        r.mean_group_pop_rel * 100.0,
        r.max_group_food_rel * 100.0,
        r.p95_group_food_rel * 100.0,
        r.mean_group_food_rel * 100.0,
        r.max_abs_pop_diff,
        r.max_abs_food_diff,
        r.first_divergence_tick,
        r.max_agg_pop_rel_seen * 100.0,
        r.max_agg_food_rel_seen * 100.0,
        r.within_bounds,
        r.control_checksum,
        r.experiment_checksum
    );
}

fn main() {
    println!("=== lod-catchup-bench（LOD 远区积分/补结原型；纯 std；整数/Q12 定点）===");
    println!("{}", host_line());
    println!("consts: {}", consts_summary());
    println!("seed: 0x{:016X}", SEED);
    println!();

    // ---------- 1. 误差表 ----------
    println!("-- 1. F_n / catch_up 误差表（1000 组；A=逐 tick step_active，B=catch_up(0→n)：周期 8 积分点 + 到期事件）--");
    let ns = [1u64, 8, 10, 40, 100, 400, 1000];
    let rows = error_table(&ns, 1000, SEED);
    for r in &rows {
        println!(
            "[err] n={:<4} groups={} famine_groups={} | max|dpop|={:<4} mean|dpop|={:.3} | pop_rel max={:.4}% p95={:.4}% mean={:.4}% | max|dfood|={:<7} | food_rel max={:.4}% p95={:.4}% mean={:.4}% | max|dmood|={:<3} | agg_pop_rel={:.4}% agg_food_rel={:.4}% | exact_pop={}/{} exact_food={}/{} | normal(pop={:.4}%,food={:.4}%) famine(pop={:.4}%,food={:.4}%)",
            r.n,
            r.groups,
            r.famine_groups,
            r.max_abs_pop,
            r.mean_abs_pop,
            r.max_pop_rel * 100.0,
            r.p95_pop_rel * 100.0,
            r.mean_pop_rel * 100.0,
            r.max_abs_food,
            r.max_food_rel * 100.0,
            r.p95_food_rel * 100.0,
            r.mean_food_rel * 100.0,
            r.max_mood_abs,
            r.agg_pop_rel * 100.0,
            r.agg_food_rel * 100.0,
            r.exact_pop_groups,
            r.groups,
            r.exact_food_groups,
            r.groups,
            r.max_pop_rel_normal * 100.0,
            r.max_food_rel_normal * 100.0,
            r.max_pop_rel_famine * 100.0,
            r.max_food_rel_famine * 100.0
        );
    }
    println!("-- 1b. 对照：Background 折叠分段（period=40：F_40 分段 + 到期事件）误差表（1000 组）--");
    let rows40 = error_table_period(&[40u64, 400, 1000], 1000, SEED, 40);
    for r in &rows40 {
        println!(
            "[err40] n={:<4} max|dpop|={:<3} pop_rel max={:.4}% p95={:.4}% mean={:.4}% | max|dfood|={:<6} food_rel max={:.4}% p95={:.4}% mean={:.4}% | max|dmood|={:<3} | agg_pop_rel={:.4}% agg_food_rel={:.4}% | exact_pop={}/{} exact_food={}/{} | normal(pop={:.4}%,food={:.4}%) famine(pop={:.4}%,food={:.4}%)",
            r.n,
            r.max_abs_pop,
            r.max_pop_rel * 100.0,
            r.p95_pop_rel * 100.0,
            r.mean_pop_rel * 100.0,
            r.max_abs_food,
            r.max_food_rel * 100.0,
            r.p95_food_rel * 100.0,
            r.mean_food_rel * 100.0,
            r.max_mood_abs,
            r.agg_pop_rel * 100.0,
            r.agg_food_rel * 100.0,
            r.exact_pop_groups,
            r.groups,
            r.exact_food_groups,
            r.groups,
            r.max_pop_rel_normal * 100.0,
            r.max_food_rel_normal * 100.0,
            r.max_pop_rel_famine * 100.0,
            r.max_food_rel_famine * 100.0
        );
    }
    println!();

    // ---------- 2. 观察者一致性 ----------
    println!("-- 2. 观察者一致性（对照组全程 Active；实验组暖 Loaded → 冷 Background 周期积分 → catch_up）--");
    for &cold in &[40u64, 50, 100, 400] {
        let cycle = 20 + cold;
        // ticks 取 cycle 的整数倍，保证终态落在周期末 catch_up 之后（对照组与实验组对齐）
        let ticks = cycle * if cold >= 400 { 10 } else { 30 };
        let r = observer_experiment(256, ticks, SEED, 20, cold, 0.02, 0.05);
        print_consistency(&format!("direct cold={cold}"), &r);
    }
    // 完整 zone 状态机（含迟滞 2/4/8；focus 周期切换 = Focus 命令）
    let cfg = ZoneConfig::default();
    let (zr, switches) = zone_machine_experiment(256, 4200, SEED, 300, 700, &cfg);
    print_consistency("zone-machine hyst warm=300 cold=700", &zr);
    println!("[zone-machine] switches={} (hysteresis 2/4/8; integrated={})", switches, cfg.integrated);
    // 无迟滞对照（zone 状态机）
    let cfg_no = ZoneConfig { hysteresis: false, ..cfg };
    let (zr2, switches2) = zone_machine_experiment(256, 4200, SEED, 300, 700, &cfg_no);
    print_consistency("zone-machine no-hyst warm=300 cold=700", &zr2);
    println!("[zone-machine] switches={} (hysteresis off; integrated={})", switches2, cfg_no.integrated);
    println!();

    // ---------- 3. 性能基准 ----------
    println!("-- 3. 性能基准（每项内部 repeats 次取中位；单位 µs，除注明外）--");
    for &n in &[1000usize, 2000] {
        let b = bench_active(n, 400, 5, SEED);
        println!(
            "[active] {} 单位: median={:.3} µs/tick p95={:.3} mean={:.3} | {:.1} ns/单位",
            b.groups, b.median_us, b.p95_us, b.mean_us, b.ns_per_group
        );
    }
    for &n in &[20_000usize, 200_000] {
        for &step in &[8u64, 40] {
            let b = bench_bg_full_sweep(n, step, 7, SEED);
            println!(
                "[bg-full-sweep] {} 单位 F_{}: median={:.3} µs/sweep p95={:.3} | {:.1} ns/单位（全量单 tick 最坏情形）",
                b.groups, b.n, b.median_us, b.p95_us, b.ns_per_group
            );
        }
    }
    for &n in &[20_000usize, 200_000] {
        for &period in &[40u64, 8] {
            let b = bench_bg_staggered(n, period, 400, 3, SEED);
            println!(
                "[bg-staggered] {} 单位 period={} (每 tick {} 单位): median={:.3} µs/tick p95={:.3} mean={:.3} | {:.1} ns/单位 | 400 tick 总积分={}",
                b.groups, b.period, b.units_per_tick, b.median_us, b.p95_us, b.mean_us, b.ns_per_unit, b.total_integrations
            );
        }
    }
    for &n in &[40u64, 400] {
        let b = bench_catchup(1000, n, 5, n <= 40, SEED);
        let exact = b
            .exact_median_us_total
            .map(|e| format!(" | exact(catch_up_exact)={:.1} µs（{:.1}×）", e, e / b.median_us_total))
            .unwrap_or_default();
        let p40 = b
            .period40_median_us_total
            .map(|e| format!(" | 折叠 period=40 分段={:.1} µs（{:.1}× faster）", e, b.median_us_total / e))
            .unwrap_or_default();
        println!(
            "[catch-up] 1000 单位 0→{} tick: median={:.1} µs total ({:.3} µs/单位) | intervals/单位={:.2} events/单位={:.2}{}{}",
            b.n, b.median_us_total, b.us_per_group, b.intervals_per_group, b.events_per_group, exact, p40
        );
    }
    // 迟滞防抖
    for h in bench_hysteresis_suite(1000, 10_000, 8) {
        println!(
            "[hysteresis] 1000 单位 10000 tick 检查周期=8 信号翻转周期={:<2}: checks={} signal_edges={} | switches_hyst={} switches_no_hyst={} (ratio={:.3}) | loaded_share hyst={:.3}% no={:.3}%",
            h.signal_toggle_period,
            h.checks,
            h.signal_edges,
            h.switches_hyst,
            h.switches_no_hyst,
            if h.switches_no_hyst > 0 { h.switches_hyst as f64 / h.switches_no_hyst as f64 } else { 0.0 },
            h.loaded_time_hyst as f64 * 100.0 / (h.groups as u64 * h.ticks) as f64,
            h.loaded_time_no_hyst as f64 * 100.0 / (h.groups as u64 * h.ticks) as f64
        );
    }
    println!();

    // ---------- 4. 确定性 ----------
    println!("-- 4. 确定性 --");
    let a = observer_experiment(128, 2000, SEED, 20, 100, 0.02, 0.05);
    let b = observer_experiment(128, 2000, SEED, 20, 100, 0.02, 0.05);
    println!(
        "[determinism] direct cold=100 run1={:016x} run2={:016x} equal={}",
        a.experiment_checksum,
        b.experiment_checksum,
        a.experiment_checksum == b.experiment_checksum && a.control_checksum == b.control_checksum
    );
    let (z1, _) = zone_machine_experiment(64, 1200, SEED, 200, 500, &cfg);
    let (z2, _) = zone_machine_experiment(64, 1200, SEED, 200, 500, &cfg);
    println!(
        "[determinism] zone-machine run1={:016x} run2={:016x} equal={}",
        z1.experiment_checksum,
        z2.experiment_checksum,
        z1.experiment_checksum == z2.experiment_checksum && z1.control_checksum == z2.control_checksum
    );
    // catch_up 双实例逐位一致
    let mut g1 = init_world(64, SEED);
    let mut g2 = init_world(64, SEED);
    for g in g1.iter_mut() {
        g.mode = SimMode::Background;
        g.last_tick = 0;
    }
    for g in g2.iter_mut() {
        g.mode = SimMode::Background;
        g.last_tick = 0;
    }
    for g in g1.iter_mut() {
        let _ = catch_up(g, 400, SEED);
    }
    for g in g2.iter_mut() {
        let _ = catch_up(g, 400, SEED);
    }
    let c1 = world_checksum(&g1);
    let c2 = world_checksum(&g2);
    println!("[determinism] catch_up(0→400) 64 组双实例: run1={:016x} run2={:016x} equal={}", c1, c2, c1 == c2);
    println!("=== done ===");
}
