//! JobClaim / Reservation 微基准（05 §5.5、06 §4.2、07 工单；CONTRACTS-R0 SYS-0034 JOB_CLAIM 周期 4 / IdMod）。
//!
//! 稀疏工作位（512 个：资源节点 kind=0 采完后耗尽 20–39 tick 重生；工位 kind=1 立即复用）。
//! 个体（think_rate=4 → IdMod 错峰 `id % 4 == tick % 4`）在规划阶段查找最近可用工作位：
//!   - 空间网格：16×16 桶（桶 64×64 格，1024² 世界），按 Chebyshev 环扩展 + Manhattan 精确比较，
//!     平局取槽 id 小者；超出 MAX_RING 且有可用槽时退回全量直接扫描（计数 fallbacks）。
//! 裁决阶段（阶段 5）：请求按 `(score desc, stable_id asc)` 全序排序后依次分配（先匹配后移除）；
//! 分数 = priority_class·1_000_000 + natural·1000 + min(wait,600)·10 − dist·8（R-SA §3.4 公式）。
//! 释放：工作到期 → 释放；资源节点进入 Depleted 并计时重生。

use std::hint::black_box;
use std::time::Instant;

use crate::rng::{splitmix64, Hasher, WorldSeed};
use crate::util::stats_full;

pub const WORLD_W: u32 = 1024;
pub const WORLD_MASK: u32 = 1023;
pub const CELL_SHIFT: u32 = 6;
pub const GRID_W: usize = 16;
pub const GRID_CELLS: usize = GRID_W * GRID_W;
pub const MAX_RING: i32 = 12;

pub const SLOT_AVAILABLE: u8 = 0;
pub const SLOT_CLAIMED: u8 = 1;
pub const SLOT_DEPLETED: u8 = 2;
pub const NO_SLOT: u32 = u32::MAX;

#[derive(Copy, Clone, Debug)]
pub struct Slot {
    pub pos: u32,
    pub kind: u8,
    pub state: u8,
    pub holder: u32,
    pub release_tick: u32,
    pub respawn_tick: u32,
    pub version: u32,
}

#[derive(Copy, Clone, Debug)]
pub struct ClaimReq {
    pub agent: u32,
    pub slot: u16,
    pub dist: u16,
    pub score: i32,
}

#[inline]
pub fn claim_score(priority_class: u8, natural: i16, wait_ticks: u32, dist: u16) -> i32 {
    priority_class as i32 * 1_000_000
        + natural as i32 * 1000
        + wait_ticks.min(600) as i32 * 10
        - dist as i32 * 8
}

pub struct JobBoard {
    pub n_slots: usize,
    pub slots: Vec<Slot>,
    pub buckets: Vec<Vec<u16>>,
    pub free_count: u32,
    pub claims: u64,
    pub releases: u64,
    pub contended: u64,
    pub failed: u64,
    pub requests: u64,
    pub fallbacks: u64,
    pub skipped_no_free: u64,
    pub agent_slot: Vec<u32>,
    pub waiting_since: Vec<u32>,
}

impl JobBoard {
    pub fn new(n_slots: usize, seed: WorldSeed) -> Self {
        let mut slots = Vec::with_capacity(n_slots);
        let mut buckets: Vec<Vec<u16>> = vec![Vec::new(); GRID_CELLS];
        for i in 0..n_slots {
            let h = splitmix64(seed.0 ^ (i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let x = (h & WORLD_MASK as u64) as u32;
            let y = ((h >> 16) & WORLD_MASK as u64) as u32;
            let pos = (y << 10) | x;
            let kind = (i % 2) as u8;
            slots.push(Slot {
                pos,
                kind,
                state: SLOT_AVAILABLE,
                holder: NO_SLOT,
                release_tick: 0,
                respawn_tick: 0,
                version: 0,
            });
            let b = ((y >> CELL_SHIFT) as usize) * GRID_W + (x >> CELL_SHIFT) as usize;
            buckets[b].push(i as u16);
        }
        JobBoard {
            n_slots,
            slots,
            buckets,
            free_count: n_slots as u32,
            claims: 0,
            releases: 0,
            contended: 0,
            failed: 0,
            requests: 0,
            fallbacks: 0,
            skipped_no_free: 0,
            agent_slot: vec![NO_SLOT; 4096],
            waiting_since: vec![0; 4096],
        }
    }

    pub fn reset_runtime_counters(&mut self) {
        self.claims = 0;
        self.releases = 0;
        self.contended = 0;
        self.failed = 0;
        self.requests = 0;
        self.fallbacks = 0;
        self.skipped_no_free = 0;
        for v in self.agent_slot.iter_mut() {
            *v = NO_SLOT;
        }
        for v in self.waiting_since.iter_mut() {
            *v = 0;
        }
    }

    #[inline]
    fn scan_bucket(
        &self,
        bx: i32,
        by: i32,
        x: u32,
        y: u32,
        best_si: &mut u16,
        best_d: &mut u32,
        found: &mut bool,
    ) {
        let bucket = &self.buckets[(by as usize) * GRID_W + bx as usize];
        for &si in bucket {
            let s = &self.slots[si as usize];
            if s.state == SLOT_AVAILABLE {
                let sx = s.pos & WORLD_MASK;
                let sy = s.pos >> 10;
                let d = sx.abs_diff(x) + sy.abs_diff(y);
                if !*found || d < *best_d || (d == *best_d && si < *best_si) {
                    *best_si = si;
                    *best_d = d;
                    *found = true;
                }
            }
        }
    }

    /// 空间网格最近可用工作位：返回 `(slot, manhattan_dist, used_fallback)`。
    #[inline]
    pub fn find_slot(&self, pos: u32) -> Option<(u16, u16, bool)> {
        if self.free_count == 0 {
            return None;
        }
        let x = pos & WORLD_MASK;
        let y = pos >> 10;
        let cx = (x >> CELL_SHIFT) as i32;
        let cy = (y >> CELL_SHIFT) as i32;
        let mut best_si = 0u16;
        let mut best_d = u32::MAX;
        let mut found = false;
        for r in 0..=MAX_RING {
            let y0 = (cy - r).max(0);
            let y1 = (cy + r).min(GRID_W as i32 - 1);
            let x0 = (cx - r).max(0);
            let x1 = (cx + r).min(GRID_W as i32 - 1);
            for by in y0..=y1 {
                if (by - cy).abs() == r {
                    for bx in x0..=x1 {
                        self.scan_bucket(bx, by, x, y, &mut best_si, &mut best_d, &mut found);
                    }
                } else {
                    self.scan_bucket(x0, by, x, y, &mut best_si, &mut best_d, &mut found);
                    if x1 != x0 {
                        self.scan_bucket(x1, by, x, y, &mut best_si, &mut best_d, &mut found);
                    }
                }
            }
            // 桶环 ≥ r+1 的槽与个体所在格至少相差 (r+1)·64−63 = r·64+1 格（Manhattan 下界）
            if found && best_d <= (r as u32) * (1 << CELL_SHIFT) {
                return Some((best_si, best_d as u16, false));
            }
        }
        if found {
            return Some((best_si, best_d as u16, false));
        }
        // 有界环搜索未找到但仍有可用槽：退回全量直接扫描（正确性兜底）
        let mut bsi = 0u16;
        let mut bd = u32::MAX;
        let mut f2 = false;
        for si in 0..self.n_slots {
            let s = &self.slots[si];
            if s.state == SLOT_AVAILABLE {
                let sx = s.pos & WORLD_MASK;
                let sy = s.pos >> 10;
                let d = sx.abs_diff(x) + sy.abs_diff(y);
                if !f2 || d < bd || (d == bd && (si as u16) < bsi) {
                    bsi = si as u16;
                    bd = d;
                    f2 = true;
                }
            }
        }
        if f2 { Some((bsi, bd as u16, true)) } else { None }
    }

    /// 直接扫描全表（对照用；与 `find_slot` 结果应完全一致）。
    pub fn find_slot_direct(&self, pos: u32) -> Option<(u16, u16)> {
        let x = pos & WORLD_MASK;
        let y = pos >> 10;
        let mut best: Option<(u16, u32)> = None;
        for si in 0..self.n_slots {
            let s = &self.slots[si];
            if s.state == SLOT_AVAILABLE {
                let sx = s.pos & WORLD_MASK;
                let sy = s.pos >> 10;
                let d = sx.abs_diff(x) + sy.abs_diff(y);
                if best.map_or(true, |(bsi, bd)| d < bd || (d == bd && (si as u16) < bsi)) {
                    best = Some((si as u16, d));
                }
            }
        }
        best.map(|(si, d)| (si, d as u16))
    }

    /// 规划阶段：为一个个体构造请求（若可找到工作位）。
    #[inline]
    pub fn make_request(
        &self,
        agent: u32,
        pos: u32,
        priority_class: u8,
        natural: i16,
        now: u32,
    ) -> Option<ClaimReq> {
        if self.free_count == 0 {
            return None;
        }
        let (slot, dist, _fb) = self.find_slot(pos)?;
        let wait = now.saturating_sub(self.waiting_since[agent as usize]);
        let score = claim_score(priority_class, natural, wait, dist);
        Some(ClaimReq {
            agent,
            slot,
            dist,
            score,
        })
    }

    /// 裁决阶段：按 (score desc, stable_id asc) 全序分配；冲突记 contended。
    pub fn adjudicate(&mut self, reqs: &mut [ClaimReq], now: u32) -> u32 {
        reqs.sort_unstable_by(|a, b| b.score.cmp(&a.score).then_with(|| a.agent.cmp(&b.agent)));
        let mut assigned = 0u32;
        for r in reqs.iter() {
            let s = &mut self.slots[r.slot as usize];
            if s.state == SLOT_AVAILABLE {
                let work = 12 + (r.agent.wrapping_add(r.slot as u32) % 28);
                s.state = SLOT_CLAIMED;
                s.holder = r.agent;
                s.release_tick = now + work;
                s.version = s.version.wrapping_add(1);
                self.free_count -= 1;
                self.claims += 1;
                assigned += 1;
                self.agent_slot[r.agent as usize] = r.slot as u32;
                self.waiting_since[r.agent as usize] = now;
            } else {
                self.contended += 1;
                self.failed += 1;
            }
        }
        assigned
    }

    #[inline]
    fn release_claim(&mut self, si: usize, now: u32) {
        let s = &mut self.slots[si];
        let holder = s.holder;
        s.holder = NO_SLOT;
        self.releases += 1;
        if (holder as usize) < self.agent_slot.len() && self.agent_slot[holder as usize] == si as u32 {
            self.agent_slot[holder as usize] = NO_SLOT;
        }
        if s.kind == 0 {
            s.state = SLOT_DEPLETED;
            s.respawn_tick = now + 20 + (si as u32 % 20);
        } else {
            s.state = SLOT_AVAILABLE;
            self.free_count += 1;
        }
    }

    /// 阶段 6：到期释放 + 耗尽节点重生（每 tick 扫描 512 槽，开销可测）。
    pub fn release_due(&mut self, now: u32) -> u32 {
        let mut released = 0u32;
        for si in 0..self.n_slots {
            let st = self.slots[si].state;
            if st == SLOT_CLAIMED && self.slots[si].release_tick <= now {
                self.release_claim(si, now);
                released += 1;
            } else if st == SLOT_DEPLETED && self.slots[si].respawn_tick <= now {
                self.slots[si].state = SLOT_AVAILABLE;
                self.free_count += 1;
            }
        }
        released
    }

    /// 由时间轮事件驱动的强制释放（World 集成用）。返回是否确实释放。
    pub fn force_release(&mut self, si: usize, now: u32) -> bool {
        if si >= self.n_slots {
            return false;
        }
        if self.slots[si].state == SLOT_CLAIMED {
            self.release_claim(si, now);
            true
        } else {
            false
        }
    }

    /// 校验不变量（测试/场景结束后调用）。
    pub fn check_invariants(&self) -> Result<(), String> {
        let mut free = 0u32;
        let mut active = 0u64;
        for (si, s) in self.slots.iter().enumerate() {
            if s.state == SLOT_AVAILABLE {
                free += 1;
                if s.holder != NO_SLOT {
                    return Err(format!("available slot {si} has holder {}", s.holder));
                }
            } else if s.state == SLOT_CLAIMED {
                active += 1;
                if s.holder == NO_SLOT {
                    return Err(format!("claimed slot {si} has no holder"));
                }
                let h = s.holder as usize;
                if h >= self.agent_slot.len() || self.agent_slot[h] != si as u32 {
                    return Err(format!("agent_slot mismatch for holder {h} slot {si}"));
                }
            } else if s.holder != NO_SLOT {
                return Err(format!("depleted slot {si} still has holder {}", s.holder));
            }
        }
        if free != self.free_count {
            return Err(format!("free_count {} != actual {free}", self.free_count));
        }
        let held = self.agent_slot.iter().filter(|&&v| v != NO_SLOT).count() as u64;
        if held != active {
            return Err(format!("agent_slot held {held} != active claims {active}"));
        }
        if self.claims != self.releases + active {
            return Err(format!(
                "claims {} != releases {} + active {active}",
                self.claims, self.releases
            ));
        }
        Ok(())
    }

    pub fn state_hash(&self) -> u64 {
        let mut h = Hasher::new();
        h.write_u64(self.free_count as u64);
        for s in &self.slots {
            h.write_u8(s.state);
            h.write_u32(s.holder);
            h.write_u32(s.release_tick);
            h.write_u32(s.respawn_tick);
            h.write_u32(s.version);
        }
        h.finish()
    }
}

struct ScenarioOut {
    tick_samples: Vec<f64>,
    reqs_total: u64,
    claims: u64,
    releases: u64,
    contended: u64,
    failed: u64,
    active: u64,
    fallbacks: u64,
    skipped: u64,
    due_total: u64,
}

fn run_scenario(
    n: usize,
    think_rate: u32,
    n_slots: usize,
    ticks: u32,
    warm: u32,
    seed: WorldSeed,
) -> Result<ScenarioOut, String> {
    let mut board = JobBoard::new(n_slots, seed);
    let mut reqs: Vec<ClaimReq> = Vec::with_capacity(n);
    // 个体位置/优先级/自然权重（确定性）
    let mut pos = Vec::with_capacity(n);
    let mut prio = Vec::with_capacity(n);
    let mut natural = Vec::with_capacity(n);
    for i in 0..n {
        let h = splitmix64(seed.0 ^ (i as u64 + 7).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let x = (h & WORLD_MASK as u64) as u32;
        let y = ((h >> 16) & WORLD_MASK as u64) as u32;
        pos.push((y << 10) | x);
        prio.push((i % 3) as u8);
        natural.push(((i * 5) % 7) as i16);
    }
    let mut samples = Vec::with_capacity(ticks as usize);
    let mut due_total = 0u64;
    let mut fallbacks = 0u64;
    let mut skipped = 0u64;

    for t in 0..(warm + ticks) {
        let now = t;
        let start = Instant::now();
        reqs.clear();
        // 阶段 4 规划：due 个体查找最近可用工作位
        let phase = now % think_rate;
        for i in 0..n {
            if think_rate > 1 && (i as u32) % think_rate != phase {
                continue;
            }
            if t >= warm {
                due_total += 1;
            }
            if board.agent_slot[i] != NO_SLOT {
                continue;
            }
            if board.free_count == 0 {
                if t >= warm {
                    skipped += 1;
                }
                continue;
            }
            // 记录是否触发 fallback（make_request 内部已调用 find_slot；这里直接展开以便计数）
            if let Some((slot, dist, fb)) = board.find_slot(pos[i]) {
                if fb {
                    fallbacks += 1;
                }
                let wait = now.saturating_sub(board.waiting_since[i]);
                let score = claim_score(prio[i], natural[i], wait, dist);
                reqs.push(ClaimReq {
                    agent: i as u32,
                    slot,
                    dist,
                    score,
                });
            }
        }
        let nreq = reqs.len();
        board.requests += nreq as u64;
        // 阶段 5 裁决
        board.adjudicate(&mut reqs, now);
        // 阶段 6 释放/重生
        board.release_due(now);
        let dt = start.elapsed().as_nanos() as f64;
        if t >= warm {
            samples.push(dt);
        }
    }
    board.check_invariants()?;
    let active = board.agent_slot.iter().filter(|&&v| v != NO_SLOT).count() as u64;
    Ok(ScenarioOut {
        tick_samples: samples,
        reqs_total: board.requests,
        claims: board.claims,
        releases: board.releases,
        contended: board.contended,
        failed: board.failed,
        active,
        fallbacks,
        skipped,
        due_total,
    })
}

pub fn run() {
    let seed = WorldSeed(0x5EED_A1BE_0000_0003);
    println!("## jobs：JobClaim / Reservation（512 稀疏工作位；空间网格 16×16 桶；裁决 (score desc, id asc)）");

    // --- 搜索微基准：空间网格 vs 直接扫描（全部可用）---
    let board = JobBoard::new(512, seed);
    let nq = 20_000usize;
    let mut qpos = Vec::with_capacity(nq);
    for i in 0..nq {
        let h = splitmix64(seed.0 ^ (i as u64 + 99).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let x = (h & WORLD_MASK as u64) as u32;
        let y = ((h >> 16) & WORLD_MASK as u64) as u32;
        qpos.push((y << 10) | x);
    }
    let mut mismatches = 0u64;
    let t0 = Instant::now();
    for &p in &qpos {
        let r = board.find_slot(p);
        black_box(r);
    }
    let ring_ns = t0.elapsed().as_nanos() as f64 / nq as f64;
    let t0 = Instant::now();
    for &p in &qpos {
        let r = board.find_slot_direct(p);
        black_box(r);
    }
    let direct_ns = t0.elapsed().as_nanos() as f64 / nq as f64;
    for &p in &qpos {
        let a = board.find_slot(p).map(|(s, d, _)| (s, d));
        let b = board.find_slot_direct(p);
        if a != b {
            mismatches += 1;
        }
    }
    println!(
        "[jobs] 最近可用位搜索（512 槽全部可用，{nq} 次随机位置）: 空间网格 {:.1} ns/req vs 直接扫描 {:.1} ns/req（{:.1}x）| 结果一致={}（不一致 {mismatches}）",
        ring_ns,
        direct_ns,
        direct_ns / ring_ns,
        mismatches == 0
    );

    // --- 完整场景 ---
    let scenarios: [(usize, u32, usize, &str); 3] = [
        (2000, 4, 512, "默认档饱和(N=2000, think=4)"),
        (500, 4, 512, "小档(N=500, think=4)"),
        (2000, 1, 512, "压力(N=2000, think=1 全量)"),
    ];
    for (n, tr, slots, name) in scenarios {
        match run_scenario(n, tr, slots, 2000, 100, seed) {
            Ok(o) => {
                let st = stats_full(&o.tick_samples);
                let contention = if o.reqs_total > 0 {
                    o.contended as f64 / o.reqs_total as f64 * 100.0
                } else {
                    0.0
                };
                let ticks = 2000.0;
                println!(
                    "[jobs] {name} slots={slots} ticks=2000: 到期={:.0}/tick 提交请求={:.1}/tick 成功 claim={:.1}/tick 释放={:.1}/tick 争用={:.1}% 失败={:.1}% 无空闲跳过={:.1}/tick 活跃={} | fallback={} | 不变量=OK",
                    o.due_total as f64 / ticks,
                    o.reqs_total as f64 / ticks,
                    o.claims as f64 / ticks,
                    o.releases as f64 / ticks,
                    contention,
                    if o.reqs_total > 0 { o.failed as f64 / o.reqs_total as f64 * 100.0 } else { 0.0 },
                    o.skipped as f64 / ticks,
                    o.active,
                    o.fallbacks
                );
                println!(
                    "[jobs]   {name} tick: median={:.2} µs p95={:.2} µs p99={:.2} µs max={:.2} µs mean={:.2} µs | 单到期个体均摊 {:.1} ns",
                    st.median / 1e3,
                    st.p95 / 1e3,
                    st.p99 / 1e3,
                    st.max / 1e3,
                    st.mean / 1e3,
                    st.median / (o.due_total as f64 / ticks).max(1.0)
                );
            }
            Err(e) => println!("[jobs] {name} 不变量失败: {e}"),
        }
    }
}
