//! LOD 四档状态机（`Loaded/Settled/Periphery/Background`）+ 迟滞（进 2 次热 / 退 4 次冷，Periphery→Background 再 8 次冷）
//! + 观察者一致性实验 + 误差界表 + 迟滞防抖基准。
//!
//! 铁律：`focus` 是模拟状态（由 `CommandKind::Focus` / 事件设置），zone 判定**只看模拟状态、不看镜头**。

use crate::integrate::{
    BG_PERIOD, CatchUpRecord, INTEGRATE_PERIOD, SETTLED_PERIOD, advance_exact, catch_up, catch_up_exact,
    due_bg, due_integrate, integrate_block,
};
use crate::model::{Group, Metrics, SimMode, init_world, metrics, step_active, world_checksum};

/// zone 配置（迟滞参数）。
#[derive(Clone, Copy, Debug)]
pub struct ZoneConfig {
    /// 每 8 tick 检查一次（错相 `(tick + id*7) % 8 == 0`）。
    pub check_period: u64,
    /// 进入 Loaded 需连续热检查次数（默认 2）。
    pub hot_enter: u8,
    /// 退出 Loaded→Settled 与 Settled→Periphery 需连续冷检查次数（默认 4）。
    pub cold_exit: u8,
    /// Periphery→Background 需连续冷检查次数（默认 8）。
    pub cold_to_bg: u8,
    /// 是否启用迟滞（false 等价 1/1/1，用于防抖对照）。
    pub hysteresis: bool,
    /// 是否启用闭式积分（false = P1 安全默认：逐 tick 精确 f）。
    pub integrated: bool,
}

impl Default for ZoneConfig {
    fn default() -> Self {
        ZoneConfig { check_period: 8, hot_enter: 2, cold_exit: 4, cold_to_bg: 8, hysteresis: true, integrated: true }
    }
}

/// 纯状态转移函数（无副作用，供 `zone_check` 与迟滞基准共用）。
/// 返回 `(new_mode, streak_hot, streak_cold)`。
pub fn fsm_step(mode: SimMode, sh: u8, sc: u8, hot: bool, cfg: &ZoneConfig) -> (SimMode, u8, u8) {
    let need_hot = if cfg.hysteresis { cfg.hot_enter.max(1) } else { 1 };
    let need_exit = if cfg.hysteresis { cfg.cold_exit.max(1) } else { 1 };
    let need_bg = if cfg.hysteresis { cfg.cold_to_bg.max(1) } else { 1 };
    if hot {
        let sh = sh.saturating_add(1);
        if mode != SimMode::Loaded && sh >= need_hot {
            (SimMode::Loaded, 0, 0)
        } else {
            (mode, sh, 0)
        }
    } else {
        let sc = sc.saturating_add(1);
        match mode {
            SimMode::Loaded if sc >= need_exit => (SimMode::Settled, 0, 0),
            SimMode::Settled if sc >= need_exit => (SimMode::Periphery, 0, 0),
            SimMode::Periphery if sc >= need_bg => (SimMode::Background, 0, 0),
            _ => (mode, 0, sc),
        }
    }
}

/// zone 检查（带副作用）：`Loaded→Settled` 无需补结；`Settled→Periphery` 先精确同步到 tick；
/// `Periphery/Background→Loaded` 执行 `catch_up`（或 `integrated=false` 时 `catch_up_exact`）。返回是否发生切换。
pub fn zone_check(g: &mut Group, tick: u64, seed: u64, cfg: &ZoneConfig) -> bool {
    let prev = g.mode;
    let (new_mode, nsh, nsc) = fsm_step(g.mode, g.streak_hot, g.streak_cold, g.focus, cfg);
    g.streak_hot = nsh;
    g.streak_cold = nsc;
    if new_mode == prev {
        return false;
    }
    match new_mode {
        SimMode::Loaded => match prev {
            SimMode::Periphery | SimMode::Background => {
                let rec: Option<CatchUpRecord> = if cfg.integrated {
                    catch_up(g, tick, seed)
                } else {
                    catch_up_exact(g, tick, seed)
                };
                if rec.is_none() {
                    // 周期积分刚好在本次检查前已推进到 tick：只需切 zone
                    g.mode = SimMode::Loaded;
                    g.streak_hot = 0;
                    g.streak_cold = 0;
                }
            }
            SimMode::Settled => {
                if g.last_tick < tick {
                    advance_exact(g, tick, seed);
                }
                g.mode = SimMode::Loaded;
                g.last_tick = tick;
                g.dirty = true;
                g.revision = g.revision.wrapping_add(1);
            }
            SimMode::Loaded => {}
        },
        SimMode::Settled => {
            g.mode = SimMode::Settled;
            g.last_tick = tick;
        }
        SimMode::Periphery => {
            if g.last_tick < tick {
                advance_exact(g, tick, seed);
            }
            g.mode = SimMode::Periphery;
            g.last_tick = tick;
        }
        SimMode::Background => {
            // 保留 last_tick，由背景积分器从 last_tick 推进（不丢 tick）
            g.mode = SimMode::Background;
        }
    }
    true
}

/// 单 tick 推进整个世界（按各 group 当前 mode 执行），随后执行错相的 zone 检查。返回本 tick 切换次数。
pub fn step_world(groups: &mut [Group], tick: u64, seed: u64, cfg: &ZoneConfig) -> u32 {
    for g in groups.iter_mut() {
        match g.mode {
            SimMode::Loaded => {
                step_active(g, tick, seed);
                g.last_tick = tick;
            }
            SimMode::Settled => {
                if tick > g.last_tick && (tick + g.id as u64) % SETTLED_PERIOD == 0 {
                    advance_exact(g, tick, seed);
                }
            }
            SimMode::Periphery => {
                if due_integrate(g.id, tick) {
                    if cfg.integrated {
                        integrate_block(g, tick, seed, INTEGRATE_PERIOD);
                    } else {
                        advance_exact(g, tick, seed);
                    }
                }
            }
            SimMode::Background => {
                if due_bg(g.id, tick) {
                    if cfg.integrated {
                        integrate_block(g, tick, seed, BG_PERIOD);
                    } else {
                        advance_exact(g, tick, seed);
                    }
                }
            }
        }
    }
    let mut switches = 0u32;
    for g in groups.iter_mut() {
        if (tick + (g.id as u64) * 7) % cfg.check_period == 0 && zone_check(g, tick, seed, cfg) {
            switches += 1;
        }
    }
    switches
}

/// 对照组：全程 Loaded 精算（一直观察）。
pub fn run_control(groups: &mut [Group], ticks: u64, seed: u64) {
    for tick in 1..=ticks {
        for g in groups.iter_mut() {
            step_active(g, tick, seed);
            g.last_tick = tick;
            g.mode = SimMode::Loaded;
        }
    }
}

/// 观察者一致性结果（直接周期实验：暖 Loaded `warm_len` tick → 冷 Background `cold_len` tick → `catch_up`）。
#[derive(Clone, Debug)]
pub struct ConsistencyResult {
    pub groups: usize,
    pub ticks: u64,
    pub warm_len: u64,
    pub cold_len: u64,
    pub cycles: u32,
    pub control: Metrics,
    pub experiment: Metrics,
    pub agg_pop_rel: f64,
    pub agg_food_rel: f64,
    pub agg_mood_abs: f64,
    pub max_group_pop_rel: f64,
    pub p95_group_pop_rel: f64,
    pub mean_group_pop_rel: f64,
    pub max_group_food_rel: f64,
    pub p95_group_food_rel: f64,
    pub mean_group_food_rel: f64,
    pub max_abs_pop_diff: i64,
    pub max_abs_food_diff: i64,
    pub first_divergence_tick: Option<u64>,
    pub max_agg_pop_rel_seen: f64,
    pub max_agg_food_rel_seen: f64,
    pub control_checksum: u64,
    pub experiment_checksum: u64,
    pub within_bounds: bool,
    pub catchups: u32,
}

#[inline]
fn rel(a: i64, b: i64) -> f64 {
    let denom = (b.abs() as f64).max(1.0);
    (a - b).abs() as f64 / denom
}

fn p95(sorted: &[f64]) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() as f64 * 0.95).ceil() as usize).saturating_sub(1).min(sorted.len() - 1);
    sorted[idx]
}

/// 直接周期实验：对照组全程 Active；实验组每周期 `warm_len` tick Loaded + `cold_len` tick Background（每 40 tick 闭式积分），
/// 周期末 `catch_up` 切回 Loaded。逐 tick 比较聚合指标，记录 `FirstDivergence` 风格最大偏差。
pub fn observer_experiment(
    n_groups: usize,
    ticks: u64,
    seed: u64,
    warm_len: u64,
    cold_len: u64,
    pop_bound: f64,
    food_bound: f64,
) -> ConsistencyResult {
    let mut control = init_world(n_groups, seed);
    let mut exp = init_world(n_groups, seed);
    let cycle = warm_len + cold_len;
    assert!(cycle >= 2 && warm_len >= 1 && cold_len >= 1);

    let mut first_div: Option<u64> = None;
    let mut max_agg_pop = 0.0f64;
    let mut max_agg_food = 0.0f64;
    let mut catchups = 0u32;
    let mut cycles = 0u32;

    for tick in 1..=ticks {
        // 对照组：一直观察（全程 Loaded 精算）
        for g in control.iter_mut() {
            step_active(g, tick, seed);
            g.last_tick = tick;
            g.mode = SimMode::Loaded;
        }
        // 实验组：暖（Loaded 精算）→ 冷（Background 积分）→ 周期末 catch_up
        let phase = (tick - 1) % cycle + 1; // 1..=cycle
        for g in exp.iter_mut() {
            if phase <= warm_len {
                step_active(g, tick, seed);
                g.last_tick = tick;
                g.mode = SimMode::Loaded;
                g.focus = true;
            } else if phase < cycle {
                g.mode = SimMode::Background;
                g.focus = false;
                if due_bg(g.id, tick) {
                    integrate_block(g, tick, seed, BG_PERIOD);
                }
            } else {
                // 周期末：Background → Loaded 的 catch_up（七步）
                g.mode = SimMode::Background;
                g.focus = false;
                match catch_up(g, tick, seed) {
                    Some(_) => catchups += 1,
                    None => {
                        g.mode = SimMode::Loaded;
                        g.last_tick = tick;
                        catchups += 1;
                    }
                }
                cycles += 1;
            }
        }
        // 逐 tick 比较聚合指标
        let mc = metrics(&control);
        let me = metrics(&exp);
        let rp = rel(me.pop, mc.pop);
        let rf = rel(me.food, mc.food);
        if rp > max_agg_pop {
            max_agg_pop = rp;
        }
        if rf > max_agg_food {
            max_agg_food = rf;
        }
        if first_div.is_none() && (rp > pop_bound || rf > food_bound) {
            first_div = Some(tick);
        }
    }

    let mc = metrics(&control);
    let me = metrics(&exp);
    let mut pop_rels = Vec::with_capacity(n_groups);
    let mut food_rels = Vec::with_capacity(n_groups);
    let mut max_abs_pop = 0i64;
    let mut max_abs_food = 0i64;
    for (c, e) in control.iter().zip(exp.iter()) {
        pop_rels.push(rel(e.pop as i64, c.pop as i64));
        food_rels.push(rel(e.food, c.food));
        max_abs_pop = max_abs_pop.max((e.pop as i64 - c.pop as i64).abs());
        max_abs_food = max_abs_food.max((e.food - c.food).abs());
    }
    let mean_pop = pop_rels.iter().sum::<f64>() / pop_rels.len().max(1) as f64;
    let mean_food = food_rels.iter().sum::<f64>() / food_rels.len().max(1) as f64;
    pop_rels.sort_by(|a, b| a.partial_cmp(b).unwrap());
    food_rels.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p95_pop = p95(&pop_rels);
    let p95_food = p95(&food_rels);
    let max_pop = *pop_rels.last().unwrap_or(&0.0);
    let max_food = *food_rels.last().unwrap_or(&0.0);

    let agg_pop_rel = rel(me.pop, mc.pop);
    let agg_food_rel = rel(me.food, mc.food);
    let agg_mood_abs = (me.mood_sum - mc.mood_sum).abs() as f64 / n_groups.max(1) as f64;
    let within_bounds = agg_pop_rel <= pop_bound && agg_food_rel <= food_bound && max_pop <= pop_bound && max_food <= food_bound;

    ConsistencyResult {
        groups: n_groups,
        ticks,
        warm_len,
        cold_len,
        cycles,
        control: mc,
        experiment: me,
        agg_pop_rel,
        agg_food_rel,
        agg_mood_abs,
        max_group_pop_rel: max_pop,
        p95_group_pop_rel: p95_pop,
        mean_group_pop_rel: mean_pop,
        max_group_food_rel: max_food,
        p95_group_food_rel: p95_food,
        mean_group_food_rel: mean_food,
        max_abs_pop_diff: max_abs_pop,
        max_abs_food_diff: max_abs_food,
        first_divergence_tick: first_div,
        max_agg_pop_rel_seen: max_agg_pop,
        max_agg_food_rel_seen: max_agg_food,
        control_checksum: world_checksum(&control),
        experiment_checksum: world_checksum(&exp),
        within_bounds,
        catchups,
    }
}

/// 完整 zone 状态机（含迟滞）观察者一致性：`focus` 按周期切换（模拟 Focus 命令），
/// 对照组全程 Loaded，实验组经 `step_world` 走四档与迟滞。返回终态比较与切换计数。
pub fn zone_machine_experiment(
    n_groups: usize,
    ticks: u64,
    seed: u64,
    warm_len: u64,
    cold_len: u64,
    cfg: &ZoneConfig,
) -> (ConsistencyResult, u32) {
    let mut control = init_world(n_groups, seed);
    let mut exp = init_world(n_groups, seed);
    let cycle = warm_len + cold_len;
    let mut switches = 0u32;
    let mut first_div: Option<u64> = None;
    let mut max_agg_pop = 0.0f64;
    let mut max_agg_food = 0.0f64;
    for tick in 1..=ticks {
        for g in control.iter_mut() {
            step_active(g, tick, seed);
            g.last_tick = tick;
            g.mode = SimMode::Loaded;
        }
        let phase = (tick - 1) % cycle + 1;
        let hot = phase <= warm_len;
        for g in exp.iter_mut() {
            g.focus = hot;
        }
        switches += step_world(&mut exp, tick, seed, cfg);
        let mc = metrics(&control);
        let me = metrics(&exp);
        let rp = rel(me.pop, mc.pop);
        let rf = rel(me.food, mc.food);
        max_agg_pop = max_agg_pop.max(rp);
        max_agg_food = max_agg_food.max(rf);
        if first_div.is_none() && (rp > 0.02 || rf > 0.05) {
            first_div = Some(tick);
        }
    }
    let mc = metrics(&control);
    let me = metrics(&exp);
    let mut pop_rels = Vec::with_capacity(n_groups);
    let mut food_rels = Vec::with_capacity(n_groups);
    let mut max_abs_pop = 0i64;
    let mut max_abs_food = 0i64;
    for (c, e) in control.iter().zip(exp.iter()) {
        pop_rels.push(rel(e.pop as i64, c.pop as i64));
        food_rels.push(rel(e.food, c.food));
        max_abs_pop = max_abs_pop.max((e.pop as i64 - c.pop as i64).abs());
        max_abs_food = max_abs_food.max((e.food - c.food).abs());
    }
    let mean_pop = pop_rels.iter().sum::<f64>() / pop_rels.len().max(1) as f64;
    let mean_food = food_rels.iter().sum::<f64>() / food_rels.len().max(1) as f64;
    pop_rels.sort_by(|a, b| a.partial_cmp(b).unwrap());
    food_rels.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let max_pop = *pop_rels.last().unwrap_or(&0.0);
    let max_food = *food_rels.last().unwrap_or(&0.0);
    let agg_pop_rel = rel(me.pop, mc.pop);
    let agg_food_rel = rel(me.food, mc.food);
    let res = ConsistencyResult {
        groups: n_groups,
        ticks,
        warm_len,
        cold_len,
        cycles: (ticks / cycle) as u32,
        control: mc,
        experiment: me,
        agg_pop_rel,
        agg_food_rel,
        agg_mood_abs: (me.mood_sum - mc.mood_sum).abs() as f64 / n_groups.max(1) as f64,
        max_group_pop_rel: max_pop,
        p95_group_pop_rel: p95(&pop_rels),
        mean_group_pop_rel: mean_pop,
        max_group_food_rel: max_food,
        p95_group_food_rel: p95(&food_rels),
        mean_group_food_rel: mean_food,
        max_abs_pop_diff: max_abs_pop,
        max_abs_food_diff: max_abs_food,
        first_divergence_tick: first_div,
        max_agg_pop_rel_seen: max_agg_pop,
        max_agg_food_rel_seen: max_agg_food,
        control_checksum: world_checksum(&control),
        experiment_checksum: world_checksum(&exp),
        within_bounds: agg_pop_rel <= 0.02 && agg_food_rel <= 0.05 && max_pop <= 0.02 && max_food <= 0.05,
        catchups: 0,
    };
    (res, switches)
}

/// `F_n` / catch_up 误差表一行（`advance_integrated` vs `advance_exact`，同一初始世界）。
#[derive(Clone, Copy, Debug)]
pub struct ErrorRow {
    pub n: u64,
    pub groups: usize,
    pub max_abs_pop: i64,
    pub mean_abs_pop: f64,
    pub max_pop_rel: f64,
    pub mean_pop_rel: f64,
    pub p95_pop_rel: f64,
    pub max_abs_food: i64,
    pub max_food_rel: f64,
    pub mean_food_rel: f64,
    pub p95_food_rel: f64,
    pub max_mood_abs: i64,
    pub agg_pop_rel: f64,
    pub agg_food_rel: f64,
    pub exact_pop_groups: usize,
    pub exact_food_groups: usize,
    pub max_pop_rel_normal: f64,
    pub max_pop_rel_famine: f64,
    pub max_food_rel_normal: f64,
    pub max_food_rel_famine: f64,
    pub famine_groups: usize,
}

/// 对每个 n：A 组逐 tick `step_active` n 步；B 组按 `period` 积分点分段 `F_n`（+ 到期事件 + 饥荒修正）。
/// `period = 8` 即 13 §4.3 的 INTEGRATE 分段；`period = 40` 为 Background rtsim 表折叠分段（供 13 章参考）。
pub fn error_table_period(ns: &[u64], n_groups: usize, seed: u64, period: u64) -> Vec<ErrorRow> {
    let base = init_world(n_groups, seed);
    let famine_groups = base.iter().filter(|g| g.land_cap < g.pop).count();
    let mut rows = Vec::with_capacity(ns.len());
    for &n in ns {
        let mut a = base.clone();
        let mut b = base.clone();
        for tick in 1..=n {
            for g in a.iter_mut() {
                step_active(g, tick, seed);
                g.last_tick = tick;
            }
        }
        for g in b.iter_mut() {
            integrate_block(g, n, seed, period);
        }
        let mut pop_rels = Vec::with_capacity(n_groups);
        let mut food_rels = Vec::with_capacity(n_groups);
        let mut max_abs_pop = 0i64;
        let mut max_abs_food = 0i64;
        let mut max_mood = 0i64;
        let mut sum_abs_pop = 0i64;
        let mut exact_pop = 0usize;
        let mut exact_food = 0usize;
        let mut max_pop_norm = 0.0f64;
        let mut max_pop_fam = 0.0f64;
        let mut max_food_norm = 0.0f64;
        let mut max_food_fam = 0.0f64;
        for (ga, gb) in a.iter().zip(b.iter()) {
            let dp = (gb.pop as i64 - ga.pop as i64).abs();
            let df = (gb.food - ga.food).abs();
            let dm = (gb.mood as i64 - ga.mood as i64).abs();
            let rp = rel(gb.pop as i64, ga.pop as i64);
            let rf = rel(gb.food, ga.food);
            pop_rels.push(rp);
            food_rels.push(rf);
            max_abs_pop = max_abs_pop.max(dp);
            max_abs_food = max_abs_food.max(df);
            max_mood = max_mood.max(dm);
            sum_abs_pop += dp;
            if dp == 0 {
                exact_pop += 1;
            }
            if df == 0 {
                exact_food += 1;
            }
            if ga.land_cap < ga.pop {
                max_pop_fam = max_pop_fam.max(rp);
                max_food_fam = max_food_fam.max(rf);
            } else {
                max_pop_norm = max_pop_norm.max(rp);
                max_food_norm = max_food_norm.max(rf);
            }
        }
        let ma = metrics(&a);
        let mb = metrics(&b);
        let mean_pop = pop_rels.iter().sum::<f64>() / n_groups.max(1) as f64;
        let mean_food = food_rels.iter().sum::<f64>() / n_groups.max(1) as f64;
        pop_rels.sort_by(|x, y| x.partial_cmp(y).unwrap());
        food_rels.sort_by(|x, y| x.partial_cmp(y).unwrap());
        rows.push(ErrorRow {
            n,
            groups: n_groups,
            max_abs_pop,
            mean_abs_pop: sum_abs_pop as f64 / n_groups.max(1) as f64,
            max_pop_rel: *pop_rels.last().unwrap_or(&0.0),
            mean_pop_rel: mean_pop,
            p95_pop_rel: p95(&pop_rels),
            max_abs_food,
            max_food_rel: *food_rels.last().unwrap_or(&0.0),
            mean_food_rel: mean_food,
            p95_food_rel: p95(&food_rels),
            max_mood_abs: max_mood,
            agg_pop_rel: rel(mb.pop, ma.pop),
            agg_food_rel: rel(mb.food, ma.food),
            exact_pop_groups: exact_pop,
            exact_food_groups: exact_food,
            max_pop_rel_normal: max_pop_norm,
            max_pop_rel_famine: max_pop_fam,
            max_food_rel_normal: max_food_norm,
            max_food_rel_famine: max_food_fam,
            famine_groups,
        });
    }
    rows
}

/// 13 §4.3 口径（INTEGRATE 周期 8 分段）的误差表。
pub fn error_table(ns: &[u64], n_groups: usize, seed: u64) -> Vec<ErrorRow> {
    error_table_period(ns, n_groups, seed, INTEGRATE_PERIOD)
}

/// 迟滞防抖基准结果。
#[derive(Clone, Copy, Debug)]
pub struct HysteresisResult {
    pub groups: usize,
    pub ticks: u64,
    pub check_period: u64,
    pub signal_toggle_period: u64,
    pub checks: u64,
    pub signal_edges: u64,
    pub switches_hyst: u64,
    pub switches_no_hyst: u64,
    pub loaded_time_hyst: u64,
    pub loaded_time_no_hyst: u64,
}

/// 噪声热/冷信号（在**检查点**上翻转：每 `burst = max(1, toggle_period/check_period)` 次检查翻转一次，按 id 错相）
/// 下，比较迟滞（2/4/8）与无迟滞（1/1/1）的切换次数与 Loaded 占比。
pub fn hysteresis_bench(groups: usize, ticks: u64, toggle_period: u64, check_period: u64) -> HysteresisResult {
    let cfg_h = ZoneConfig { check_period, hysteresis: true, ..Default::default() };
    let cfg_n = ZoneConfig { check_period, hysteresis: false, ..Default::default() };
    let burst = (toggle_period / check_period).max(1);
    let mut mode_h = vec![SimMode::Loaded; groups];
    let mut mode_n = vec![SimMode::Loaded; groups];
    let mut sh = vec![0u8; groups];
    let mut sc = vec![0u8; groups];
    let mut sh2 = vec![0u8; groups];
    let mut sc2 = vec![0u8; groups];
    let mut k = vec![0u64; groups];
    let mut prev_hot = vec![true; groups];
    let mut switches_h = 0u64;
    let mut switches_n = 0u64;
    let mut checks = 0u64;
    let mut edges = 0u64;
    let mut loaded_h = 0u64;
    let mut loaded_n = 0u64;

    for tick in 1..=ticks {
        for i in 0..groups {
            if mode_h[i] == SimMode::Loaded {
                loaded_h += 1;
            }
            if mode_n[i] == SimMode::Loaded {
                loaded_n += 1;
            }
            if (tick + (i as u64) * 7) % check_period == 0 {
                checks += 1;
                k[i] += 1;
                // 检查点上的噪声信号：每 burst 次检查翻转（burst=1 → 每次检查都抖）
                let hot = ((k[i] / burst + i as u64) % 2) == 0;
                if k[i] > 1 && hot != prev_hot[i] {
                    edges += 1;
                }
                prev_hot[i] = hot;
                let (m1, a, b) = fsm_step(mode_h[i], sh[i], sc[i], hot, &cfg_h);
                if m1 != mode_h[i] {
                    switches_h += 1;
                }
                mode_h[i] = m1;
                sh[i] = a;
                sc[i] = b;
                let (m2, a2, b2) = fsm_step(mode_n[i], sh2[i], sc2[i], hot, &cfg_n);
                if m2 != mode_n[i] {
                    switches_n += 1;
                }
                mode_n[i] = m2;
                sh2[i] = a2;
                sc2[i] = b2;
            }
        }
    }
    HysteresisResult {
        groups,
        ticks,
        check_period,
        signal_toggle_period: toggle_period,
        checks,
        signal_edges: edges,
        switches_hyst: switches_h,
        switches_no_hyst: switches_n,
        loaded_time_hyst: loaded_h,
        loaded_time_no_hyst: loaded_n,
    }
}
