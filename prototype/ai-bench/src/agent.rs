//! 效用 AI 决策微基准（蓝图 05 §5.1–5.4、06 §4.1–4.3；CONTRACTS-R0 §2.1 阶段 4 / §2.3 PLANNING）。
//!
//! 每个体 6 项需求（0..=1000 整数，deficit 语义：越大越急）、8 个行为候选、Q12 定点打分：
//!   score(a) = base(a)·diligence/4096 + bias(a) + Σ_i [ (w_i · sat_i(need_i) >> 12) · benefit_i(a) >> 12 ]
//!              − time_cost(a) − (cooldown(a) ? score/2) + (a == current ? commit_bias : 0)
//! 响应曲线：分段线性/平方/反平方查表（1001 项）；平局确定性规则：分数相同取候选 id 小者。
//! 分频：think_rate ∈ {1,5,10}，相位 = hash(seed, PLANNING=0x0030, stable_id) % period；
//! 对照「全量扫描 + 相位过滤」与「按相位分组紧凑遍历」。

use std::hint::black_box;
use std::time::Instant;

use crate::rng::{WorldSeed, derive_seed, splitmix64};
use crate::util::{fmt_ns, stats_full};

pub const N_NEEDS: usize = 6;
pub const N_CAND: usize = 8;
pub const SYS_PLANNING: u16 = 0x0030;
const SALT_PHASE: u64 = 0x5048_4153_4500_0001;

pub const NEED_HUNGER: usize = 0;
pub const NEED_ENERGY: usize = 1;
pub const NEED_HEALTH: usize = 2;
pub const NEED_SOCIAL: usize = 3;
pub const NEED_SAFETY: usize = 4;
pub const NEED_WARMTH: usize = 5;

pub const CAND_FORAGE: u8 = 0;
pub const CAND_REST: u8 = 1;
pub const CAND_SOCIALIZE: u8 = 2;
pub const CAND_FLEE: u8 = 3;
pub const CAND_WORK: u8 = 4;
pub const CAND_DRINK: u8 = 5;
pub const CAND_WARMUP: u8 = 6;
pub const CAND_IDLE: u8 = 7;

pub const FLAG_SICK: u16 = 1 << 0;
pub const FLAG_INJURED: u16 = 1 << 1;
pub const FLAG_GREEDY: u16 = 1 << 2;
pub const FLAG_COWARD: u16 = 1 << 3;
pub const FLAG_COLD: u16 = 1 << 4;
pub const FLAG_LONELY: u16 = 1 << 5;
pub const FLAG_DILIGENT: u16 = 1 << 6;

/// 响应曲线编号：0 线性、1 平方（越缺越急）、2 反平方（轻度即急、高位饱和）。
pub const CURVE: [usize; N_NEEDS] = [1, 2, 1, 1, 1, 2];

/// 候选基础效用（Q12 基准；乘 diligence/4096）。
const CAND_BASE: [i32; N_CAND] = [220, 120, 160, 60, 900, 140, 120, 90];
/// 候选时间成本（Q12，对应 05 §5.1 `w_time·time(a)`）。
const CAND_TIME_COST: [i32; N_CAND] = [120, 80, 150, 100, 200, 60, 70, 0];
/// 放弃后冷却（决策次数；对应 05 §5.4 觅食 40/追猎 60/逃离 0 的缩比）。
const COOLDOWN_ON_SWITCH: [u16; N_CAND] = [4, 2, 3, 0, 2, 2, 2, 0];
/// 当前动作承诺偏置（05 §5.1 commit_bias = 614 ≈ 0.15）。
pub const COMMIT_BIAS: i32 = 614;

/// 收益表 benefit[cand][need]（Q12；0 = 无收益，4096 = 完全满足该需求）。
const BENEFIT: [[i32; N_NEEDS]; N_CAND] = [
    // hunger energy health social safety warmth
    [4096, 200, 0, 0, 0, 0],  // Forage
    [0, 4096, 1200, 0, 0, 0], // Rest
    [0, 0, 0, 4096, 0, 0],    // Socialize
    [0, 800, 0, 0, 4096, 0],  // Flee
    [0, 0, 0, 0, 0, 0],       // Work（靠 base·diligence）
    [1800, 0, 900, 0, 0, 0],  // Drink
    [0, 0, 0, 0, 0, 4096],    // WarmUp
    [0, 0, 0, 0, 0, 0],       // Idle
];

#[derive(Clone, Debug)]
pub struct Agent {
    pub needs: [u16; N_NEEDS],
    pub weights: [u16; N_NEEDS],
    pub bias: [i16; N_CAND],
    pub cooldown: [u16; N_CAND],
    pub flags: u16,
    pub tags: u16,
    pub diligence: u16,
    pub pos: u32,
    pub current: u8,
    pub last_score: i32,
    pub last_rule_tick: u32,
    pub decisions: u32,
}

fn build_sat() -> Box<[[i32; 1001]; 3]> {
    let mut t = Box::new([[0i32; 1001]; 3]);
    for n in 0..=1000usize {
        let q = (n as i64 * 4096 + 500) / 1000; // Q12 0..4096
        let lin = q as i32;
        let sq = ((q * q + 2048) >> 12) as i32;
        let inv = 4096 - (((4096 - q) * (4096 - q) + 2048) >> 12) as i32;
        t[0][n] = lin;
        t[1][n] = sq;
        t[2][n] = inv;
    }
    t
}

impl Agent {
    #[inline]
    pub fn apply_action(&mut self, cand: u8) {
        match cand {
            CAND_FORAGE => self.needs[NEED_HUNGER] = self.needs[NEED_HUNGER].saturating_sub(450),
            CAND_REST => {
                self.needs[NEED_ENERGY] = self.needs[NEED_ENERGY].saturating_sub(520);
                self.needs[NEED_HEALTH] = self.needs[NEED_HEALTH].saturating_sub(120);
            }
            CAND_SOCIALIZE => self.needs[NEED_SOCIAL] = self.needs[NEED_SOCIAL].saturating_sub(520),
            CAND_FLEE => {
                self.needs[NEED_SAFETY] = self.needs[NEED_SAFETY].saturating_sub(480);
                self.needs[NEED_ENERGY] = (self.needs[NEED_ENERGY] + 100).min(1000);
            }
            CAND_WORK => {
                self.needs[NEED_ENERGY] = (self.needs[NEED_ENERGY] + 60).min(1000);
                self.needs[NEED_SOCIAL] = (self.needs[NEED_SOCIAL] + 20).min(1000);
            }
            CAND_DRINK => {
                self.needs[NEED_HUNGER] = self.needs[NEED_HUNGER].saturating_sub(160);
                self.needs[NEED_HEALTH] = self.needs[NEED_HEALTH].saturating_sub(220);
            }
            CAND_WARMUP => self.needs[NEED_WARMTH] = self.needs[NEED_WARMTH].saturating_sub(520),
            _ => {}
        }
    }

    /// 被动漂移（阶段 2 Environment 的最小替身；确定性、无随机）。
    #[inline]
    pub fn drift(&mut self) {
        self.needs[NEED_HUNGER] = (self.needs[NEED_HUNGER] + 2).min(1000);
        self.needs[NEED_ENERGY] = (self.needs[NEED_ENERGY] + 1).min(1000);
        self.needs[NEED_HEALTH] = if self.flags & FLAG_SICK != 0 {
            (self.needs[NEED_HEALTH] + 1).min(1000)
        } else {
            self.needs[NEED_HEALTH].saturating_sub(1)
        };
        self.needs[NEED_SOCIAL] = (self.needs[NEED_SOCIAL] + 1).min(1000);
        self.needs[NEED_SAFETY] = if self.flags & FLAG_INJURED != 0 {
            (self.needs[NEED_SAFETY] + 1).min(1000)
        } else {
            self.needs[NEED_SAFETY].saturating_sub(1)
        };
        self.needs[NEED_WARMTH] = (self.needs[NEED_WARMTH] + 1).min(1000);
    }
}

/// 纯效用打分（无副作用，便于单测与复用）。
#[inline]
pub fn score_candidate(sat: &[[i32; 1001]; 3], a: &Agent, cand: usize) -> i32 {
    let mut s = ((CAND_BASE[cand] as i32) * (a.diligence as i32)) >> 12;
    s += a.bias[cand] as i32;
    let b = &BENEFIT[cand];
    let mut acc = 0i32;
    for i in 0..N_NEEDS {
        let q = sat[CURVE[i]][a.needs[i] as usize];
        acc += (((a.weights[i] as i32 * q) >> 12) * b[i]) >> 12;
    }
    s += acc - CAND_TIME_COST[cand];
    if a.cooldown[cand] != 0 {
        s >>= 1;
    }
    if cand == a.current as usize {
        s += COMMIT_BIAS;
    }
    s
}

/// 平局确定性规则：分数相同取候选 id 小者。
#[inline]
pub fn pick_best(scores: &[i32; N_CAND]) -> (u8, i32) {
    let mut best = 0u8;
    let mut best_s = i32::MIN;
    for cand in 0..N_CAND {
        let s = scores[cand];
        if s > best_s {
            best_s = s;
            best = cand as u8;
        }
    }
    (best, best_s)
}

/// 单个体一次决策：打分 → 取最高（平局取候选 id 小者）→ 切换冷却 → 应用效果。
#[inline]
pub fn decide_one(sat: &[[i32; 1001]; 3], a: &mut Agent) -> (u8, i32) {
    let mut scores = [0i32; N_CAND];
    for cand in 0..N_CAND {
        scores[cand] = score_candidate(sat, a, cand);
    }
    let (best, best_s) = pick_best(&scores);
    if best != a.current {
        let old = a.current as usize;
        a.cooldown[old] = COOLDOWN_ON_SWITCH[old];
        a.current = best;
    }
    a.apply_action(best);
    for c in a.cooldown.iter_mut() {
        *c = c.saturating_sub(1);
    }
    a.last_score = best_s;
    a.decisions += 1;
    (best, best_s)
}

pub struct AgentSim {
    pub seed: WorldSeed,
    pub period: u32,
    pub agents: Vec<Agent>,
    /// 相位分组：groups[phase] = 该相位的个体下标（按稳定 id 升序，即创建顺序）。
    pub groups: Vec<Vec<u32>>,
    pub phase_of: Vec<u32>,
    pub sat: Box<[[i32; 1001]; 3]>,
    pub total_decisions: u64,
}

impl AgentSim {
    pub fn with_period(n: usize, seed: WorldSeed, period: u32) -> Self {
        let period = period.max(1);
        let sat = build_sat();
        let mut agents = Vec::with_capacity(n);
        let mut groups: Vec<Vec<u32>> = vec![Vec::new(); period as usize];
        let mut phase_of = Vec::with_capacity(n);
        for i in 0..n {
            let id = i as u64;
            let h = splitmix64(seed.0 ^ id.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let mut needs = [0u16; N_NEEDS];
            let mut weights = [0u16; N_NEEDS];
            for k in 0..N_NEEDS {
                needs[k] = ((h >> (k * 9)) % 1001) as u16;
                weights[k] = (1500 + ((h >> (k * 7 + 3)) % 1501)) as u16;
            }
            let mut flags = 0u16;
            let fbits = (h >> 40) as u16;
            if fbits & 1 != 0 {
                flags |= FLAG_SICK;
            }
            if fbits & 2 != 0 {
                flags |= FLAG_INJURED;
            }
            if fbits & 4 != 0 {
                flags |= FLAG_GREEDY;
            }
            if fbits & 8 != 0 {
                flags |= FLAG_COWARD;
            }
            if fbits & 16 != 0 {
                flags |= FLAG_COLD;
            }
            if fbits & 32 != 0 {
                flags |= FLAG_LONELY;
            }
            if fbits & 64 != 0 {
                flags |= FLAG_DILIGENT;
            }
            let mut tags = 0u16;
            let tb = (h >> 56) as u16;
            tags |= 1 << (tb & 15);
            tags |= 1 << ((tb >> 4) & 15);
            tags |= 1 << ((tb >> 8) & 15);
            let mut bias = [0i16; N_CAND];
            if flags & FLAG_DILIGENT != 0 {
                bias[CAND_WORK as usize] += 400;
            }
            if flags & FLAG_COWARD != 0 {
                bias[CAND_FLEE as usize] += 500;
            }
            if flags & FLAG_GREEDY != 0 {
                bias[CAND_FORAGE as usize] += 300;
                bias[CAND_WORK as usize] += 150;
            }
            if flags & FLAG_COLD != 0 {
                bias[CAND_WARMUP as usize] += 400;
            }
            if flags & FLAG_LONELY != 0 {
                bias[CAND_SOCIALIZE as usize] += 400;
            }
            if flags & FLAG_SICK != 0 {
                bias[CAND_REST as usize] += 300;
                bias[CAND_DRINK as usize] += 200;
            }
            if flags & FLAG_INJURED != 0 {
                bias[CAND_REST as usize] += 200;
                bias[CAND_FLEE as usize] += 150;
            }
            let diligence = (2000 + ((h >> 50) % 2000)) as u16;
            let pos = ((h >> 20) & 0xF_FFFF) as u32 % (1024 * 1024);
            agents.push(Agent {
                needs,
                weights,
                bias,
                cooldown: [0; N_CAND],
                flags,
                tags,
                diligence,
                pos,
                current: (h % N_CAND as u64) as u8,
                last_score: 0,
                last_rule_tick: 0,
                decisions: 0,
            });
            let ph = (derive_seed(seed, SYS_PLANNING, id, 0, SALT_PHASE) % period as u64) as u32;
            phase_of.push(ph);
            groups[ph as usize].push(i as u32);
        }
        AgentSim {
            seed,
            period,
            agents,
            groups,
            phase_of,
            sat,
            total_decisions: 0,
        }
    }

    pub fn new(n: usize, seed: WorldSeed) -> Self {
        Self::with_period(n, seed, 1)
    }

    #[inline]
    pub fn due(&self, tick: u64) -> &[u32] {
        &self.groups[(tick % self.period as u64) as usize]
    }

    #[inline]
    pub fn decide_idx(&mut self, idx: usize) -> (u8, i32) {
        let sat = &self.sat;
        let r = decide_one(sat, &mut self.agents[idx]);
        self.total_decisions += 1;
        r
    }

    pub fn drift_all(&mut self) {
        for a in self.agents.iter_mut() {
            a.drift();
        }
    }
}

fn bench_tick<F: FnMut(&mut AgentSim, u64)>(
    sim: &mut AgentSim,
    warm: u32,
    ticks: u32,
    mut f: F,
) -> Vec<f64> {
    for t in 0..warm {
        f(sim, t as u64);
    }
    let mut samples = Vec::with_capacity(ticks as usize);
    for t in warm..(warm + ticks) {
        let start = Instant::now();
        f(sim, t as u64);
        samples.push(start.elapsed().as_nanos() as f64);
    }
    samples
}

fn print_tick_line(label: &str, n: usize, period: u32, decisions_per_tick: usize, samples: &[f64]) {
    let st = stats_full(samples);
    let ns_per_dec = st.median / decisions_per_tick.max(1) as f64;
    let pct = st.median / 300_000.0 * 100.0; // 4u 峰值 0.30 ms = 300 µs
    println!(
        "[agent] {label} N={n} think_rate={period} tick: median={:.2} µs p95={:.2} µs p99={:.2} µs max={:.2} µs mean={:.2} µs | decisions/tick={decisions_per_tick} | {:.1} ns/decision | vs 4u 0.30ms: {:.1}% (余量 {:.2}x)",
        st.median / 1e3,
        st.p95 / 1e3,
        st.p99 / 1e3,
        st.max / 1e3,
        st.mean / 1e3,
        ns_per_dec,
        pct,
        if st.median > 0.0 {
            300_000.0 / st.median
        } else {
            f64::INFINITY
        }
    );
}

pub fn run() {
    let seed = WorldSeed(0x5EED_A1BE_0000_0001);
    println!("## agent：效用 AI 决策（Q12 整数 + LUT 响应曲线；8 候选 × 6 需求）");
    for &n in &[500usize, 2000usize] {
        // 1) 纯决策吞吐（无漂移；重复 rounds 轮）
        let rounds = 20usize;
        let mut sim = AgentSim::with_period(n, seed, 1);
        for i in 0..n {
            black_box(sim.decide_idx(i));
        }
        let t0 = Instant::now();
        for _ in 0..rounds {
            for i in 0..n {
                let r = sim.decide_idx(i);
                black_box(r);
            }
        }
        let total = (rounds * n) as f64;
        let ns_per = t0.elapsed().as_nanos() as f64 / total;
        println!(
            "[agent] N={n} 纯决策吞吐（无漂移，{total:.0} 次）: {:.1} ns/decision ({}) | 全量 2000 决策外推 {:.1} µs",
            ns_per,
            fmt_ns(ns_per),
            ns_per * n as f64 / 1e3
        );

        // 2) 分频：phase-grouped 每 tick 只遍历到期组
        for &period in &[1u32, 5, 10] {
            let mut sim = AgentSim::with_period(n, seed, period);
            let ticks = 1000u32;
            let warm = 100u32;
            let samples = bench_tick(&mut sim, warm, ticks, |s, t| {
                let phase = (t % s.period as u64) as usize;
                let len = s.groups[phase].len();
                for k in 0..len {
                    let idx = s.groups[phase][k] as usize;
                    let r = s.decide_idx(idx);
                    black_box(r);
                }
            });
            let dpt = (n as u32).div_ceil(period) as usize;
            // 每 tick 实际到期数（周期 5/10 时相位分组大小可能 ±1）
            let _ = dpt;
            let avg_due = n as f64 / period as f64;
            print_tick_line(
                "phase-grouped",
                n,
                period,
                avg_due.round() as usize,
                &samples,
            );
            let _ = sim.total_decisions;
        }

        // 3) 对照：全量扫描 + 相位过滤（原槽位 + 哈希错峰；sim-core B 的布局）
        for &period in &[5u32, 10] {
            let mut sim = AgentSim::with_period(n, seed, period);
            let ticks = 1000u32;
            let warm = 100u32;
            let samples = bench_tick(&mut sim, warm, ticks, |s, t| {
                let phase = (t % s.period as u64) as u32;
                for i in 0..s.agents.len() {
                    if s.phase_of[i] == phase {
                        let r = s.decide_idx(i);
                        black_box(r);
                    }
                }
            });
            let avg_due = n as f64 / period as f64;
            print_tick_line(
                "full-scan+filter",
                n,
                period,
                avg_due.round() as usize,
                &samples,
            );
        }

        // 4) 漂移（阶段 2 替身）单独计时
        let mut sim = AgentSim::with_period(n, seed, 1);
        let ticks = 1000u32;
        let samples = bench_tick(&mut sim, 50, ticks, |s, _t| {
            s.drift_all();
            black_box(s.agents[0].needs[0]);
        });
        let st = stats_full(&samples);
        println!(
            "[agent] drift N={n} tick: median={:.2} µs p95={:.2} µs ({:.1} ns/agent)",
            st.median / 1e3,
            st.p95 / 1e3,
            st.median / n as f64
        );
    }
}
