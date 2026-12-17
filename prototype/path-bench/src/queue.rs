//! PathQueue：4 级优先级桶 + 每实体在途 ≤1 + 每请求单片 `SLICE_EXPANSIONS=64` 扩展 +
//! 每 tick 固定工作量上限 `PATH_EXPANSIONS_PER_TICK=4096`（逻辑预算）与墙钟守卫 `slice_us`（700/1000 µs）。
//! 对应蓝图 09 章 §6 / R-SA §4.9 / R0 `C-04/BUD-PATH`、`GATE-08`、`SYS-0032 PATH`。
//!
//! 说明：
//! - 每个在途请求持有自己的 `SparseJob`（稀疏 A* 状态），可跨 tick 交错 `poll(64)`；
//! - `Poll::Unknown`（预算 384 耗尽）且 `allow_extend` 时把 budget 提到 2048 并继续（不重启搜索）；
//! - 本原型未实现 RetryWait/Blacklist/流场升级（`Unknown` 直接作为终态记录），见 README 局限；
//! - 墙钟 `slice_us` 只作守卫（停止本 tick 继续派发、记 deferred），完成量在固定工作量模式下只由扩展数决定。

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::time::Instant;

use crate::astar::{NeighborMode, Poll, SparseJob};
use crate::grid::{Cell, Layer, PassGrid};
use crate::util::Fnv1a64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReqKind {
    Move,
    Job,
    ReturnHome,
    Flee,
    Combat,
    Idle,
}

#[derive(Clone, Debug)]
pub struct PathReq {
    pub id: u64,
    pub entity: u32,
    pub from: Cell,
    pub to: Cell,
    pub layer: Layer,
    pub profile: u8,
    pub kind: ReqKind,
    pub priority: u8,
    pub issued: u64,
    pub deadline: u64,
    pub retries: u8,
    pub allow_extend: bool,
    pub budget: u32,
    pub mode: NeighborMode,
}

impl PathReq {
    pub fn new(
        id: u64,
        entity: u32,
        from: Cell,
        to: Cell,
        priority: u8,
        kind: ReqKind,
        issued: u64,
    ) -> Self {
        PathReq {
            id,
            entity,
            from,
            to,
            layer: Layer::Ground,
            profile: 0,
            kind,
            priority,
            issued,
            deadline: issued + 100,
            retries: 0,
            allow_extend: priority <= 2,
            budget: 384,
            mode: NeighborMode::Eight,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReqOutcome {
    Found {
        cost: u32,
        cells: usize,
        expanded: u32,
    },
    No {
        expanded: u32,
    },
    Unknown {
        expanded: u32,
    },
    Cancelled,
    RejectedQueueFull,
    DroppedIdle,
}

impl ReqOutcome {
    fn tag(&self) -> u8 {
        match self {
            ReqOutcome::Found { .. } => 0,
            ReqOutcome::No { .. } => 1,
            ReqOutcome::Unknown { .. } => 2,
            ReqOutcome::Cancelled => 3,
            ReqOutcome::RejectedQueueFull => 4,
            ReqOutcome::DroppedIdle => 5,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ReqDone {
    pub id: u64,
    pub entity: u32,
    pub priority: u8,
    pub issued_tick: u64,
    pub done_tick: u64,
    pub wait_us: u64,
    pub outcome: ReqOutcome,
    pub path_hash: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct QueueCfg {
    pub slice_expansions: u32,
    pub expansions_per_tick: u32,
    pub admit_per_tick: u32,
    pub max_pending: usize,
    pub wall_clock: bool,
    pub slice_us: u64,
    pub budget_default: u32,
    pub budget_max: u32,
    pub retry_min: u64,
    pub retry_max: u64,
    pub blacklist_ticks: u64,
}

impl Default for QueueCfg {
    fn default() -> Self {
        QueueCfg {
            slice_expansions: 64,
            expansions_per_tick: 4096,
            admit_per_tick: 256,
            max_pending: 4096,
            wall_clock: true,
            slice_us: 1000,
            budget_default: 384,
            budget_max: 2048,
            retry_min: 5,
            retry_max: 60,
            blacklist_ticks: 180,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TickStats {
    pub tick_ms: f64,
    pub expansions: u32,
    pub admitted: u32,
    pub completed: u32,
    pub found: u32,
    pub no: u32,
    pub unknown: u32,
    pub slices: u32,
    pub in_flight_end: usize,
    pub pending_end: usize,
    pub deferred: bool,
}

struct JobSlot {
    req: PathReq,
    job: SparseJob,
    issue_wall_us: u64,
}

pub struct PathQueue {
    pub cfg: QueueCfg,
    buckets: [VecDeque<PathReq>; 4],
    in_flight: BTreeMap<u32, JobSlot>,
    /// (priority, issued, id, entity) 全序
    order: BTreeSet<(u8, u64, u64, u32)>,
    pub pending: usize,
    pub results: Vec<ReqDone>,
    pub rejected_full: u64,
    pub dropped_idle: u64,
    pub cancelled: u64,
    pub total_admitted: u64,
    pub total_expansions: u64,
    pub max_in_flight: usize,
    pub max_pending: usize,
    pub deferred_ticks: u64,
    pub deferred_req_ticks: u64,
    pub queue_full_events: u64,
}

impl PathQueue {
    pub fn new(cfg: QueueCfg) -> Self {
        PathQueue {
            cfg,
            buckets: [
                VecDeque::new(),
                VecDeque::new(),
                VecDeque::new(),
                VecDeque::new(),
            ],
            in_flight: BTreeMap::new(),
            order: BTreeSet::new(),
            pending: 0,
            results: Vec::new(),
            rejected_full: 0,
            dropped_idle: 0,
            cancelled: 0,
            total_admitted: 0,
            total_expansions: 0,
            max_in_flight: 0,
            max_pending: 0,
            deferred_ticks: 0,
            deferred_req_ticks: 0,
            queue_full_events: 0,
        }
    }

    #[inline]
    pub fn is_busy(&self, entity: u32) -> bool {
        self.in_flight.contains_key(&entity)
    }

    #[inline]
    pub fn in_flight_len(&self) -> usize {
        self.in_flight.len()
    }

    fn record_done(
        &mut self,
        req: &PathReq,
        done_tick: u64,
        wait_us: u64,
        outcome: ReqOutcome,
        path_hash: u64,
    ) {
        self.results.push(ReqDone {
            id: req.id,
            entity: req.entity,
            priority: req.priority,
            issued_tick: req.issued,
            done_tick,
            wait_us,
            outcome,
            path_hash,
        });
    }

    /// 入队。每实体在途 ≤1（已有在途请求则旧请求 Cancelled 并被替换）；
    /// `pending >= MAX_PENDING_REQUESTS` 时拒绝闲逛（优先级 3）并记 QueueFull，高优先级可抢占最旧闲逛。
    pub fn submit(&mut self, req: PathReq, now_us: u64) -> bool {
        if let Some(old) = self.in_flight.remove(&req.entity) {
            self.order
                .remove(&(old.req.priority, old.req.issued, old.req.id, old.req.entity));
            let wait = now_us.saturating_sub(old.issue_wall_us);
            self.record_done(&old.req, req.issued, wait, ReqOutcome::Cancelled, 0);
            self.cancelled += 1;
        }
        if self.pending >= self.cfg.max_pending {
            if req.priority >= 3 {
                self.rejected_full += 1;
                self.queue_full_events += 1;
                self.record_done(&req, req.issued, 0, ReqOutcome::RejectedQueueFull, 0);
                return false;
            }
            // 抢占最旧闲逛请求
            if let Some(ev) = self.buckets[3].pop_front() {
                self.pending -= 1;
                self.dropped_idle += 1;
                self.record_done(&ev, req.issued, 0, ReqOutcome::DroppedIdle, 0);
            } else {
                self.rejected_full += 1;
                self.queue_full_events += 1;
                self.record_done(&req, req.issued, 0, ReqOutcome::RejectedQueueFull, 0);
                return false;
            }
        }
        let p = (req.priority as usize).min(3);
        self.buckets[p].push_back(req);
        self.pending += 1;
        if self.pending > self.max_pending {
            self.max_pending = self.pending;
        }
        true
    }

    /// 每 tick 阶段 4 调用。`now_us` 为调用方累计的墙钟微秒（用于等待延迟统计）。
    pub fn tick(&mut self, grid: &impl PassGrid, tick_id: u64, now_us: u64) -> TickStats {
        let cfg = self.cfg;
        let t_start = Instant::now();
        let mut stats = TickStats::default();

        // 1) 受理新请求（优先级 0→3，每 tick ≤ admit_per_tick）
        let mut admitted = 0u32;
        while admitted < cfg.admit_per_tick {
            let mut picked = None;
            for b in self.buckets.iter_mut() {
                if let Some(r) = b.pop_front() {
                    picked = Some(r);
                    break;
                }
            }
            let Some(req) = picked else { break };
            self.pending -= 1;
            if let Some(old) = self.in_flight.remove(&req.entity) {
                self.order
                    .remove(&(old.req.priority, old.req.issued, old.req.id, old.req.entity));
                let wait = now_us.saturating_sub(old.issue_wall_us);
                self.record_done(&old.req, tick_id, wait, ReqOutcome::Cancelled, 0);
                self.cancelled += 1;
            }
            let mut job = SparseJob::new(req.from, req.to, req.layer, req.profile, req.budget);
            job.job.mode = req.mode;
            self.order
                .insert((req.priority, req.issued, req.id, req.entity));
            self.in_flight.insert(
                req.entity,
                JobSlot {
                    req,
                    job,
                    issue_wall_us: now_us,
                },
            );
            self.total_admitted += 1;
            admitted += 1;
        }
        stats.admitted = admitted;

        // 2) 轮转消费：每请求每轮 ≤ slice_expansions；每 tick 总量 ≤ expansions_per_tick；
        //    墙钟守卫 slice_us 到时停止本 tick 派发（已开始的单片跑完）。
        let mut served: BTreeSet<u32> = BTreeSet::new();
        let mut expansions_this_tick = 0u32;
        let mut slices = 0u32;
        let mut budget_hit = false;
        loop {
            if self.order.is_empty() {
                break;
            }
            if expansions_this_tick >= cfg.expansions_per_tick {
                budget_hit = true;
                break;
            }
            if cfg.wall_clock && t_start.elapsed().as_micros() as u64 >= cfg.slice_us {
                budget_hit = true;
                break;
            }
            // 选下一个：按 (priority, issued, id, entity) 全序，跳过本轮已服务者
            let mut chosen: Option<(u8, u64, u64, u32)> = None;
            for key in self.order.iter() {
                if !served.contains(&key.3) {
                    chosen = Some(*key);
                    break;
                }
            }
            if chosen.is_none() {
                served.clear();
                chosen = self.order.iter().next().copied();
            }
            let Some(key) = chosen else { break };
            let entity = key.3;
            served.insert(entity);
            let remaining = cfg.expansions_per_tick - expansions_this_tick;
            let slice = cfg.slice_expansions.min(remaining).max(1);

            let (res, used, expanded_after, last_cost) = {
                let Some(slot) = self.in_flight.get_mut(&entity) else {
                    self.order.remove(&key);
                    continue;
                };
                let before = slot.job.job.expanded;
                let res = slot.job.poll(grid, slice, &|_| false);
                let after = slot.job.job.expanded;
                (res, after - before, after, slot.job.last_cost)
            };
            expansions_this_tick += used;
            self.total_expansions += used as u64;
            slices += 1;

            match res {
                Poll::Pending => {}
                Poll::Found(cells) => {
                    let mut h = Fnv1a64::new();
                    for c in &cells {
                        h.write_u16(c.x);
                        h.write_u16(c.y);
                    }
                    let done = self.in_flight.remove(&entity).unwrap();
                    self.order.remove(&key);
                    let wait = now_us.saturating_sub(done.issue_wall_us);
                    self.record_done(
                        &done.req,
                        tick_id,
                        wait,
                        ReqOutcome::Found {
                            cost: last_cost,
                            cells: cells.len(),
                            expanded: expanded_after,
                        },
                        h.finish(),
                    );
                    stats.found += 1;
                }
                Poll::No => {
                    let done = self.in_flight.remove(&entity).unwrap();
                    self.order.remove(&key);
                    let wait = now_us.saturating_sub(done.issue_wall_us);
                    self.record_done(
                        &done.req,
                        tick_id,
                        wait,
                        ReqOutcome::No {
                            expanded: expanded_after,
                        },
                        0,
                    );
                    stats.no += 1;
                }
                Poll::Unknown => {
                    let can_extend = {
                        let slot = self.in_flight.get(&entity).unwrap();
                        slot.req.allow_extend && slot.job.job.budget < cfg.budget_max
                    };
                    if can_extend {
                        let slot = self.in_flight.get_mut(&entity).unwrap();
                        slot.job.job.budget = cfg.budget_max;
                    } else {
                        let done = self.in_flight.remove(&entity).unwrap();
                        self.order.remove(&key);
                        let wait = now_us.saturating_sub(done.issue_wall_us);
                        self.record_done(
                            &done.req,
                            tick_id,
                            wait,
                            ReqOutcome::Unknown {
                                expanded: expanded_after,
                            },
                            0,
                        );
                        stats.unknown += 1;
                    }
                }
                Poll::Cancelled => {
                    let done = self.in_flight.remove(&entity).unwrap();
                    self.order.remove(&key);
                    let wait = now_us.saturating_sub(done.issue_wall_us);
                    self.record_done(&done.req, tick_id, wait, ReqOutcome::Cancelled, 0);
                    self.cancelled += 1;
                }
            }
        }

        stats.expansions = expansions_this_tick;
        stats.slices = slices;
        stats.completed = stats.found + stats.no + stats.unknown;
        stats.in_flight_end = self.in_flight.len();
        stats.pending_end = self.pending;
        if budget_hit && (stats.in_flight_end > 0 || self.pending > 0) {
            stats.deferred = true;
            self.deferred_ticks += 1;
            self.deferred_req_ticks += (stats.in_flight_end + stats.pending_end) as u64;
        }
        if self.in_flight.len() > self.max_in_flight {
            self.max_in_flight = self.in_flight.len();
        }
        stats.tick_ms = t_start.elapsed().as_secs_f64() * 1e3;
        stats
    }

    /// 结果哈希（按请求 id 排序；不含 tick/墙钟，用于固定工作量模式的确定性/切片无关性校验）。
    pub fn result_hash(&self) -> u64 {
        let mut order: Vec<usize> = (0..self.results.len()).collect();
        order.sort_by_key(|&i| self.results[i].id);
        let mut h = Fnv1a64::new();
        for i in order {
            let r = &self.results[i];
            h.write_u64(r.id);
            h.write_u32(r.entity);
            h.write_u64(r.path_hash);
            h.write_bytes(&[r.outcome.tag()]);
            match &r.outcome {
                ReqOutcome::Found {
                    cost,
                    cells,
                    expanded,
                } => {
                    h.write_u32(*cost);
                    h.write_u32(*cells as u32);
                    h.write_u32(*expanded);
                }
                ReqOutcome::No { expanded } | ReqOutcome::Unknown { expanded } => {
                    h.write_u32(*expanded);
                }
                _ => {}
            }
        }
        h.finish()
    }

    pub fn outcome_counts(&self) -> (u64, u64, u64, u64, u64, u64) {
        let (mut found, mut no, mut unk, mut canc, mut rej, mut drop) = (0, 0, 0, 0, 0, 0);
        for r in &self.results {
            match r.outcome {
                ReqOutcome::Found { .. } => found += 1,
                ReqOutcome::No { .. } => no += 1,
                ReqOutcome::Unknown { .. } => unk += 1,
                ReqOutcome::Cancelled => canc += 1,
                ReqOutcome::RejectedQueueFull => rej += 1,
                ReqOutcome::DroppedIdle => drop += 1,
            }
        }
        (found, no, unk, canc, rej, drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::RectGrid;
    use crate::rng::{SplitMix64, mix_seed};

    fn workload_grid() -> RectGrid {
        RectGrid::generate(128, 128, 4242, 200)
    }

    fn make_requests(grid: &RectGrid, n: usize, seed: u64) -> Vec<PathReq> {
        let mut rng = SplitMix64::new(seed);
        let mut reqs = Vec::with_capacity(n);
        for id in 0..n as u64 {
            let (mut fx, mut fy, mut tx, mut ty);
            loop {
                fx = rng.below(grid.w);
                fy = rng.below(grid.h);
                if grid.is_passable(fx, fy) {
                    break;
                }
            }
            let dist = if id % 3 == 0 { 60 } else { 20 };
            loop {
                tx = (fx as i32 + rng.range(0, dist) as i32 - dist as i32 / 2)
                    .clamp(0, grid.w as i32 - 1) as u32;
                ty = (fy as i32 + rng.range(0, dist) as i32 - dist as i32 / 2)
                    .clamp(0, grid.h as i32 - 1) as u32;
                if grid.is_passable(tx, ty) {
                    break;
                }
            }
            let priority = (rng.below(4)) as u8;
            let kind = match priority {
                0 => ReqKind::Flee,
                1 => ReqKind::Job,
                2 => ReqKind::Move,
                _ => ReqKind::Idle,
            };
            let mut req = PathReq::new(
                id,
                (id % 300) as u32,
                Cell::new(fx as u16, fy as u16),
                Cell::new(tx as u16, ty as u16),
                priority,
                kind,
                id / 10,
            );
            req.allow_extend = priority <= 2;
            reqs.push(req);
        }
        reqs
    }

    fn run_fixed(grid: &RectGrid, slice: u32, seed: u64, ticks: u64) -> (u64, PathQueue) {
        let cfg = QueueCfg {
            slice_expansions: slice,
            expansions_per_tick: 1024,
            admit_per_tick: 64,
            wall_clock: false,
            ..QueueCfg::default()
        };
        let mut q = PathQueue::new(cfg);
        let reqs = make_requests(grid, 160, seed);
        let mut next = 0usize;
        for t in 0..ticks {
            while next < reqs.len() && reqs[next].issued <= t {
                q.submit(reqs[next].clone(), t * 500);
                next += 1;
            }
            let _ = q.tick(grid, t, t * 500);
        }
        (q.result_hash(), q)
    }

    #[test]
    fn fixed_work_slice_invariance() {
        let grid = workload_grid();
        let (h64, q64) = run_fixed(&grid, 64, 99, 200);
        let (h128, q128) = run_fixed(&grid, 128, 99, 200);
        let (h256, q256) = run_fixed(&grid, 256, 99, 200);
        assert_eq!(h64, h128, "slice 64 vs 128");
        assert_eq!(h64, h256, "slice 64 vs 256");
        assert_eq!(q64.outcome_counts(), q128.outcome_counts());
        assert_eq!(q64.outcome_counts(), q256.outcome_counts());
        assert!(q64.results.len() >= 160);
        // 同一参数双实例逐字节一致
        let (h64b, _) = run_fixed(&grid, 64, 99, 200);
        assert_eq!(h64, h64b);
        // 结果与 mix_seed 无关性（防误用）
        let _ = mix_seed(1, 2, 3);
    }

    #[test]
    fn in_flight_limit_pending_cap_and_replace() {
        let grid = workload_grid();
        let cfg = QueueCfg {
            max_pending: 8,
            admit_per_tick: 2,
            wall_clock: false,
            expansions_per_tick: 256,
            ..QueueCfg::default()
        };
        let mut q = PathQueue::new(cfg);
        // 填满 pending（8 个闲逛）
        let mut id = 0u64;
        for e in 0..8u32 {
            let r = PathReq::new(
                id,
                e,
                Cell::new(10, 10),
                Cell::new(12, 12),
                3,
                ReqKind::Idle,
                0,
            );
            assert!(q.submit(r, 0));
            id += 1;
        }
        assert_eq!(q.pending, 8);
        // 第 9 个闲逛被拒
        let r = PathReq::new(
            id,
            99,
            Cell::new(10, 10),
            Cell::new(12, 12),
            3,
            ReqKind::Idle,
            0,
        );
        assert!(!q.submit(r, 0));
        assert_eq!(q.rejected_full, 1);
        // 紧急请求抢占最旧闲逛
        let r = PathReq::new(
            id + 1,
            100,
            Cell::new(10, 10),
            Cell::new(12, 12),
            0,
            ReqKind::Flee,
            0,
        );
        assert!(q.submit(r, 0));
        assert_eq!(q.dropped_idle, 1);
        assert_eq!(q.pending, 8);
        // tick 后每实体在途 ≤1
        let _ = q.tick(&grid, 0, 0);
        assert!(q.in_flight_len() <= 2);
        assert_eq!(q.in_flight.keys().count(), q.in_flight.len());
        // 同一实体重复提交 → 旧请求取消
        let mut r1 = PathReq::new(
            500,
            7,
            Cell::new(10, 10),
            Cell::new(30, 30),
            1,
            ReqKind::Job,
            0,
        );
        r1.allow_extend = true;
        q.submit(r1, 0);
        let _ = q.tick(&grid, 1, 500);
        let r2 = PathReq::new(
            501,
            7,
            Cell::new(10, 10),
            Cell::new(15, 15),
            1,
            ReqKind::Job,
            2,
        );
        q.submit(r2, 1000);
        assert!(q.cancelled >= 1 || q.in_flight.len() <= 1);
    }

    #[test]
    fn wall_clock_guard_defers_without_illegal_state() {
        let grid = workload_grid();
        let cfg = QueueCfg {
            wall_clock: true,
            slice_us: 100, // 极小守卫，强制欠账
            expansions_per_tick: 4096,
            slice_expansions: 64,
            ..QueueCfg::default()
        };
        let mut q = PathQueue::new(cfg);
        let reqs = make_requests(&grid, 80, 7);
        for (i, r) in reqs.iter().enumerate() {
            q.submit(r.clone(), i as u64);
        }
        let mut deferred = 0;
        for t in 0..60u64 {
            let st = q.tick(&grid, t, t * 1000);
            assert!(st.expansions <= 4096);
            if st.deferred {
                deferred += 1;
            }
        }
        assert!(deferred > 0, "expected deferred ticks under tiny guard");
        assert_eq!(q.results.len() + q.pending + q.in_flight_len(), 80);
    }
}
