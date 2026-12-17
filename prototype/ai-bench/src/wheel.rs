//! 4096 桶时间轮 + 分频注册表调度微基准（CONTRACTS-R0 C-02/WHEEL-01、C-02/FREQ；EV-P15 对照）。
//!
//! 时间轮：固定 `WHEEL_BUCKETS = 4096`（1 桶 = 1 tick），桶内按 `(due_tick, category, serial)` 全序；
//! 超出窗口（`due >= now + 4096`）的进溢出表 `BTreeMap<u64, Vec<Op>>`，随 `now` 推进迁回；
//! 每 tick `advance` 弹出到期桶（阶段 1 Command 的 `pop_due` 语义）。
//! 分频表：≥20 个系统/周期（1,2,3,4,8,10,16,40,100,400,4000），对照「逐条 due() 循环取模」与
//! 「LCM 窗口位图（u64 位掩码，每 tick O(1) 取到期系统集合）」。

use std::collections::{BTreeMap, BTreeSet};
use std::hint::black_box;
use std::time::Instant;

use crate::rng::{WorldSeed, splitmix64};
use crate::util::{fmt_ns, stats_full};

pub const WHEEL_BUCKETS: usize = 4096;
pub const WHEEL_MASK: usize = WHEEL_BUCKETS - 1;

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Op {
    pub due: u64,
    pub category: u8,
    pub serial: u64,
    pub payload: u32,
}

#[inline]
fn insert_sorted(v: &mut Vec<Op>, op: Op) {
    let pos = v.partition_point(|o| *o < op);
    v.insert(pos, op);
}

pub struct TimeWheel {
    pub buckets: Vec<Vec<Op>>,
    pub overflow: BTreeMap<u64, Vec<Op>>,
    pub now: u64,
    pub serial: u64,
    pub scheduled: u64,
    pub popped: u64,
    pub migrated: u64,
    pub pending: u64,
}

impl TimeWheel {
    pub fn new() -> Self {
        TimeWheel {
            buckets: (0..WHEEL_BUCKETS).map(|_| Vec::new()).collect(),
            overflow: BTreeMap::new(),
            now: 0,
            serial: 0,
            scheduled: 0,
            popped: 0,
            migrated: 0,
            pending: 0,
        }
    }

    pub fn schedule(&mut self, due: u64, category: u8, payload: u32) {
        assert!(due > self.now, "due {due} must be > now {}", self.now);
        let op = Op {
            due,
            category,
            serial: self.serial,
            payload,
        };
        self.serial += 1;
        self.scheduled += 1;
        self.pending += 1;
        if due < self.now + WHEEL_BUCKETS as u64 {
            let b = (due as usize) & WHEEL_MASK;
            insert_sorted(&mut self.buckets[b], op);
        } else {
            self.overflow.entry(due).or_default().push(op);
        }
    }

    /// 推进 1 tick：迁回溢出表到期项 → 弹出当前桶。`out` 按 (due, category, serial) 全序。
    pub fn advance(&mut self, out: &mut Vec<Op>) {
        self.now += 1;
        let horizon = self.now + WHEEL_BUCKETS as u64;
        loop {
            let first = match self.overflow.first_key_value() {
                Some((&k, _)) => k,
                None => break,
            };
            if first >= horizon {
                break;
            }
            let ops = self.overflow.remove(&first).unwrap();
            for op in ops {
                let b = (op.due as usize) & WHEEL_MASK;
                insert_sorted(&mut self.buckets[b], op);
                self.migrated += 1;
            }
        }
        let b = (self.now as usize) & WHEEL_MASK;
        let v = &mut self.buckets[b];
        if !v.is_empty() {
            for op in v.drain(..) {
                debug_assert!(
                    op.due <= self.now,
                    "missed due op: {} now {}",
                    op.due,
                    self.now
                );
                self.popped += 1;
                self.pending -= 1;
                out.push(op);
            }
        }
    }
}

impl Default for TimeWheel {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// 分频注册表（≥20 个系统；周期取自 C-02/SYS 表默认值）
// ---------------------------------------------------------------------------

#[derive(Copy, Clone, Debug)]
pub struct FreqSpec {
    pub sys: u16,
    pub period: u32,
    pub offset: u32, // tick % period == offset
}

pub const SYS_SPECS: [FreqSpec; 25] = [
    FreqSpec {
        sys: 0x0002,
        period: 1,
        offset: 0,
    }, // COMMAND_INPUT
    FreqSpec {
        sys: 0x0003,
        period: 1,
        offset: 0,
    }, // POWER
    FreqSpec {
        sys: 0x0010,
        period: 1,
        offset: 0,
    }, // FIRE
    FreqSpec {
        sys: 0x0011,
        period: 1,
        offset: 0,
    }, // WATER
    FreqSpec {
        sys: 0x0020,
        period: 2,
        offset: 0,
    }, // PERCEPTION v0
    FreqSpec {
        sys: 0x0020,
        period: 3,
        offset: 1,
    }, // PERCEPTION v1
    FreqSpec {
        sys: 0x0020,
        period: 4,
        offset: 2,
    }, // PERCEPTION v2
    FreqSpec {
        sys: 0x0021,
        period: 4,
        offset: 0,
    }, // COMMUNICATION
    FreqSpec {
        sys: 0x0030,
        period: 1,
        offset: 0,
    }, // PLANNING
    FreqSpec {
        sys: 0x0031,
        period: 1,
        offset: 0,
    }, // STEER
    FreqSpec {
        sys: 0x0032,
        period: 1,
        offset: 0,
    }, // PATH
    FreqSpec {
        sys: 0x0034,
        period: 4,
        offset: 0,
    }, // JOB_CLAIM
    FreqSpec {
        sys: 0x0040,
        period: 1,
        offset: 0,
    }, // ADJUDICATE
    FreqSpec {
        sys: 0x0050,
        period: 1,
        offset: 0,
    }, // MOVE
    FreqSpec {
        sys: 0x0052,
        period: 1,
        offset: 0,
    }, // COMBAT
    FreqSpec {
        sys: 0x0060,
        period: 4,
        offset: 0,
    }, // ECOLOGY
    FreqSpec {
        sys: 0x0061,
        period: 10,
        offset: 0,
    }, // VEGETATION
    FreqSpec {
        sys: 0x0064,
        period: 8,
        offset: 0,
    }, // FAMILY
    FreqSpec {
        sys: 0x0065,
        period: 16,
        offset: 0,
    }, // SETTLEMENT
    FreqSpec {
        sys: 0x0068,
        period: 40,
        offset: 0,
    }, // ECONOMY
    FreqSpec {
        sys: 0x0072,
        period: 10,
        offset: 3,
    }, // RTSIM
    FreqSpec {
        sys: 0x0073,
        period: 100,
        offset: 0,
    }, // LIFE_EVENT
    FreqSpec {
        sys: 0x0074,
        period: 100,
        offset: 0,
    }, // SEASON
    FreqSpec {
        sys: 0x0075,
        period: 400,
        offset: 0,
    }, // YEAR_LEDGER
    FreqSpec {
        sys: 0x0075,
        period: 4000,
        offset: 0,
    }, // 4000 tick 周期样本（06 §4.5 拟新增“断代巡检”；原型以 0x0075 第二档占位，待 13 章登记）
];

/// 逐条 due() 循环（`tick % period == offset`）。
pub fn due_loop(specs: &[FreqSpec], tick: u64, out: &mut Vec<u16>) {
    out.clear();
    for s in specs {
        if s.period <= 1 || (tick % s.period as u64) == s.offset as u64 {
            out.push(s.sys);
        }
    }
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn lcm(a: u64, b: u64) -> u64 {
    a / gcd(a, b) * b
}

/// LCM 窗口位图：把 `due()` 编译为 `window` 个 u64 掩码（每系统 1 bit；≤64 系统）。
pub struct FreqBitmap {
    pub window: u64,
    pub mask: Vec<u64>,
    pub n_specs: usize,
}

impl FreqBitmap {
    pub fn new(specs: &[FreqSpec]) -> Self {
        assert!(specs.len() <= 64);
        let mut window = 1u64;
        for s in specs {
            window = lcm(window, s.period.max(1) as u64);
        }
        let mut mask = vec![0u64; window as usize];
        for (i, s) in specs.iter().enumerate() {
            let p = s.period.max(1) as u64;
            let mut t = s.offset as u64 % p;
            while t < window {
                mask[t as usize] |= 1u64 << i;
                t += p;
            }
        }
        FreqBitmap {
            window,
            mask,
            n_specs: specs.len(),
        }
    }

    #[inline]
    pub fn due_mask(&self, tick: u64) -> u64 {
        self.mask[(tick % self.window) as usize]
    }
}

/// 校验：时间轮弹出序列与 BTreeSet 参考全序逐项一致（含溢出表迁回）。
pub fn verify_wheel_order(seed: WorldSeed) -> (bool, u64, u64, u64) {
    let n = 10_000usize;
    let mut wheel = TimeWheel::new();
    let mut reference: BTreeSet<Op> = BTreeSet::new();
    let mut expected: Vec<Op> = Vec::with_capacity(n);
    let mut ops: Vec<Op> = Vec::with_capacity(n);
    for i in 0..n {
        let h = splitmix64(seed.0 ^ (i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        // 一半落在窗口内，一半落在溢出区（覆盖迁回路径）
        let due = 1 + if i % 2 == 0 {
            h % 4096
        } else {
            4096 + h % 8192
        };
        let op = Op {
            due,
            category: (h >> 8) as u8 & 3,
            serial: i as u64,
            payload: i as u32,
        };
        ops.push(op);
        wheel.schedule(op.due, op.category, op.payload);
        // 注意 schedule 内部重排 serial；用 wheel.serial-1 对齐
        let real = Op {
            serial: wheel.serial - 1,
            ..op
        };
        reference.insert(real);
        expected.push(real);
    }
    let _ = ops;
    expected.sort();
    let mut popped: Vec<Op> = Vec::with_capacity(n);
    let mut out = Vec::new();
    for _ in 0..(4096 + 8192 + 8) {
        out.clear();
        wheel.advance(&mut out);
        popped.extend_from_slice(&out);
    }
    let ok = popped == expected && wheel.popped as usize == n && wheel.pending == 0;
    (ok, wheel.popped, wheel.migrated, reference.len() as u64)
}

fn bench_wheel_churn(pending: usize, seed: WorldSeed) -> (Vec<f64>, u64) {
    let mut wheel = TimeWheel::new();
    for i in 0..pending {
        let due = 1 + (i as u64 * WHEEL_BUCKETS as u64 / pending as u64);
        let h = splitmix64(seed.0 ^ i as u64);
        wheel.schedule(due.min(WHEEL_BUCKETS as u64), (h & 3) as u8, i as u32);
    }
    let mut out: Vec<Op> = Vec::new();
    let mut samples = Vec::with_capacity(WHEEL_BUCKETS);
    let mut popped_total = 0u64;
    for _ in 0..WHEEL_BUCKETS {
        let start = Instant::now();
        out.clear();
        wheel.advance(&mut out);
        let n = out.len();
        popped_total += n as u64;
        // 稳态：把弹出的每个事件重新排入（延迟 1..512 tick，保持在窗口内）
        for op in out.iter() {
            let due = wheel.now + 1 + (op.payload as u64 % 512);
            wheel.schedule(due, op.category, op.payload);
        }
        samples.push(start.elapsed().as_nanos() as f64);
        black_box(n);
    }
    (samples, popped_total)
}

pub fn run() {
    let seed = WorldSeed(0x5EED_A1BE_0000_0004);
    println!("## wheel：4096 桶时间轮 + 分频注册表调度（C-02/WHEEL-01；25 系统；对照 EV-P15）");

    // --- 顺序/溢出正确性 ---
    let (ok, popped, migrated, nref) = verify_wheel_order(seed);
    println!(
        "[wheel] 顺序校验（10,000 事件，半在窗口内/半在溢出区，BTreeSet 全序参考）: 一致={} popped={} migrated={} reference={}",
        ok, popped, migrated, nref
    );

    // --- 空轮推进 ---
    let mut wheel = TimeWheel::new();
    let mut out = Vec::new();
    let t0 = Instant::now();
    for _ in 0..1_000_000u32 {
        wheel.advance(&mut out);
        black_box(out.len());
    }
    let empty_ns = t0.elapsed().as_nanos() as f64 / 1_000_000.0;
    println!(
        "[wheel] 空轮 advance（1,000,000 tick）: {:.1} ns/tick ({})",
        empty_ns,
        fmt_ns(empty_ns)
    );

    // --- 入轮吞吐 ---
    let mut wheel = TimeWheel::new();
    let n_sched = 100_000usize;
    let t0 = Instant::now();
    for i in 0..n_sched {
        let due = wheel.now + 1 + ((i as u64 * 4095) / n_sched as u64);
        wheel.schedule(due, (i & 3) as u8, i as u32);
    }
    let sched_ns = t0.elapsed().as_nanos() as f64 / n_sched as f64;
    println!(
        "[wheel] schedule 入轮（100,000 次，窗口内均匀分布）: {:.1} ns/op | pending={}",
        sched_ns, wheel.pending
    );

    // --- 单次推进（只弹出，不重排）：1,000 / 10,000 已排事件 ---
    for &e in &[1000usize, 10_000usize] {
        let mut wheel = TimeWheel::new();
        for i in 0..e {
            let due = 1 + (i as u64 * WHEEL_BUCKETS as u64 / e as u64);
            wheel.schedule(due.min(WHEEL_BUCKETS as u64), (i & 3) as u8, i as u32);
        }
        let mut out = Vec::new();
        // 第一遍：单次计时包住 4096 tick（不含逐 tick 计时器开销）
        let t0 = Instant::now();
        for _ in 0..WHEEL_BUCKETS {
            out.clear();
            wheel.advance(&mut out);
            black_box(out.len());
        }
        let total_ns = t0.elapsed().as_nanos();
        // 第二遍：逐 tick 分布（同一场景重建）
        let mut wheel2 = TimeWheel::new();
        for i in 0..e {
            let due = 1 + (i as u64 * WHEEL_BUCKETS as u64 / e as u64);
            wheel2.schedule(due.min(WHEEL_BUCKETS as u64), (i & 3) as u8, i as u32);
        }
        let mut samples = Vec::with_capacity(WHEEL_BUCKETS);
        for _ in 0..WHEEL_BUCKETS {
            let start = Instant::now();
            out.clear();
            wheel2.advance(&mut out);
            let dt = start.elapsed().as_nanos();
            samples.push(dt as f64);
            black_box(out.len());
        }
        let st = stats_full(&samples);
        println!(
            "[wheel] 已排 {e} 事件·逐 tick 推进 4096 tick（仅弹出；含 4096 次空轮 advance 固定开销）: 合计 {:.2} ms（单次计时）| 每事件均摊 {:.1} ns/op | 逐 tick 样本 median={:.2} µs p95={:.2} µs max={:.2} µs | popped={}",
            total_ns as f64 / 1e6,
            total_ns as f64 / e as f64,
            st.median / 1e3,
            st.p95 / 1e3,
            st.max / 1e3,
            wheel.popped
        );
    }

    // --- 稳态：弹出即重排（保持 pending 不变）---
    for &pending in &[1000usize, 10_000usize] {
        let (samples, popped_total) = bench_wheel_churn(pending, seed);
        let st = stats_full(&samples);
        let total_popped = popped_total as f64;
        println!(
            "[wheel] 稳态 churn pending={pending}（4096 tick，弹出即重排）: tick median={:.2} µs p95={:.2} µs p99={:.2} µs max={:.2} µs | popped/tick={:.1} | 每事件 {:.1} ns（含重排）",
            st.median / 1e3,
            st.p95 / 1e3,
            st.p99 / 1e3,
            st.max / 1e3,
            total_popped / WHEEL_BUCKETS as f64,
            st.mean / (total_popped / WHEEL_BUCKETS as f64).max(1.0)
        );
    }

    // --- 分频表：25 个系统 ---
    let bmp = FreqBitmap::new(&SYS_SPECS);
    let mut a = Vec::new();
    let mut b = Vec::new();
    let mut mismatch = 0u64;
    let mut due_total = 0u64;
    let window_check = 24_000u64;
    for t in 0..window_check {
        due_loop(&SYS_SPECS, t, &mut a);
        let m = bmp.due_mask(t);
        b.clear();
        let mut mm = m;
        while mm != 0 {
            let bit = mm.trailing_zeros() as usize;
            mm &= mm - 1;
            b.push(SYS_SPECS[bit].sys);
        }
        due_total += a.len() as u64;
        if a != b {
            mismatch += 1;
        }
    }
    let avg_due = due_total as f64 / window_check as f64;
    println!(
        "[wheel] 分频注册表: {} 系统 | 周期集合含 1/2/3/4/8/10/16/40/100/400/4000 | LCM 窗口={} tick ({:.2} KB) | 到期系统均值={:.2}/tick | 循环 vs 位图一致={}（不一致 {mismatch}）",
        SYS_SPECS.len(),
        bmp.window,
        bmp.mask.len() as f64 * 8.0 / 1024.0,
        avg_due,
        mismatch == 0
    );
    let ticks = 1_000_000u64;
    let mut due_cnt = 0u64;
    let t0 = Instant::now();
    for t in 0..ticks {
        due_loop(&SYS_SPECS, t, &mut a);
        due_cnt += a.len() as u64;
        black_box(a.len());
    }
    let loop_ns = t0.elapsed().as_nanos() as f64 / ticks as f64;
    let t0 = Instant::now();
    let mut bits_total = 0u64;
    for t in 0..ticks {
        let m = bmp.due_mask(t);
        bits_total += m.count_ones() as u64;
        black_box(m);
    }
    let bmp_ns = t0.elapsed().as_nanos() as f64 / ticks as f64;
    println!(
        "[wheel] 25 系统调度开销（1,000,000 tick）: 循环取模 {:.1} ns/tick vs LCM 位图 {:.1} ns/tick（{:.1}x）| 到期系统合计={} / {} | 占 STG-1 0.05ms 预算 {:.4}% / {:.4}% | 对照 EV-P15 0.103 ms/百万到期",
        loop_ns,
        bmp_ns,
        loop_ns / bmp_ns.max(0.001),
        due_cnt,
        bits_total,
        loop_ns / 50_000.0 * 100.0,
        bmp_ns / 50_000.0 * 100.0
    );
}
