//! 正确性单测（≥15）：闭式 F_n 与 Active 的 n=1 等价、n 步误差界、catch_up 幂等/单调/确定性、
//! zone 迟滞、观察者一致性、边界（pop 归零/封顶）、序列化往返。

use crate::integrate::{
    CatchUpRecord, apply_f_n, avg_pop_q12_geom, catch_up, catch_up_exact, clamp_state, due_integrate,
    f_n_pop_q12, group_checksum, integrate_phase, integrate_range,
};
use crate::model::{
    Group, Q12, SimMode, apply_event, due_event as model_due_event, init_world, metrics, step_active, world_checksum,
};
use crate::serialize::{decode_bg, decode_group, decode_world, encode_bg, encode_group, encode_world};
use crate::zone::{
    ZoneConfig, error_table, fsm_step, hysteresis_bench, observer_experiment, step_world, zone_check,
    zone_machine_experiment,
};

const SEED: u64 = 0x5EED_1234_ABCD_0001;

fn base_group(id: u32) -> Group {
    Group {
        id,
        pop: 300,
        pop_acc: 0,
        food: 100 * Q12,
        mood: 700,
        housing: 600,
        land_cap: 400,
        r_q12: 20,
        food_cap: 300 * Q12,
        last_tick: 0,
        mode: SimMode::Loaded,
        dirty: false,
        revision: 0,
        streak_hot: 0,
        streak_cold: 0,
        focus: false,
    }
}

// 1. 闭式人口 n=1 与精算公式逐位一致（含 pop<popt / pop>popt / pop==popt）
#[test]
fn f_n_1_pop_equals_active_formula() {
    let cases = [
        (100, 400, 20),
        (500, 200, 16),
        (300, 300, 24),
        (0, 1000, 12),
        (1000, 0, 40),
        (1, 500, 12),
        (499, 500, 16),
    ];
    for &(pop0, popt, r) in &cases {
        let pop0_q12 = pop0 as i64 * Q12;
        let popt_q12 = popt as i64 * Q12;
        let active_q12 = pop0_q12 + (r as i64 * (popt_q12 - pop0_q12)) / Q12;
        assert_eq!(f_n_pop_q12(pop0_q12, popt_q12, r, 1), active_q12, "case pop0={pop0} popt={popt} r={r}");
        assert_eq!(avg_pop_q12_geom(pop0_q12, popt_q12, r, 1), pop0_q12, "avg n=1 must equal pop0_q12");
    }
}

// 2. 连续量：apply_f_n(n=1) == step_active（非事件 tick），随机初始世界 300 组
#[test]
fn f_n_1_equals_active_continuous_random_states() {
    let world = init_world(300, SEED);
    for g0 in world {
        let tick = if model_due_event(g0.id, 1) { 2 } else { 1 };
        let mut a = g0;
        let mut b = g0;
        step_active(&mut a, tick, SEED);
        apply_f_n(&mut b, 1, SEED);
        assert_eq!(a.pop, b.pop, "pop id={}", g0.id);
        assert_eq!(a.food, b.food, "food id={}", g0.id);
        assert_eq!(a.mood, b.mood, "mood id={}", g0.id);
    }
}

// 3. catch_up(0→1) 与 step_active 逐位一致（含到期离散事件）
#[test]
fn catch_up_1tick_equals_active_including_event() {
    let world = init_world(300, SEED);
    let mut event_hits = 0;
    for g0 in world {
        let mut a = g0;
        step_active(&mut a, 1, SEED);
        let mut b = g0;
        b.mode = SimMode::Background;
        b.last_tick = 0;
        let rec = catch_up(&mut b, 1, SEED).expect("catch_up 0→1 must run");
        if model_due_event(g0.id, 1) {
            event_hits += 1;
        }
        assert_eq!(a.pop, b.pop, "pop id={}", g0.id);
        assert_eq!(a.food, b.food, "food id={}", g0.id);
        assert_eq!(a.mood, b.mood, "mood id={}", g0.id);
        assert_eq!(b.last_tick, 1);
        assert_eq!(b.mode, SimMode::Loaded);
        assert!(b.dirty);
        assert_eq!(b.revision, 1);
        assert_eq!(rec.events as u64, model_due_event(g0.id, 1) as u64);
        assert_eq!(rec.intervals, 1);
    }
    assert!(event_hits > 0, "fixture must hit at least one due event tick");
}

// 4. n=1 精确等价覆盖边界：食物归零/封顶、饥荒死亡、pop=0、pop>housing
#[test]
fn f_n_n1_clamp_and_famine_exact() {
    let mut cases = Vec::new();
    // 食物耗尽 + 饥荒
    let mut g = base_group(0);
    g.pop = 900;
    g.land_cap = 100;
    g.food = 0;
    cases.push(g);
    // 食物封顶 + 盈余
    let mut g = base_group(0);
    g.pop = 100;
    g.land_cap = 500;
    g.food = g.food_cap;
    cases.push(g);
    // pop = 0（吸收态）
    let mut g = base_group(0);
    g.pop = 0;
    g.food = 0;
    cases.push(g);
    // pop > housing（钳制）
    let mut g = base_group(0);
    g.pop = 700;
    g.housing = 500;
    g.land_cap = 800;
    g.food = g.food_cap;
    cases.push(g);
    // 小额缺口（ceil 至少死 1）
    let mut g = base_group(0);
    g.pop = 10;
    g.land_cap = 0;
    g.food = 0;
    cases.push(g);
    for g0 in cases {
        let mut a = g0;
        let mut b = g0;
        step_active(&mut a, 1, SEED); // id=0 → tick 1 非事件 tick
        assert!(!model_due_event(0, 1));
        apply_f_n(&mut b, 1, SEED);
        assert_eq!(a.pop, b.pop, "pop mismatch: {g0:?}");
        assert_eq!(a.food, b.food, "food mismatch: {g0:?}");
        assert_eq!(a.mood, b.mood, "mood mismatch: {g0:?}");
    }
}

// 5. n 步误差界（正常态：pop ≤2%、food ≤5%）
#[test]
fn f_n_error_within_bounds_normal() {
    let rows = error_table(&[1, 8, 40, 400], 500, SEED);
    assert_eq!(rows[0].max_abs_pop, 0);
    assert_eq!(rows[0].max_abs_food, 0);
    for row in &rows[1..] {
        assert!(
            row.max_pop_rel_normal <= 0.02,
            "n={} normal pop rel {} > 2%",
            row.n,
            row.max_pop_rel_normal
        );
        assert!(
            row.max_food_rel_normal <= 0.05,
            "n={} normal food rel {} > 5%",
            row.n,
            row.max_food_rel_normal
        );
    }
}

// 6. 误差表 n=1：所有组 pop/food/mood 逐位相等
#[test]
fn error_table_n1_exact_all_groups() {
    let rows = error_table(&[1], 300, SEED);
    let r = &rows[0];
    assert_eq!(r.exact_pop_groups, 300);
    assert_eq!(r.exact_food_groups, 300);
    assert_eq!(r.max_mood_abs, 0);
    assert_eq!(r.max_abs_pop, 0);
    assert_eq!(r.max_abs_food, 0);
}

// 7. 边界：pop=0 为吸收态，食物不再消耗，情绪回到基线 300
#[test]
fn active_pop_zero_is_absorbing() {
    let mut g = base_group(0);
    g.pop = 0;
    g.food = 50 * Q12;
    g.mood = 900;
    // 1..=39（id=0 的到期事件在 tick 40，避开离散事件）
    for t in 1..=39u64 {
        step_active(&mut g, t, SEED);
        assert_eq!(g.pop, 0);
    }
    assert_eq!(g.pop, 0);
    assert_eq!(g.food, 50 * Q12);
    // 情绪收敛到 target = 300 + 700 * food/food_cap = 300 + 700*50/300 = 416；
    // 整数除法向零截断在 |diff| < MOOD_DIV(8) 处有 ≤7‰ 死区 → 落在 [416, 423]
    assert!((416..=423).contains(&g.mood), "mood={}", g.mood);
}

// 8. 边界：人口不超过 housing / popt 并收敛到 Popt
#[test]
fn active_pop_capped_and_converges_to_popt() {
    let mut g = base_group(0);
    g.pop = 900;
    g.housing = 1000;
    g.land_cap = 1000;
    g.r_q12 = 40;
    g.food = g.food_cap;
    for t in 1..=2000u64 {
        step_active(&mut g, t, SEED);
        assert!(g.pop <= g.housing);
    }
    // 40 tick 错相的离散事件（瘟疫 −1/64）使平衡略低于 Popt；允许 [950, 1000]
    assert!(g.pop >= 950 && g.pop <= 1000, "should hover near Popt=1000, got {}", g.pop);
    // 超上限初始值：向 popt 回落且不越界
    let mut g = base_group(1);
    g.pop = 1500;
    g.housing = 1000;
    g.land_cap = 1000;
    g.food = g.food_cap;
    step_active(&mut g, 1, SEED);
    assert!(g.pop <= 1500 && g.pop >= 1000);
    assert!(g.pop <= g.housing);
}

// 9. 饥荒：land_cap=0 时食物耗尽、人口归零（不出现负数）
#[test]
fn famine_drains_food_and_pop_to_zero() {
    let mut g = base_group(0);
    g.pop = 2000;
    g.land_cap = 0;
    g.housing = 3000;
    g.r_q12 = 12;
    g.food = 5 * Q12;
    g.food_cap = 10 * Q12;
    let mut reached_zero = false;
    for t in 1..=5000u64 {
        step_active(&mut g, t, SEED);
        assert!(g.pop >= 0, "pop must never be negative");
        assert!(g.food >= 0);
        if g.pop == 0 {
            reached_zero = true;
            break;
        }
    }
    assert!(reached_zero, "famine with land_cap=0 must drive pop to 0 (pop={})", g.pop);
    assert_eq!(g.food, 0);
}

// 10. catch_up 幂等：对同一 t1 重复调用返回 None 且状态逐字段不变
#[test]
fn catch_up_idempotent_same_t1() {
    let mut g = base_group(0);
    g.mode = SimMode::Background;
    g.last_tick = 0;
    let rec = catch_up(&mut g, 40, SEED).expect("first catch_up");
    assert!(rec.intervals >= 1);
    let snap = g;
    let rec2 = catch_up(&mut g, 40, SEED);
    assert!(rec2.is_none(), "second catch_up at same tick must be a no-op");
    assert_eq!(g, snap, "state must be unchanged after idempotent call");
}

// 11. catch_up 单调：不回退（t1 <= last_tick 不改变状态）
#[test]
fn catch_up_monotonic_ignores_past() {
    let mut g = base_group(0);
    g.mode = SimMode::Background;
    g.last_tick = 0;
    let _ = catch_up(&mut g, 50, SEED);
    let snap = g;
    assert!(catch_up(&mut g, 30, SEED).is_none());
    assert!(catch_up(&mut g, 50, SEED).is_none());
    assert_eq!(g, snap);
}

// 12. catch_up 确定性：两个副本同输入 → 状态与记录逐字段一致
#[test]
fn catch_up_deterministic_two_copies() {
    for id in [0u32, 7, 39, 123] {
        let mut a = base_group(id);
        let mut b = base_group(id);
        for g in [&mut a, &mut b] {
            g.mode = SimMode::Background;
            g.last_tick = 0;
            g.pop = 800;
            g.land_cap = 300;
            g.food = 10 * Q12;
        }
        let ra: CatchUpRecord = catch_up(&mut a, 400, SEED).unwrap();
        let rb: CatchUpRecord = catch_up(&mut b, 400, SEED).unwrap();
        assert_eq!(ra, rb);
        assert_eq!(a, b);
        assert_eq!(group_checksum(&a), ra.checksum);
    }
}

// 13. catch_up 在积分点处可拆分：catch_up(0→t1)+catch_up(t1→80) == catch_up(0→80)
#[test]
fn catch_up_split_additivity_at_integration_point() {
    let mut a = base_group(0);
    a.mode = SimMode::Background;
    a.last_tick = 0;
    let _ = catch_up(&mut a, 80, SEED);

    let phase = integrate_phase(0);
    let t1 = if phase == 0 { 8 } else { 8 - phase };
    assert!(due_integrate(0, t1), "t1={t1} must be an integration point");
    let mut b = base_group(0);
    b.mode = SimMode::Background;
    b.last_tick = 0;
    let _ = catch_up(&mut b, t1, SEED).unwrap();
    b.mode = SimMode::Background;
    b.last_tick = t1;
    let _ = catch_up(&mut b, 80, SEED).unwrap();
    assert_eq!(a.pop, b.pop);
    assert_eq!(a.food, b.food);
    assert_eq!(a.mood, b.mood);
    assert_eq!(a.last_tick, b.last_tick);
}

// 14. catch_up 七步副作用：切 zone→Loaded、last_tick=t1、dirty、revision+1、迟滞清零、记录完整
#[test]
fn catch_up_switches_zone_dirty_revision_and_record() {
    let mut g = base_group(0);
    g.mode = SimMode::Background;
    g.last_tick = 0;
    g.dirty = false;
    g.revision = 5;
    g.streak_hot = 1;
    g.streak_cold = 3;
    let rec = catch_up(&mut g, 40, SEED).expect("catch_up");
    assert_eq!(g.mode, SimMode::Loaded);
    assert_eq!(g.last_tick, 40);
    assert!(g.dirty);
    assert_eq!(g.revision, 6);
    assert_eq!(g.streak_hot, 0);
    assert_eq!(g.streak_cold, 0);
    assert_eq!(rec.id, 0);
    assert_eq!(rec.t0, 0);
    assert_eq!(rec.t1, 40);
    assert!(!rec.exact);
    // 期望边界：区间 (0,40] 内的 INTEGRATE 积分点 + 到期事件 tick
    let mut boundaries = 0u32;
    let mut events = 0u32;
    for t in 1..=40u64 {
        if due_integrate(0, t) {
            boundaries += 1;
        }
        if model_due_event(0, t) {
            events += 1;
            if !due_integrate(0, t) {
                boundaries += 1;
            }
        }
    }
    assert_eq!(rec.intervals, boundaries);
    assert_eq!(rec.events, events);
    assert_eq!(rec.checksum, group_checksum(&g));
    assert_eq!(rec.pop_after, g.pop);
    assert_eq!(rec.food_after, g.food);
}

// 15. integrated=false 安全默认：catch_up_exact 与逐 tick step_active 逐位一致
#[test]
fn catch_up_exact_matches_active() {
    let world = init_world(120, SEED);
    for g0 in world {
        let mut a = g0;
        for t in 1..=40u64 {
            step_active(&mut a, t, SEED);
            a.last_tick = t;
        }
        let mut b = g0;
        b.mode = SimMode::Background;
        b.last_tick = 0;
        let rec = catch_up_exact(&mut b, 40, SEED).unwrap();
        assert!(rec.exact);
        assert_eq!(a.pop, b.pop, "id={}", g0.id);
        assert_eq!(a.food, b.food, "id={}", g0.id);
        assert_eq!(a.mood, b.mood, "id={}", g0.id);
        assert_eq!(b.last_tick, 40);
        assert_eq!(b.mode, SimMode::Loaded);
    }
}

// 16. zone 迟滞：进入 Loaded 需连续 2 次热检查
#[test]
fn zone_hysteresis_enter_requires_two_hot_checks() {
    let cfg = ZoneConfig::default();
    let mut g = base_group(0);
    g.mode = SimMode::Background;
    g.last_tick = 0;
    g.focus = true;
    // 第 1 次热检查：不切换
    assert!(!zone_check(&mut g, 8, SEED, &cfg));
    assert_eq!(g.mode, SimMode::Background);
    assert_eq!(g.streak_hot, 1);
    // 第 2 次热检查：切到 Loaded 并执行 catch_up(0→16)
    assert!(zone_check(&mut g, 16, SEED, &cfg));
    assert_eq!(g.mode, SimMode::Loaded);
    assert_eq!(g.last_tick, 16);
    assert_eq!(g.streak_hot, 0);
    assert_eq!(g.streak_cold, 0);
    assert!(g.dirty);
}

// 17. zone 迟滞：退出 Loaded 需连续 4 次冷检查（3 次不抖）
#[test]
fn zone_hysteresis_exit_requires_four_cold_checks() {
    let cfg = ZoneConfig::default();
    let mut g = base_group(0);
    g.mode = SimMode::Loaded;
    g.focus = false;
    for (i, tick) in [8u64, 16, 24].iter().enumerate() {
        assert!(!zone_check(&mut g, *tick, SEED, &cfg), "check {}", i + 1);
        assert_eq!(g.mode, SimMode::Loaded);
    }
    assert!(zone_check(&mut g, 32, SEED, &cfg));
    assert_eq!(g.mode, SimMode::Settled);
    assert_eq!(g.last_tick, 32);
    assert_eq!(g.streak_cold, 0);
}

// 18. 迟滞防抖：噪声信号下带迟滞切换次数显著少于无迟滞
#[test]
fn zone_hysteresis_reduces_switches_vs_none() {
    for &tp in &[8u64, 16, 32] {
        let h = hysteresis_bench(200, 4000, tp, 8);
        assert!(
            h.switches_hyst < h.switches_no_hyst,
            "toggle_period={tp}: hyst={} no={}",
            h.switches_hyst,
            h.switches_no_hyst
        );
        assert!(h.switches_hyst * 2 <= h.switches_no_hyst, "toggle_period={tp}: expected ≥2× reduction");
    }
    // 纯状态转移函数：单次热不够、3 次冷不够
    let cfg = ZoneConfig::default();
    let (m, sh, _) = fsm_step(SimMode::Background, 0, 0, true, &cfg);
    assert_eq!((m, sh), (SimMode::Background, 1));
    let (m, _, _) = fsm_step(SimMode::Background, 1, 0, true, &cfg);
    assert_eq!(m, SimMode::Loaded);
    let (m, _, sc) = fsm_step(SimMode::Loaded, 0, 2, false, &cfg);
    assert_eq!((m, sc), (SimMode::Loaded, 3));
    let (m, _, _) = fsm_step(SimMode::Loaded, 0, 3, false, &cfg);
    assert_eq!(m, SimMode::Settled);
}

// 19. 完整 zone 状态机：冷 → Background，热（Focus 命令）→ 迟滞后 catch_up 回 Loaded
#[test]
fn zone_background_integrates_and_returns_to_loaded() {
    let cfg = ZoneConfig::default();
    let mut gs = init_world(16, SEED);
    for g in gs.iter_mut() {
        g.focus = false;
    }
    for tick in 1..=400u64 {
        step_world(&mut gs, tick, SEED, &cfg);
    }
    assert!(gs.iter().all(|g| g.mode == SimMode::Background), "all groups should cool to Background");
    assert!(gs.iter().all(|g| g.last_tick > 0 && g.last_tick <= 400));
    // 热（Focus 命令写入模拟状态）
    for g in gs.iter_mut() {
        g.focus = true;
    }
    let mut total_switches = 0u32;
    for tick in 401..=440u64 {
        total_switches += step_world(&mut gs, tick, SEED, &cfg);
    }
    assert_eq!(total_switches, 16, "each group switches once");
    assert!(gs.iter().all(|g| g.mode == SimMode::Loaded));
    assert!(gs.iter().all(|g| g.last_tick == 440));
    assert!(gs.iter().all(|g| g.dirty));
    assert!(gs.iter().all(|g| g.pop >= 0 && g.food >= 0 && g.food <= g.food_cap));
}

// 20. 观察者一致性：40/400 tick Background 后 catch_up，聚合与逐组误差在设计界内
#[test]
fn observer_consistency_40_and_400_within_bounds() {
    let r40 = observer_experiment(256, 4200, SEED, 20, 40, 0.02, 0.05);
    assert!(r40.within_bounds, "cold=40 out of bounds: pop={}% food={}% max_pop={}% max_food={}%",
        r40.agg_pop_rel * 100.0, r40.agg_food_rel * 100.0, r40.max_group_pop_rel * 100.0, r40.max_group_food_rel * 100.0);
    let r400 = observer_experiment(256, 4200, SEED, 20, 400, 0.02, 0.05);
    assert!(r400.within_bounds, "cold=400 out of bounds: pop={}% food={}% max_pop={}% max_food={}%",
        r400.agg_pop_rel * 100.0, r400.agg_food_rel * 100.0, r400.max_group_pop_rel * 100.0, r400.max_group_food_rel * 100.0);
    assert!(r400.cycles >= 9);
    assert!(r400.max_abs_pop_diff < r400.control.pop as i64);
}

// 21. 观察者实验确定性：同参数两次运行校验和/指标完全一致
#[test]
fn observer_experiment_deterministic_two_runs() {
    let a = observer_experiment(128, 1500, SEED, 20, 100, 0.02, 0.05);
    let b = observer_experiment(128, 1500, SEED, 20, 100, 0.02, 0.05);
    assert_eq!(a.experiment_checksum, b.experiment_checksum);
    assert_eq!(a.control_checksum, b.control_checksum);
    assert_eq!(a.experiment, b.experiment);
    assert_eq!(a.control, b.control);
    assert_eq!(a.max_abs_pop_diff, b.max_abs_pop_diff);
}

// 22. 完整 zone 状态机确定性：双实例同调度终态哈希一致
#[test]
fn zone_machine_experiment_deterministic() {
    let cfg = ZoneConfig::default();
    let (a, sa) = zone_machine_experiment(64, 1200, SEED, 200, 500, &cfg);
    let (b, sb) = zone_machine_experiment(64, 1200, SEED, 200, 500, &cfg);
    assert_eq!(sa, sb);
    assert_eq!(a.experiment_checksum, b.experiment_checksum);
    assert_eq!(a.control_checksum, b.control_checksum);
    assert_eq!(a.experiment, b.experiment);
}

// 23. LOD 切换顺序无关：先 A 后 B == 先 B 后 A（组独立）
#[test]
fn lod_switch_order_invariance() {
    let mut w1 = init_world(2, SEED);
    let mut w2 = init_world(2, SEED);
    for w in [&mut w1, &mut w2] {
        for g in w.iter_mut() {
            g.mode = SimMode::Background;
            g.last_tick = 0;
        }
    }
    let _ = catch_up(&mut w1[0], 40, SEED);
    let _ = catch_up(&mut w1[1], 40, SEED);
    let _ = catch_up(&mut w2[1], 40, SEED);
    let _ = catch_up(&mut w2[0], 40, SEED);
    assert_eq!(w1, w2);
    assert_eq!(world_checksum(&w1), world_checksum(&w2));
}

// 24. 序列化往返：world（含 zone 档位/迟滞/last_tick/dirty/revision）编码→解码逐字段一致
#[test]
fn serialization_world_roundtrip() {
    let mut gs = init_world(64, SEED);
    for (i, g) in gs.iter_mut().enumerate() {
        g.mode = match i % 4 {
            0 => SimMode::Loaded,
            1 => SimMode::Settled,
            2 => SimMode::Periphery,
            _ => SimMode::Background,
        };
        g.last_tick = (i as u64) * 37;
        g.dirty = i % 2 == 0;
        g.revision = i as u32 * 3;
        g.streak_hot = (i % 3) as u8;
        g.streak_cold = (i % 5) as u8;
        g.focus = i % 7 == 0;
    }
    let enc = encode_world(&gs);
    let dec = decode_world(&enc).expect("decode_world");
    assert_eq!(gs, dec);
    assert_eq!(world_checksum(&gs), world_checksum(&dec));
    assert_eq!(enc, encode_world(&dec), "re-encode must be byte-identical");
    // 单行编解码
    for g in &gs {
        let line = encode_group(g);
        assert_eq!(decode_group(&line).as_ref(), Some(g));
    }
}

// 25. 序列化损坏检测：篡改任意一个字符 → 校验和失败返回 None
#[test]
fn serialization_corruption_detected() {
    let gs = init_world(16, SEED);
    let enc = encode_world(&gs);
    let bytes = enc.as_bytes();
    let mut bad = bytes.to_vec();
    // 篡改第 2 行（首个 group 的 pop 字段附近）
    let pos = enc.find("\n0 ").expect("first group line") + 3;
    bad[pos] = if bad[pos] == b'5' { b'6' } else { b'5' };
    let bad_s = String::from_utf8(bad).unwrap();
    assert!(decode_world(&bad_s).is_none(), "tampered payload must fail checksum");
    // 截断
    let cut = &enc[..enc.len() / 2];
    assert!(decode_world(cut).is_none());
}

// 26. 背景态 ↔ 活跃态互转 + 背景标量编解码往返
#[test]
fn bg_active_conversion_roundtrip() {
    let mut g = base_group(42);
    g.pop = 321;
    g.food = 123 * Q12 + 77;
    g.mood = 654;
    g.last_tick = 987;
    g.mode = SimMode::Background;
    g.pop_acc = 2048;
    let bg = g.to_bg();
    assert_eq!(bg.id, g.id);
    assert_eq!(bg.pop_q12, g.pop as i64 * Q12 + g.pop_acc as i64);
    assert_eq!(bg.food, g.food);
    assert_eq!(bg.mood, g.mood);
    assert_eq!(bg.last_tick, g.last_tick);
    let s = encode_bg(&bg);
    let bg2 = decode_bg(&s).expect("decode_bg");
    assert_eq!(bg, bg2);
    let mut g2 = g;
    g2.pop = 0;
    g2.pop_acc = 0;
    g2.food = 0;
    g2.mood = 0;
    g2.last_tick = 0;
    g2.write_bg(&bg2);
    assert_eq!(g2.pop, g.pop);
    assert_eq!(g2.pop_acc, g.pop_acc);
    assert_eq!(g2.food, g.food);
    assert_eq!(g2.mood, g.mood);
    assert_eq!(g2.last_tick, g.last_tick);
    assert_eq!(g2.housing, g.housing, "static params preserved");
    assert_eq!(g2.mode, SimMode::Background);
}

// 27. 大 n / 极端值：F_n 无溢出、全部钳制在合法区间
#[test]
fn f_n_large_n_no_overflow_and_clamped() {
    let mut g = base_group(0);
    g.pop = 5000;
    g.housing = 5000;
    g.land_cap = 5000;
    g.r_q12 = 40;
    g.food = g.food_cap;
    g.mood = 900;
    apply_f_n(&mut g, 100_000, SEED);
    assert_eq!(g.pop, 5000);
    assert_eq!(g.food, g.food_cap);
    assert!(g.mood <= 1000 && g.mood >= 0);
    // 从 0 出发的大 n：收敛到 popt，不越界
    let mut g = base_group(1);
    g.pop = 0;
    g.housing = 100;
    g.land_cap = 100;
    g.r_q12 = 16;
    g.food = 0;
    apply_f_n(&mut g, 400, SEED);
    assert!(g.pop >= 0 && g.pop <= 100);
    assert!(g.food >= 0 && g.food <= g.food_cap);
    assert_eq!(f_n_pop_q12(0, 1000 * Q12, 16, 100_000), 1000 * Q12);
    // clamp_state 兜底
    let mut g = base_group(2);
    g.pop = -5;
    g.pop_acc = 99999;
    g.food = -1;
    g.mood = 5000;
    assert!(clamp_state(&mut g));
    assert_eq!(g.pop, 0);
    assert_eq!(g.pop_acc, 4095);
    assert_eq!(g.food, 0);
    assert_eq!(g.mood, 1000);
}

// 28. 辅助一致性：integrate_range 对 n=1（非事件 tick）与 apply_f_n 一致；事件应用后指标有限
#[test]
fn integrate_range_matches_apply_f_n_and_metrics_bounded() {
    let mut a = base_group(3);
    let mut b = base_group(3);
    let (ints, evs) = integrate_range(&mut a, 0, 1, SEED, 8);
    apply_f_n(&mut b, 1, SEED);
    assert_eq!(ints, 1);
    assert_eq!(evs, 0);
    assert_eq!(a.pop, b.pop);
    assert_eq!(a.food, b.food);
    assert_eq!(a.mood, b.mood);
    // 手动事件：丰收不超上限、瘟疫不减到负
    let mut g = base_group(4);
    g.food = g.food_cap - 1;
    g.pop = 1;
    apply_event(&mut g, 40, SEED);
    assert!(g.food <= g.food_cap && g.food >= 0 && g.pop >= 0);
    let m = metrics(&init_world(10, SEED));
    assert_eq!(m.groups, 10);
    assert!(m.pop > 0 && m.food > 0);
}
