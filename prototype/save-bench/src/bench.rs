//! 基准驱动：BLAKE3 吞吐、world_hash、地形 RLE、存档写/读（1024²/2048²）、
//! 10,000 tick 回放、迁移与正确性冒烟。输出 `[bench] key value unit` 行供 `tools/summarize.py` 取中位数。

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command as ProcCommand;
use std::time::Instant;

use crate::blake3;
use crate::replay::{self, RecordKind, VerifyError};
use crate::save::{self, LoadOptions};
use crate::world::*;

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    if n == 0 {
        return f64::NAN;
    }
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

fn time_ms<F: FnMut()>(reps: usize, mut f: F) -> (f64, f64, f64) {
    let mut ts = Vec::with_capacity(reps);
    for _ in 0..reps {
        let t = Instant::now();
        f();
        ts.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    let mn = ts.iter().cloned().fold(f64::INFINITY, f64::min);
    let mx = ts.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    (median(ts), mn, mx)
}

fn emit(key: &str, value: f64, unit: &str) {
    println!("[bench] {key} {value:.3} {unit}");
}

fn emit_extra(key: &str, value: f64, unit: &str, extra: &str) {
    println!("[bench] {key} {value:.3} {unit} | {extra}");
}

fn info(msg: &str) {
    println!("[info] {msg}");
}

fn hw_info() -> String {
    let ps = r#"$c=Get-CimInstance Win32_Processor|Select-Object -First 1; $cs=Get-CimInstance Win32_ComputerSystem; $os=Get-CimInstance Win32_OperatingSystem; Write-Output ($c.Name.Trim()+' | cores='+$c.NumberOfCores+' | logical='+$c.NumberOfLogicalProcessors+' | RAM_GiB='+[math]::Round($cs.TotalPhysicalMemory/1GB,1)+' | OS='+$os.Caption)"#;
    let cpu = ProcCommand::new("powershell").args(["-NoProfile", "-Command", ps]).output();
    let cpu_s = match cpu {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        _ => "unknown CPU".to_string(),
    };
    let rustc = ProcCommand::new("rustc").arg("--version").output();
    let rustc_s = match rustc {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        _ => "rustc unknown".to_string(),
    };
    let par = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0);
    format!("host: CPU={cpu_s} | rustc={rustc_s} | available_parallelism={par}")
}

fn tmp_path(name: &str) -> PathBuf {
    let mut p = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    p.push("results");
    let _ = fs::create_dir_all(&p);
    p.push(name);
    p
}

pub fn run_all() {
    println!("=== save-bench 存档/哈希/回放原型（《新世界盒》12 章 / R0 v0.2 C-03 SAVE-00..22）===");
    println!("{}", hw_info());
    println!("profile: release(opt-level=3, lto=thin, codegen-units=1) | deps: none (std-only) | forbid(unsafe_code)");
    println!("blake3: self-written scalar reference impl (not production; production uses blake3 crate SIMD/rayon)");

    // ------------------------------------------------------------------
    // 1. BLAKE3 吞吐（16 MiB）
    // ------------------------------------------------------------------
    {
        let n = 16 * 1024 * 1024usize;
        let mut buf = vec![0u8; n];
        let mut x = 0x1234_5678_9ABC_DEF0u64;
        for chunk in buf.chunks_mut(8) {
            x = crate::rng::splitmix64(x);
            chunk.copy_from_slice(&x.to_le_bytes());
        }
        let mut out = [0u8; 32];
        let (ms, _, _) = time_ms(3, || {
            out = blake3::hash(&buf);
        });
        let mb_s = (n as f64 / (1024.0 * 1024.0)) / (ms / 1000.0);
        info(&format!("blake3 16 MiB: median={ms:.2} ms => {mb_s:.1} MiB/s (hash={})", &blake3::hex(&out)[..16]));
        emit("blake3_16m_ms", ms, "ms");
        emit("blake3_16m_mb_s", mb_s, "MiB/s");
    }

    // ------------------------------------------------------------------
    // 2. 构造世界（记录生成耗时）
    // ------------------------------------------------------------------
    let t0 = Instant::now();
    let w1024_20k = World::synthetic(1024, 1024, 20_000, 3271);
    let gen_1024_20k_ms = t0.elapsed().as_secs_f64() * 1000.0;
    info(&format!("world 1024_20k: {} (gen {gen_1024_20k_ms:.1} ms)", w1024_20k.summary_counts()));
    emit("gen.1024_20k_ms", gen_1024_20k_ms, "ms");

    let t0 = Instant::now();
    let w1024_100k = World::synthetic(1024, 1024, 100_000, 3271);
    let gen_1024_100k_ms = t0.elapsed().as_secs_f64() * 1000.0;
    info(&format!("world 1024_100k: {} (gen {gen_1024_100k_ms:.1} ms)", w1024_100k.summary_counts()));
    emit("gen.1024_100k_ms", gen_1024_100k_ms, "ms");

    let t0 = Instant::now();
    let w2048_100k = World::synthetic(2048, 2048, 100_000, 3271);
    let gen_2048_100k_ms = t0.elapsed().as_secs_f64() * 1000.0;
    info(&format!("world 2048_100k: {} (gen {gen_2048_100k_ms:.1} ms)", w2048_100k.summary_counts()));
    emit("gen.2048_100k_ms", gen_2048_100k_ms, "ms");

    // ------------------------------------------------------------------
    // 3. world_hash 全图
    // ------------------------------------------------------------------
    {
        let (ms, mn, mx) = time_ms(5, || {
            let _ = save::world_hash(&w1024_20k, b"sim");
        });
        let h = save::world_hash(&w1024_20k, b"sim");
        info(&format!("world_hash 1024_20k: median={ms:.2} ms (min {mn:.2}, max {mx:.2}) hash={}", &blake3::hex(&h)[..16]));
        emit("world_hash.1024_20k_ms", ms, "ms");
        let (pms, _, _) = time_ms(5, || {
            let _ = save::world_parts(&w1024_20k);
        });
        info(&format!("world_parts 1024_20k: median={pms:.2} ms"));
        emit("world_parts.1024_20k_ms", pms, "ms");
        let (tms, _, _) = time_ms(5, || {
            let _ = blake3::hash(&w1024_20k.terrain.data);
        });
        info(&format!(
            "world_hash breakdown 1024_20k: terrain-only blake3={tms:.2} ms (16.00 MiB), non-terrain+encode={:.2} ms",
            ms - tms
        ));
        emit("world_hash.1024_20k_terrain_ms", tms, "ms");
    }
    {
        let (ms, mn, mx) = time_ms(3, || {
            let _ = save::world_hash(&w2048_100k, b"sim");
        });
        let h = save::world_hash(&w2048_100k, b"sim");
        info(&format!("world_hash 2048_100k: median={ms:.2} ms (min {mn:.2}, max {mx:.2}) hash={}", &blake3::hex(&h)[..16]));
        emit("world_hash.2048_100k_ms", ms, "ms");
    }

    // ------------------------------------------------------------------
    // 4. 地形 RLE 压缩实验（GAP-P13）
    // ------------------------------------------------------------------
    {
        let raw = w1024_20k.terrain.data.len();
        let enc = save::encode_18a(&w1024_20k.terrain);
        let (ems, _, _) = time_ms(5, || {
            let _ = save::encode_18a(&w1024_20k.terrain);
        });
        let (dms, _, _) = time_ms(5, || {
            let t = save::decode_18a(&enc).unwrap();
            std::hint::black_box(t);
        });
        let ratio = raw as f64 / enc.len() as f64;
        info(&format!(
            "RLE 18A 1024²: raw={raw} B ({:.2} MiB) -> rle={} B ({:.2} MiB), ratio={ratio:.2}x, encode={ems:.2} ms, decode={dms:.2} ms",
            raw as f64 / 1048576.0,
            enc.len(),
            enc.len() as f64 / 1048576.0
        ));
        emit("rle.1024_raw_bytes", raw as f64, "B");
        emit("rle.1024_bytes", enc.len() as f64, "B");
        emit("rle.1024_ratio", ratio, "x");
        emit("rle.1024_encode_ms", ems, "ms");
        emit("rle.1024_decode_ms", dms, "ms");

        // 行内 delta + RLE（对比过滤器是否有收益）
        let enc_delta = save::rle_encode_terrain_delta_rows(&w1024_20k.terrain, 64);
        let (edms, _, _) = time_ms(3, || {
            let _ = save::rle_encode_terrain_delta_rows(&w1024_20k.terrain, 64);
        });
        info(&format!(
            "RLE 18A 1024² row-delta+RLE: rle={} B ({:.2} MiB), ratio={:.2}x, encode={edms:.2} ms",
            enc_delta.len(),
            enc_delta.len() as f64 / 1048576.0,
            raw as f64 / enc_delta.len() as f64
        ));
        emit("rle.1024_delta_rows_bytes", enc_delta.len() as f64, "B");
        emit("rle.1024_delta_rows_ratio", raw as f64 / enc_delta.len() as f64, "x");

        // 32×32 块（蓝图 12 §6.3 口径）对比
        let enc32 = save::rle_encode_terrain_custom(&w1024_20k.terrain, 32);
        let (ems32, _, _) = time_ms(3, || {
            let _ = save::rle_encode_terrain_custom(&w1024_20k.terrain, 32);
        });
        info(&format!(
            "RLE 18A 1024² chunk=32×32: rle={} B ({:.2} MiB), ratio={:.2}x, encode={ems32:.2} ms",
            enc32.len(),
            enc32.len() as f64 / 1048576.0,
            raw as f64 / enc32.len() as f64
        ));
        emit("rle.1024_side32_bytes", enc32.len() as f64, "B");
        emit("rle.1024_side32_ratio", raw as f64 / enc32.len() as f64, "x");

        // 最坏情况：随机地形
        let rt = random_terrain(1024, 1024, 99);
        let enc_rand = save::encode_18a(&rt);
        info(&format!(
            "RLE 18A 1024² worst-case(random): raw={} B -> rle={} B, ratio={:.3}x (RLE 最坏膨胀 3 B/run；实现必须 'RLE 更大则存 raw' 回退)",
            raw,
            enc_rand.len(),
            raw as f64 / enc_rand.len() as f64
        ));
        emit("rle.random_1024_bytes", enc_rand.len() as f64, "B");
        emit("rle.random_1024_ratio", raw as f64 / enc_rand.len() as f64, "x");
    }
    {
        let raw = w2048_100k.terrain.data.len();
        let enc = save::encode_18a(&w2048_100k.terrain);
        let (ems, _, _) = time_ms(3, || {
            let _ = save::encode_18a(&w2048_100k.terrain);
        });
        let (dms, _, _) = time_ms(3, || {
            let t = save::decode_18a(&enc).unwrap();
            std::hint::black_box(t);
        });
        let ratio = raw as f64 / enc.len() as f64;
        info(&format!(
            "RLE 18A 2048²: raw={raw} B ({:.2} MiB) -> rle={} B ({:.2} MiB), ratio={ratio:.2}x, encode={ems:.2} ms, decode={dms:.2} ms",
            raw as f64 / 1048576.0,
            enc.len(),
            enc.len() as f64 / 1048576.0
        ));
        emit("rle.2048_raw_bytes", raw as f64, "B");
        emit("rle.2048_bytes", enc.len() as f64, "B");
        emit("rle.2048_ratio", ratio, "x");
        emit("rle.2048_encode_ms", ems, "ms");
        emit("rle.2048_decode_ms", dms, "ms");
    }

    // ------------------------------------------------------------------
    // 5. 存档 / 读档（1024_20k、1024_100k、2048_100k）
    // ------------------------------------------------------------------
    let meta = br#"{"name":"save-bench prototype","format":"WBSV","r0":"v0.2","note":"meta JSON in header; not hashed into world_hash"}"#;
    bench_save_load("1024_20k", &w1024_20k, meta, 5, true);
    bench_save_load("1024_100k", &w1024_100k, meta, 3, false);
    bench_save_load("2048_100k", &w2048_100k, meta, 3, false);

    // ------------------------------------------------------------------
    // 6. 回放（NWRP）：10,000 tick，hash 每 400 tick
    // ------------------------------------------------------------------
    {
        let mut sim = World::synthetic(1024, 1024, 20_000, 3271);
        let (file, st) = replay::record_run(&mut sim, 10_000, 777, 400, b"sim");
        let bytes = file.to_bytes();
        let parsed = replay::ReplayFile::from_bytes(&bytes).expect("parse nwrp");
        let out = replay::verify_replay(&parsed).expect("verify replay");
        let final_sim_hash = save::world_hash(&sim, b"sim");
        let ok = out.final_hash == final_sim_hash && out.ticks == 10_000;
        info(&format!(
            "replay 1024²/20k 10,000 tick: commands={} hash_checks={} nwrp={} B | record total={:.1} ms (step {:.1} + hash {:.1}) | verify total={:.1} ms (step {:.1} + hash {:.1}) | verify {:.3} ms/tick, step-only {:.3} ms/tick",
            st.commands,
            st.hash_checks,
            bytes.len(),
            st.total_ms,
            st.step_ms,
            st.hash_ms,
            out.total_ms,
            out.step_ms,
            out.hash_ms,
            out.total_ms / 10_000.0,
            out.step_ms / 10_000.0
        ));
        emit("replay.record_total_ms", st.total_ms, "ms");
        emit("replay.record_step_ms", st.step_ms, "ms");
        emit("replay.record_hash_ms", st.hash_ms, "ms");
        emit("replay.verify_total_ms", out.total_ms, "ms");
        emit("replay.verify_step_ms", out.step_ms, "ms");
        emit("replay.verify_hash_ms", out.hash_ms, "ms");
        emit("replay.verify_ms_per_tick", out.total_ms / 10_000.0, "ms/tick");
        emit("replay.step_ms_per_tick", out.step_ms / 10_000.0, "ms/tick");
        emit("replay.hash_check_ms", out.hash_ms / out.hash_checks.max(1) as f64, "ms");
        emit("replay.commands", st.commands as f64, "count");
        emit("replay.hash_checks", out.hash_checks as f64, "count");
        emit("replay.nwrp_bytes", bytes.len() as f64, "B");
        emit("replay.verify_ok", if ok { 1.0 } else { 0.0 }, "bool");
        info(&format!("replay verify final_hash={} match_sim={ok}", &blake3::hex(&out.final_hash)[..16]));

        // 篡改首条命令 → 报告首个不匹配 tick
        let mut bad = parsed.clone();
        let cmd_tick = replay::tamper_first_command(&mut bad).unwrap_or(u64::MAX);
        let tamper_msg = match replay::verify_replay(&bad) {
            Err(VerifyError::Diverge(d)) => format!("Diverge tick={} part={} cmd_tick={}", d.tick, d.part, cmd_tick),
            Err(e) => format!("other error: {e}"),
            Ok(_) => "UNEXPECTED OK".to_string(),
        };
        info(&format!("replay tamper: {tamper_msg}"));
        let tamper_tick = match replay::verify_replay(&bad) {
            Err(VerifyError::Diverge(d)) => d.tick as f64,
            _ => -1.0,
        };
        emit("replay.tamper_diverge_tick", tamper_tick, "tick");
    }
    // 回放短测：1,000 tick，hash 每 100 tick（更高哈希频率的开销）
    {
        let mut sim = World::synthetic(1024, 1024, 20_000, 3271);
        let (file, st) = replay::record_run(&mut sim, 1_000, 777, 100, b"sim");
        let parsed = replay::ReplayFile::from_bytes(&file.to_bytes()).unwrap();
        let out = replay::verify_replay(&parsed).expect("verify replay 1k");
        info(&format!(
            "replay 1,000 tick hash/100: verify {:.3} ms/tick (step {:.3} + hash {:.3} ms/tick), checks={}",
            out.total_ms / 1000.0,
            out.step_ms / 1000.0,
            out.hash_ms / 1000.0,
            out.hash_checks
        ));
        emit("replay1k.verify_ms_per_tick", out.total_ms / 1000.0, "ms/tick");
        emit("replay1k.step_ms_per_tick", out.step_ms / 1000.0, "ms/tick");
        emit("replay1k.hash_checks", out.hash_checks as f64, "count");
        let _ = st;
    }

    // ------------------------------------------------------------------
    // 7. 迁移 v0 → v1
    // ------------------------------------------------------------------
    {
        let w = World::minimal(64, 64);
        let v0 = save::encode_v0_legacy(&w, 7);
        let h_want = save::world_hash(&w, b"sim");
        let (ms, _, _) = time_ms(5, || {
            let l = save::load_bytes(&v0, &LoadOptions::default()).unwrap();
            std::hint::black_box(l);
        });
        let l = save::load_bytes(&v0, &LoadOptions::default()).unwrap();
        let ok = save::world_hash(&l.world, b"sim") == h_want && l.from == (0, 1);
        info(&format!(
            "migration v0-draft12(simplified) -> v1: load={ms:.3} ms, from={:?}, assumptions={}, world_hash_ok={ok}",
            l.from,
            l.assumed.len()
        ));
        emit("migration.load_ms", ms, "ms");
        emit("migration.assumptions", l.assumed.len() as f64, "count");
        emit("migration.ok", if ok { 1.0 } else { 0.0 }, "bool");
    }

    // ------------------------------------------------------------------
    // 8. 正确性冒烟（单测之外的运行期内检查，结果写入结果文件）
    // ------------------------------------------------------------------
    {
        let w = World::synthetic(256, 256, 500, 99);
        let bytes = save::save_to_bytes(&w, meta);
        let loaded = save::load_bytes(&bytes, &LoadOptions::default()).expect("smoke load");
        let rt = save::world_hash(&w, b"sim") == save::world_hash(&loaded.world, b"sim");
        let mut b1 = bytes.clone();
        let n = b1.len();
        b1[n - 100] ^= 1;
        let corrupt = save::load_bytes(&b1, &LoadOptions::default()).err().map(|e| e.code()).unwrap_or("NONE");
        let mut b2 = bytes.clone();
        b2[4..6].copy_from_slice(&2u16.to_le_bytes());
        let ver = save::load_bytes(&b2, &LoadOptions::default()).err().map(|e| e.code()).unwrap_or("NONE");
        let mut b3 = bytes.clone();
        b3[0] ^= 0x20;
        let magic = save::load_bytes(&b3, &LoadOptions::default()).err().map(|e| e.code()).unwrap_or("NONE");
        info(&format!("smoke: roundtrip={rt} corrupt_1bit={corrupt} higher_version={ver} bad_magic={magic}"));
        emit("smoke.roundtrip", if rt { 1.0 } else { 0.0 }, "bool");
    }
    println!("=== done ===");
}

fn bench_save_load(name: &str, w: &World, meta: &[u8], reps: usize, breakdown: bool) {
    let bytes = save::save_to_bytes(w, meta);
    let file_bytes = bytes.len() as f64;
    let file_mib = file_bytes / 1048576.0;
    let (enc_ms, enc_min, enc_max) = time_ms(reps, || {
        let b = save::save_to_bytes(w, meta);
        std::hint::black_box(b);
    });
    let path = tmp_path(&format!("_bench_{name}.wbsv"));
    // 磁盘写（write_all + sync_all）
    let mut disk_write_samples = Vec::new();
    for _ in 0..reps {
        let t = Instant::now();
        {
            let mut f = fs::File::create(&path).unwrap();
            f.write_all(&bytes).unwrap();
            f.sync_all().unwrap();
        }
        disk_write_samples.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    let disk_write_ms = median(disk_write_samples);
    // 校验（仅哈希）
    let (verify_ms, _, _) = time_ms(reps, || {
        save::verify_container(&bytes).unwrap();
    });
    // 内存读档（校验 + 解码）
    let (load_ms, load_min, load_max) = time_ms(reps, || {
        let l = save::load_bytes(&bytes, &LoadOptions::default()).unwrap();
        std::hint::black_box(l);
    });
    // 磁盘读 + 读档
    let mut disk_load_samples = Vec::new();
    for _ in 0..reps {
        let t = Instant::now();
        let raw = fs::read(&path).unwrap();
        let l = save::load_bytes(&raw, &LoadOptions::default()).unwrap();
        std::hint::black_box(l);
        disk_load_samples.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    let disk_load_ms = median(disk_load_samples);
    // 往返校验
    let loaded = save::load_bytes(&bytes, &LoadOptions::default()).unwrap();
    let h_ok = save::world_hash(w, b"sim") == save::world_hash(&loaded.world, b"sim");
    let resave_ok = save::save_to_bytes(&loaded.world, meta) == bytes;
    // 分段哈希 / 文件哈希拆分（仅一次）
    let (mut sec_hash_ms, mut file_hash_ms, mut rle_ms, mut ent_enc_ms) = (0.0, 0.0, 0.0, 0.0);
    if breakdown {
        let sections = save::encode_sections(w, meta);
        let t = Instant::now();
        for (_, p) in &sections {
            std::hint::black_box(blake3::hash(p));
        }
        sec_hash_ms = t.elapsed().as_secs_f64() * 1000.0;
        let t = Instant::now();
        std::hint::black_box(blake3::hash(&bytes[..bytes.len() - save::FOOTER_BYTES]));
        file_hash_ms = t.elapsed().as_secs_f64() * 1000.0;
        let t = Instant::now();
        std::hint::black_box(save::encode_18a(&w.terrain));
        rle_ms = t.elapsed().as_secs_f64() * 1000.0;
        let t = Instant::now();
        std::hint::black_box(save::encode_entities(&w.entities));
        ent_enc_ms = t.elapsed().as_secs_f64() * 1000.0;
    }
    let _ = fs::remove_file(&path);
    info(&format!(
        "save/load {name}: file={file_bytes:.0} B ({file_mib:.2} MiB) | encode+hash median={enc_ms:.2} ms (min {enc_min:.2}, max {enc_max:.2}) | disk_write={disk_write_ms:.2} ms | verify={verify_ms:.2} ms | load={load_ms:.2} ms (min {load_min:.2}, max {load_max:.2}) | disk_load={disk_load_ms:.2} ms | roundtrip={h_ok} resave_equal={resave_ok}"
    ));
    emit(&format!("save.{name}.encode_ms"), enc_ms, "ms");
    emit(&format!("save.{name}.file_bytes"), file_bytes, "B");
    emit(&format!("save.{name}.file_mib"), file_mib, "MiB");
    emit(&format!("save.{name}.disk_write_ms"), disk_write_ms, "ms");
    emit(&format!("save.{name}.verify_ms"), verify_ms, "ms");
    emit(&format!("save.{name}.load_ms"), load_ms, "ms");
    emit(&format!("save.{name}.disk_load_ms"), disk_load_ms, "ms");
    emit(&format!("save.{name}.roundtrip"), if h_ok { 1.0 } else { 0.0 }, "bool");
    emit(&format!("save.{name}.resave_equal"), if resave_ok { 1.0 } else { 0.0 }, "bool");
    emit(&format!("save.{name}.entities"), w.entities.len() as f64, "count");
    if breakdown {
        emit_extra("breakdown.1024_20k.section_hash_ms", sec_hash_ms, "ms", "blake3 over all section payloads");
        emit_extra("breakdown.1024_20k.file_hash_ms", file_hash_ms, "ms", "blake3 over header+TOC+meta+sections");
        emit_extra("breakdown.1024_20k.rle_encode_ms", rle_ms, "ms", "18A encode inside encode_sections");
        emit_extra("breakdown.1024_20k.entities_encode_ms", ent_enc_ms, "ms", "roster 20k x 64 B");
    }
}

/// 供单元测试使用：检查 NWRP 记录顺序（StateHash 周期）。
#[allow(dead_code)]
pub fn count_hash_records(r: &replay::ReplayFile) -> usize {
    r.records.iter().filter(|x| matches!(x.kind, RecordKind::StateHash { .. })).count()
}
