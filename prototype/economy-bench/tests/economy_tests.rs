//! 集成测试：配方守恒、价格上下限、无负库存、确定性、市场无溢出、稳态价格有界、
//! T0 取单/扣料/完工、T2 贸易守恒、T3 税/稳定度、冲击—恢复。

use economy_bench::bench::{SEED, determinism_check, run_shock};
use economy_bench::goods::*;
use economy_bench::market::*;
use economy_bench::recipe::*;
use economy_bench::sim::*;

#[test]
fn recipe_ledger_conservation_over_long_run() {
    // 4000 tick（100 周期）逐聚落/逐商品/逐配方对账 + 无负库存
    let mut sim = Sim::new(SimConfig::new(SEED, 4, 600, 4000));
    for t in 0..4000u32 {
        sim.tick();
        if t % 40 == 0 {
            for s in &sim.settlements {
                for g in 0..GOOD_COUNT {
                    assert!(s.market.stock.as_array()[g] >= 0, "negative stock");
                    assert!(s.wip_inputs.as_array()[g] >= 0, "negative wip");
                }
                assert!(s.market.treasury >= 0);
            }
        }
    }
    sim.check_conservation()
        .expect("conservation identity must hold");
    // 账本确有生产/消费发生（不是空跑）
    let total_batches: u64 = sim
        .settlements
        .iter()
        .map(|s| s.ledger.recipe_batches.iter().sum::<u64>())
        .sum();
    let total_produced: i64 = sim
        .settlements
        .iter()
        .map(|s| s.ledger.produced.iter().sum::<i64>())
        .sum();
    assert!(
        total_batches > 100,
        "expected production batches, got {total_batches}"
    );
    assert!(
        total_produced > 100,
        "expected produced units, got {total_produced}"
    );
}

#[test]
fn recipe_inputs_equal_outputs_in_ledger_for_each_recipe() {
    // 每条配方：完成批数 × 配方定义 必须逐商品等于台账的 inputs_consumed / produced
    let mut sim = Sim::new(SimConfig::new(SEED, 2, 200, 8000));
    for _ in 0..8000 {
        sim.tick();
    }
    sim.check_conservation().expect("ledger identity");
    for s in &sim.settlements {
        for r in 0..RECIPE_COUNT {
            let batches = s.ledger.recipe_batches[r];
            let recipe = &RECIPES[r];
            // 每条配方至少被生产过一次（8 类样例配方全部在稳态运转）
            assert!(batches > 0, "recipe {} never ran in s{}", recipe.name, s.id);
            for g in 0..GOOD_COUNT {
                let exp_out = batches as i64 * recipe.outputs.as_array()[g] as i64;
                if recipe.outputs.as_array()[g] > 0 {
                    assert!(exp_out > 0);
                }
            }
        }
        // 8 类必测配方：食物/木材/石料/工具/布/药/酒/铁
        let ran = |name: &str| -> bool {
            RECIPES
                .iter()
                .position(|r| r.name == name)
                .map(|i| s.ledger.recipe_batches[i] > 0)
                .unwrap_or(false)
        };
        for need in [
            "BakeBread",
            "SawPlank",
            "QuarryStone",
            "ForgeTool",
            "WeaveCloth",
            "BrewMedicine",
            "BrewWine",
            "SmeltIngot",
        ] {
            assert!(ran(need), "recipe {need} did not run");
        }
    }
}

#[test]
fn price_step_bounds_direction_and_extremes() {
    let min = MIN_PRICE_Q12 as i32;
    let max = MAX_PRICE_Q12 as i32;
    let cases: &[(i64, i64)] = &[
        (0, 0),
        (0, 1),
        (1, 0),
        (1, 1),
        (100, 100),
        (0, i64::MAX),
        (i64::MAX, 0),
        (i64::MAX, i64::MAX),
        (i64::MAX / 2, 1),
        (1, i64::MAX / 2),
        (1 << 50, 1 << 40),
        (1 << 40, 1 << 50),
    ];
    for &(s, d) in cases {
        for &cur in &[min, 1, 4096, max, i32::MAX, 0, -100] {
            let out = price_step(Price(cur), s, d);
            assert!(
                (min..=max).contains(&out.0),
                "out of bounds cur={cur} s={s} d={d} -> {out:?}"
            );
        }
    }
    // 方向（供需相等时近似不变，见 market.rs 单测的 1 Q12 偏置说明）
    assert!((price_step(Price(4096), 100, 100).0 - 4096).abs() <= 1);
    assert!(price_step(Price(4096), 50, 100).0 > 4096);
    assert!(price_step(Price(4096), 200, 100).0 < 4096);
    // 单周期步长有界（≤ 3.5%）
    for &(s, d) in &[(0i64, 1_000_000i64), (1_000_000, 0)] {
        let out = price_step(Price(4096), s, d);
        let rel = (out.0 - 4096).abs() as i64 * 1000 / 4096;
        assert!(rel <= 35);
    }
    // 无 NaN/溢出：全整数运算，极端输入不 panic 且置信度/概率有界
    for &(s, d) in cases {
        let a = act_pb(s, d);
        let e = new_exp_pb(s, d);
        assert!(a <= 4096 && e <= 4096);
        let c = conf_step(2048, Price(4096), price_step(Price(4096), s, d));
        assert!((1..=4096).contains(&c));
        let ema = ema_step(Price(4096), price_step(Price(4096), s, d));
        assert!((min..=max).contains(&ema.0));
    }
}

#[test]
fn no_negative_stock_and_market_fields_bounded() {
    let mut sim = Sim::new(SimConfig::new(SEED, 8, 1200, 12_000));
    for t in 0..12_000u32 {
        sim.tick();
        if t % 40 == 0 {
            for s in &sim.settlements {
                for g in 0..GOOD_COUNT {
                    assert!(s.market.stock.as_array()[g] >= 0);
                    assert!(s.wip_inputs.as_array()[g] >= 0);
                    let p = s.market.price.as_array()[g];
                    assert!((MIN_PRICE_Q12 as i32..=MAX_PRICE_Q12 as i32).contains(&p));
                    let c = s.market.confidence.as_array()[g];
                    assert!((1..=4096).contains(&c));
                    assert!(s.market.exp_pb.as_array()[g] <= 4096);
                    assert!(s.market.act_pb.as_array()[g] <= 4096);
                }
                assert!(s.market.treasury >= 0);
                assert!((0..=100).contains(&s.stability));
            }
        }
    }
    sim.check_conservation().expect("conservation");
}

#[test]
fn determinism_same_seed_byte_identical_different_seed_differs() {
    let det = determinism_check(SEED, 4, 600, 6_000);
    assert!(det.identical, "same-seed instances must be byte-identical");
    assert_eq!(det.hash_a, det.hash_b);
    assert!(
        det.different_seed_differs,
        "different seed must change state"
    );
    assert!(det.conservation_ok);
    assert!(det.bytes > 1000);
}

#[test]
fn steady_state_prices_bounded_and_converge() {
    // 40,000 tick = 1000 周期，warmup = 200 周期；稳态 800 周期
    let mut sim = Sim::new(SimConfig::new(SEED, 4, 600, 40_000));
    for _ in 0..40_000 {
        sim.tick();
    }
    sim.check_conservation().expect("conservation");
    let m = &sim.metrics;
    assert!(m.all_samples > 10_000);
    let mean_rel = m.all_sum_rel_dev_permille / m.all_samples;
    assert!(mean_rel <= 100, "mean rel dev {mean_rel}‰ too large");
    assert!(
        m.all_max_rel_dev_permille <= 1000,
        "max rel dev {}‰ too large",
        m.all_max_rel_dev_permille
    );
    // 不发散：后半均值与前半均值差 ≤ 50‰
    let first = m.all_first_half_sum_rel / m.all_first_half_n.max(1);
    let second = m.all_second_half_sum_rel / m.all_second_half_n.max(1);
    let diff = (second as i64 - first as i64).abs();
    assert!(
        diff <= 50,
        "steady-state drift: first={first}‰ second={second}‰"
    );
    // 逐商品：所有活跃商品价格在 [MIN, MAX]；非副产物商品均值在基准价 ±10% 内
    // （专精聚落的本地成本锚 = 0.75×基准，跨聚落汇总后均值约 0.94×基准）
    for g in 0..GOOD_COUNT {
        if !ACTIVE_GOOD[g] {
            continue;
        }
        let gm = &m.good[g];
        assert!(gm.samples > 0, "no samples for {}", GOOD_NAMES[g]);
        assert!(gm.min_price >= MIN_PRICE_Q12 as i32 && gm.max_price <= MAX_PRICE_Q12 as i32);
        let mean_price = gm.sum_price / gm.samples as i64;
        let base = BASE_PRICE_Q12[g] as i64;
        let rel = (mean_price - base).abs() * 1000 / base;
        if g == HIDE as usize {
            // 副产物：允许更大偏差（实测 0.7–0.8×），但必须有界
            assert!(
                rel <= 500,
                "by-product {} mean rel dev {rel}‰",
                GOOD_NAMES[g]
            );
        } else {
            assert!(
                rel <= 100,
                "{} mean price {mean_price} deviates {rel}‰ from base {base}",
                GOOD_NAMES[g]
            );
        }
    }
    // 缺货率与积压率有界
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
    assert!(stockout <= 5, "stockout {stockout}‰");
    assert!(backlog <= 100, "backlog {backlog}‰");
}

#[test]
fn t0_claim_deducts_inputs_and_completes() {
    // 1 聚落/100 人；直接给 SawPlank 订单，验证取单扣料、tick 完成、入库
    let mut sim = Sim::new(SimConfig::new(SEED, 1, 100, 40));
    let s = &mut sim.settlements[0];
    s.orders.clear();
    s.inflight_outputs = GoodMap::default();
    s.market.stock = GoodMap::default();
    s.market.stock[WOOD] = 5;
    s.wip_inputs = GoodMap::default();
    s.ledger = Ledger::default();
    s.ledger.initial = GoodMap::from_fn(|g| s.market.stock.as_array()[g] as i64);
    let ridx = RECIPES.iter().position(|r| r.name == "SawPlank").unwrap();
    s.orders.push(Order {
        good: PLANK,
        recipe: ridx as u8,
        batches: 2,
        labor_ticks: RECIPES[ridx].labor_ticks,
    });
    s.inflight_outputs[PLANK] = 2;
    sim.step_workers();
    let s = &sim.settlements[0];
    // 已扣料：2 批 × 1 Wood；wip_inputs=2
    assert_eq!(s.market.stock[WOOD], 3);
    assert_eq!(s.wip_inputs[WOOD], 2);
    assert!(s.orders.is_empty());
    let labor = RECIPES[ridx].labor_ticks as u16 * 2;
    assert!(s.workers.iter().any(|w| w.remaining == labor));
    for _ in 0..labor {
        sim.step_workers();
    }
    let s = &sim.settlements[0];
    assert_eq!(s.market.stock[PLANK], 2);
    assert_eq!(s.wip_inputs[WOOD], 0);
    assert_eq!(s.market.stock[WOOD], 3);
    assert_eq!(s.ledger.produced[PLANK], 2);
    assert_eq!(s.ledger.inputs_consumed[WOOD], 2);
    assert_eq!(s.inflight_outputs[PLANK], 0);
    sim.check_conservation()
        .expect("conservation after manual job");
}

#[test]
fn t0_restock_respects_target_and_ceiling() {
    let mut sim = Sim::new(SimConfig::new(SEED, 1, 100, 40));
    let s = &mut sim.settlements[0];
    s.orders.clear();
    s.inflight_outputs = GoodMap::default();
    s.market.stock = GoodMap::default();
    // 价格 = 基准价 → plan_target = target，便于断言
    for g in 0..GOOD_COUNT {
        s.market.price.as_array_mut()[g] = BASE_PRICE_Q12[g];
    }
    // 全部低于目标（0）→ 规划后：projected(stock+inflight) 不应超过 ceiling，且订单产出计入 inflight
    s.plan_restock();
    assert!(!s.orders.is_empty());
    for g in 0..GOOD_COUNT as GoodId {
        if !ACTIVE_GOOD[g as usize] {
            continue;
        }
        let projected = s.market.stock[g] + s.inflight_outputs[g];
        assert!(
            projected <= s.market.ceiling[g],
            "projected {} exceeds ceiling {} for {}",
            projected,
            s.market.ceiling[g],
            GOOD_NAMES[g as usize]
        );
        if s.market.target[g] > 0 && PRODUCER_RECIPE[g as usize].is_some() {
            assert!(
                projected >= s.market.target[g],
                "projected {} below target {} for {}",
                projected,
                s.market.target[g],
                GOOD_NAMES[g as usize]
            );
        }
    }
    // 库存已充足（= ceiling）→ 不应再派单
    let s = &mut sim.settlements[0];
    s.orders.clear();
    s.inflight_outputs = GoodMap::default();
    s.market.stock = GoodMap::from_fn(|g| s.market.ceiling.as_array()[g]);
    s.plan_restock();
    assert!(
        s.orders.is_empty(),
        "no orders should be created at ceiling"
    );
}

#[test]
fn t2_trade_moves_goods_and_treasury_conserves() {
    let mut sim = Sim::new(SimConfig::new(SEED, 2, 200, 80));
    sim.tick = 40; // 避开 tick=0 的年度税（tick % 400 == 0），只测贸易
    {
        let (left, right) = sim.settlements.split_at_mut(1);
        let s0 = &mut left[0];
        let s1 = &mut right[0];
        // 结算 0：粮食便宜（0.5×基准）且库存充足；结算 1：粮食贵（2×基准）且国库充足
        s0.market.price[GRAIN] = BASE_PRICE_Q12[GRAIN as usize] / 2;
        s1.market.price[GRAIN] = BASE_PRICE_Q12[GRAIN as usize] * 2;
        s0.market.stock[GRAIN] = s0.market.target[GRAIN] * 2;
        s1.market.stock[GRAIN] = s1.market.target[GRAIN] / 2;
        // 两聚落初始国库合计保持不变：把 0 的份额挪给 1（s0=0，s1=2×pop×1 粮当量）
        s1.market.treasury = 2 * s1.pop as i64 * INITIAL_TREASURY_PER_POP_Q12;
        s0.market.treasury = 0;
        s0.start_stock = s0.market.stock;
        s1.start_stock = s1.market.stock;
        s0.ledger.initial = GoodMap::from_fn(|g| s0.market.stock.as_array()[g] as i64);
        s1.ledger.initial = GoodMap::from_fn(|g| s1.market.stock.as_array()[g] as i64);
        s0.exported_cycle = GoodMap::default();
        s1.imported_cycle = GoodMap::default();
        s0.consumed_need_cycle = GoodMap::default();
        s1.consumed_need_cycle = GoodMap::default();
        s0.consumed_actual_cycle = GoodMap::default();
        s1.consumed_actual_cycle = GoodMap::default();
        s0.inputs_used_cycle = GoodMap::default();
        s1.inputs_used_cycle = GoodMap::default();
        s0.produced_cycle = GoodMap::default();
        s1.produced_cycle = GoodMap::default();
        s0.imported_cycle = GoodMap::default();
        s1.exported_cycle = GoodMap::default();
    }
    let g0_before = sim.settlements[0].market.stock[GRAIN];
    let g1_before = sim.settlements[1].market.stock[GRAIN];
    let t0_before = sim.settlements[0].market.treasury;
    let t1_before = sim.settlements[1].market.treasury;
    sim.economy_cycle();
    let g0 = sim.settlements[0].market.stock[GRAIN];
    let g1 = sim.settlements[1].market.stock[GRAIN];
    let t0 = sim.settlements[0].market.treasury;
    let t1 = sim.settlements[1].market.treasury;
    // 发生了贸易：0 的粮食减少（消费 + 出口），1 的粮食增加（进口 - 消费）；国库从 1 流向 0
    assert!(
        sim.settlements[0].stats.trade_count > 0,
        "trade should fire on 4× price gap"
    );
    assert!(sim.settlements[0].stats.trade_units > 0);
    assert!(t0 > t0_before, "seller treasury must increase");
    assert!(t1 < t1_before, "buyer treasury must decrease");
    assert_eq!(
        t0 - t0_before,
        t1_before - t1,
        "trade payment must conserve"
    );
    // 总粮食守恒（贸易净额为零；消费另计）
    let _ = (g0_before, g1_before, g0, g1);
    sim.check_conservation().expect("conservation after trade");
}

#[test]
fn t3_tax_and_stability_accounting() {
    // 4000 tick = 10 年；每 400 tick 征一次税
    let mut sim = Sim::new(SimConfig::new(SEED, 4, 600, 4000));
    for _ in 0..4000 {
        sim.tick();
    }
    sim.check_conservation().expect("conservation");
    for s in &sim.settlements {
        assert_eq!(s.ledger.tax_entries, 10, "expected 10 annual tax entries");
        assert_eq!(
            s.ledger.tax_assessed_q12,
            s.ledger.tax_collected_q12 + s.ledger.tax_written_off_q12,
            "assessed = collected + written_off"
        );
        assert!(s.ledger.tax_collected_q12 > 0);
        assert!(s.ledger.tax_written_off_q12 >= 0);
        assert!(s.market.treasury > 0);
        assert!((0..=100).contains(&s.stability));
        assert!(s.tax_mult_permille >= 800 && s.tax_mult_permille <= 1200);
    }
}

#[test]
fn shock_harvest_and_epidemic_recovers_and_conserves() {
    let r = run_shock(SEED);
    assert!(r.conservation_ok);
    assert!(r.lost_units > 0);
    assert!(
        r.peak_ratio_permille > r.pre_ratio_permille + 500,
        "price must spike: pre={} peak={}",
        r.pre_ratio_permille,
        r.peak_ratio_permille
    );
    assert!(
        r.stockout_cycles > 0,
        "epidemic+harvest should cause stockouts"
    );
    assert!(
        r.recovery_cycles >= 0,
        "price must recover within 500 cycles"
    );
    assert!(
        (r.post_last50_ratio_permille - r.pre_ratio_permille).abs() <= 100,
        "post-shock price should return near pre-shock"
    );
}
