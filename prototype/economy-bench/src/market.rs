//! T1 市场与价格：`Market`（16 商品定长 `GoodMap`）、Q12 定点供需反馈价。
//!
//! 公式逐行对照蓝图 08 §2B（Alice 简化、整数 Q12）：
//! - `SPEED_Q12 = 82`（0.02）、`SMOOTH_Q12 = 31`（0.0075）、`MIN=1`、`MAX=1<<24`；
//! - `expm1_trunc_q12(x)`：截断泰勒 `x + x²/2 + x³/6`，`x∈[-1,1]`，`x=±1` 误差约 3%；
//! - `price_step`、`conf_step`、`ema_step`、`exp_pb/act_pb` 全整数，无浮点、无 NaN。

use crate::goods::{ACTIVE_GOOD, BASE_PRICE_Q12, GOOD_COUNT, GoodId, GoodMap, Q12};
use crate::goods::TARGET_PER_1000_POP as TARGET_PER_1000_POP_LOCAL;

pub const SPEED_Q12: i64 = 82; // round(0.02 × 4096)
pub const SMOOTH_Q12: i64 = 31; // round(0.0075 × 4096)
pub const MIN_PRICE_Q12: i64 = 1; // 1/4096 单位价
pub const MAX_PRICE_Q12: i64 = 1 << 24; // 4096 单位价
pub const CONF_GAIN_PER_CYCLE_Q12: i64 = 410; // 4096 × 0.1 年（一年 10 个经济周期回满）
pub const EXP_DELAY_Q12: i64 = 410; // 期望购买概率平滑 k = 0.1
pub const EMA_OLD_Q12: i64 = 3277; // 0.8 × 4096
pub const EMA_NEW_Q12: i64 = 819; // 0.2 × 4096

/// 供给/需求输入的安全上限，防 i64 溢出（真实库存远小于此值）。
const MAX_FLOW: i64 = 1 << 30;

/// Q12 定点价格；P0-3：`Price(i32)` 为 `#[repr(transparent)]` newtype。
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
#[repr(transparent)]
pub struct Price(pub i32);

impl Price {
    #[inline]
    pub const fn from_q12(v: i32) -> Self {
        Self(v)
    }
}

/// `expm1` 截断泰勒：`x + x²/2 + x³/6`，`x ∈ [-1, 1]`（Q12 输入/输出）。
#[inline]
pub fn expm1_trunc_q12(x: i32) -> i32 {
    let x = x.clamp(-(Q12 as i32), Q12 as i32) as i64;
    let x2 = (x * x) >> 12;
    let x3 = (x2 * x) >> 12;
    (x + x2 / 2 + x3 / 6).clamp(-Q12, Q12) as i32
}

/// 单商品单周期价格步进（蓝图 08 §2B 原式）。
///
/// 供 > 求 → `p_sell < 1`、`p_buy = 1` → `delta < 0` → 降价；
/// 供 < 求 → `p_sell = 1`、`p_buy < 1` → `delta > 0` → 涨价；
/// 供 == 求 → `delta = 0` → 价格不变。结果恒夹在 `[MIN_PRICE_Q12, MAX_PRICE_Q12]`。
#[inline]
pub fn price_step(cur: Price, supply: i64, demand: i64) -> Price {
    let supply = supply.clamp(0, MAX_FLOW);
    let demand = demand.clamp(0, MAX_FLOW);
    let s = supply * Q12 + SMOOTH_Q12 * 105 / 100; // supply + 0.0075×1.05，防除零/奇点
    let d = demand * Q12 + SMOOTH_Q12;
    let p_sell = ((d * Q12) / s).min(Q12); // min(demand/supply, 1)
    let p_buy = ((s * Q12) / d).min(Q12); // min(supply/demand, 1)
    let delta = expm1_trunc_q12((p_sell - p_buy) as i32) as i64;
    let next = cur.0 as i64 + (((cur.0 as i64 * delta) >> 12) * SPEED_Q12 >> 12);
    Price(next.clamp(MIN_PRICE_Q12, MAX_PRICE_Q12) as i32)
}

/// 置信度步进（Alice：`conf = clamp(conf×min(r,1/r) + 1/365, 1e-4, 1)`，按 0.1 年折算 +410/周期）。
#[inline]
pub fn conf_step(conf_q12: i32, old: Price, new: Price) -> i32 {
    let hi = old.0.max(new.0).max(1) as i64;
    let lo = old.0.min(new.0).max(0) as i64;
    let r = (lo << 12) / hi;
    (((conf_q12 as i64 * r) >> 12) + CONF_GAIN_PER_CYCLE_Q12).clamp(1, Q12) as i32
}

/// 参考价 EMA：`ema = (old × 3277 + new × 819) >> 12`（0.8/0.2）。
#[inline]
pub fn ema_step(old: Price, new: Price) -> Price {
    let v = (old.0 as i64 * EMA_OLD_Q12 + new.0 as i64 * EMA_NEW_Q12) >> 12;
    Price(v.clamp(MIN_PRICE_Q12, MAX_PRICE_Q12) as i32)
}

/// 实际购买概率 Q12：`act_pb = min(supply/demand, 1)`；`demand == 0` → 0。
#[inline]
pub fn act_pb(supply: i64, demand: i64) -> u16 {
    let supply = supply.clamp(0, MAX_FLOW);
    let demand = demand.clamp(0, MAX_FLOW);
    if demand == 0 {
        0
    } else {
        ((supply * Q12) / demand).clamp(0, Q12) as u16
    }
}

/// 期望购买概率的即时值（0.25 平滑，Q12）。
#[inline]
pub fn new_exp_pb(supply: i64, demand: i64) -> u16 {
    let supply = supply.clamp(0, MAX_FLOW);
    let demand = demand.clamp(0, MAX_FLOW);
    if demand == 0 {
        0
    } else {
        (((supply * Q12 + 1024) * Q12) / (demand * Q12 + 1024)).clamp(0, Q12) as u16
    }
}

/// 期望购买概率 EMA（`k = 0.1 → 410`）。
#[inline]
pub fn exp_pb_step(old_exp_pb: u16, new_exp: u16) -> u16 {
    (((old_exp_pb as i64) * (Q12 - EXP_DELAY_Q12) + (new_exp as i64) * EXP_DELAY_Q12) >> 12)
        .clamp(0, Q12) as u16
}

/// 每聚落 1 个 `Market`（与 `Settlement` 1:1）：16 商品定长表 + Q12 价格 + 国库。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Market {
    /// 库存（整数件；与聚落库存池同源）。
    pub stock: GoodMap<i32>,
    /// 目标库存（来自 StockPolicy，随人口缩放；demand 的“合意库存”取 (floor+target)/2）。
    pub target: GoodMap<i32>,
    /// 下限/上限（floor = target/2，ceiling = target×2）。
    pub floor: GoodMap<i32>,
    pub ceiling: GoodMap<i32>,
    /// 现价 Q12。
    pub price: GoodMap<i32>,
    /// 参考价 EMA Q12。
    pub ema_price: GoodMap<i32>,
    /// 本周期快照（期初冻结，不读已更新价格）。
    pub supply: GoodMap<i32>,
    pub demand: GoodMap<i32>,
    /// 置信度 Q12 0..=4096。
    pub confidence: GoodMap<u16>,
    /// 期望/实际购买概率 Q12。
    pub exp_pb: GoodMap<u16>,
    pub act_pb: GoodMap<u16>,
    /// 国库（粮当量 Q12，i64 防溢出）。
    pub treasury: i64,
}

impl Market {
    /// 按人口初始化：库存 0、价格 = 基准价、置信度 2048（0.5）、目标/上下限由人口缩放。
    pub fn new(pop: u32) -> Self {
        let target = GoodMap::from_fn(|g| {
            let per = TARGET_PER_1000_POP_LOCAL[g];
            if per == 0 {
                0
            } else {
                ((pop as i32) * per / 1000).max(4)
            }
        });
        let floor = GoodMap::from_fn(|g| target.as_array()[g]); // 订货点=目标（order-up-to；原型关闭迟滞死区，见 README §设计取舍）
        let ceiling = GoodMap::from_fn(|g| target.as_array()[g] * 2);
        let price = GoodMap::from_fn(|g| BASE_PRICE_Q12[g]);
        Self {
            stock: GoodMap::default(),
            target,
            floor,
            ceiling,
            price,
            ema_price: price,
            supply: GoodMap::default(),
            demand: GoodMap::default(),
            confidence: GoodMap::from_fn(|_| 2048),
            exp_pb: GoodMap::from_fn(|_| 2048),
            act_pb: GoodMap::default(),
            treasury: 0,
        }
    }

    /// 单商品市场结算：用本周期冻结的 supply/demand 更新价格/EMA/置信度/概率。
    #[inline]
    pub fn settle_good(&mut self, g: GoodId, supply: i64, demand: i64) {
        let old = Price(self.price[g]);
        let new = price_step(old, supply, demand);
        let ema = ema_step(Price(self.ema_price[g]), new);
        let conf = conf_step(self.confidence[g] as i32, old, new);
        let act = act_pb(supply, demand);
        let nexp = new_exp_pb(supply, demand);
        let exp = exp_pb_step(self.exp_pb[g], nexp);
        self.price[g] = new.0;
        self.ema_price[g] = ema.0;
        self.confidence[g] = conf as u16;
        self.act_pb[g] = act;
        self.exp_pb[g] = exp;
        self.supply[g] = supply.clamp(0, i32::MAX as i64) as i32;
        self.demand[g] = demand.clamp(0, i32::MAX as i64) as i32;
    }
}

/// 对所有活跃商品做一次结算（`supply`/`demand` 为已冻结快照）。
#[inline]
pub fn settle_market(market: &mut Market, supply: &GoodMap<i64>, demand: &GoodMap<i64>) {
    for g in 0..GOOD_COUNT as GoodId {
        if ACTIVE_GOOD[g as usize] {
            market.settle_good(g, supply[g], demand[g]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goods::{GRAIN, GOOD_COUNT};

    #[test]
    fn expm1_trunc_bounds_and_known_points() {
        assert_eq!(expm1_trunc_q12(0), 0);
        // x = 1.0：1 + 0.5 + 1/6 = 1.6667 → clamp 1.0
        assert_eq!(expm1_trunc_q12(4096), 4096);
        // x = -1.0：-1 + 0.5 - 1/6 = -0.6667 → -2730 Q12（截断泰勒在负端误差约 3%）
        assert_eq!(expm1_trunc_q12(-4096), -2730);
        // 单调递增
        let mut prev = i32::MIN;
        for x in (-4096..=4096).step_by(64) {
            let v = expm1_trunc_q12(x);
            assert!(v >= prev);
            assert!((-4096..=4096).contains(&v));
            prev = v;
        }
        // 小 x：expm1(x) ≈ x + x²/2
        let v = expm1_trunc_q12(512); // x = 0.125
        let expect = 512 + ((512i64 * 512 >> 12) / 2) as i32 + (((512i64 * 512 >> 12) * 512 >> 12) / 6) as i32;
        assert_eq!(v, expect);
    }

    #[test]
    fn price_step_direction() {
        let p = Price(4096);
        // 供需相等 → 近似不变（蓝图原式 s 侧 +32、d 侧 +31 的 1 单位差导致 -1 Q12 的
        // 极小单向偏置：0.024%/周期，可忽略）
        let eq = price_step(p, 100, 100);
        assert!((eq.0 - p.0).abs() <= 1, "equal supply/demand should be neutral: {eq:?}");
        // 供 < 求 → 涨价
        let up = price_step(p, 50, 100);
        assert!(up.0 > p.0, "shortage must raise price: {up:?}");
        // 供 > 求 → 降价
        let down = price_step(p, 200, 100);
        assert!(down.0 < p.0, "glut must lower price: {down:?}");
        // 极值不越界、不 panic
        let hi = price_step(Price(MAX_PRICE_Q12 as i32), 0, 1_000_000);
        assert_eq!(hi.0, MAX_PRICE_Q12 as i32);
        let lo = price_step(Price(MIN_PRICE_Q12 as i32), 1_000_000, 0);
        assert_eq!(lo.0, MIN_PRICE_Q12 as i32);
    }

    #[test]
    fn price_step_bounds_and_extremes() {
        let cases: &[(i64, i64)] = &[
            (0, 0),
            (0, 1),
            (1, 0),
            (1, 1),
            (0, i64::MAX),
            (i64::MAX, 0),
            (i64::MAX, i64::MAX),
            (i64::MAX / 2, 1),
            (1, i64::MAX / 2),
            (10_000_000_000, 1),
            (1, 10_000_000_000),
        ];
        for &(s, d) in cases {
            for &cur in &[MIN_PRICE_Q12 as i32, 4096, MAX_PRICE_Q12 as i32, i32::MAX, 0, -5] {
                let out = price_step(Price(cur), s, d);
                assert!(
                    (MIN_PRICE_Q12 as i32..=MAX_PRICE_Q12 as i32).contains(&out.0),
                    "out of bounds: cur={cur} s={s} d={d} out={out:?}"
                );
            }
        }
    }

    #[test]
    fn price_step_max_step_is_bounded() {
        // 单周期最大涨跌幅：需求=∞ 或 供给=∞ 时 |Δ|/p ≤ 约 3.5%
        for &(s, d) in &[(0i64, 1_000_000i64), (1_000_000, 0)] {
            let cur = Price(4096);
            let out = price_step(cur, s, d);
            let rel = ((out.0 - cur.0).abs() as i64) * 1000 / cur.0 as i64;
            assert!(rel <= 35, "single-cycle step {rel}‰ too large");
        }
    }

    #[test]
    fn conf_ema_prob_bounded() {
        let old = Price(4096);
        for &new_v in &[1i32, 2048, 4096, 8192, MAX_PRICE_Q12 as i32] {
            let c = conf_step(2048, old, Price(new_v));
            assert!((1..=4096).contains(&c));
            let e = ema_step(old, Price(new_v));
            assert!((MIN_PRICE_Q12 as i32..=MAX_PRICE_Q12 as i32).contains(&e.0));
        }
        for &(s, d) in &[(0i64, 0i64), (0, 10), (10, 0), (5, 10), (10, 5), (1_000_000, 1)] {
            let a = act_pb(s, d);
            let e = new_exp_pb(s, d);
            assert!(a <= 4096);
            assert!(e <= 4096);
            let e2 = exp_pb_step(2048, e);
            assert!(e2 <= 4096);
        }
        // 实际购买概率：供给 >= 需求 → 满额；需求 0 → 0
        assert_eq!(act_pb(100, 100), 4096);
        assert_eq!(act_pb(50, 100), 2048);
        assert_eq!(act_pb(100, 0), 0);
    }

    #[test]
    fn market_settle_good_updates_and_clamps() {
        let mut m = Market::new(100);
        assert_eq!(m.stock.as_array().len(), GOOD_COUNT);
        let before = m.price[GRAIN];
        let mut supply = GoodMap::<i64>::default();
        let mut demand = GoodMap::<i64>::default();
        supply[GRAIN] = 10;
        demand[GRAIN] = 100;
        settle_market(&mut m, &supply, &demand);
        assert!(m.price[GRAIN] > before);
        assert!(m.confidence[GRAIN] >= 1 && m.confidence[GRAIN] <= 4096);
        assert!(m.act_pb[GRAIN] <= 4096 && m.exp_pb[GRAIN] <= 4096);
        assert_eq!(m.supply[GRAIN], 10);
        assert_eq!(m.demand[GRAIN], 100);
        // 非活跃商品（Coin）不更新
        assert_eq!(m.price[crate::goods::COIN], BASE_PRICE_Q12[crate::goods::COIN as usize]);
        assert_eq!(m.supply[crate::goods::COIN], 0);
    }
}
