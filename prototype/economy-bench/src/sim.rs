//! 经济原型主模拟：T0 库存池+配方+最低库存派单 → T1 聚落 Market（Q12 供需反馈价）
//! → T2-lite 价差商队 → T3-lite 税-国库-稳定度。
//!
//! 运行期每 tick 推进（D-05：运行期经济必须 tick）：
//! - 每 tick：工人推进在制工单（tick 完成、入库）；空闲工人从聚落订单队列取单、扣料；
//! - 每 40 tick（经济周期，阶段 7）：T2-lite 贸易 → 消费 → T1 市场结算 → T3-lite 税/稳定度
//!   → 采样指标 → T0 补货规划（生成下一周期订单）→ 复位周期累计。
//!
//! 确定性：全整数 / Q12；固定遍历顺序（聚落 id 升序、商品 id 升序、配方 id 升序、订单 FIFO）；
//! 无 HashMap 迭代、无浮点；运行期不取随机（初始化抖动使用 `rng::stream` 风格派生）。

use crate::goods::*;
use crate::market::*;
use crate::recipe::*;
use crate::rng::*;

pub const CYCLE_TICKS: u32 = 40;
pub const YEAR_TICKS: u32 = 400;
pub const TAX_RATE_PERMILLE: u16 = 100; // 10% 人头税率（0–30% 区间内）
pub const POLL_UNIT_Q12: i64 = Q12; // 每成人每年 1 粮当量
pub const WORKER_SHARE_PERMILLE: u32 = 500; // 50% 人口为生产者
pub const SPECIALTY_LABOR_PERMILLE: u16 = 700; // 专精商品劳动 70%
pub const TRADE_MARGIN_PERMILLE: i64 = 150; // 运输+风险 15%
pub const TRADE_TARIFF_PERMILLE: i64 = 50; // 关税 5%
pub const MAX_BATCHES_PER_ORDER: u16 = 4;
pub const PRICE_ELASTIC_MIN_Q12: i64 = 3072; // 0.75
pub const PRICE_ELASTIC_MAX_Q12: i64 = 6144; // 1.5
pub const INITIAL_TREASURY_PER_POP_Q12: i64 = Q12; // 1 粮当量/人

pub const SPECIALTIES: [GoodId; 8] = [GRAIN, FISH, ORE, WOOD, MEAT, STONE, CLOTH, GRAIN];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Worker {
    /// 0 = 空闲；>0 = 剩余工人-tick（每 tick 减 1，到 0 完成入库）。
    pub remaining: u16,
    pub recipe: u8,
    pub batches: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub good: GoodId,
    pub recipe: u8,
    pub batches: u16,
    /// 单批劳动 tick（已按专精修正）。
    pub labor_ticks: u16,
}

/// 逐聚落守恒账本：`stock + wip = initial + produced + imported - inputs - pop - exported - taxed`。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ledger {
    pub initial: GoodMap<i64>,
    pub produced: GoodMap<i64>,
    pub inputs_consumed: GoodMap<i64>,
    pub pop_consumed: GoodMap<i64>,
    pub imported: GoodMap<i64>,
    pub exported: GoodMap<i64>,
    pub taxed: GoodMap<i64>,
    /// 外部冲击损耗（如歉收：直接从库存扣除并记账，保证守恒）。
    pub lost: GoodMap<i64>,
    pub recipe_batches: [u64; RECIPE_COUNT],
    pub tax_assessed_q12: i64,
    pub tax_collected_q12: i64,
    pub tax_written_off_q12: i64,
    pub tax_entries: u64,
}

impl Default for Ledger {
    fn default() -> Self {
        Self {
            initial: GoodMap::default(),
            produced: GoodMap::default(),
            inputs_consumed: GoodMap::default(),
            pop_consumed: GoodMap::default(),
            imported: GoodMap::default(),
            exported: GoodMap::default(),
            taxed: GoodMap::default(),
            lost: GoodMap::default(),
            recipe_batches: [0u64; RECIPE_COUNT],
            tax_assessed_q12: 0,
            tax_collected_q12: 0,
            tax_written_off_q12: 0,
            tax_entries: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct SettlementStats {
    pub trade_units: u64,
    pub trade_count: u64,
    pub trade_value_q12: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settlement {
    pub id: u16,
    pub pop: u32,
    pub specialty: GoodId,
    pub workers: Vec<Worker>,
    pub market: Market,
    pub stability: i16,
    pub tax_rate_permille: u16,
    pub tax_mult_permille: u16,
    /// 在岗工人千分比（默认 1000；冲击/疫病可临时下调，冻结下标 ≥ active 的工人）。
    pub work_permille: u16,
    // 周期累计（每 40 tick 复位）
    pub start_stock: GoodMap<i32>,
    pub produced_cycle: GoodMap<i32>,
    pub consumed_need_cycle: GoodMap<i32>,
    pub consumed_actual_cycle: GoodMap<i32>,
    /// 本周期被生产工单领料消耗的投入品（需求口径的“生产消费/预留”项）。
    pub inputs_used_cycle: GoodMap<i32>,
    /// 消费需求的千分比余数进位（0..999），保证长期平均消费率 = pop×per/1000（无整数截断偏差）。
    pub consume_carry: GoodMap<i32>,
    pub exported_cycle: GoodMap<i32>,
    pub imported_cycle: GoodMap<i32>,
    // T0 在制 / 排队
    pub wip_inputs: GoodMap<i32>,
    pub inflight_outputs: GoodMap<i32>,
    pub orders: Vec<Order>,
    pub scan_failed: bool,
    pub ledger: Ledger,
    pub stats: SettlementStats,
    // 指标采样用（上一周期价格）
    pub prev_sample_price: GoodMap<i32>,
    pub prev_sample_valid: bool,
}

impl Settlement {
    /// 本周期计划消费需求（整数件）：食物按 `FOOD_GOODS` 份额 + 非食物磨损；
    /// 用千分比余数进位（carry）保证长期平均消费率精确等于 `pop × per / 1000`。
    pub fn consumption_need(&mut self) -> GoodMap<i32> {
        let mut need = GoodMap::<i32>::default();
        let pop = self.pop as i32;
        for &(g, share) in &FOOD_GOODS {
            need[g] += acc_need(pop, share, &mut self.consume_carry[g]);
        }
        for g in 0..GOOD_COUNT as GoodId {
            let per = CONSUME_PER_1000_POP[g as usize];
            if per > 0 {
                need[g] += acc_need(pop, per, &mut self.consume_carry[g]);
            }
        }
        need
    }

    /// 消费：计划需求 → 实际扣库存（不足记缺货，不扣成负数）。
    fn consume_cycle(&mut self) {
        let need = self.consumption_need();
        for g in 0..GOOD_COUNT as GoodId {
            let n = need[g];
            if n > 0 {
                let take = n.min(self.market.stock[g].max(0));
                self.market.stock[g] -= take;
                self.consumed_need_cycle[g] = n;
                self.consumed_actual_cycle[g] = take;
                self.ledger.pop_consumed[g] += take as i64;
            }
        }
    }

    #[inline]
    pub fn effective_labor(&self, ridx: usize) -> u16 {
        let r = &RECIPES[ridx];
        if r.output_good == self.specialty {
            ((r.labor_ticks as u32 * SPECIALTY_LABOR_PERMILLE as u32) / 1000).max(1) as u16
        } else {
            r.labor_ticks
        }
    }

    /// T0 最低库存派单：`projected = stock + inflight_outputs`；
    /// `projected < plan_floor` → 派单到 `plan_target`，不超过 `ceiling`。
    /// `plan_target = target × clamp(price/base, 0.75, 1.5)`（价格弹性负反馈锚）。
    pub fn plan_restock(&mut self) {
        for g in 0..GOOD_COUNT as GoodId {
            let ridx = match PRODUCER_RECIPE[g as usize] {
                Some(r) => r as usize,
                None => continue,
            };
            let recipe = &RECIPES[ridx];
            let out_per_batch = recipe.outputs[g];
            if out_per_batch <= 0 {
                continue;
            }
            let base_target = self.market.target[g];
            if base_target <= 0 {
                continue;
            }
            let price = self.market.price[g].max(1) as i64;
            let base = BASE_PRICE_Q12[g as usize] as i64;
            let ratio_q12 = ((price << 12) / base).clamp(PRICE_ELASTIC_MIN_Q12, PRICE_ELASTIC_MAX_Q12);
            let plan_target = ((base_target as i64 * ratio_q12) >> 12).max(1) as i32;
            let plan_floor = plan_target; // order-up-to-target：projected < plan_target 即补货到 plan_target
            let ceiling = self.market.ceiling[g];
            let projected = self.market.stock[g] + self.inflight_outputs[g];
            if projected >= plan_floor {
                continue;
            }
            let want = (plan_target - projected).min(ceiling - projected);
            if want <= 0 {
                continue;
            }
            let batches_total = (want + out_per_batch - 1) / out_per_batch;
            let labor = self.effective_labor(ridx);
            let outs = &RECIPE_OUTPUTS[ridx];
            let mut remaining = batches_total;
            while remaining > 0 {
                let b = remaining.min(MAX_BATCHES_PER_ORDER as i32) as u16;
                self.orders.push(Order {
                    good: g,
                    recipe: ridx as u8,
                    batches: b,
                    labor_ticks: labor,
                });
                for k in 0..outs.len as usize {
                    let og = outs.goods[k];
                    self.inflight_outputs[og] += outs.qty[k] * b as i32;
                }
                remaining -= b as i32;
            }
        }
        if !self.orders.is_empty() {
            self.scan_failed = false;
        }
    }

    /// T3-lite 稳定度：目标 + 惯性 0.8/0.2 + 软饱和（蓝图 08 §5.5 简化）。
    fn stability_step(&mut self) {
        let mut food_stock = 0i64;
        let mut food_target = 0i64;
        let mut food_unmet = 0i64;
        for &(g, _) in &FOOD_GOODS {
            food_stock += self.market.stock[g] as i64;
            food_target += self.market.target[g] as i64;
            food_unmet += (self.consumed_need_cycle[g] - self.consumed_actual_cycle[g]).max(0) as i64;
        }
        let ratio_permille = if food_target > 0 {
            (food_stock * 1000 / food_target).clamp(0, 1500)
        } else {
            1000
        };
        let mut c: i32 = 0;
        c += ((ratio_permille.min(1000) - 800) * 25 / 1000) as i32; // 0.8→0；1.0→+5；0→-20
        c += if self.market.treasury >= 0 { 5 } else { -10 };
        c += if food_unmet > 0 { -10 } else { 0 };
        let target = 50 + soft_half(c);
        let old = self.stability as i32;
        self.stability = ((old * 80 + target * 20) / 100).clamp(0, 100) as i16;
    }
}

#[inline]
pub fn soft_half(c: i32) -> i32 {
    if c > 50 {
        50 + (c - 50) / 2
    } else if c < -50 {
        -50 + (c + 50) / 2
    } else {
        c
    }
}

/// 逐商品指标（稳态窗口内按聚落汇总）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoodMetric {
    pub samples: u64,
    pub sum_rel_dev_permille: u64,
    pub max_rel_dev_permille: u32,
    pub sum_step_permille: u64,
    pub max_step_permille: u32,
    pub min_price: i32,
    pub max_price: i32,
    pub sum_price: i64,
    pub first_half_sum_rel: u64,
    pub first_half_n: u64,
    pub second_half_sum_rel: u64,
    pub second_half_n: u64,
}

impl Default for GoodMetric {
    fn default() -> Self {
        Self {
            samples: 0,
            sum_rel_dev_permille: 0,
            max_rel_dev_permille: 0,
            sum_step_permille: 0,
            max_step_permille: 0,
            min_price: i32::MAX,
            max_price: i32::MIN,
            sum_price: 0,
            first_half_sum_rel: 0,
            first_half_n: 0,
            second_half_sum_rel: 0,
            second_half_n: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Metrics {
    pub cycles: u64,
    pub good: [GoodMetric; GOOD_COUNT],
    pub all_samples: u64,
    pub all_sum_rel_dev_permille: u64,
    pub all_max_rel_dev_permille: u32,
    pub all_sum_step_permille: u64,
    pub all_max_step_permille: u32,
    pub all_min_price: i32,
    pub all_max_price: i32,
    pub all_first_half_sum_rel: u64,
    pub all_first_half_n: u64,
    pub all_second_half_sum_rel: u64,
    pub all_second_half_n: u64,
    pub stockout_cycles: u64,
    pub food_need_units: u64,
    pub food_unmet_units: u64,
    pub good_need: [u64; GOOD_COUNT],
    pub good_unmet: [u64; GOOD_COUNT],
    pub backlog_samples: u64,
    pub severe_backlog_samples: u64,
    pub stock_samples: u64,
    pub stability_min: i16,
    pub stability_max: i16,
    pub stability_sum: i64,
    pub stability_n: u64,
}

impl Default for Metrics {
    fn default() -> Self {
        Self {
            cycles: 0,
            good: std::array::from_fn(|_| GoodMetric::default()),
            all_samples: 0,
            all_sum_rel_dev_permille: 0,
            all_max_rel_dev_permille: 0,
            all_sum_step_permille: 0,
            all_max_step_permille: 0,
            all_min_price: i32::MAX,
            all_max_price: i32::MIN,
            all_first_half_sum_rel: 0,
            all_first_half_n: 0,
            all_second_half_sum_rel: 0,
            all_second_half_n: 0,
            stockout_cycles: 0,
            food_need_units: 0,
            food_unmet_units: 0,
            good_need: [0u64; GOOD_COUNT],
            good_unmet: [0u64; GOOD_COUNT],
            backlog_samples: 0,
            severe_backlog_samples: 0,
            stock_samples: 0,
            stability_min: i16::MAX,
            stability_max: i16::MIN,
            stability_sum: 0,
            stability_n: 0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SimConfig {
    pub seed: u64,
    pub settlements: usize,
    pub total_pop: u32,
    pub planned_ticks: u32,
    /// 0 = 自动 `planned_cycles / 5`。
    pub warmup_cycles: u32,
}

impl SimConfig {
    pub fn new(seed: u64, settlements: usize, total_pop: u32, planned_ticks: u32) -> Self {
        Self {
            seed,
            settlements,
            total_pop,
            planned_ticks,
            warmup_cycles: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sim {
    pub seed: u64,
    pub tick: u32,
    pub settlements: Vec<Settlement>,
    pub metrics: Metrics,
    pub warmup_cycles: u32,
    pub planned_cycles: u32,
    pub cycles_done: u32,
}

impl Sim {
    pub fn new(cfg: SimConfig) -> Self {
        let n = cfg.settlements.clamp(1, 8);
        let total_pop = cfg.total_pop.max(n as u32);
        let planned_cycles = (cfg.planned_ticks / CYCLE_TICKS).max(1);
        let warmup_cycles = if cfg.warmup_cycles > 0 {
            cfg.warmup_cycles
        } else {
            (planned_cycles / 5).max(1)
        };
        let mut settlements = Vec::with_capacity(n);
        let base_pop = total_pop / n as u32;
        let rem = total_pop % n as u32;
        for i in 0..n {
            let pop = base_pop + if (i as u32) < rem { 1 } else { 0 };
            let mut market = Market::new(pop);
            let mut rng_stock = Rng::new(cfg.seed, SYS_ECONOMY, i as u64, 0, SALT_INIT_STOCK);
            let mut rng_price = Rng::new(cfg.seed, SYS_ECONOMY, i as u64, 0, SALT_INIT_PRICE);
            for g in 0..GOOD_COUNT {
                if market.target.as_array()[g] <= 0 {
                    continue;
                }
                let target = market.target.as_array()[g];
                let floor = market.floor.as_array()[g];
                let ceiling = market.ceiling.as_array()[g];
                let jitter = (target / 8).max(1);
                let delta = rng_stock.range_inclusive(-jitter, jitter);
                let stock = (floor + delta).clamp(1, ceiling);
                market.stock.as_array_mut()[g] = stock;
            }
            for g in 0..GOOD_COUNT {
                if !ACTIVE_GOOD[g] {
                    continue;
                }
                let base = BASE_PRICE_Q12[g] as i64;
                let pct = rng_price.range_inclusive(900, 1100) as i64;
                let p = ((base * pct) / 1000).clamp(MIN_PRICE_Q12, MAX_PRICE_Q12) as i32;
                market.price.as_array_mut()[g] = p;
                market.ema_price.as_array_mut()[g] = p;
            }
            market.treasury = pop as i64 * INITIAL_TREASURY_PER_POP_Q12;
            let worker_count = ((pop * WORKER_SHARE_PERMILLE) / 1000).max(1) as usize;
            let workers = vec![Worker::default(); worker_count];
            let specialty = SPECIALTIES[i % SPECIALTIES.len()];
            let start_stock = market.stock;
            let mut ledger = Ledger::default();
            ledger.initial = GoodMap::from_fn(|g| start_stock.as_array()[g] as i64);
            settlements.push(Settlement {
                id: i as u16,
                pop,
                specialty,
                workers,
                market,
                stability: 50,
                tax_rate_permille: TAX_RATE_PERMILLE,
                tax_mult_permille: 1000,
                work_permille: 1000,
                start_stock,
                produced_cycle: GoodMap::default(),
                consumed_need_cycle: GoodMap::default(),
                consumed_actual_cycle: GoodMap::default(),
                inputs_used_cycle: GoodMap::default(),
                consume_carry: GoodMap::default(),
                exported_cycle: GoodMap::default(),
                imported_cycle: GoodMap::default(),
                wip_inputs: GoodMap::default(),
                inflight_outputs: GoodMap::default(),
                orders: Vec::new(),
                scan_failed: false,
                ledger,
                stats: SettlementStats::default(),
                prev_sample_price: GoodMap::default(),
                prev_sample_valid: false,
            });
        }
        Self {
            seed: cfg.seed,
            tick: 0,
            settlements,
            metrics: Metrics::default(),
            warmup_cycles,
            planned_cycles,
            cycles_done: 0,
        }
    }

    /// 推进 1 tick：阶段 6（工人推进/取单/完成入库）→ 阶段 7（每 40 tick 经济周期）。
    #[inline]
    pub fn tick(&mut self) {
        self.tick += 1;
        self.step_workers();
        if self.tick % CYCLE_TICKS == 0 {
            self.economy_cycle();
        }
    }

    /// 基准用：与 `tick` 完全一致，额外记录经济周期单次耗时（纳秒）到 `econ_ns`。
    #[inline]
    pub fn tick_timed(&mut self, econ_ns: &mut Vec<u64>) {
        self.tick += 1;
        self.step_workers();
        if self.tick % CYCLE_TICKS == 0 {
            let t0 = std::time::Instant::now();
            self.economy_cycle();
            econ_ns.push(t0.elapsed().as_nanos() as u64);
        }
    }

    /// 每 tick 的工人推进与取单（T0 生产）。
    pub fn step_workers(&mut self) {
        for s in self.settlements.iter_mut() {
            let mut stock_changed = false;
            let active = (s.workers.len() * s.work_permille as usize) / 1000;
            // 1) 推进在制工单；到 0 完成：扣 wip 输入、产出入库、记台账
            for wi in 0..active {
                let w = &mut s.workers[wi];
                if w.remaining == 0 {
                    continue;
                }
                w.remaining -= 1;
                if w.remaining == 0 {
                    let ridx = w.recipe as usize;
                    let batches = w.batches as i32;
                    let ins = &RECIPE_INPUTS[ridx];
                    let outs = &RECIPE_OUTPUTS[ridx];
                    for k in 0..ins.len as usize {
                        let g = ins.goods[k];
                        let q = ins.qty[k] * batches;
                        s.wip_inputs[g] -= q;
                        s.ledger.inputs_consumed[g] += q as i64;
                    }
                    for k in 0..outs.len as usize {
                        let g = outs.goods[k];
                        let q = outs.qty[k] * batches;
                        s.market.stock[g] += q;
                        s.produced_cycle[g] += q;
                        s.inflight_outputs[g] -= q;
                        s.ledger.produced[g] += q as i64;
                    }
                    s.ledger.recipe_batches[ridx] += w.batches as u64;
                    w.recipe = 0;
                    w.batches = 0;
                    stock_changed = true;
                }
            }
            if stock_changed {
                s.scan_failed = false;
            }
            // 2) 空闲工人取单：从队首找第一条可领取订单，领取时扣料（stock → wip_inputs）
            if s.orders.is_empty() {
                continue;
            }
            if s.scan_failed && !stock_changed {
                continue;
            }
            for wi in 0..active {
                if s.workers[wi].remaining > 0 {
                    continue;
                }
                match find_claimable_order(s) {
                    Some(pos) => {
                        let order = s.orders.remove(pos);
                        let ridx = order.recipe as usize;
                        let batches = order.batches as i32;
                        let ins = &RECIPE_INPUTS[ridx];
                        for k in 0..ins.len as usize {
                            let g = ins.goods[k];
                            let q = ins.qty[k] * batches;
                            s.market.stock[g] -= q;
                            s.wip_inputs[g] += q;
                            s.inputs_used_cycle[g] += q;
                        }
                        let w = &mut s.workers[wi];
                        w.recipe = order.recipe;
                        w.batches = order.batches;
                        w.remaining = order.labor_ticks * order.batches;
                    }
                    None => {
                        s.scan_failed = true;
                        break;
                    }
                }
            }
        }
    }

    /// T2-lite 价差商队：对每对聚落（a<b）、每个可贸易商品，低价聚落 → 高价聚落；
    /// 仅当 `price_b - price_a > price_a×15% + price_b×5%` 时发运；单次最多移动卖方
    /// 超出 floor 库存的一半；买方用国库按本地价支付（Q12 粮当量），国库不足则按可负担量。
    fn trade_cycle(&mut self) {
        let n = self.settlements.len();
        for a in 0..n {
            for b in (a + 1)..n {
                for g in 0..GOOD_COUNT as GoodId {
                    if !TRADEABLE[g as usize] {
                        continue;
                    }
                    let pa = self.settlements[a].market.price[g];
                    let pb = self.settlements[b].market.price[g];
                    if pa == pb {
                        continue;
                    }
                    let (seller, buyer) = if pa < pb { (a, b) } else { (b, a) };
                    self.try_trade(seller, buyer, g);
                }
            }
        }
    }

    fn try_trade(&mut self, seller: usize, buyer: usize, g: GoodId) {
        let (lo, hi) = if seller < buyer { (seller, buyer) } else { (buyer, seller) };
        let (left, right) = self.settlements.split_at_mut(hi);
        let s = &mut left[lo];
        let b = &mut right[0];
        let ps = s.market.price[g] as i64;
        let pb = b.market.price[g] as i64;
        if pb <= ps {
            return;
        }
        let diff = pb - ps;
        let unit_cost = ps * TRADE_MARGIN_PERMILLE / 1000 + pb * TRADE_TARIFF_PERMILLE / 1000;
        if diff <= unit_cost {
            return;
        }
        let floor_s = s.market.floor[g];
        let avail = s.market.stock[g] - floor_s;
        if avail <= 0 {
            return;
        }
        let space = b.market.ceiling[g] - b.market.stock[g];
        if space <= 0 {
            return;
        }
        // 国库（Q12 粮当量）÷ 买方本地价（Q12/件）= 可负担件数
        let affordable = if pb > 0 {
            (b.market.treasury / pb).clamp(0, i32::MAX as i64) as i32
        } else {
            0
        };
        // 每周期最多移动卖方剩余库存的一半（向上取整），避免一次性搬空
        let half_avail = (avail + 1) / 2;
        let qty = avail.min(space).min(affordable).min(half_avail);
        if qty <= 0 {
            return;
        }
        let pay = qty as i64 * pb;
        if pay > b.market.treasury {
            return;
        }
        s.market.stock[g] -= qty;
        b.market.stock[g] += qty;
        s.exported_cycle[g] += qty;
        b.imported_cycle[g] += qty;
        s.ledger.exported[g] += qty as i64;
        b.ledger.imported[g] += qty as i64;
        b.market.treasury -= pay;
        s.market.treasury += pay;
        s.stats.trade_units += qty as u64;
        s.stats.trade_count += 1;
        s.stats.trade_value_q12 += pay;
    }

    /// T3-lite 年度税（每 400 tick）：人头税 `base = pop × 1 粮当量/年`，
    /// `assessed = base × rate × (1000 + (stability−50)×4)`，从食物库存按基准价征收，
    /// 不足部分记 `written_off`（`assessed = collected + written_off`），入库国库。
    fn tax_year(&mut self) {
        for s in self.settlements.iter_mut() {
            let base_q12 = s.pop as i64 * POLL_UNIT_Q12;
            let rate = s.tax_rate_permille as i64;
            let mult = 1000 + (s.stability as i64 - 50) * 4;
            let assessed = base_q12 * rate / 1000 * mult / 1000;
            let mut remaining = assessed;
            let mut collected = 0i64;
            for &(g, _) in &FOOD_GOODS {
                if remaining <= 0 {
                    break;
                }
                let price = BASE_PRICE_Q12[g as usize] as i64;
                let max_units = remaining / price;
                let take = (s.market.stock[g] as i64).min(max_units);
                if take > 0 {
                    s.market.stock[g] -= take as i32;
                    s.ledger.taxed[g] += take;
                    let val = take * price;
                    collected += val;
                    remaining -= val;
                }
            }
            let written_off = assessed - collected;
            s.market.treasury += collected;
            s.ledger.tax_assessed_q12 += assessed;
            s.ledger.tax_collected_q12 += collected;
            s.ledger.tax_written_off_q12 += written_off;
            s.ledger.tax_entries += 1;
        }
    }

    /// 经济周期（每 40 tick，阶段 7）。
    pub fn economy_cycle(&mut self) {
        let cycle = self.tick / CYCLE_TICKS;
        // 1) T2-lite 贸易（用上周期价格；本期 import/export 计入本期供需）
        self.trade_cycle();
        // 2) 消费（计划需求 → 实际扣库存）
        for s in self.settlements.iter_mut() {
            s.consume_cycle();
        }
        // 3) T1 市场结算（冻结快照）
        for s in self.settlements.iter_mut() {
            let mut supply = GoodMap::<i64>::default();
            let mut demand = GoodMap::<i64>::default();
            for g in 0..GOOD_COUNT as GoodId {
                supply[g] = s.start_stock[g] as i64
                    + s.produced_cycle[g] as i64
                    + s.imported_cycle[g] as i64;
                // 需求 = 最终消费 + 生产领料 + 外销 + 合意库存。
                // order-up-to-target 下，稳态期末库存 ≈ target - c（c 为本期吞吐），故取
                // desired = max(0, target - c)：在 price = base（plan_target = target）时
                // supply = (target - c) + c = target = c + desired = demand（逐周期平衡，
                // 无锯齿凸性偏置）；price > base 时 plan_target > target → 累库 → supply > demand
                // → 降价，price < base 时反向 → 价格被拉回基准价。
                let c = s.consumed_need_cycle[g] as i64
                    + s.inputs_used_cycle[g] as i64
                    + s.exported_cycle[g] as i64;
                let target = s.market.target[g] as i64;
                let desired = if PRODUCER_RECIPE[g as usize].is_none() {
                    // 副产物（无独立派单，如 Hide）：库存由主产品生产节拍驱动、净流量≈0，
                    // 合意库存取期初库存（而非 target - c），使 supply - demand = 产出 - 消费。
                    s.start_stock[g] as i64
                } else {
                    (target - c).max(0)
                };
                demand[g] = c + desired;
            }
            settle_market(&mut s.market, &supply, &demand);
        }
        // 4) T3-lite：税（每 400 tick）+ 稳定度（每 40 tick）
        if self.tick % YEAR_TICKS == 0 {
            self.tax_year();
        }
        for s in self.settlements.iter_mut() {
            s.stability_step();
            s.tax_mult_permille = (1000 + (s.stability as i32 - 50) * 4).clamp(0, 2000) as u16;
        }
        // 5) 指标采样（价格/缺货/积压/稳定度）
        self.sample_metrics(cycle);
        // 6) T0 补货规划（价格更新之后 → 下周期订单）
        for s in self.settlements.iter_mut() {
            s.plan_restock();
        }
        // 7) 复位周期累计；start_stock = 当前库存
        for s in self.settlements.iter_mut() {
            s.start_stock = s.market.stock;
            s.produced_cycle = GoodMap::default();
            s.consumed_need_cycle = GoodMap::default();
            s.consumed_actual_cycle = GoodMap::default();
            s.inputs_used_cycle = GoodMap::default();
            s.exported_cycle = GoodMap::default();
            s.imported_cycle = GoodMap::default();
            s.scan_failed = false;
        }
        self.cycles_done += 1;
    }

    fn sample_metrics(&mut self, cycle: u32) {
        let warmup = self.warmup_cycles;
        let mid = warmup + (self.planned_cycles.saturating_sub(warmup)) / 2;
        let in_steady = cycle > warmup;
        // 缺货/积压/稳定度
        for si in 0..self.settlements.len() {
            let s = &self.settlements[si];
            let mut need = 0u64;
            let mut unmet = 0u64;
            for &(g, _) in &FOOD_GOODS {
                let n = s.consumed_need_cycle[g].max(0) as u64;
                let a = s.consumed_actual_cycle[g].max(0) as u64;
                let u = n.saturating_sub(a);
                need += n;
                unmet += u;
                self.metrics.good_need[g as usize] += n;
                self.metrics.good_unmet[g as usize] += u;
            }
            self.metrics.food_need_units += need;
            self.metrics.food_unmet_units += unmet;
            if unmet > 0 {
                self.metrics.stockout_cycles += 1;
            }
            if in_steady {
                for g in 0..GOOD_COUNT {
                    if !ACTIVE_GOOD[g] {
                        continue;
                    }
                    let stock = s.market.stock.as_array()[g];
                    let target = s.market.target.as_array()[g];
                    let ceiling = s.market.ceiling.as_array()[g];
                    self.metrics.stock_samples += 1;
                    if stock > target {
                        self.metrics.backlog_samples += 1;
                    }
                    if stock > ceiling {
                        self.metrics.severe_backlog_samples += 1;
                    }
                }
                self.metrics.stability_min = self.metrics.stability_min.min(s.stability);
                self.metrics.stability_max = self.metrics.stability_max.max(s.stability);
                self.metrics.stability_sum += s.stability as i64;
                self.metrics.stability_n += 1;
            }
        }
        // 价格
        if in_steady {
            for si in 0..self.settlements.len() {
                let s = &mut self.settlements[si];
                for g in 0..GOOD_COUNT as GoodId {
                    if !ACTIVE_GOOD[g as usize] {
                        continue;
                    }
                    let p = s.market.price[g];
                    let base = BASE_PRICE_Q12[g as usize] as i64;
                    let rel = (((p as i64 - base).abs() * 1000) / base) as u64;
                    let step = if s.prev_sample_valid {
                        let prev = s.prev_sample_price[g].max(1) as i64;
                        (((p as i64 - s.prev_sample_price[g] as i64).abs() * 1000) / prev) as u64
                    } else {
                        0
                    };
                    s.prev_sample_price[g] = p;
                    let gm = &mut self.metrics.good[g as usize];
                    gm.samples += 1;
                    gm.sum_rel_dev_permille += rel;
                    gm.max_rel_dev_permille = gm.max_rel_dev_permille.max(rel as u32);
                    gm.sum_step_permille += step;
                    gm.max_step_permille = gm.max_step_permille.max(step as u32);
                    gm.min_price = gm.min_price.min(p);
                    gm.max_price = gm.max_price.max(p);
                    gm.sum_price += p as i64;
                    if cycle <= mid {
                        gm.first_half_sum_rel += rel;
                        gm.first_half_n += 1;
                    } else {
                        gm.second_half_sum_rel += rel;
                        gm.second_half_n += 1;
                    }
                    let m = &mut self.metrics;
                    m.all_samples += 1;
                    m.all_sum_rel_dev_permille += rel;
                    m.all_max_rel_dev_permille = m.all_max_rel_dev_permille.max(rel as u32);
                    m.all_sum_step_permille += step;
                    m.all_max_step_permille = m.all_max_step_permille.max(step as u32);
                    m.all_min_price = m.all_min_price.min(p);
                    m.all_max_price = m.all_max_price.max(p);
                    if cycle <= mid {
                        m.all_first_half_sum_rel += rel;
                        m.all_first_half_n += 1;
                    } else {
                        m.all_second_half_sum_rel += rel;
                        m.all_second_half_n += 1;
                    }
                }
                s.prev_sample_valid = true;
            }
        }
        self.metrics.cycles = cycle as u64;
    }

    /// 外部冲击：歉收（`pct_permille` 千分比的食物库存直接损失，记账到 `ledger.lost`）。
    /// 用于冲击—恢复基准（价格响应与收敛）。返回损失件数。
    pub fn shock_harvest(&mut self, settlement: usize, pct_permille: i32) -> i64 {
        let pct = pct_permille.clamp(0, 1000);
        let mut total = 0i64;
        if let Some(s) = self.settlements.get_mut(settlement) {
            for &(g, _) in &FOOD_GOODS {
                let cur = s.market.stock[g].max(0);
                let lose = (cur as i64 * pct as i64) / 1000;
                let lose = lose.min(cur as i64) as i32;
                s.market.stock[g] -= lose;
                s.ledger.lost[g] += lose as i64;
                total += lose as i64;
            }
        }
        total
    }

    /// 外部冲击：疫病/罢工（在岗工人千分比；1000 = 全员在岗）。
    pub fn shock_workers(&mut self, settlement: usize, work_permille: u16) {
        if let Some(s) = self.settlements.get_mut(settlement) {
            s.work_permille = work_permille.min(1000);
        }
    }

    // ------------------------------------------------------------------
    // 对账 / 确定性快照
    // ------------------------------------------------------------------

    /// 守恒与账本不变量检查：逐聚落、逐商品、逐配方、在途产出。
    pub fn check_conservation(&self) -> Result<(), String> {
        for s in &self.settlements {
            for g in 0..GOOD_COUNT {
                let l = &s.ledger;
                let lhs = s.market.stock.as_array()[g] as i64 + s.wip_inputs.as_array()[g] as i64;
                let rhs = l.initial.as_array()[g] + l.produced.as_array()[g] + l.imported.as_array()[g]
                    - l.inputs_consumed.as_array()[g]
                    - l.pop_consumed.as_array()[g]
                    - l.exported.as_array()[g]
                    - l.taxed.as_array()[g]
                    - l.lost.as_array()[g];
                if lhs != rhs {
                    return Err(format!(
                        "conservation mismatch s{} g{} {}: stock+wip={} ledger={}",
                        s.id, GOOD_NAMES[g], g, lhs, rhs
                    ));
                }
                if s.market.stock.as_array()[g] < 0 {
                    return Err(format!("negative stock s{} g{}: {}", s.id, g, s.market.stock.as_array()[g]));
                }
                if s.wip_inputs.as_array()[g] < 0 {
                    return Err(format!("negative wip s{} g{}: {}", s.id, g, s.wip_inputs.as_array()[g]));
                }
                // 配方台账：输入/输出与配方定义 × 批数一致
                let mut exp_in = 0i64;
                let mut exp_out = 0i64;
                for r in 0..RECIPE_COUNT {
                    let b = l.recipe_batches[r] as i64;
                    exp_in += b * RECIPES[r].inputs.as_array()[g] as i64;
                    exp_out += b * RECIPES[r].outputs.as_array()[g] as i64;
                }
                if l.inputs_consumed.as_array()[g] != exp_in {
                    return Err(format!("recipe input ledger mismatch s{} g{}", s.id, g));
                }
                if l.produced.as_array()[g] != exp_out {
                    return Err(format!("recipe output ledger mismatch s{} g{}", s.id, g));
                }
            }
            // inflight_outputs == 排队订单 + 在制工单的产出之和
            let mut expect = GoodMap::<i32>::default();
            for o in &s.orders {
                let outs = &RECIPE_OUTPUTS[o.recipe as usize];
                for k in 0..outs.len as usize {
                    expect[outs.goods[k]] += outs.qty[k] * o.batches as i32;
                }
            }
            for w in &s.workers {
                if w.remaining > 0 {
                    let outs = &RECIPE_OUTPUTS[w.recipe as usize];
                    for k in 0..outs.len as usize {
                        expect[outs.goods[k]] += outs.qty[k] * w.batches as i32;
                    }
                }
            }
            if expect != s.inflight_outputs {
                return Err(format!("inflight_outputs mismatch s{}", s.id));
            }
            // 税账：assessed = collected + written_off
            if s.ledger.tax_assessed_q12 != s.ledger.tax_collected_q12 + s.ledger.tax_written_off_q12 {
                return Err(format!("tax ledger mismatch s{}", s.id));
            }
            if s.market.treasury < 0 {
                return Err(format!("negative treasury s{}", s.id));
            }
            if !(0..=100).contains(&s.stability) {
                return Err(format!("stability out of range s{}: {}", s.id, s.stability));
            }
        }
        // 贸易净额为零
        let mut net = GoodMap::<i64>::default();
        let mut treasury_sum = 0i64;
        let mut treasury_init = 0i64;
        let mut tax_collected = 0i64;
        for s in &self.settlements {
            for g in 0..GOOD_COUNT {
                net.as_array_mut()[g] += s.ledger.imported.as_array()[g] - s.ledger.exported.as_array()[g];
            }
            treasury_sum += s.market.treasury;
            treasury_init += s.pop as i64 * INITIAL_TREASURY_PER_POP_Q12;
            tax_collected += s.ledger.tax_collected_q12;
        }
        for g in 0..GOOD_COUNT {
            if net.as_array()[g] != 0 {
                return Err(format!("trade net not zero g{}: {}", g, net.as_array()[g]));
            }
        }
        if treasury_sum != treasury_init + tax_collected {
            return Err(format!(
                "treasury mismatch: {} != {} + {}",
                treasury_sum, treasury_init, tax_collected
            ));
        }
        Ok(())
    }

    /// 规范字节快照（确定性检查：双实例逐字节一致）。
    pub fn snapshot_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(4096);
        put_u64(&mut out, self.seed);
        put_u32(&mut out, self.tick);
        put_u32(&mut out, self.cycles_done);
        put_u32(&mut out, self.warmup_cycles);
        put_u32(&mut out, self.planned_cycles);
        put_u32(&mut out, self.settlements.len() as u32);
        for s in &self.settlements {
            put_u16(&mut out, s.id);
            put_u32(&mut out, s.pop);
            out.push(s.specialty);
            put_u16(&mut out, s.stability as u16);
            put_u16(&mut out, s.tax_rate_permille);
            put_u16(&mut out, s.tax_mult_permille);
            put_u16(&mut out, s.work_permille);
            out.push(s.scan_failed as u8);
            out.push(s.prev_sample_valid as u8);
            put_u32(&mut out, s.workers.len() as u32);
            for w in &s.workers {
                put_u16(&mut out, w.remaining);
                out.push(w.recipe);
                put_u16(&mut out, w.batches);
            }
            for arr in [
                &s.market.stock,
                &s.market.target,
                &s.market.floor,
                &s.market.ceiling,
                &s.market.price,
                &s.market.ema_price,
                &s.market.supply,
                &s.market.demand,
                &s.start_stock,
                &s.produced_cycle,
                &s.consumed_need_cycle,
                &s.consumed_actual_cycle,
                &s.inputs_used_cycle,
                &s.consume_carry,
                &s.exported_cycle,
                &s.imported_cycle,
                &s.wip_inputs,
                &s.inflight_outputs,
                &s.prev_sample_price,
            ] {
                for &v in arr.as_array() {
                    put_i32(&mut out, v);
                }
            }
            for arr in [&s.market.confidence, &s.market.exp_pb, &s.market.act_pb] {
                for &v in arr.as_array() {
                    put_u16(&mut out, v);
                }
            }
            put_i64(&mut out, s.market.treasury);
            put_u32(&mut out, s.orders.len() as u32);
            for o in &s.orders {
                out.push(o.good);
                out.push(o.recipe);
                put_u16(&mut out, o.batches);
                put_u16(&mut out, o.labor_ticks);
            }
            let l = &s.ledger;
            for arr in [
                &l.initial,
                &l.produced,
                &l.inputs_consumed,
                &l.pop_consumed,
                &l.imported,
                &l.exported,
                &l.taxed,
                &l.lost,
            ] {
                for &v in arr.as_array() {
                    put_i64(&mut out, v);
                }
            }
            for &v in &l.recipe_batches {
                put_u64(&mut out, v);
            }
            put_i64(&mut out, l.tax_assessed_q12);
            put_i64(&mut out, l.tax_collected_q12);
            put_i64(&mut out, l.tax_written_off_q12);
            put_u64(&mut out, l.tax_entries);
            put_u64(&mut out, s.stats.trade_units);
            put_u64(&mut out, s.stats.trade_count);
            put_i64(&mut out, s.stats.trade_value_q12);
        }
        out
    }

    /// FNV-1a 64 over `snapshot_bytes`（仅作指纹；生产用 blake3/CRC 见 12 章）。
    pub fn state_hash(&self) -> u64 {
        let bytes = self.snapshot_bytes();
        let mut h: u64 = 0xcbf29ce484222325;
        for &b in &bytes {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }
}

/// 千分比消费累加：`num = pop*per + carry`，返回整数件并把余数写回 carry。
#[inline]
fn acc_need(pop: i32, per: i32, carry: &mut i32) -> i32 {
    let num = pop * per + *carry;
    *carry = num % 1000;
    num / 1000
}

#[inline]
fn find_claimable_order(s: &Settlement) -> Option<usize> {
    for (i, o) in s.orders.iter().enumerate() {
        let ins = &RECIPE_INPUTS[o.recipe as usize];
        let batches = o.batches as i32;
        let mut ok = true;
        for k in 0..ins.len as usize {
            if s.market.stock[ins.goods[k]] < ins.qty[k] * batches {
                ok = false;
                break;
            }
        }
        if ok {
            return Some(i);
        }
    }
    None
}

#[inline]
fn put_u16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}
#[inline]
fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}
#[inline]
fn put_i32(out: &mut Vec<u8>, v: i32) {
    out.extend_from_slice(&v.to_le_bytes());
}
#[inline]
fn put_u64(out: &mut Vec<u8>, v: u64) {
    out.extend_from_slice(&v.to_le_bytes());
}
#[inline]
fn put_i64(out: &mut Vec<u8>, v: i64) {
    out.extend_from_slice(&v.to_le_bytes());
}
