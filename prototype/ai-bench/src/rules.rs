//! 数据驱动 Job/规则表与倒排索引（05 §4/§5、06 §4、20 章规则 DSL 简化版）。
//!
//! 规则 = `on(事件) / when(条件) / then(动作) / priority / weight / cooldown / tags`；
//! 128 条规则以 `const` 表给出（`RULES_128`，编译期生成，等价于简化 RON 表）；
//! 倒排索引 = `event×tag` 位集（`event_any[ev]` + `postings[ev][tag]`，u64 位集，支持 ≤4096 条规则）。
//! 查询：事件 ev + 主体标签掩码 → 位集并集（候选）→ `when` 条件过滤 → 取 (priority, weight, id) 最优。
//! 对照：暴力扫描全表；规模 128 / 1024 / 4096 条规则；N=2000 每 tick 2000 次查询 vs 4u 0.30 ms 预算。

use std::hint::black_box;
use std::time::Instant;

use crate::rng::{derive_seed, splitmix64, WorldSeed};
use crate::util::stats_full;

pub const N_EVENTS: usize = 16;
pub const N_TAGS: usize = 16;
pub const MAX_WORDS: usize = 64; // 最多 4096 条规则
const SALT_RULES: u64 = 0x5255_4C45_5300_0003;
const SYS_RULES: u16 = 0x0030;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    pub on: u8,        // 事件种类 0..16
    pub tags_req: u16, // 主体必须包含的标签位（全部满足）
    pub need_idx: u8,  // 0..6；0xFF = 无需求条件
    pub need_thr: u16, // needs[need_idx] >= thr
    pub flag_req: u16, // flags 必须包含
    pub flag_ban: u16, // flags 不得包含
    pub dist_max: u16, // 0 = 无距离条件；否则 dist <= dist_max
    pub cooldown: u16, // tick；0 = 无冷却（elapsed >= cooldown 才可触发）
    pub then: u16,     // 动作 id
    pub priority: u8,  // 0..=9
    pub weight: u16,   // 权重（Q12/千分比，用于平局与加权）
    pub tags: u16,     // 规则自身标签
}

impl Rule {
    pub const ZERO: Rule = Rule {
        on: 0,
        tags_req: 0,
        need_idx: 0xFF,
        need_thr: 0,
        flag_req: 0,
        flag_ban: 0,
        dist_max: 0,
        cooldown: 0,
        then: 0,
        priority: 0,
        weight: 0,
        tags: 0,
    };
}

#[inline]
const fn gen_rule(i: usize) -> Rule {
    let on = (i % N_EVENTS) as u8;
    let k = i / N_EVENTS;
    let t1 = (i * 7 + 3) % N_TAGS;
    let t2 = (i * 5 + 11) % N_TAGS;
    let mut tags_req = 1u16 << t1;
    // 约 2/3 的规则要求 2 个标签（更稀疏、更贴近“按标签展开”后的规则）
    if k % 3 != 0 && t2 != t1 {
        tags_req |= 1u16 << t2;
    }
    let need_idx = if i % 5 == 4 {
        0xFF
    } else {
        ((i * 3 + 1) % 6) as u8
    };
    let need_thr = (180 + (i * 137) % 520) as u16;
    let flag_req = if i % 6 == 0 {
        1u16 << (i % 8)
    } else {
        0
    };
    let flag_ban = if i % 7 == 0 {
        1u16 << ((i + 3) % 8)
    } else {
        0
    };
    let dist_max = if i % 3 == 0 {
        0
    } else {
        (8 + (i * 7) % 56) as u16
    };
    let cooldown = [0u16, 5, 10, 40, 60, 100][i % 6];
    let priority = (i % 5) as u8;
    let weight = (512 + (i * 97) % 3000) as u16;
    let tags = (1u16 << (i % N_TAGS)) | (1u16 << ((i * 5 + 3) % N_TAGS));
    let then = ((i * 11) % 64) as u16;
    Rule {
        on,
        tags_req,
        need_idx,
        need_thr,
        flag_req,
        flag_ban,
        dist_max,
        cooldown,
        then,
        priority,
        weight,
        tags,
    }
}

const fn make_rules<const N: usize>() -> [Rule; N] {
    let mut out = [Rule::ZERO; N];
    let mut i = 0usize;
    while i < N {
        out[i] = gen_rule(i);
        i += 1;
    }
    out
}

/// 128 条规则 const 表（简化 RON 表；编译期生成）。
pub const RULES_128: [Rule; 128] = make_rules::<128>();

pub fn generate_rules(n: usize) -> Vec<Rule> {
    (0..n).map(gen_rule).collect()
}

#[derive(Copy, Clone, Debug)]
pub struct Subject {
    pub tags: u16,
    pub needs: [u16; 6],
    pub flags: u16,
    pub dist: u16,
    pub last_action_tick: u32,
}

#[derive(Copy, Clone, Debug, Default)]
pub struct QueryResult {
    pub cand: u32,
    pub eval: u32,
    pub hits: u32,
    pub best_rule: u16, // u16::MAX = 无命中
}

#[inline]
fn when_ok(r: &Rule, s: &Subject, tick: u32) -> bool {
    if r.tags_req & !s.tags != 0 {
        return false;
    }
    if r.need_idx != 0xFF && s.needs[r.need_idx as usize] < r.need_thr {
        return false;
    }
    if s.flags & r.flag_req != r.flag_req {
        return false;
    }
    if s.flags & r.flag_ban != 0 {
        return false;
    }
    if r.dist_max != 0 && s.dist > r.dist_max {
        return false;
    }
    if r.cooldown != 0 && tick.wrapping_sub(s.last_action_tick) < r.cooldown as u32 {
        return false;
    }
    true
}

#[inline]
fn better(a: &Rule, a_id: usize, b: &Rule, b_id: usize) -> bool {
    if a.priority != b.priority {
        a.priority > b.priority
    } else if a.weight != b.weight {
        a.weight > b.weight
    } else {
        a_id < b_id
    }
}

pub struct RuleIndex {
    pub rules: Vec<Rule>,
    pub words: usize,
    pub event_any: Vec<u64>, // [event][word]
    pub postings: Vec<u64>,  // [event][tag][word]
    pub build_ns: u128,
}

impl RuleIndex {
    pub fn build(rules: Vec<Rule>) -> Self {
        let t0 = Instant::now();
        let n = rules.len();
        let words = n.div_ceil(64);
        assert!(words <= MAX_WORDS, "rules exceed {MAX_WORDS} words");
        let mut event_any = vec![0u64; N_EVENTS * words];
        let mut postings = vec![0u64; N_EVENTS * N_TAGS * words];
        for (i, r) in rules.iter().enumerate() {
            let ev = r.on as usize;
            let w = i / 64;
            let b = 1u64 << (i % 64);
            if r.tags_req == 0 {
                event_any[ev * words + w] |= b;
            } else {
                let mut tm = r.tags_req;
                while tm != 0 {
                    let t = tm.trailing_zeros() as usize;
                    tm &= tm - 1;
                    postings[(ev * N_TAGS + t) * words + w] |= b;
                }
            }
        }
        let build_ns = t0.elapsed().as_nanos();
        RuleIndex {
            rules,
            words,
            event_any,
            postings,
            build_ns,
        }
    }

    pub fn index_bytes(&self) -> usize {
        (self.event_any.len() + self.postings.len()) * 8
    }

    #[inline]
    pub fn query(&self, ev: u8, s: &Subject, tick: u32) -> QueryResult {
        let w = self.words;
        let evt = ev as usize;
        let mut cand = [0u64; MAX_WORDS];
        let base = evt * w;
        for k in 0..w {
            cand[k] = self.event_any[base + k];
        }
        let mut tm = s.tags;
        while tm != 0 {
            let t = tm.trailing_zeros() as usize;
            tm &= tm - 1;
            let off = (evt * N_TAGS + t) * w;
            for k in 0..w {
                cand[k] |= self.postings[off + k];
            }
        }
        let mut res = QueryResult {
            best_rule: u16::MAX,
            ..QueryResult::default()
        };
        let mut best_id = usize::MAX;
        for k in 0..w {
            let mut bits = cand[k];
            while bits != 0 {
                let b = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                res.cand += 1;
                res.eval += 1;
                let rid = k * 64 + b;
                let r = &self.rules[rid];
                if when_ok(r, s, tick) {
                    res.hits += 1;
                    if best_id == usize::MAX || better(r, rid, &self.rules[best_id], best_id) {
                        best_id = rid;
                        res.best_rule = rid as u16;
                    }
                }
            }
        }
        res
    }

    pub fn query_bruteforce(&self, ev: u8, s: &Subject, tick: u32) -> QueryResult {
        let mut res = QueryResult {
            best_rule: u16::MAX,
            ..QueryResult::default()
        };
        let mut best_id = usize::MAX;
        for (rid, r) in self.rules.iter().enumerate() {
            if r.on != ev {
                continue;
            }
            res.cand += 1;
            res.eval += 1;
            if when_ok(r, s, tick) {
                res.hits += 1;
                if best_id == usize::MAX || better(r, rid, &self.rules[best_id], best_id) {
                    best_id = rid;
                    res.best_rule = rid as u16;
                }
            }
        }
        res
    }
}

/// 生成一个确定性主体（2–3 个标签位、6 项需求、随机标志/距离/冷却相位）。
#[inline]
pub fn make_subject(seed: WorldSeed, q: u64, tick: u32, ev_override: Option<u8>) -> (u8, Subject) {
    let h = derive_seed(seed, SYS_RULES, q, tick as u64, SALT_RULES);
    let h2 = splitmix64(h ^ 0xA5A5_5A5A_1234_5678);
    let mut tags = 1u16 << ((h2 & 15) as u16);
    tags |= 1u16 << (((h2 >> 4) & 15) as u16);
    if h2 & 0x100 != 0 {
        tags |= 1u16 << (((h2 >> 8) & 15) as u16);
    }
    let mut needs = [0u16; 6];
    for k in 0..6 {
        needs[k] = (((h2 >> (12 + k * 8)) & 0xFF) * 4).min(1000) as u16;
    }
    let flags = ((h2 >> 60) & 0xFF) as u16;
    let dist = ((h2 >> 52) & 63) as u16;
    let last_action_tick = tick.wrapping_sub(((h2 >> 28) % 200) as u32);
    let ev = ev_override.unwrap_or((h & 15) as u8);
    (
        ev,
        Subject {
            tags,
            needs,
            flags,
            dist,
            last_action_tick,
        },
    )
}

fn bench_queries(
    index: &RuleIndex,
    seed: WorldSeed,
    qcount: usize,
    tick: u32,
) -> (Vec<f64>, Vec<QueryResult>, QueryResult, u128) {
    let mut per_event = Vec::with_capacity(N_EVENTS);
    let mut per_event_res = Vec::with_capacity(N_EVENTS);
    let mut total = QueryResult::default();
    let mut time_ns = 0u128;
    for ev in 0..N_EVENTS as u8 {
        let mut ev_res = QueryResult::default();
        let t0 = Instant::now();
        for q in 0..qcount {
            let (_, s) = make_subject(seed, (ev as u64) << 32 | q as u64, tick, Some(ev));
            let r = index.query(ev, &s, tick);
            black_box(r.best_rule);
            ev_res.cand += r.cand;
            ev_res.eval += r.eval;
            ev_res.hits += r.hits;
        }
        let dt = t0.elapsed().as_nanos();
        time_ns += dt;
        per_event.push(dt as f64 / qcount as f64);
        total.cand += ev_res.cand;
        total.eval += ev_res.eval;
        total.hits += ev_res.hits;
        per_event_res.push(ev_res);
    }
    (per_event, per_event_res, total, time_ns)
}

pub fn run() {
    let seed = WorldSeed(0x5EED_A1BE_0000_0002);
    println!("## rules：数据驱动规则表 + event×tag 位集倒排索引（128 条 const 规则；规模 128/1024/4096）");

    // --- 128 条 const 规则 ---
    let index = RuleIndex::build(RULES_128.to_vec());
    let qcount = 1000usize;
    let tick = 500u32;
    println!(
        "[rules] build: rules={} words={} index_bytes={} B build_time={} ns ({} µs)",
        index.rules.len(),
        index.words,
        index.index_bytes(),
        index.build_ns,
        index.build_ns / 1000
    );

    let (per_event, per_event_res, total, time_ns) = bench_queries(&index, seed, qcount, tick);
    let nq = (N_EVENTS * qcount) as f64;
    let ns_per_query = time_ns as f64 / nq;
    let avg_cand = total.cand as f64 / nq;
    let avg_eval = total.eval as f64 / nq;
    let avg_hits = total.hits as f64 / nq;
    let ns_per_rule = time_ns as f64 / total.eval.max(1) as f64;
    println!(
        "[rules] 128 条索引查询（{N_EVENTS} 事件 × {qcount} 主体 = {nq:.0} 次）: {:.1} ns/query | 候选/查询={:.2} 评估/查询={:.2} 命中/查询={:.3} | {:.1} ns/规则评估",
        ns_per_query, avg_cand, avg_eval, avg_hits, ns_per_rule
    );
    for ev in 0..N_EVENTS {
        let r = per_event_res[ev];
        let q = qcount as f64;
        println!(
            "[rules]   ev={ev:02}: {:.1} ns/query | 候选={:.2} 评估={:.2} 命中={:.3}",
            per_event[ev],
            r.cand as f64 / q,
            r.eval as f64 / q,
            r.hits as f64 / q
        );
    }

    // --- 暴力扫描对照 ---
    let t0 = Instant::now();
    let mut bf_hits = 0u64;
    for ev in 0..N_EVENTS as u8 {
        for q in 0..qcount {
            let (_, s) = make_subject(seed, (ev as u64) << 32 | q as u64, tick, Some(ev));
            let r = index.query_bruteforce(ev, &s, tick);
            black_box(r.best_rule);
            bf_hits += r.hits as u64;
        }
    }
    let bf_ns = t0.elapsed().as_nanos() as f64 / nq;
    println!(
        "[rules] 128 条暴力扫描对照: {:.1} ns/query（命中合计 {bf_hits}）| 索引加速 {:.1}x",
        bf_ns,
        bf_ns / ns_per_query
    );

    // --- N=2000 每 tick 查询总耗时 ---
    for &queries_per_tick in &[2000usize, 500usize] {
        let ticks = 300u32;
        let warm = 30u32;
        let mut samples = Vec::with_capacity(ticks as usize);
        for t in warm..(warm + ticks) {
            let start = Instant::now();
            for q in 0..queries_per_tick {
                let (ev, s) = make_subject(seed, q as u64, t, None);
                let r = index.query(ev, &s, t);
                black_box(r.best_rule);
            }
            samples.push(start.elapsed().as_nanos() as f64);
        }
        let st = stats_full(&samples);
        let pct = st.median / 300_000.0 * 100.0;
        println!(
            "[rules] N=2000 每 tick {queries_per_tick} 次查询: median={:.2} µs p95={:.2} µs p99={:.2} µs | {:.1} ns/query | vs 4u 0.30ms: {:.1}%（差 {:.1} µs，{:.2}x 预算）",
            st.median / 1e3,
            st.p95 / 1e3,
            st.p99 / 1e3,
            st.median / queries_per_tick as f64,
            pct,
            (st.median - 300_000.0) / 1e3,
            st.median / 300_000.0
        );
    }

    // --- 规模扩展：1024 / 4096 条规则 ---
    for &nrules in &[1024usize, 4096usize] {
        let idx = RuleIndex::build(generate_rules(nrules));
        let qn = 200usize;
        let (_, _, tot, ns) = bench_queries(&idx, seed, qn, tick);
        let nq2 = (N_EVENTS * qn) as f64;
        let per_q = ns as f64 / nq2;
        // 暴力扫描对照（同批查询）
        let t0 = Instant::now();
        let mut bf = 0u64;
        for ev in 0..N_EVENTS as u8 {
            for q in 0..qn {
                let (_, s) = make_subject(seed, (ev as u64) << 32 | q as u64, tick, Some(ev));
                let r = idx.query_bruteforce(ev, &s, tick);
                black_box(r.best_rule);
                bf += r.hits as u64;
            }
        }
        let bf_per_q = t0.elapsed().as_nanos() as f64 / nq2;
        println!(
            "[rules] 规模 {nrules} 条: words={} index_bytes={} B build={:.1} µs | 索引 {:.1} ns/query vs 暴力 {:.1} ns/query（{:.1}x，暴力命中 {bf}）| 候选/查询={:.2} 评估/查询={:.2} 命中/查询={:.3} | {:.1} ns/规则评估 | 2000 次/tick 外推 {:.1} µs",
            idx.words,
            idx.index_bytes(),
            idx.build_ns as f64 / 1e3,
            per_q,
            bf_per_q,
            bf_per_q / per_q,
            tot.cand as f64 / nq2,
            tot.eval as f64 / nq2,
            tot.hits as f64 / nq2,
            ns as f64 / tot.eval.max(1) as f64,
            per_q * 2000.0 / 1e3
        );
    }
}
