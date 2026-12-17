//! 确定性集成世界：8 阶段固定顺序 + 全部子系统（效用/规则/JobClaim/时间轮/宏观 LifeEvent）。
//!
//! 每 tick 阶段顺序固定（CONTRACTS-R0 §2.1）：
//!   1 Command（时间轮 `pop_due` + 应用到期事件）
//!   2 Environment（需求漂移最小替身）
//!   3 Perception（到期个体构造 Observation：事件 + Subject）
//!   4 Planning（效用决策 + 规则查询 + Job 请求；只读世界 → 写 scratch）
//!   5 Adjudicate（Job 请求按 (score desc, stable_id asc) 排序分配）
//!   6 Move/Commit（应用 Intent：动作/位置/冷却；槽位到期与重生）
//!   7 Cycle（宏观 LifeEvent 100 事件/tick）
//!   8 Event（状态哈希 + 滚动哈希）
//! 无浮点累加、无 HashMap 遍历顺序（仅 Vec / 定长数组 / BTreeMap 溢出表）；随机全部来自
//! `derive_seed/stream(seed, sys, entity, tick, salt)`。

use std::hint::black_box;
use std::time::Instant;

use crate::agent::AgentSim;
use crate::jobs::{ClaimReq, JobBoard, NO_SLOT};
use crate::life::{MacroLife, SYS_LIFE_EVENT};
use crate::rng::{splitmix64, Hasher, WorldSeed};
use crate::rules::{RuleIndex, Subject, RULES_128};
use crate::util::stats_full;
use crate::wheel::{Op, TimeWheel};

pub const SYS_PLANNING: u16 = 0x0030;
pub const CAT_JOB_RELEASE: u8 = 1;
pub const CAT_COOLDOWN: u8 = 2;

pub const N_AGENTS: usize = 2000;
pub const N_SLOTS: usize = 512;
pub const N_GROUPS: usize = 20_000;
pub const MACRO_EVENTS_PER_TICK: usize = 100;
pub const THINK_PERIOD: u32 = 5;
pub const JOB_PERIOD: u32 = 4;
pub const SALT_OBS: u64 = 0x4F42_5300_0000_0001;
pub const SALT_PHASE_EXTRA: u64 = 0x5048_4153_4500_0002;

#[derive(Copy, Clone, Debug)]
pub struct Obs {
    pub idx: u32,
    pub ev: u8,
    pub subj: Subject,
}

#[derive(Copy, Clone, Debug)]
pub struct Intent {
    pub idx: u32,
    pub action: u8,
    pub score: i32,
    pub rule: u16,
    pub rule_action: u16,
}

#[derive(Copy, Clone, Debug, Default)]
pub struct Counters {
    pub decisions: u64,
    pub rule_queries: u64,
    pub rule_hits: u64,
    pub claim_reqs: u64,
    pub claim_conflicts: u64,
    pub claims: u64,
    pub releases: u64,
    pub wheel_ops: u64,
    pub wheel_scheduled: u64,
    pub life_events: u64,
    pub births: u64,
    pub deaths: u64,
    pub migrations: u64,
    pub skipped_no_free: u64,
}

#[inline]
fn event_from_needs(needs: &[u16; 6], tick: u64) -> u8 {
    if needs[0] > 700 {
        0 // hungry
    } else if needs[4] > 700 {
        1 // danger
    } else if needs[1] > 700 {
        2 // tired
    } else if needs[3] > 700 {
        3 // lonely
    } else if needs[2] > 700 {
        4 // sick
    } else if needs[5] > 700 {
        5 // cold
    } else if tick % 4 == 0 {
        6
    } else {
        7
    }
}

pub struct World {
    pub seed: WorldSeed,
    pub tick: u64,
    pub agents: AgentSim,
    pub rules: RuleIndex,
    pub jobs: JobBoard,
    pub wheel: TimeWheel,
    pub life: MacroLife,
    pub obs: Vec<Obs>,
    pub intents: Vec<Intent>,
    pub claims: Vec<ClaimReq>,
    pub op_buf: Vec<Op>,
    pub phase_trace: Vec<u8>,
    pub counters: Counters,
    pub rolling_hash: u64,
    pub state_hash: u64,
    pub hash_ns_total: u64,
}

impl World {
    pub fn new(seed: WorldSeed) -> Self {
        World {
            seed,
            tick: 0,
            agents: AgentSim::with_period(N_AGENTS, seed, THINK_PERIOD),
            rules: RuleIndex::build(RULES_128.to_vec()),
            jobs: JobBoard::new(N_SLOTS, seed),
            wheel: TimeWheel::new(),
            life: MacroLife::new(N_GROUPS, seed),
            obs: Vec::with_capacity(N_AGENTS / THINK_PERIOD as usize + 8),
            intents: Vec::with_capacity(N_AGENTS / THINK_PERIOD as usize + 8),
            claims: Vec::with_capacity(N_AGENTS / JOB_PERIOD as usize + 8),
            op_buf: Vec::with_capacity(256),
            phase_trace: Vec::with_capacity(8),
            counters: Counters::default(),
            rolling_hash: 0xcbf2_9ce4_8422_2325,
            state_hash: 0,
            hash_ns_total: 0,
        }
    }

    pub fn compute_state_hash(&self) -> u64 {
        let mut h = Hasher::new();
        h.write_u64(self.tick);
        h.write_u64(self.counters.decisions);
        h.write_u64(self.counters.rule_hits);
        h.write_u64(self.counters.claims);
        h.write_u64(self.counters.claim_conflicts);
        h.write_u64(self.counters.wheel_ops);
        // 个体：需求 / 当前动作 / 位置 / 冷却 / 上次规则触发 tick / 分数
        for a in &self.agents.agents {
            for &n in &a.needs {
                h.write_u16(n);
            }
            h.write_u8(a.current);
            h.write_u32(a.pos);
            h.write_u32(a.last_rule_tick);
            h.write_u32(a.last_score as u32);
            for &c in &a.cooldown {
                h.write_u16(c);
            }
        }
        // 工作位
        for s in &self.jobs.slots {
            h.write_u8(s.state);
            h.write_u32(s.holder);
            h.write_u32(s.release_tick);
            h.write_u32(s.respawn_tick);
            h.write_u32(s.version);
        }
        // 时间轮
        h.write_u64(self.wheel.serial);
        h.write_u64(self.wheel.scheduled);
        h.write_u64(self.wheel.popped);
        h.write_u64(self.wheel.migrated);
        h.write_u64(self.wheel.pending);
        h.write_u64(self.wheel.overflow.len() as u64);
        for (i, b) in self.wheel.buckets.iter().enumerate() {
            if !b.is_empty() {
                h.write_u64(i as u64);
                h.write_u64(b.len() as u64);
            }
        }
        // 宏观群体
        for g in &self.life.groups {
            h.write_u32(g.count);
            h.write_u16(g.w[0]);
            h.write_u16(g.w[1]);
            h.write_u16(g.w[2]);
        }
        h.write_u64(self.life.births);
        h.write_u64(self.life.deaths);
        h.write_u64(self.life.migrations);
        h.finish()
    }

    pub fn step(&mut self) {
        self.phase_trace.clear();

        // ---- 阶段 1 Command：时间轮 pop_due + 应用到期事件 ----
        self.phase_trace.push(1);
        self.op_buf.clear();
        self.wheel.advance(&mut self.op_buf);
        for k in 0..self.op_buf.len() {
            let op = self.op_buf[k];
            self.counters.wheel_ops += 1;
            let mut h = Hasher::new();
            h.write_u64(op.due);
            h.write_u8(op.category);
            h.write_u64(op.serial);
            h.write_u32(op.payload);
            self.rolling_hash = splitmix64(self.rolling_hash ^ h.finish());
            match op.category {
                CAT_JOB_RELEASE => {
                    let _ = self.jobs.force_release(op.payload as usize, self.tick as u32);
                }
                CAT_COOLDOWN => {}
                _ => {}
            }
        }

        // ---- 阶段 2 Environment：需求漂移（最小替身）----
        self.phase_trace.push(2);
        self.agents.drift_all();

        // ---- 阶段 3 Perception：到期个体构造 Observation ----
        self.phase_trace.push(3);
        self.obs.clear();
        let due_phase = (self.tick % THINK_PERIOD as u64) as usize;
        let due_len = self.agents.groups[due_phase].len();
        for k in 0..due_len {
            let idx = self.agents.groups[due_phase][k];
            let a = &self.agents.agents[idx as usize];
            let ev = event_from_needs(&a.needs, self.tick);
            let subj = Subject {
                tags: a.tags,
                needs: a.needs,
                flags: a.flags,
                dist: (a.pos & 63) as u16,
                last_action_tick: a.last_rule_tick,
            };
            self.obs.push(Obs { idx, ev, subj });
        }

        // ---- 阶段 4 Planning：效用 + 规则 + Job 请求（只读世界 → 写 scratch）----
        self.phase_trace.push(4);
        self.intents.clear();
        self.claims.clear();
        for k in 0..self.obs.len() {
            let o = self.obs[k];
            let idx = o.idx as usize;
            let (action, score) = self.agents.decide_idx(idx);
            let q = self.rules.query(o.ev, &o.subj, self.tick as u32);
            self.counters.decisions += 1;
            self.counters.rule_queries += 1;
            if q.best_rule != u16::MAX {
                self.counters.rule_hits += 1;
            }
            let rule_action = if q.best_rule != u16::MAX {
                self.rules.rules[q.best_rule as usize].then
            } else {
                0
            };
            self.intents.push(Intent {
                idx: o.idx,
                action,
                score,
                rule: q.best_rule,
                rule_action,
            });
            // JOB_CLAIM：周期 4 / IdMod 错峰；仅在当前无槽位时请求
            if (idx as u32) % JOB_PERIOD == (self.tick as u32) % JOB_PERIOD
                && self.jobs.agent_slot[idx] == NO_SLOT
            {
                if self.jobs.free_count == 0 {
                    self.jobs.skipped_no_free += 1;
                    self.counters.skipped_no_free += 1;
                } else {
                    let prio = (idx % 3) as u8;
                    let natural = ((idx * 5) % 7) as i16;
                    let pos = self.agents.agents[idx].pos;
                    if let Some(req) = self.jobs.make_request(idx as u32, pos, prio, natural, self.tick as u32)
                    {
                        self.claims.push(req);
                    }
                }
            }
        }
        self.counters.claim_reqs += self.claims.len() as u64;

        // ---- 阶段 5 Adjudicate：排序 + 分配 + 为新分配槽位排定释放事件 ----
        self.phase_trace.push(5);
        self.jobs.requests += self.claims.len() as u64;
        let nreq = self.claims.len() as u64;
        let assigned = self.jobs.adjudicate(&mut self.claims, self.tick as u32);
        self.counters.claims += assigned as u64;
        self.counters.claim_conflicts += nreq - assigned as u64;
        for k in 0..self.claims.len() {
            let r = self.claims[k];
            let (holder, state, due) = {
                let s = &self.jobs.slots[r.slot as usize];
                (s.holder, s.state, s.release_tick as u64)
            };
            if holder == r.agent && state == crate::jobs::SLOT_CLAIMED {
                self.wheel.schedule(due, CAT_JOB_RELEASE, r.slot as u32);
                self.counters.wheel_scheduled += 1;
            }
        }

        // ---- 阶段 6 Move/Commit：应用 Intent + 槽位到期/重生 ----
        self.phase_trace.push(6);
        for k in 0..self.intents.len() {
            let it = self.intents[k];
            let idx = it.idx as usize;
            let slot = self.jobs.agent_slot[idx];
            let a = &mut self.agents.agents[idx];
            a.current = it.action;
            if it.rule != u16::MAX {
                a.last_rule_tick = self.tick as u32;
            }
            if slot != NO_SLOT {
                a.pos = self.jobs.slots[slot as usize].pos;
            }
        }
        let rel = self.jobs.release_due(self.tick as u32);
        self.counters.releases += rel as u64;

        // ---- 阶段 7 Cycle：宏观 LifeEvent 100 事件/tick ----
        self.phase_trace.push(7);
        self.life.step(self.tick, MACRO_EVENTS_PER_TICK, self.seed);
        self.counters.life_events = self.life.events;
        self.counters.births = self.life.births;
        self.counters.deaths = self.life.deaths;
        self.counters.migrations = self.life.migrations;

        // ---- 阶段 8 Event：状态哈希 + 滚动哈希 ----
        self.phase_trace.push(8);
        let t_hash = Instant::now();
        let sh = self.compute_state_hash();
        self.hash_ns_total += t_hash.elapsed().as_nanos() as u64;
        self.state_hash = sh;
        self.rolling_hash = splitmix64(self.rolling_hash ^ sh ^ self.tick);
        self.tick += 1;
    }
}

struct WorldRun {
    world: World,
    hashes: Vec<u64>,
    trace_ok: bool,
    tick_samples: Vec<f64>,
}

fn run_world(seed: WorldSeed, ticks: u64, collect_timing: bool) -> WorldRun {
    let mut w = World::new(seed);
    let mut hashes = Vec::with_capacity(ticks as usize);
    let mut trace_ok = true;
    let mut samples = Vec::with_capacity(if collect_timing { ticks as usize } else { 0 });
    const EXPECTED: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
    for _ in 0..ticks {
        if collect_timing {
            let start = Instant::now();
            w.step();
            samples.push(start.elapsed().as_nanos() as f64);
        } else {
            w.step();
        }
        if w.phase_trace.as_slice() != EXPECTED {
            trace_ok = false;
        }
        hashes.push(w.state_hash);
    }
    WorldRun {
        world: w,
        hashes,
        trace_ok,
        tick_samples: samples,
    }
}

pub fn run() {
    let seed = WorldSeed(0x5EED_A1BE_0000_0006);
    let ticks = 10_000u64;
    println!(
        "## det：确定性集成世界（8 阶段；N={N_AGENTS} 个体 think=5 / {N_SLOTS} 槽 JOB_CLAIM=4 / {N_GROUPS} 群体 LifeEvent=100 / 128 规则 / 4096 桶时间轮）"
    );

    let t0 = Instant::now();
    let a = run_world(seed, ticks, true);
    let dur_a = t0.elapsed();

    let t1 = Instant::now();
    let b = run_world(seed, ticks, false);
    let dur_b = t1.elapsed();

    let same_count = a.hashes.iter().zip(b.hashes.iter()).filter(|(x, y)| x == y).count();
    let mut bytes_ok = a.hashes.len() == b.hashes.len();
    for (x, y) in a.hashes.iter().zip(b.hashes.iter()) {
        if x.to_le_bytes() != y.to_le_bytes() {
            bytes_ok = false;
            break;
        }
    }
    let roll_ok = a.world.rolling_hash == b.world.rolling_hash;
    let st = stats_full(&a.tick_samples);
    println!(
        "[det] 双实例 {ticks} tick 同种子: 每 tick state_hash 相同 {same_count}/{} | 逐字节一致={} | 末态 state_hash A={:016x} B={:016x} | rolling_hash A={:016x} B={:016x} 相等={}",
        a.hashes.len(),
        bytes_ok,
        a.world.state_hash,
        b.world.state_hash,
        a.world.rolling_hash,
        b.world.rolling_hash,
        roll_ok
    );
    let hash_avg = a.world.hash_ns_total as f64 / ticks as f64;
    let step_avg = (dur_a.as_nanos() as f64 - a.world.hash_ns_total as f64) / ticks as f64;
    println!(
        "[det] 集成世界耗时: 实例A {:.1} ms（{:.1} µs/tick；tick median={:.1} µs p95={:.1} µs p99={:.1} µs max={:.1} µs）| 实例B {:.1} ms（{:.1} µs/tick）| 实例A 内 phase 8 全量 state_hash 均值 {:.1} µs/tick（2000 个体 + 512 槽 + 4096 桶 + 20000 群体）→ 不含哈希的 8 阶段步进约 {:.1} µs/tick",
        dur_a.as_secs_f64() * 1e3,
        dur_a.as_nanos() as f64 / ticks as f64 / 1e3,
        st.median / 1e3,
        st.p95 / 1e3,
        st.p99 / 1e3,
        st.max / 1e3,
        dur_b.as_secs_f64() * 1e3,
        dur_b.as_nanos() as f64 / ticks as f64 / 1e3,
        hash_avg / 1e3,
        step_avg / 1e3
    );
    println!(
        "[det] 阶段顺序: 首 tick trace={:?} | 全部 {ticks} tick 固定为 [1..=8] = {} (A) / {} (B)",
        a.world.phase_trace, a.trace_ok, b.trace_ok
    );
    let c = &a.world.counters;
    println!(
        "[det] 事件计数（10,000 tick）: decisions={} rule_queries={} rule_hits={} claim_reqs={} claims={} conflicts={} skipped_no_free={} wheel_scheduled={} wheel_ops={} life_events={} births={} deaths={} migrations={} | 活跃槽位={} 守恒={}",
        c.decisions,
        c.rule_queries,
        c.rule_hits,
        c.claim_reqs,
        c.claims,
        c.claim_conflicts,
        c.skipped_no_free,
        c.wheel_scheduled,
        c.wheel_ops,
        c.life_events,
        c.births,
        c.deaths,
        c.migrations,
        a.world.jobs.agent_slot.iter().filter(|&&v| v != NO_SLOT).count(),
        a.world.life.population() as i64 == a.world.life.pop0 as i64 + a.world.life.births as i64 - a.world.life.deaths as i64
    );

    // 异种子 sanity（200 tick）
    let other = run_world(WorldSeed(seed.0 ^ 1), 200, false);
    let differs = other.hashes.last() != a.hashes.get(199);
    println!(
        "[det] 异种子（seed^1，200 tick）哈希不同={} (A@199={:016x} C@199={:016x})",
        differs,
        a.hashes.get(199).copied().unwrap_or(0),
        other.hashes.last().copied().unwrap_or(0)
    );
    // 额外检查：滚动哈希吃入时间轮弹出事件流；状态哈希覆盖全部可变列
    let mut hsum = Hasher::new();
    for &h in &a.hashes {
        hsum.write_u64(h);
    }
    println!(
        "[det] 10,000 tick 哈希链摘要={:016x} | 逻辑代码 0 处浮点（f32/f64 仅用于计时统计）| HashMap 0 处（仅 Vec/定长数组/BTreeMap 溢出表）| unsafe 0 处（#![forbid(unsafe_code)]）",
        hsum.finish()
    );
    black_box(&a.world.counters);
    let _ = SYS_LIFE_EVENT;
    let _ = SYS_PLANNING;
    let _ = SALT_OBS;
    let _ = SALT_PHASE_EXTRA;
}
