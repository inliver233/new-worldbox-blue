//! Rhai 1.27 基准：同一 think 逻辑、操作数上限、Scope 状态。

use crate::logic::*;
use rhai::{Array, Dynamic, Engine, EvalAltResult, Scope};
use std::hint::black_box;
use std::time::Instant;

const ENGINE: &str = "rhai";

fn build_engine(max_ops: u64) -> Engine {
    let mut e = Engine::new();
    e.set_max_operations(max_ops);
    e
}

fn make_neighbors(x: &RawInput) -> Array {
    let mut nb: Array = Array::with_capacity(16);
    for k in &x[8..24] {
        nb.push(Dynamic::from(*k as i64));
    }
    nb
}

#[inline]
fn call_think(
    engine: &Engine,
    scope: &mut Scope,
    ast: &rhai::AST,
    x: &RawInput,
) -> i64 {
    let nb = make_neighbors(x);
    engine
        .call_fn::<i64>(
            scope,
            ast,
            "think",
            (
                x[0] as i64,
                x[1] as i64,
                x[2] as i64,
                x[3] as i64,
                x[4] as i64,
                x[5] as i64,
                x[6] as i64,
                x[7] as i64,
                nb,
            ),
        )
        .expect("rhai think failed")
}

fn call_simple(engine: &Engine, scope: &mut Scope, ast: &rhai::AST, name: &str) -> i64 {
    engine
        .call_fn::<i64>(scope, ast, name, ())
        .unwrap_or_else(|e| panic!("rhai {name} failed: {e}"))
}

pub fn run(raw: &[RawInput], enc: &[EncInput]) {
    let _ = enc;
    // ---------- 加载 / 创建成本 ----------
    let mut t = Vec::new();
    for _ in 0..20 {
        let t0 = Instant::now();
        let e = build_engine(0);
        t.push(t0.elapsed().as_nanos() as f64 / 1e3);
        black_box(e);
    }
    let engine_new_us = median_f64(&mut t);

    let mut engine0 = build_engine(0);
    let mut t = Vec::new();
    for _ in 0..20 {
        let t0 = Instant::now();
        let ast = engine0.compile(RHAI_SRC).expect("compile rhai");
        t.push(t0.elapsed().as_nanos() as f64 / 1e3);
        black_box(ast);
    }
    let compile_us = median_f64(&mut t);

    let ast0 = engine0.compile(RHAI_SRC).expect("compile rhai");
    let engine50 = build_engine(50_000);
    let ast50 = engine50.compile(RHAI_SRC).expect("compile rhai");

    // Scope（每实例状态载体）创建成本
    let mut t = Vec::new();
    for _ in 0..10_000 {
        let t0 = Instant::now();
        let mut s = Scope::new();
        s.push("mem", 0i64);
        s.push("calls", 0i64);
        s.push("anger", 0i64);
        s.push("last_dir", 0i64);
        t.push(t0.elapsed().as_nanos() as f64);
        black_box(s);
    }
    let scope_new_ns = median_f64(&mut t);

    // 每实例状态内存：10k 个带 4 个 i64 变量的 Scope 常驻
    let mem_before = private_bytes();
    let mut scopes: Vec<Scope> = Vec::with_capacity(10_000);
    for _ in 0..10_000 {
        let mut s = Scope::new();
        s.push("mem", 0i64);
        s.push("calls", 0i64);
        s.push("anger", 0i64);
        s.push("last_dir", 0i64);
        scopes.push(s);
    }
    let mem_after = private_bytes();
    let scope_bytes = mem_after.saturating_sub(mem_before) as f64 / scopes.len() as f64;
    drop(scopes);

    println!("LOAD {ENGINE} engine_new_us={engine_new_us:.2}");
    println!("LOAD {ENGINE} compile_us={compile_us:.2} src_bytes={}", RHAI_SRC.len());
    println!("LOAD {ENGINE} scope4_new_ns={scope_new_ns:.1}");
    println!("MEM {ENGINE} scope4_private_bytes={scope_bytes:.0} (10k scopes, 4 i64 vars)");

    // ---------- 正确性：对全部输入与 Rust 真值比较 ----------
    let mut scope = Scope::new();
    let mut mismatches = 0u64;
    for x in raw.iter() {
        let got = call_think(&engine0, &mut scope, &ast0, x);
        if got != reference_think(x) as i64 {
            mismatches += 1;
        }
    }
    println!(
        "CHECK {ENGINE} think_vs_reference mismatches={mismatches} inputs={}",
        raw.len()
    );

    // ---------- 跨刻状态（Scope 变量）验证 ----------
    {
        let mut sa = Scope::new();
        sa.push("mem", 0i64);
        sa.push("calls", 0i64);
        let mut sb = Scope::new();
        sb.push("mem", 0i64);
        sb.push("calls", 0i64);
        let r1 = engine0.call_fn::<i64>(&mut sa, &ast0, "think_stateful", (10i64,)).unwrap();
        let r2 = engine0.call_fn::<i64>(&mut sa, &ast0, "think_stateful", (10i64,)).unwrap();
        let r3 = engine0.call_fn::<i64>(&mut sa, &ast0, "think_stateful", (10i64,)).unwrap();
        let rb = engine0.call_fn::<i64>(&mut sb, &ast0, "think_stateful", (7i64,)).unwrap();
        let r4 = engine0.call_fn::<i64>(&mut sa, &ast0, "think_stateful", (5i64,)).unwrap();
        let a_mem = sa.get_value::<i64>("mem").unwrap_or(-1);
        let a_calls = sa.get_value::<i64>("calls").unwrap_or(-1);
        let b_mem = sb.get_value::<i64>("mem").unwrap_or(-1);
        let b_calls = sb.get_value::<i64>("calls").unwrap_or(-1);
        let pass = r1 == 10 && r2 == 20 && r3 == 30 && rb == 7 && r4 == 35 && a_mem == 35 && a_calls == 4 && b_mem == 7 && b_calls == 1;
        println!(
            "STATE {ENGINE} scope_vars_persist_pass={pass} a_out=[{r1},{r2},{r3},{r4}] a_mem={a_mem} a_calls={a_calls} b_out=[{rb}] b_mem={b_mem} b_calls={b_calls}"
        );
    }

    // ---------- max_operations 阈值（think 最大消耗操作数；在 8192 条输入上二分） ----------
    let subset = &raw[..8192];
    let mut lo: u64 = 1;
    let mut hi: u64 = 200_000;
    // 先确认 200k 能过
    {
        let e = build_engine(hi);
        let a = e.compile(RHAI_SRC).unwrap();
        let mut s = Scope::new();
        for x in subset {
            let r = e.call_fn::<i64>(&mut s, &a, "think", (x[0] as i64, x[1] as i64, x[2] as i64, x[3] as i64, x[4] as i64, x[5] as i64, x[6] as i64, x[7] as i64, make_neighbors(x)));
            assert!(r.is_ok(), "200k ops not enough: {r:?}");
        }
    }
    while lo < hi {
        let mid = (lo + hi) / 2;
        let e = build_engine(mid);
        let a = e.compile(RHAI_SRC).unwrap();
        let mut s = Scope::new();
        let mut ok = true;
        for x in subset {
            let r = e.call_fn::<i64>(&mut s, &a, "think", (x[0] as i64, x[1] as i64, x[2] as i64, x[3] as i64, x[4] as i64, x[5] as i64, x[6] as i64, x[7] as i64, make_neighbors(x)));
            if r.is_err() {
                ok = false;
                break;
            }
        }
        if ok {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    let think_ops = lo;
    // 验证恰好 max_ops=think_ops 时全量 131072 输入通过、think_ops-1 失败
    let e_exact = build_engine(think_ops);
    let a_exact = e_exact.compile(RHAI_SRC).unwrap();
    let mut s = Scope::new();
    let mut fails_exact = 0u64;
    for x in raw.iter() {
        let r = e_exact.call_fn::<i64>(&mut s, &a_exact, "think", (x[0] as i64, x[1] as i64, x[2] as i64, x[3] as i64, x[4] as i64, x[5] as i64, x[6] as i64, x[7] as i64, make_neighbors(x)));
        if r.is_err() { fails_exact += 1; }
    }
    let e_less = build_engine(think_ops - 1);
    let a_less = e_less.compile(RHAI_SRC).unwrap();
    let mut s = Scope::new();
    let mut fails_less = 0u64;
    for x in raw.iter() {
        let r = e_less.call_fn::<i64>(&mut s, &a_less, "think", (x[0] as i64, x[1] as i64, x[2] as i64, x[3] as i64, x[4] as i64, x[5] as i64, x[6] as i64, x[7] as i64, make_neighbors(x)));
        if r.is_err() { fails_less += 1; }
    }
    println!(
        "LIMIT {ENGINE} think_max_ops={think_ops} (min max_operations where all inputs pass; fails@exact={fails_exact} fails@exact-1={fails_less})"
    );

    // ---------- 超限行为与耗时：spin 在不同 max_operations 下 ----------
    for &limit in &[10_000u64, 50_000u64] {
        let e = build_engine(limit);
        let a = e.compile(RHAI_SRC).unwrap();
        let mut s = Scope::new();
        let mut us = Vec::new();
        let mut kinds = std::collections::BTreeSet::new();
        for _ in 0..20 {
            let t0 = Instant::now();
            let r = e.call_fn::<i64>(&mut s, &a, "spin", ());
            us.push(t0.elapsed().as_nanos() as f64 / 1e3);
            match r {
                Err(err) => {
                    kinds.insert(match *err {
                        EvalAltResult::ErrorTooManyOperations(..) => "ErrorTooManyOperations",
                        _ => "OtherError",
                    });
                }
                Ok(v) => {
                    kinds.insert("Ok(no abort)");
                    black_box(v);
                }
            }
        }
        println!(
            "LIMIT {ENGINE} spin max_operations={limit} err={:?} median_us={:.1} iters=20",
            kinds, median_f64(&mut us)
        );
    }
    // think 在 max_operations=10k/50k 下是否超限
    for &(limit, ref achk) in &[(10_000u64, 0u32), (50_000u64, 0u32)] {
        let _ = achk;
        let e = build_engine(limit);
        let a = e.compile(RHAI_SRC).unwrap();
        let mut s = Scope::new();
        let mut errs = 0u64;
        for x in raw.iter() {
            let r = e.call_fn::<i64>(&mut s, &a, "think", (x[0] as i64, x[1] as i64, x[2] as i64, x[3] as i64, x[4] as i64, x[5] as i64, x[6] as i64, x[7] as i64, make_neighbors(x)));
            if r.is_err() { errs += 1; }
        }
        println!("LIMIT {ENGINE} think max_operations={limit} errors={errs} inputs={}", raw.len());
    }

    // ---------- 单次调用延迟 ----------
    let cases: &[(&str, &Engine, &rhai::AST, bool)] = &[
        ("think(ops=0)", &engine0, &ast0, true),
        ("think(ops=50000)", &engine50, &ast50, true),
        ("nop", &engine0, &ast0, false),
    ];
    for (mode, engine, ast, is_think) in cases {
        let mut scope = Scope::new();
        for &(n, reps) in &[(100usize, 20usize), (1_000, 10), (10_000, 5), (100_000, 3)] {
            let (mean_ns, _chk) = measure_mean_ns(n, reps, |idx| {
                let x = &raw[idx & INPUT_MASK];
                if *is_think {
                    call_think(engine, &mut scope, ast, x)
                } else {
                    call_simple(engine, &mut scope, ast, "nop")
                }
            });
            println!("CALL {ENGINE} mode={mode} n={n} mean_ns={mean_ns:.1} reps={reps}");
        }
        let d = measure_dist(10_000, |idx| {
            let x = &raw[idx & INPUT_MASK];
            if *is_think {
                call_think(engine, &mut scope, ast, x)
            } else {
                call_simple(engine, &mut scope, ast, "nop")
            }
        });
        println!(
            "DIST {ENGINE} mode={mode} samples=10000 min_ns={:.0} median_ns={:.0} p95_ns={:.0} p99_ns={:.0} max_ns={:.0}",
            d.min_ns, d.median_ns, d.p95_ns, d.p99_ns, d.max_ns
        );
    }

    // ---------- 每 tick 批量模拟 ----------
    let batch_cases: &[(&str, &Engine, &rhai::AST)] = &[
        ("think(ops=0)", &engine0, &ast0),
        ("think(ops=50000)", &engine50, &ast50),
    ];
    for (mode, engine, ast) in batch_cases {
        let mut scope = Scope::new();
        for &(n, ticks) in &[(100usize, 1000usize), (1_000, 300), (4_000, 100)] {
            let (med, p95, p99, _chk) = measure_batch(n, ticks, |idx| {
                let x = &raw[idx & INPUT_MASK];
                call_think(engine, &mut scope, ast, x)
            });
            println!(
                "BATCH {ENGINE} mode={mode} n_per_tick={n} ticks={ticks} median_ms={med:.4} p95_ms={p95:.4} p99_ms={p99:.4} pct_of_4ms={:.2}",
                med / 4.0 * 100.0
            );
        }
    }
}
