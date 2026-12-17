//! 诊断用小程序：复现 wasmi 两次实例化之间燃料计量的差异，定位输入与差值。
#[path = "../logic.rs"]
mod logic;

use logic::*;
use wasmi::{Config, Engine, Linker, Module, Store};

fn make(engine: &Engine, module: &Module, linker: &Linker<()>) -> (Store<()>, wasmi::Memory, wasmi::TypedFunc<i32, i32>) {
    let mut store = Store::new(engine, ());
    let inst = linker.instantiate_and_start(&mut store, module).unwrap();
    let memory = inst.get_memory(&store, "memory").unwrap();
    let think = inst.get_typed_func::<i32, i32>(&store, "think").unwrap();
    (store, memory, think)
}

fn main() {
    let wasm = wat::parse_str(WAT_SRC).unwrap();
    let mut cfg = Config::default();
    cfg.consume_fuel(true);
    cfg.floats(false);
    let engine = Engine::new(&cfg);
    let module = Module::new(&engine, &wasm).unwrap();
    let linker: Linker<()> = Linker::new(&engine);

    let raw = gen_inputs(1 << 17);
    let enc: Vec<EncInput> = raw.iter().map(encode).collect();

    let (mut s1, m1, f1) = make(&engine, &module, &linker);
    let (mut s2, m2, f2) = make(&engine, &module, &linker);

    let mut diffs = 0;
    let mut hist: std::collections::BTreeMap<u64, u64> = Default::default();
    for i in 0..4096 {
        s1.set_fuel(1_000_000).unwrap();
        m1.write(&mut s1, 0, &enc[i]).unwrap();
        let r1 = f1.call(&mut s1, 0).unwrap();
        let u1 = 1_000_000 - s1.get_fuel().unwrap();

        s2.set_fuel(1_000_000).unwrap();
        m2.write(&mut s2, 0, &enc[i]).unwrap();
        let r2 = f2.call(&mut s2, 0).unwrap();
        let u2 = 1_000_000 - s2.get_fuel().unwrap();

        *hist.entry(u1).or_default() += 1;
        if r1 != r2 || u1 != u2 {
            diffs += 1;
            println!("DIFF i={i} r1={r1} r2={r2} u1={u1} u2={u2} out_ref={} input={:?}", reference_think(&raw[i]), &raw[i]);
        }
    }
    println!("diffs={diffs}");
    println!("hist(first run fuel): {:?}", hist);

    // 同一实例重复同一输入 5 次
    for k in 0..5 {
        s1.set_fuel(1_000_000).unwrap();
        m1.write(&mut s1, 0, &enc[0]).unwrap();
        let _ = f1.call(&mut s1, 0).unwrap();
        let u = 1_000_000 - s1.get_fuel().unwrap();
        println!("same-instance input0 iter{k} fuel={u}");
    }
    // 新实例，先跑别的输入再跑 input 0
    let (mut s3, m3, f3) = make(&engine, &module, &linker);
    for i in [1usize, 2, 3, 0] {
        s3.set_fuel(1_000_000).unwrap();
        m3.write(&mut s3, 0, &enc[i]).unwrap();
        let _ = f3.call(&mut s3, 0).unwrap();
        let u = 1_000_000 - s3.get_fuel().unwrap();
        println!("fresh inst3 input{i} fuel={u}");
    }

    // 第二个 Engine：是否每个 Engine 各有一次性的首次调用附加燃料？
    let mut cfg2 = Config::default();
    cfg2.consume_fuel(true);
    cfg2.floats(false);
    let engine2 = Engine::new(&cfg2);
    let module2 = Module::new(&engine2, &wasm).unwrap();
    let linker2: Linker<()> = Linker::new(&engine2);
    let (mut s4, m4, f4) = make(&engine2, &module2, &linker2);
    s4.set_fuel(1_000_000).unwrap();
    m4.write(&mut s4, 0, &enc[0]).unwrap();
    let _ = f4.call(&mut s4, 0).unwrap();
    let u4a = 1_000_000 - s4.get_fuel().unwrap();
    s4.set_fuel(1_000_000).unwrap();
    m4.write(&mut s4, 0, &enc[0]).unwrap();
    let _ = f4.call(&mut s4, 0).unwrap();
    let u4b = 1_000_000 - s4.get_fuel().unwrap();
    println!("engine2 first-call fuel={u4a} second-call fuel={u4b}");

    // 紧预算下首次调用是否误报 OutOfFuel：新 Engine，燃料=1000（稳态需 794）
    let mut cfg3 = Config::default();
    cfg3.consume_fuel(true);
    cfg3.floats(false);
    let engine3 = Engine::new(&cfg3);
    let module3 = Module::new(&engine3, &wasm).unwrap();
    let linker3: Linker<()> = Linker::new(&engine3);
    let (mut s5, m5, f5) = make(&engine3, &module3, &linker3);
    s5.set_fuel(1000).unwrap();
    m5.write(&mut s5, 0, &enc[0]).unwrap();
    let r5 = f5.call(&mut s5, 0);
    println!("engine3 first call with fuel=1000: {:?}", r5.as_ref().map_err(|e| format!("{e:?}")));
    s5.set_fuel(1000).unwrap();
    m5.write(&mut s5, 0, &enc[0]).unwrap();
    let r5b = f5.call(&mut s5, 0);
    println!("engine3 second call with fuel=1000: {:?}", r5b.as_ref().map_err(|e| format!("{e:?}")));

    // Eager 编译模式：加载期完成翻译，首次调用不再有一次性附加燃料
    let mut cfg4 = Config::default();
    cfg4.consume_fuel(true);
    cfg4.floats(false);
    cfg4.compilation_mode(wasmi::CompilationMode::Eager);
    let engine4 = Engine::new(&cfg4);
    let t0 = std::time::Instant::now();
    let module4 = Module::new(&engine4, &wasm).unwrap();
    let compile_us = t0.elapsed().as_nanos() as f64 / 1e3;
    let linker4: Linker<()> = Linker::new(&engine4);
    let (mut s6, m6, f6) = make(&engine4, &module4, &linker4);
    s6.set_fuel(1_000_000).unwrap();
    m6.write(&mut s6, 0, &enc[0]).unwrap();
    let _ = f6.call(&mut s6, 0).unwrap();
    let u6a = 1_000_000 - s6.get_fuel().unwrap();
    s6.set_fuel(1_000_000).unwrap();
    m6.write(&mut s6, 0, &enc[0]).unwrap();
    let _ = f6.call(&mut s6, 0).unwrap();
    let u6b = 1_000_000 - s6.get_fuel().unwrap();
    println!("eager compile_us={compile_us:.1} first-call fuel={u6a} second-call fuel={u6b}");

    // 视图/参数编码开销拆分：Rhai Array(16) 构造、wasmi memory.write(96B)
    {
        use rhai::{Array, Dynamic, Engine as RhaiEngine, Scope};
        let re: RhaiEngine = RhaiEngine::new();
        let ast = re.compile(RHAI_SRC).unwrap();
        let mut scope = Scope::new();
        let n = 100_000usize;
        let t0 = std::time::Instant::now();
        let mut acc = 0i64;
        for i in 0..n {
            let x = &raw[i & INPUT_MASK];
            let mut nb: Array = Array::with_capacity(16);
            for k in &x[8..24] {
                nb.push(Dynamic::from(*k as i64));
            }
            acc += nb.len() as i64;
            std::hint::black_box(&nb);
        }
        let enc_ns = t0.elapsed().as_nanos() as f64 / n as f64;
        let t0 = std::time::Instant::now();
        for i in 0..n {
            let x = &raw[i & INPUT_MASK];
            let mut nb: Array = Array::with_capacity(16);
            for k in &x[8..24] {
                nb.push(Dynamic::from(*k as i64));
            }
            let r = re
                .call_fn::<i64>(
                    &mut scope,
                    &ast,
                    "think",
                    (
                        x[0] as i64, x[1] as i64, x[2] as i64, x[3] as i64, x[4] as i64,
                        x[5] as i64, x[6] as i64, x[7] as i64, nb,
                    ),
                )
                .unwrap();
            acc += r;
        }
        let full_ns = t0.elapsed().as_nanos() as f64 / n as f64;
        println!("rhai array16_build_ns={enc_ns:.1} full_call_ns={full_ns:.1} acc={acc}");

        let t0 = std::time::Instant::now();
        for i in 0..n {
            s1.set_fuel(1_000_000).unwrap();
            m1.write(&mut s1, 0, &enc[i & INPUT_MASK]).unwrap();
            let _ = f1.call(&mut s1, 0).unwrap();
            acc += 1;
        }
        let full2_ns = t0.elapsed().as_nanos() as f64 / n as f64;
        let t0 = std::time::Instant::now();
        for i in 0..n {
            m1.write(&mut s1, 0, &enc[i & INPUT_MASK]).unwrap();
        }
        let write_ns = t0.elapsed().as_nanos() as f64 / n as f64;
        println!("wasmi mem_write96_ns={write_ns:.1} full_call_with_reset_ns={full2_ns:.1} acc={acc}");
    }
}
