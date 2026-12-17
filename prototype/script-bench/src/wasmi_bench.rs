//! wasmi 2.0.6（纯 Rust 解释器）基准：同一 WAT 模块、燃料计量、每实例 Store/Instance。

use crate::logic::*;
use std::hint::black_box;
use std::time::Instant;
use wasmi::{Config, Engine, Linker, Module, Store, TrapCode, TypedFunc};

const ENGINE: &str = "wasmi";
const CALL_FUEL_LIMIT: u64 = 20_000;

struct Inst {
    store: Store<()>,
    think: TypedFunc<i32, i32>,
    nop: TypedFunc<(), i32>,
    spin: TypedFunc<(), i32>,
    memory: wasmi::Memory,
}

fn make_engine(consume_fuel: bool) -> Engine {
    let mut cfg = Config::default();
    cfg.consume_fuel(consume_fuel);
    cfg.floats(false); // 禁用浮点指令：示例只用 i32 整数/定点
    Engine::new(&cfg)
}

fn instantiate(engine: &Engine, module: &Module, linker: &Linker<()>) -> Inst {
    let mut store = Store::new(engine, ());
    let inst = linker
        .instantiate_and_start(&mut store, module)
        .expect("wasmi instantiate");
    let memory = inst.get_memory(&store, "memory").expect("memory export");
    let think = inst
        .get_typed_func::<i32, i32>(&store, "think")
        .expect("think export");
    let nop = inst
        .get_typed_func::<(), i32>(&store, "nop")
        .expect("nop export");
    let spin = inst
        .get_typed_func::<(), i32>(&store, "spin")
        .expect("spin export");
    Inst {
        store,
        think,
        nop,
        spin,
        memory,
    }
}

#[inline]
fn call_think_nofuel(inst: &mut Inst, enc: &EncInput) -> i64 {
    inst.memory.write(&mut inst.store, 0, enc).unwrap();
    inst.think.call(&mut inst.store, 0).unwrap() as i64
}

#[inline]
fn call_think_fuel_fixed(inst: &mut Inst, enc: &EncInput) -> i64 {
    inst.memory.write(&mut inst.store, 0, enc).unwrap();
    inst.think.call(&mut inst.store, 0).unwrap() as i64
}

#[inline]
fn call_think_fuel_reset(inst: &mut Inst, enc: &EncInput) -> i64 {
    inst.store.set_fuel(CALL_FUEL_LIMIT).unwrap();
    inst.memory.write(&mut inst.store, 0, enc).unwrap();
    let r = inst.think.call(&mut inst.store, 0).unwrap() as i64;
    let _left = inst.store.get_fuel().unwrap();
    r
}

pub fn run(raw: &[RawInput], enc: &[EncInput]) {
    // ---------- 加载 / 编译 / 实例化成本 ----------
    let wasm: Vec<u8> = wat::parse_str(WAT_SRC).expect("wat parse");
    println!("LOAD {ENGINE} wasm_bytes={}", wasm.len());

    let mut t = Vec::new();
    for _ in 0..10 {
        let t0 = Instant::now();
        let e = make_engine(true);
        t.push(t0.elapsed().as_nanos() as f64 / 1e3);
        black_box(e);
    }
    let engine_new_us = median_f64(&mut t);

    let engine_fuel = make_engine(true);
    let engine_nofuel = make_engine(false);
    let mut t = Vec::new();
    let mut first_compile_us = 0.0;
    for i in 0..10 {
        let t0 = Instant::now();
        let m = Module::new(&engine_fuel, &wasm).expect("module compile");
        let us = t0.elapsed().as_nanos() as f64 / 1e3;
        if i == 0 {
            first_compile_us = us;
        }
        t.push(us);
        black_box(m);
    }
    let compile_us = median_f64(&mut t);
    let module = Module::new(&engine_fuel, &wasm).expect("module compile");
    let module_nf = Module::new(&engine_nofuel, &wasm).expect("module compile");
    let linker: Linker<()> = Linker::new(&engine_fuel);
    let linker_nf: Linker<()> = Linker::new(&engine_nofuel);

    // 每实例创建：1000 个 Store+Instance（燃料版引擎）
    let mut per_inst_us = Vec::new();
    let mut insts: Vec<Inst> = Vec::with_capacity(1000);
    let mem_before = private_bytes();
    for _ in 0..1000 {
        let t0 = Instant::now();
        let inst = instantiate(&engine_fuel, &module, &linker);
        per_inst_us.push(t0.elapsed().as_nanos() as f64 / 1e3);
        insts.push(inst);
    }
    let mem_after = private_bytes();
    let inst_mem_bytes = mem_after.saturating_sub(mem_before) as f64 / insts.len() as f64;
    per_inst_us.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let inst_us_median = median_f64(&mut per_inst_us);
    let inst_us_p95 = pct_f64(&per_inst_us, 0.95);
    drop(insts);

    println!("LOAD {ENGINE} engine_new_us={engine_new_us:.2}");
    println!("LOAD {ENGINE} module_compile_us_median={compile_us:.2} first={first_compile_us:.2}");
    println!("LOAD {ENGINE} instance_create_us_median={inst_us_median:.2} p95={inst_us_p95:.2} (Store+Instance, 1000x)");
    println!("MEM {ENGINE} per_instance_private_bytes={inst_mem_bytes:.0} (1000 live instances, 1-page memory = 65536 B min)");

    let mut inst = instantiate(&engine_fuel, &module, &linker);
    let mut inst_nf = instantiate(&engine_nofuel, &module_nf, &linker_nf);

    // ---------- 正确性 + 燃料消耗 ----------
    let mut mismatches = 0u64;
    let mut fuel_min = u64::MAX;
    let mut fuel_max = 0u64;
    let mut fuel_sum = 0u64;
    let mut fuel_first: Vec<u64> = Vec::with_capacity(raw.len().min(4096));
    for (i, (x, e)) in raw.iter().zip(enc.iter()).enumerate() {
        inst.store.set_fuel(1_000_000).unwrap();
        inst.memory.write(&mut inst.store, 0, e).unwrap();
        let got = inst.think.call(&mut inst.store, 0).unwrap();
        let used = 1_000_000 - inst.store.get_fuel().unwrap();
        if i < 4096 {
            fuel_first.push(used);
        }
        fuel_min = fuel_min.min(used);
        fuel_max = fuel_max.max(used);
        fuel_sum += used;
        if got != reference_think(x) {
            mismatches += 1;
        }
    }
    let fuel_avg = fuel_sum as f64 / raw.len() as f64;
    // 确定性复跑：新实例逐输入比较输出与燃料
    let mut inst2 = instantiate(&engine_fuel, &module, &linker);
    let mut det_bad = 0u64;
    for (i, (x, e)) in raw.iter().zip(enc.iter()).enumerate() {
        inst2.store.set_fuel(1_000_000).unwrap();
        inst2.memory.write(&mut inst2.store, 0, e).unwrap();
        let got = inst2.think.call(&mut inst2.store, 0).unwrap();
        let used = 1_000_000 - inst2.store.get_fuel().unwrap();
        if got != reference_think(x) {
            det_bad += 1;
        }
        if i < 4096 && fuel_first[i] != used {
            det_bad += 1;
        }
    }
    println!(
        "CHECK {ENGINE} think_vs_reference mismatches={mismatches} inputs={} rerun_state_mismatches={det_bad}",
        raw.len()
    );
    println!(
        "LIMIT {ENGINE} think_fuel_per_call min={fuel_min} max={fuel_max} avg={fuel_avg:.2} (consume_fuel=true, floats=false)"
    );

    // ---------- 燃料上限：spin 在 10k / 50k 下 ----------
    run_spin_limits(&mut inst);
    // think 在 fuel=10k/50k 下是否超限
    for &limit in &[10_000u64, 50_000u64] {
        let mut i2 = instantiate(&engine_fuel, &module, &linker);
        let mut errs = 0u64;
        let mut out_of_fuel = 0u64;
        for e in enc.iter() {
            i2.store.set_fuel(limit).unwrap();
            i2.memory.write(&mut i2.store, 0, e).unwrap();
            match i2.think.call(&mut i2.store, 0) {
                Ok(_) => {}
                Err(err) => {
                    errs += 1;
                    if err.as_trap_code() == Some(TrapCode::OutOfFuel) {
                        out_of_fuel += 1;
                    }
                }
            }
        }
        println!("LIMIT {ENGINE} think fuel={limit} errors={errs} out_of_fuel={out_of_fuel} inputs={}", enc.len());
    }

    // ---------- 单次调用延迟 ----------
    struct Case<'a> {
        mode: &'a str,
        fuel: bool,
        kind: u8, // 0=think nofuel, 1=think fuel fixed, 2=think fuel reset, 3=nop
    }
    let cases = [
        Case { mode: "think(nofuel)", fuel: false, kind: 0 },
        Case { mode: "think(fuel,fixed)", fuel: true, kind: 1 },
        Case { mode: "think(fuel,reset20k)", fuel: true, kind: 2 },
        Case { mode: "nop(nofuel)", fuel: false, kind: 3 },
    ];
    for c in &cases {
        let target = if c.fuel { &mut inst } else { &mut inst_nf };
        if c.fuel {
            target.store.set_fuel(1_000_000_000).unwrap();
        }
        let run_one = |target: &mut Inst, idx: usize| -> i64 {
            let e = &enc[idx & INPUT_MASK];
            match c.kind {
                0 => call_think_nofuel(target, e),
                1 => call_think_fuel_fixed(target, e),
                2 => call_think_fuel_reset(target, e),
                _ => target.nop.call(&mut target.store, ()).unwrap() as i64,
            }
        };
        for &(n, reps) in &[(100usize, 20usize), (1_000, 10), (10_000, 5), (100_000, 3)] {
            let (mean_ns, _chk) = measure_mean_ns(n, reps, |idx| run_one(target, idx));
            println!("CALL {ENGINE} mode={} n={n} mean_ns={mean_ns:.1} reps={reps}", c.mode);
        }
        let d = measure_dist(10_000, |idx| run_one(target, idx));
        println!(
            "DIST {ENGINE} mode={} samples=10000 min_ns={:.0} median_ns={:.0} p95_ns={:.0} p99_ns={:.0} max_ns={:.0}",
            c.mode, d.min_ns, d.median_ns, d.p95_ns, d.p99_ns, d.max_ns
        );
    }

    // ---------- 每 tick 批量模拟 ----------
    inst.store.set_fuel(1_000_000_000).unwrap();
    for &(mode, fuel_mode) in &[("think(fuel,reset20k)", 2u8), ("think(nofuel)", 0u8)] {
        let target = if fuel_mode == 2 { &mut inst } else { &mut inst_nf };
        for &(n, ticks) in &[(100usize, 1000usize), (1_000, 300), (4_000, 100)] {
            let (med, p95, p99, _chk) = measure_batch(n, ticks, |idx| {
                let e = &enc[idx & INPUT_MASK];
                if fuel_mode == 2 {
                    call_think_fuel_reset(target, e)
                } else {
                    call_think_nofuel(target, e)
                }
            });
            println!(
                "BATCH {ENGINE} mode={mode} n_per_tick={n} ticks={ticks} median_ms={med:.4} p95_ms={p95:.4} p99_ms={p99:.4} pct_of_4ms={:.2}",
                med / 4.0 * 100.0
            );
        }
    }
}

fn run_spin_limits(inst: &mut Inst) {
    for &limit in &[10_000u64, 50_000u64] {
        let mut us = Vec::new();
        let mut trap = 0u64;
        let mut ok_cnt = 0u64;
        for _ in 0..20 {
            inst.store.set_fuel(limit).unwrap();
            let t0 = Instant::now();
            let r = inst.spin.call(&mut inst.store, ());
            us.push(t0.elapsed().as_nanos() as f64 / 1e3);
            match r {
                Err(err) => {
                    if err.as_trap_code() == Some(TrapCode::OutOfFuel) {
                        trap += 1;
                    }
                }
                Ok(v) => {
                    ok_cnt += 1;
                    black_box(v);
                }
            }
        }
        println!(
            "LIMIT {ENGINE} spin fuel={limit} trap_out_of_fuel={trap} ok={ok_cnt} median_us={:.1} iters=20",
            median_f64(&mut us)
        );
    }
}
