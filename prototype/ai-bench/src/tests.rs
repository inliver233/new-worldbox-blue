//! 单元测试：确定性/正确性/不变量（`cargo test --release`）。

use crate::agent::{pick_best, AgentSim, N_CAND};
use crate::jobs::{ClaimReq, JobBoard, NO_SLOT};
use crate::life::{Fenwick, MacroLife, NamedLife};
use crate::rng::{derive_seed, splitmix64, Rng, WorldSeed};
use crate::rules::{generate_rules, make_subject, RuleIndex, RULES_128};
use crate::wheel::{due_loop, verify_wheel_order, FreqBitmap, TimeWheel, SYS_SPECS};
use crate::world::World;

#[test]
fn rng_derive_seed_and_stream() {
    let seed = WorldSeed(42);
    let a = derive_seed(seed, 0x0030, 7, 100, 0xABCD);
    assert_eq!(a, derive_seed(seed, 0x0030, 7, 100, 0xABCD));
    assert_ne!(a, derive_seed(seed, 0x0031, 7, 100, 0xABCD));
    assert_ne!(a, derive_seed(seed, 0x0030, 8, 100, 0xABCD));
    assert_ne!(a, derive_seed(seed, 0x0030, 7, 101, 0xABCD));
    assert_ne!(a, derive_seed(seed, 0x0030, 7, 100, 0xABCE));
    assert_eq!(splitmix64(0), 0xE220_A839_7B1D_CDAF);
    let mut r1 = Rng::new(seed, 0x0030, 7, 100, 0xABCD);
    let mut r2 = Rng::new(seed, 0x0030, 7, 100, 0xABCD);
    for _ in 0..1000 {
        let x = r1.below(1000);
        assert!(x < 1000);
        assert_eq!(x, r2.below(1000));
    }
    assert_eq!(r1.below(0), 0);
}

#[test]
fn utility_tiebreak_and_determinism() {
    // 平局：同分取候选 id 小者
    assert_eq!(pick_best(&[5, 9, 9, 3, 9, 1, 0, 2]), (1, 9));
    assert_eq!(pick_best(&[7; N_CAND]), (0, 7));
    assert_eq!(pick_best(&[-1, -1, -2, -1, -3, -4, -5, -6]), (0, -1));

    let seed = WorldSeed(7);
    let mut a = AgentSim::with_period(200, seed, 5);
    let mut b = AgentSim::with_period(200, seed, 5);
    for t in 0..500u64 {
        a.drift_all();
        b.drift_all();
        let ph = (t % 5) as usize;
        let la = a.groups[ph].clone();
        let lb = b.groups[ph].clone();
        assert_eq!(la, lb);
        for idx in la {
            let ra = a.decide_idx(idx as usize);
            let rb = b.decide_idx(idx as usize);
            assert_eq!(ra, rb);
        }
    }
    assert_eq!(a.agents[0].needs, b.agents[0].needs);
    assert_eq!(a.agents[0].current, b.agents[0].current);
    assert_eq!(a.total_decisions, b.total_decisions);
    // 相位分组完备且互斥
    let mut seen = vec![0u32; 200];
    for g in &a.groups {
        for &i in g {
            seen[i as usize] += 1;
        }
    }
    assert!(seen.iter().all(|&c| c == 1));
}

#[test]
fn rules_index_matches_bruteforce() {
    assert_eq!(RULES_128.len(), 128);
    let idx = RuleIndex::build(RULES_128.to_vec());
    let seed = WorldSeed(11);
    let mut hits = 0u64;
    for ev in 0..16u8 {
        for q in 0..300u64 {
            let (_, s) = make_subject(seed, (ev as u64) << 32 | q, 1000, Some(ev));
            let a = idx.query(ev, &s, 1000);
            let b = idx.query_bruteforce(ev, &s, 1000);
            // 索引候选是暴力“on==ev”集合的子集（标签不交的规则被索引提前排除）；
            // 命中数与最优规则必须完全一致。
            assert!(a.cand <= b.cand, "ev={ev} q={q}");
            assert_eq!(a.cand, a.eval);
            assert_eq!(
                (a.hits, a.best_rule),
                (b.hits, b.best_rule),
                "ev={ev} q={q}"
            );
            hits += a.hits as u64;
        }
    }
    assert!(hits > 0, "expected some rule hits");
    // 1024 规则规模也能与暴力一致
    let idx2 = RuleIndex::build(generate_rules(1024));
    for q in 0..100u64 {
        let (ev, s) = make_subject(seed, q, 77, None);
        let a = idx2.query(ev, &s, 77);
        let b = idx2.query_bruteforce(ev, &s, 77);
        assert!(a.cand <= b.cand);
        assert_eq!((a.hits, a.best_rule), (b.hits, b.best_rule));
    }
}

#[test]
fn jobs_claim_tiebreak_invariants_and_determinism() {
    let seed = WorldSeed(21);
    let mut b = JobBoard::new(64, seed);
    // 平局：同分 stable_id 小者胜；低分落败
    let slot = 0u16;
    let mut reqs = vec![
        ClaimReq {
            agent: 9,
            slot,
            dist: 5,
            score: 1000,
        },
        ClaimReq {
            agent: 3,
            slot,
            dist: 5,
            score: 1000,
        },
        ClaimReq {
            agent: 7,
            slot,
            dist: 1,
            score: 999,
        },
    ];
    let assigned = b.adjudicate(&mut reqs, 10);
    assert_eq!(assigned, 1);
    assert_eq!(b.slots[slot as usize].holder, 3);
    assert_eq!(b.contended, 2);
    // find_slot == find_slot_direct（含已占用槽）
    for i in 0..200u64 {
        let h = splitmix64(seed.0 ^ i);
        let pos = ((((h >> 16) & 1023) as u32) << 10) | ((h & 1023) as u32);
        let x = b.find_slot(pos).map(|(s, d, _)| (s, d));
        let y = b.find_slot_direct(pos);
        assert_eq!(x, y, "pos={pos}");
    }
    // 两实例 300 tick 确定性 + 不变量
    let run = |seed: WorldSeed| -> (u64, u64) {
        let mut b = JobBoard::new(64, seed);
        let mut reqs = Vec::new();
        for t in 0..300u32 {
            reqs.clear();
            for i in 0..64u32 {
                if i % 4 != t % 4 {
                    continue;
                }
                if b.agent_slot[i as usize] != NO_SLOT {
                    continue;
                }
                let h = splitmix64(seed.0 ^ i as u64);
                let pos = ((((h >> 16) & 1023) as u32) << 10) | ((h & 1023) as u32);
                if let Some(r) = b.make_request(i, pos, (i % 3) as u8, (i % 5) as i16, t) {
                    reqs.push(r);
                }
            }
            b.adjudicate(&mut reqs, t);
            b.release_due(t);
        }
        b.check_invariants().unwrap();
        (b.state_hash(), b.claims)
    };
    let r1 = run(seed);
    let r2 = run(seed);
    assert_eq!(r1, r2);
    assert!(r1.1 > 0);
    let r3 = run(WorldSeed(seed.0 ^ 1));
    assert_ne!(r1.0, r3.0);
}

#[test]
fn wheel_order_overflow_and_steady_state() {
    let seed = WorldSeed(31);
    let (ok, popped, migrated, _) = verify_wheel_order(seed);
    assert!(ok);
    assert_eq!(popped, 10_000);
    assert!(migrated > 0);

    // 基本推进与全序（含溢出表迁回）
    let mut w = TimeWheel::new();
    w.schedule(3, 2, 30);
    w.schedule(3, 1, 31);
    w.schedule(1, 5, 10);
    w.schedule(5000, 0, 50);
    let mut out = Vec::new();
    let mut got = Vec::new();
    for _ in 0..5002 {
        out.clear();
        w.advance(&mut out);
        got.extend_from_slice(&out);
    }
    let keys: Vec<(u64, u8, u32)> = got.iter().map(|o| (o.due, o.category, o.payload)).collect();
    assert_eq!(keys, vec![(1, 5, 10), (3, 1, 31), (3, 2, 30), (5000, 0, 50)]);
    assert_eq!(w.pending, 0);
    assert_eq!(w.popped, 4);

    // 稳态 churn 保持 pending
    let mut w = TimeWheel::new();
    for i in 0..1000u64 {
        w.schedule(1 + (i * 4096 / 1000), (i & 3) as u8, i as u32);
    }
    let mut out = Vec::new();
    for _ in 0..4096 {
        out.clear();
        w.advance(&mut out);
        for op in out.iter() {
            let due = w.now + 1 + (op.payload as u64 % 64);
            w.schedule(due, op.category, op.payload);
        }
    }
    assert_eq!(w.pending, 1000);
    assert_eq!(w.popped, w.scheduled - 1000);
}

#[test]
fn freq_bitmap_matches_loop() {
    let bmp = FreqBitmap::new(&SYS_SPECS);
    assert_eq!(bmp.window, 12_000);
    assert!(SYS_SPECS.len() >= 20);
    let mut a = Vec::new();
    let mut b = Vec::new();
    for t in 0..24_000u64 {
        due_loop(&SYS_SPECS, t, &mut a);
        b.clear();
        let mut m = bmp.due_mask(t);
        while m != 0 {
            let bit = m.trailing_zeros() as usize;
            m &= m - 1;
            b.push(SYS_SPECS[bit].sys);
        }
        assert_eq!(a, b, "tick {t}");
    }
}

#[test]
fn fenwick_lower_bound_matches_bruteforce() {
    let weights: Vec<i64> = (0..1000).map(|i| 1 + ((i * 37) % 29) as i64).collect();
    let f = Fenwick::build(&weights);
    let total: i64 = weights.iter().sum();
    assert_eq!(f.total(), total);
    let mut rng = Rng::new(WorldSeed(1), 1, 2, 3, 4);
    for _ in 0..5000 {
        let r = rng.below(total as u64) as i64;
        let idx = f.lower_bound(r);
        let mut acc = 0i64;
        let mut expect = weights.len() - 1;
        for (i, w) in weights.iter().enumerate() {
            acc += *w;
            if r < acc {
                expect = i;
                break;
            }
        }
        assert_eq!(idx, expect, "r={r}");
        assert_eq!(f.prefix(idx), weights[..idx].iter().sum::<i64>());
    }
}

#[test]
fn macro_life_determinism_and_conservation() {
    let seed = WorldSeed(41);
    let mut a = MacroLife::new(500, seed);
    let mut b = MacroLife::new(500, seed);
    for t in 0..400u64 {
        a.step(t, 50, seed);
        b.step(t, 50, seed);
    }
    assert_eq!(a.state_hash(), b.state_hash());
    assert_eq!(a.population(), a.pop0 + a.births - a.deaths);
    assert!(a.events > 0);
    let mut c = MacroLife::new(500, WorldSeed(seed.0 ^ 1));
    for t in 0..400u64 {
        c.step(t, 50, WorldSeed(seed.0 ^ 1));
    }
    assert_ne!(a.state_hash(), c.state_hash());
}

#[test]
fn named_life_determinism_and_events() {
    let seed = WorldSeed(51);
    let run = |seed: WorldSeed| -> (u64, u64) {
        let mut n = NamedLife::new(300, seed);
        for t in 0..1000u32 {
            let phase = (t % 100) as u16;
            for pid in 0..300 {
                if n.phase[pid] == phase {
                    n.evaluate_person(pid, t, seed);
                }
            }
        }
        (n.state_hash(), n.total_events)
    };
    let a = run(seed);
    let b = run(seed);
    assert_eq!(a, b);
    assert!(a.1 > 0, "expected some life events");
    let c = run(WorldSeed(seed.0 ^ 1));
    assert_ne!(a.0, c.0);
}

#[test]
fn world_dual_instance_determinism_and_phase_order() {
    let seed = WorldSeed(61);
    let mut a = World::new(seed);
    let mut b = World::new(seed);
    for t in 0..200u64 {
        a.step();
        b.step();
        assert_eq!(a.phase_trace, vec![1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(
            a.state_hash.to_le_bytes(),
            b.state_hash.to_le_bytes(),
            "tick {t}"
        );
    }
    assert_eq!(a.rolling_hash, b.rolling_hash);
    assert!(a.counters.decisions > 0);
    assert!(a.counters.claims > 0);
    assert!(a.life.events > 0);
    a.jobs.check_invariants().unwrap();
    let mut c = World::new(WorldSeed(seed.0 ^ 1));
    for _ in 0..200 {
        c.step();
    }
    assert_ne!(a.state_hash, c.state_hash);
}

