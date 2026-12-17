//! 实体调度微基准：100 万条轻量实体，按“分频 + 哈希错峰”遍历。
//! 对照三种遍历方式（每 tick 的耗时，取中位数）：
//!   A. 全量扫描：所有实体每 tick 都执行工作（最坏基线）
//!   B. 全量扫描 + 错峰过滤：扫描 100 万条，仅当 `tick % period == phase` 时执行工作
//!   C. 预分桶错峰：按 (period, phase) 预建 71 个桶，每 tick 只遍历到期桶（分频哈希错峰的推荐实现）
//! period ∈ {1,2,4,8,16,40}（对应蓝图《13》§5 的移动/感知/生态/家庭/聚落/政权分频），
//! phase = splitmix64(id ^ SALT) % period（哈希错峰）。

use std::hint::black_box;
use std::time::Instant;

use crate::rng::{splitmix64, Pcg32};
use crate::util::{fmt_ms, stats};

pub const N: usize = 1_000_000;
const SALT: u64 = 0x5C4E_D01E_1234_5678;
const PERIODS: [u8; 6] = [1, 2, 4, 8, 16, 40];

pub struct Crowd {
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub energy: Vec<i32>,
    pub state: Vec<u32>,
    pub period: Vec<u8>,
    pub phase: Vec<u8>,
}

impl Crowd {
    pub fn new(n: usize, seed: u64) -> Self {
        let mut rng = Pcg32::new(seed, 0x5C4E);
        let mut c = Crowd {
            x: Vec::with_capacity(n),
            y: Vec::with_capacity(n),
            energy: Vec::with_capacity(n),
            state: Vec::with_capacity(n),
            period: Vec::with_capacity(n),
            phase: Vec::with_capacity(n),
        };
        for i in 0..n {
            let r = rng.below(100);
            let p = match r {
                0..5 => 1u8,
                5..15 => 2,
                15..30 => 4,
                30..50 => 8,
                50..70 => 16,
                _ => 40,
            };
            let id = i as u64 + 1;
            let ph = (splitmix64(id ^ SALT) % p as u64) as u8;
            c.x.push(rng.f32() * 1024.0);
            c.y.push(rng.f32() * 1024.0);
            c.energy.push(rng.below(1000) as i32);
            c.state.push(rng.next_u32());
            c.period.push(p);
            c.phase.push(ph);
        }
        c
    }

    #[inline(always)]
    fn work(&mut self, i: usize, tick: u32) {
        let s = unsafe { *self.state.get_unchecked(i) };
        let e = unsafe { self.energy.get_unchecked(i) }
            .wrapping_add(((s & 7) as i32) - 3)
            & 0x0FFF;
        let ns = s.rotate_left(1) ^ (tick & 0xFF);
        unsafe {
            *self.energy.get_unchecked_mut(i) = e;
            *self.state.get_unchecked_mut(i) = ns;
            *self.x.get_unchecked_mut(i) += ((ns & 3) as f32 - 1.0) * 0.01;
            *self.y.get_unchecked_mut(i) += (ns & 12) as f32 * 0.0025 - 0.01;
        }
    }

    pub fn checksum(&self) -> u64 {
        let mut h = 0u64;
        for i in (0..self.x.len()).step_by(997) {
            h = h.wrapping_mul(31).wrapping_add(self.state[i] as u64);
        }
        h
    }
}

/// 预分桶结构：6 个 period 的偏移 + 71 个紧凑桶（存槽位索引，按 ID 升序构建以利局部性）。
pub struct Schedule {
    pub offsets: [usize; 6],
    pub buckets: Vec<Vec<u32>>,
}

impl Schedule {
    pub fn build(c: &Crowd) -> Self {
        let mut offsets = [0usize; 6];
        let mut total = 0usize;
        for (k, &p) in PERIODS.iter().enumerate() {
            offsets[k] = total;
            total += p as usize;
        }
        let mut buckets: Vec<Vec<u32>> = (0..total).map(|_| Vec::new()).collect();
        for i in 0..c.period.len() {
            let k = PERIODS.iter().position(|&p| p == c.period[i]).unwrap();
            buckets[offsets[k] + c.phase[i] as usize].push(i as u32);
        }
        Schedule { offsets, buckets }
    }

    pub fn bucket_count(&self) -> usize {
        self.buckets.len()
    }

    /// 每 tick 访问的到期实体数（一个 80-tick 周期内的平均值）。
    pub fn avg_due_per_tick(&self, _c: &Crowd) -> f64 {
        let mut per80 = 0usize;
        for (k, &p) in PERIODS.iter().enumerate() {
            for ph in 0..p as usize {
                per80 += self.buckets[self.offsets[k] + ph].len() * (80 / p as usize);
            }
        }
        per80 as f64 / 80.0
    }
}

/// 一个 80 tick 周期内，实体 i 到期的 tick：`tick % period == phase`。
#[inline(always)]
fn due(period: u8, phase: u8, tick: u32) -> bool {
    tick % period as u32 == phase as u32
}

pub fn run() {
    let mut crowd_a = Crowd::new(N, 0x3271);
    let mut crowd_b = Crowd::new(N, 0x3271);
    let mut crowd_c = Crowd::new(N, 0x3271);
    let sched = Schedule::build(&crowd_c);
    let bytes = N * (4 + 4 + 4 + 4 + 1 + 1);
    println!(
        "[sched] 实体 {} 条 (SoA: x,y,energy,state,period,phase = {} B/实体, {:.1} MiB), 分桶 {} 个, 平均每 tick 到期 {:.0} 条 ({:.1}%)",
        N,
        bytes / N,
        bytes as f64 / (1024.0 * 1024.0),
        sched.bucket_count(),
        sched.avg_due_per_tick(&crowd_c),
        100.0 * sched.avg_due_per_tick(&crowd_c) / N as f64
    );

    const WARMUP: u32 = 80;
    const TICKS: u32 = 160; // 2 个 80-tick 周期（lcm(1,2,4,8,16,40)=80）

    // --- A: 全量扫描（全部执行工作） ---
    for t in 0..WARMUP {
        for i in 0..N {
            crowd_a.work(i, t);
        }
    }
    let mut a_ns = Vec::with_capacity(TICKS as usize);
    for t in WARMUP..WARMUP + TICKS {
        let t0 = Instant::now();
        for i in 0..N {
            crowd_a.work(i, t);
        }
        a_ns.push(t0.elapsed().as_secs_f64() * 1e9);
    }
    let (med_a, p95_a, _, mean_a) = stats(&a_ns);

    // --- B: 全量扫描 + 错峰过滤 ---
    for t in 0..WARMUP {
        for i in 0..N {
            if due(crowd_b.period[i], crowd_b.phase[i], t) {
                crowd_b.work(i, t);
            }
        }
    }
    let mut b_ns = Vec::with_capacity(TICKS as usize);
    let mut b_visits = 0u64;
    for t in WARMUP..WARMUP + TICKS {
        let t0 = Instant::now();
        let mut visits = 0u32;
        for i in 0..N {
            if due(crowd_b.period[i], crowd_b.phase[i], t) {
                crowd_b.work(i, t);
                visits += 1;
            }
        }
        b_visits += visits as u64;
        b_ns.push(t0.elapsed().as_secs_f64() * 1e9);
    }
    let (med_b, p95_b, _, mean_b) = stats(&b_ns);

    // --- C: 预分桶错峰（只遍历到期桶） ---
    for t in 0..WARMUP {
        for (k, &p) in PERIODS.iter().enumerate() {
            let list = &sched.buckets[sched.offsets[k] + (t % p as u32) as usize];
            for &i in list {
                crowd_c.work(i as usize, t);
            }
        }
    }
    let mut c_ns = Vec::with_capacity(TICKS as usize);
    let mut c_visits = 0u64;
    for t in WARMUP..WARMUP + TICKS {
        let t0 = Instant::now();
        let mut visits = 0u32;
        for (k, &p) in PERIODS.iter().enumerate() {
            let list = &sched.buckets[sched.offsets[k] + (t % p as u32) as usize];
            for &i in list {
                crowd_c.work(i as usize, t);
                visits += 1;
            }
        }
        c_visits += visits as u64;
        c_ns.push(t0.elapsed().as_secs_f64() * 1e9);
    }
    let (med_c, p95_c, _, mean_c) = stats(&c_ns);

    // 校验：B 与 C 两种遍历访问到的实体集合/次数一致，且最终状态逐字节一致
    assert_eq!(b_visits, c_visits, "B 与 C 到期访问次数不一致");
    assert!(crowd_b.x == crowd_c.x && crowd_b.y == crowd_c.y, "错峰遍历 B/C 最终位置不一致");
    assert!(crowd_b.state == crowd_c.state && crowd_b.energy == crowd_c.energy, "错峰遍历 B/C 最终状态不一致");

    println!(
        "[sched] A 全量扫描(全部工作) x{} tick: median={} p95={} mean={} | {:.3} ms/tick, {:.1} ns/实体",
        TICKS,
        fmt_ms(med_a),
        fmt_ms(p95_a),
        fmt_ms(mean_a),
        med_a / 1e6,
        med_a / N as f64
    );
    println!(
        "[sched] B 全量扫描+错峰过滤: median={} p95={} mean={} | 每 tick 访问 {:.0} 条, 相对 A {:.2}x",
        fmt_ms(med_b),
        fmt_ms(p95_b),
        fmt_ms(mean_b),
        b_visits as f64 / TICKS as f64,
        med_a / med_b
    );
    println!(
        "[sched] C 预分桶错峰(只遍历到期桶): median={} p95={} mean={} | 每 tick 访问 {:.0} 条, 相对 A {:.2}x, 相对 B {:.2}x | 每到期实体 {:.1} ns",
        fmt_ms(med_c),
        fmt_ms(p95_c),
        fmt_ms(mean_c),
        c_visits as f64 / TICKS as f64,
        med_a / med_c,
        med_b / med_c,
        med_c / (c_visits as f64 / TICKS as f64)
    );
    println!(
        "[sched] 校验: B/C 访问次数一致 ({c_visits} 次/{} tick) 且最终状态逐字节一致; checksum={:016x}",
        TICKS,
        crowd_c.checksum()
    );
    black_box(crowd_a.checksum());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bucket_schedule_matches_scan() {
        let mut a = Crowd::new(2000, 1);
        let mut b = Crowd::new(2000, 1);
        let s = Schedule::build(&a);
        let mut va = 0u64;
        let mut vb = 0u64;
        for t in 0..80u32 {
            for i in 0..a.period.len() {
                if due(a.period[i], a.phase[i], t) {
                    a.work(i, t);
                    va += 1;
                }
            }
            for (k, &p) in PERIODS.iter().enumerate() {
                for &i in &s.buckets[s.offsets[k] + (t % p as u32) as usize] {
                    b.work(i as usize, t);
                    vb += 1;
                }
            }
        }
        assert_eq!(va, vb);
        assert!(a.x == b.x && a.state == b.state);
    }
}
