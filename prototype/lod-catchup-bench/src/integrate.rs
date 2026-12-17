//! 远区闭式积分 `F_n`、`catch_up` 七步、`INTEGRATE` 相位与 Q32 查表。
//!
//! 对应 13 章 §4.3：
//! - `INT-07` 宏观人口几何收敛：精算 `P' = P + ((r·(Popt − P)) / 4096)`；闭式 `P_n = P0 + ((Popt − P0)·(1 − q^n))`，
//!   `q = 1 − r/4096`，`LUT_n = q^n` 以 Q32 预计算（n=0..=1024），n=1 时与精算逐位相等。
//! - `INT-06` 抽象营养/储备（线性账本 + 钳制）：`food_n = clamp(food0 + n·net(pop_avg), 0, food_cap)`，
//!   `pop_avg` 用几何轨迹的闭式均值 `Popt + d0·(1 − q^n)/(n·(1−q))`；n=1 时 `pop_avg = pop0`，与精算逐位相等。
//! - 饥荒离散修正：`raw < 0` 时总缺口 `−raw` 按 `STARVE_Q12` 折算饥荒死亡并从人口扣除（连续近似 + 离散修正 + clamp）。
//! - 情绪：`mood_n = target + (mood0 − target)·(7/8)^n`（Q32 查表），n=1 与精算 `mood + (target−mood)/8` 相等。
//! - 离散事件（丰收/瘟疫）在到期 tick 结算：先推进该 tick 的连续量（`F_{s_k−s_{k−1}}`），再判离散事件。
//!
//! `catch_up` 七步（13 §4.3 / 任务书）：
//! ① 读背景态 → ② 按经过 tick 积分（`INTEGRATE` 周期 8 积分点 + 到期事件）→ ③ 边界/钳制 →
//! ④ 写回活跃态 → ⑤ 标记 dirty → ⑥ 一致性记录 → ⑦ 切换 zone（→ Loaded，重置迟滞）。

use std::sync::OnceLock;

use crate::model::{
    CONSUME_Q12, EVENT_PERIOD, Group, MOOD_DIV, POP_MAX, Q12, STARVE_Q12, SimMode, YIELD_Q12,
    apply_event, step_active,
};
use crate::rng::fnv1a;

pub const Q32_ONE: u64 = 1u64 << 32;

/// `INTEGRATE` 周期 8 tick（`FD-12` / `SYS-0018`），相位 `Hash(0x494E5445)`。
pub const INTEGRATE_PERIOD: u64 = 8;
pub const INTEGRATE_SALT: u64 = 0x494E5445;
/// 背景 rtsim 表积分周期（06 §4.4 L3：每 40 tick 闭式人口）。
pub const BG_PERIOD: u64 = 40;
/// Settled 低频精算周期。
pub const SETTLED_PERIOD: u64 = 4;

const LUT_MAX_N: usize = 1024;
const LUT_MAX_R: usize = 64;

struct Lut {
    /// `pop[r * (LUT_MAX_N+1) + n] = (1 − r/4096)^n`，Q32。
    pop: Vec<u64>,
    /// `mood[n] = (7/8)^n`，Q32。
    mood: Vec<u64>,
}

static LUT: OnceLock<Lut> = OnceLock::new();

fn lut() -> &'static Lut {
    LUT.get_or_init(|| {
        let mut pop = vec![0u64; (LUT_MAX_R + 1) * (LUT_MAX_N + 1)];
        for r in 0..=LUT_MAX_R {
            let base = r * (LUT_MAX_N + 1);
            pop[base] = Q32_ONE;
            let q = Q32_ONE - ((r as u64) << 20); // 1 − r/4096（Q32）
            for n in 1..=LUT_MAX_N {
                pop[base + n] = ((pop[base + n - 1] as u128 * q as u128) >> 32) as u64;
            }
        }
        let mut mood = vec![0u64; LUT_MAX_N + 1];
        mood[0] = Q32_ONE;
        let qm = Q32_ONE - (Q32_ONE / MOOD_DIV as u64); // 7/8（Q32）
        for n in 1..=LUT_MAX_N {
            mood[n] = ((mood[n - 1] as u128 * qm as u128) >> 32) as u64;
        }
        Lut { pop, mood }
    })
}

/// `(1 − r/4096)^n`，Q32。
#[inline]
pub fn lut_pop(r: i32, n: u64) -> u64 {
    if n == 0 {
        return Q32_ONE;
    }
    if n <= LUT_MAX_N as u64 && r >= 0 && r <= LUT_MAX_R as i32 {
        lut().pop[r as usize * (LUT_MAX_N + 1) + n as usize]
    } else {
        // 快速幂回退（n > 1024 或 r 超表）
        let q = Q32_ONE.wrapping_sub((r as u64) << 20);
        let mut base = q;
        let mut exp = n;
        let mut acc = Q32_ONE;
        while exp > 0 {
            if exp & 1 == 1 {
                acc = ((acc as u128 * base as u128) >> 32) as u64;
            }
            base = ((base as u128 * base as u128) >> 32) as u64;
            exp >>= 1;
        }
        acc
    }
}

/// `(7/8)^n`，Q32。
#[inline]
pub fn lut_mood(n: u64) -> u64 {
    if n == 0 {
        return Q32_ONE;
    }
    if n <= LUT_MAX_N as u64 {
        lut().mood[n as usize]
    } else {
        let qm = Q32_ONE - (Q32_ONE / MOOD_DIV as u64);
        let mut base = qm;
        let mut exp = n;
        let mut acc = Q32_ONE;
        while exp > 0 {
            if exp & 1 == 1 {
                acc = ((acc as u128 * base as u128) >> 32) as u64;
            }
            base = ((base as u128 * base as u128) >> 32) as u64;
            exp >>= 1;
        }
        acc
    }
}

/// 积分相位：`Hash(0x494E5445)` 派生，`phase ∈ [0, period)`。
#[inline]
pub fn phase_for(id: u32, period: u64) -> u64 {
    if period == BG_PERIOD {
        // Background rtsim 表按 settlement_id 错峰（与 06 §4.4「每 40 tick 闭式人口」及到期事件同相）
        (id as u64) % period
    } else {
        crate::rng::mix64(INTEGRATE_SALT ^ (id as u64).wrapping_mul(0x9E3779B97F4A7C15)) % period
    }
}

/// 组 `id` 的 INTEGRATE 相位（0..8）。
#[inline]
pub fn integrate_phase(id: u32) -> u64 {
    phase_for(id, INTEGRATE_PERIOD)
}

/// 是否 `INTEGRATE` 到点：`(tick + phase) % 8 == 0`（tick > 0）。
#[inline]
pub fn due_integrate(id: u32, tick: u64) -> bool {
    tick > 0 && (tick.wrapping_add(integrate_phase(id))) % INTEGRATE_PERIOD == 0
}

/// 是否背景 rtsim 到点：`(tick + id) % 40 == 0`（tick > 0）。
#[inline]
pub fn due_bg(id: u32, tick: u64) -> bool {
    tick > 0 && (tick.wrapping_add(id as u64)) % BG_PERIOD == 0
}

/// 严格大于 `t` 的下一个到期点（满足 `(s + phase) % period == 0`）。
#[inline]
fn next_due_after(t: u64, phase: u64, period: u64) -> u64 {
    let rem = (t + phase) % period;
    t + (period - rem)
}

/// 闭式人口 `F_n`（`INT-07`，Q12 人口标量）：`P_n = P0 + trunc((Popt − P0)·(1 − q^n))`（Q12 单位）。
/// n=1 时 `(1 − q) = r/4096`，与精算 `pop_q12 + (r·(Popt_q12 − pop_q12))/4096` 逐位相等（含向零截断）。
#[inline]
pub fn f_n_pop_q12(pop0_q12: i64, popt_q12: i64, r: i32, n: u64) -> i64 {
    let one_minus = Q32_ONE - lut_pop(r, n); // (1 − q^n) ∈ [0, 2^32]
    let d = popt_q12 - pop0_q12;
    // |d| ≤ ~4.1e8、one_minus < 2^32 → 乘积 < 1.8e18，u64 安全；右移 32 = 向零截断（先取绝对值再定符号）
    let delta = ((d.unsigned_abs() * one_minus) >> 32) as i64;
    pop0_q12 + if d < 0 { -delta } else { delta }
}

/// 几何轨迹 `pop_0..pop_{n-1}` 的闭式均值（Q12 标量）：`Popt − d0·(1 − q^n)/(n·(1−q))`，`d0 = Popt − P0`。
/// n=1 时精确等于 `pop0_q12`。
#[inline]
pub fn avg_pop_q12_geom(pop0_q12: i64, popt_q12: i64, r: i32, n: u64) -> i64 {
    if n == 0 || r == 0 {
        return pop0_q12;
    }
    let one_minus = (Q32_ONE - lut_pop(r, n)) as i64;
    let d = popt_q12 - pop0_q12;
    let denom = (r as i64) << 20; // r/4096 的 Q32 表示
    let sum_d = (d * one_minus) / denom; // 向零截断（与 i128 除法同结果）
    let avg_d = sum_d / (n as i64);
    popt_q12 - avg_d
}

/// 闭式 `F_n`：连续量（pop/food/mood）+ 饥荒离散修正 + clamp。不结算到期离散事件。
/// n=1 且无到期事件时与 `step_active` 的连续部分逐位相等。
pub fn apply_f_n(g: &mut Group, n: u64, _seed: u64) {
    if n == 0 {
        return;
    }
    let pop0 = g.pop as i64;
    let pop0_q12 = pop0 * Q12 + g.pop_acc as i64;
    let food0 = g.food;
    let mood0 = g.mood as i64;
    let popt = g.popt();
    let popt_q12 = popt as i64 * Q12;

    // pop == 0 为灭绝吸收态（与 step_active 一致：不重生、不产出、不消耗）
    let extinct = pop0_q12 == 0;

    // 食物（INT-06 线性账本 + 几何均值人口驱动；n=1 时均值 = pop0，与精算逐位一致）
    let avg_q12 = if extinct { 0 } else { avg_pop_q12_geom(pop0_q12, popt_q12, g.r_q12, n) };
    let avg = (avg_q12 >> 12).max(0); // 与精算使用的整数 pop 同口径（向下取整；avg_q12 ≥ 0）
    let prod = avg.min(g.land_cap as i64).max(0) * YIELD_Q12;
    let consume = avg.max(0) * CONSUME_Q12;
    let net = prod - consume;
    let raw = food0 + (n as i64) * net;
    let food = raw.clamp(0, g.food_cap);

    // 人口（INT-07 几何闭式，Q12 标量）
    let mut new_q12 = if extinct { 0 } else { f_n_pop_q12(pop0_q12, popt_q12, g.r_q12, n) };

    // 饥荒离散修正：总缺口 −raw 按 STARVE_Q12 向上取整折算死亡（与精算 n=1 精确一致）
    if raw < 0 {
        new_q12 -= ((-raw) + STARVE_Q12 - 1) / STARVE_Q12 * Q12;
    }
    let cap_q12 = g.housing.min(POP_MAX).max(0) as i64 * Q12;
    new_q12 = new_q12.clamp(0, cap_q12);
    let pop = (new_q12 >> 12) as i32;
    let pop_acc = (new_q12 & 0xFFF) as i32;

    // 情绪（向 target 的 7/8 几何松弛闭式；n=1 与精算逐位一致）
    let food_ratio = ((food * 1000) / g.food_cap.max(1)).clamp(0, 1000);
    let target = 300 + (food_ratio * 700) / 1000;
    let one_minus_m = Q32_ONE - lut_mood(n);
    let dm = target - mood0;
    let delta_m = ((dm.unsigned_abs() * one_minus_m) >> 32) as i64;
    let mood = mood0 + if dm < 0 { -delta_m } else { delta_m };
    let mood = mood.clamp(0, 1000) as i16;

    g.pop = pop;
    g.pop_acc = pop_acc;
    g.food = food;
    g.mood = mood;
}

/// 在 `(t0, t1]` 上按 `period` 积分点 + 到期离散事件逐段应用 `F_n`（不写 `last_tick`/不改 zone）。
/// 返回 `(intervals, events)`。
pub fn integrate_range(g: &mut Group, t0: u64, t1: u64, seed: u64, period: u64) -> (u32, u32) {
    if t1 <= t0 {
        return (0, 0);
    }
    let phase = phase_for(g.id, period);
    let ev_phase = (g.id as u64) % EVENT_PERIOD;
    let mut cur = t0;
    let mut intervals = 0u32;
    let mut events = 0u32;
    while cur < t1 {
        let next_int = next_due_after(cur, phase, period);
        let next_evt = next_due_after(cur, ev_phase, EVENT_PERIOD);
        let next = next_int.min(next_evt).min(t1);
        apply_f_n(g, next - cur, seed);
        intervals += 1;
        cur = next;
        // 先推进该 tick 的连续量，再判离散事件
        if cur == next_evt && cur <= t1 {
            apply_event(g, cur, seed);
            events += 1;
        }
    }
    (intervals, events)
}

/// 边界/钳制（第 ③ 步）：返回是否发生钳制。
#[inline]
pub fn clamp_state(g: &mut Group) -> bool {
    let mut clamped = false;
    let pop = g.pop.clamp(0, POP_MAX).min(g.housing).max(0);
    if pop != g.pop {
        g.pop = pop;
        clamped = true;
    }
    let pop_acc = g.pop_acc.clamp(0, Q12 as i32 - 1);
    if pop_acc != g.pop_acc {
        g.pop_acc = pop_acc;
        clamped = true;
    }
    let food = g.food.clamp(0, g.food_cap);
    if food != g.food {
        g.food = food;
        clamped = true;
    }
    let mood = g.mood.clamp(0, 1000);
    if mood != g.mood {
        g.mood = mood;
        clamped = true;
    }
    clamped
}

/// 组级一致性校验和（记录用）。
pub fn group_checksum(g: &Group) -> u64 {
    let mut buf = [0u8; 38];
    buf[0..4].copy_from_slice(&g.id.to_le_bytes());
    buf[4..8].copy_from_slice(&g.pop.to_le_bytes());
    buf[8..12].copy_from_slice(&g.pop_acc.to_le_bytes());
    buf[12..20].copy_from_slice(&g.food.to_le_bytes());
    buf[20..22].copy_from_slice(&g.mood.to_le_bytes());
    buf[22..30].copy_from_slice(&g.last_tick.to_le_bytes());
    buf[30] = g.mode.to_u8();
    buf[31] = g.dirty as u8;
    buf[32..36].copy_from_slice(&g.revision.to_le_bytes());
    buf[36] = g.streak_hot;
    buf[37] = g.streak_cold;
    fnv1a(&buf)
}

/// `catch_up` 一致性记录（第 ⑥ 步产物）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatchUpRecord {
    pub id: u32,
    pub t0: u64,
    pub t1: u64,
    pub intervals: u32,
    pub events: u32,
    pub pop_before: i32,
    pub pop_after: i32,
    pub food_before: i64,
    pub food_after: i64,
    pub clamped: bool,
    pub exact: bool,
    pub checksum: u64,
}

/// 激活补结 `catch_up(g, t1)` 七步（13 §4.3；integrated=true 闭式 `F_n` 路径）。
/// 若 `t1 <= g.last_tick` 返回 `None`（幂等/单调：不倒退、不重复结算）。
pub fn catch_up(g: &mut Group, t1: u64, seed: u64) -> Option<CatchUpRecord> {
    // ① 读背景态
    let t0 = g.last_tick;
    if t1 <= t0 {
        return None;
    }
    let bg0 = g.to_bg();
    let pop_before = (bg0.pop_q12 / Q12) as i32;
    let food_before = bg0.food;

    // ② 按经过 tick 积分（INTEGRATE 周期 8 积分点 + 到期离散事件）
    let (intervals, events) = integrate_range(g, t0, t1, seed, INTEGRATE_PERIOD);

    // ③ 边界/钳制
    let clamped = clamp_state(g);

    // ④ 写回活跃态（BgState → ActiveState 字段写回，last_tick = t1）
    let mut bg1 = g.to_bg();
    bg1.last_tick = t1;
    g.write_bg(&bg1);

    // ⑤ 标记 dirty
    g.dirty = true;
    g.revision = g.revision.wrapping_add(1);

    // ⑦ 切换 zone（→ Loaded，重置迟滞）
    g.mode = SimMode::Loaded;
    g.streak_hot = 0;
    g.streak_cold = 0;

    // ⑥ 一致性记录（记录终态校验和）
    let rec = CatchUpRecord {
        id: g.id,
        t0,
        t1,
        intervals,
        events,
        pop_before,
        pop_after: g.pop,
        food_before,
        food_after: g.food,
        clamped,
        exact: false,
        checksum: group_checksum(g),
    };
    Some(rec)
}

/// `catch_up` 精确回退（`integrated=false`：逐 tick 应用精确 `f`，P1 安全默认）。
pub fn catch_up_exact(g: &mut Group, t1: u64, seed: u64) -> Option<CatchUpRecord> {
    // ① 读背景态
    let t0 = g.last_tick;
    if t1 <= t0 {
        return None;
    }
    let bg0 = g.to_bg();
    let pop_before = (bg0.pop_q12 / Q12) as i32;
    let food_before = bg0.food;

    // ② 逐 tick 精确 f
    for t in (t0 + 1)..=t1 {
        step_active(g, t, seed);
    }

    // ③ 边界/钳制
    let clamped = clamp_state(g);

    // ④ 写回活跃态
    let mut bg1 = g.to_bg();
    bg1.last_tick = t1;
    g.write_bg(&bg1);

    // ⑤ 标记 dirty
    g.dirty = true;
    g.revision = g.revision.wrapping_add(1);

    // ⑦ 切换 zone
    g.mode = SimMode::Loaded;
    g.streak_hot = 0;
    g.streak_cold = 0;

    // ⑥ 一致性记录（记录终态校验和）
    let rec = CatchUpRecord {
        id: g.id,
        t0,
        t1,
        intervals: (t1 - t0) as u32,
        events: 0,
        pop_before,
        pop_after: g.pop,
        food_before,
        food_after: g.food,
        clamped,
        exact: true,
        checksum: group_checksum(g),
    };
    Some(rec)
}

/// 精确步进（`integrated=false` / Settled 低频精算）：从 `last_tick+1` 到 `t1` 逐 tick 应用 `step_active`。
pub fn advance_exact(g: &mut Group, t1: u64, seed: u64) -> u32 {
    let t0 = g.last_tick;
    if t1 <= t0 {
        return 0;
    }
    for t in (t0 + 1)..=t1 {
        step_active(g, t, seed);
    }
    g.last_tick = t1;
    g.dirty = true;
    g.revision = g.revision.wrapping_add(1);
    (t1 - t0) as u32
}

/// 背景/远区周期积分（不切 zone）：按 `period` 积分点推进到 `t1`，写回 `last_tick` 并置 dirty。
pub fn integrate_block(g: &mut Group, t1: u64, seed: u64, period: u64) -> (u32, u32) {
    let t0 = g.last_tick;
    if t1 <= t0 {
        return (0, 0);
    }
    let r = integrate_range(g, t0, t1, seed, period);
    clamp_state(g);
    g.last_tick = t1;
    g.dirty = true;
    g.revision = g.revision.wrapping_add(1);
    r
}
