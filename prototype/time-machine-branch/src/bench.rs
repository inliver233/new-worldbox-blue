//! 基准驱动：时间轴录制/scrub/回放、快照往返、分支 A/B/B-cow 创建·演化·恢复·diff、事件查询、
//! 10/100 分支总存储、10M tick 调度成本外推与 P1 门控结论。

use std::time::Instant;

use crate::blake3;
use crate::branch::*;
use crate::snapshot::{load_snapshot, save_snapshot};
use crate::timeline::*;
use crate::world::*;

pub const SEED: u64 = 0x5EED_2026_1217_0001;
pub const W: u16 = 1024;
pub const H: u16 = 1024;
pub const N_ENTITIES: u32 = 10_000;
pub const TOTAL_TICKS: u64 = 10_000;
pub const KF_INTERVAL: u64 = 100;
pub const FORK_TICK: u64 = 1200;
pub const END_TICK: u64 = 2000;

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn out(k: &str, v: impl std::fmt::Display) {
    println!("BENCH {} {}", k, v);
}
fn text(s: &str) {
    println!("TEXT {}", s);
}
fn section(s: &str) {
    println!("SECTION {}", s);
}

fn bench_reps<F: FnMut() -> R, R>(reps: usize, mut f: F) -> (f64, R) {
    let mut times = Vec::with_capacity(reps);
    let mut last: Option<R> = None;
    for _ in 0..reps {
        let t = Instant::now();
        let r = f();
        times.push(ms(t.elapsed()));
        last = Some(r);
    }
    (median(times), last.unwrap())
}

pub fn run_all() {
    section("0. ENV");
    text("time-machine-branch prototype | std-only | 1024^2 / 10k entities / 10k ticks / keyframe every 100 ticks | toy sim [原型未迁移]");
    out("world_w", W);
    out("world_h", H);
    out("n_entities", N_ENTITIES);
    out("total_ticks", TOTAL_TICKS);
    out("kf_interval", KF_INTERVAL);

    // ------------------------------------------------------------------
    section("1. TIMELINE RECORD (10k ticks, kf/100)");
    let t_rec = Instant::now();
    let tl = record_run(SEED, W, H, N_ENTITIES, TOTAL_TICKS, KF_INTERVAL, ScriptKind::Main);
    let record_wall_ms = ms(t_rec.elapsed());
    let kf_count = tl.keyframes.len();
    let kf_avg_bytes = tl.keyframe_bytes_total as f64 / kf_count as f64;
    let kf_enc_avg = tl.keyframes.iter().map(|k| k.encode_ms).sum::<f64>() / kf_count as f64;
    let kf_wh_avg = tl.keyframes.iter().map(|k| k.world_hash_ms).sum::<f64>() / kf_count as f64;
    out("timeline_record_ms", format!("{:.3}", tl.record_ms));
    out("timeline_record_wall_ms", format!("{:.3}", record_wall_ms));
    out("timeline_keyframes", kf_count);
    out("timeline_kf_bytes_total", tl.keyframe_bytes_total);
    out("timeline_kf_avg_bytes", format!("{:.1}", kf_avg_bytes));
    out("timeline_kf_encode_avg_ms", format!("{:.3}", kf_enc_avg));
    out("timeline_kf_worldhash_avg_ms", format!("{:.3}", kf_wh_avg));
    out("timeline_kf_total_ms", format!("{:.3}", tl.keyframe_total_ms));
    out("timeline_cmds", tl.cmd_log.len());
    out("timeline_cmd_bytes", tl.command_bytes());
    out("timeline_events", tl.events.len());
    out("timeline_bookmarks", tl.bookmarks.len());
    out("timeline_index_bytes", tl.index_bytes());
    out("timeline_events_per_tick", format!("{:.4}", tl.events.len() as f64 / TOTAL_TICKS as f64));
    out("timeline_cmds_per_tick", format!("{:.4}", tl.cmd_log.len() as f64 / TOTAL_TICKS as f64));
    text(&format!(
        "timeline: record {:.0} ms (keyframes {:.0} ms), {} keyframes x {:.2} MiB avg, {} cmds ({} B), {} events, {} bookmarks",
        tl.record_ms,
        tl.keyframe_total_ms,
        kf_count,
        kf_avg_bytes / (1024.0 * 1024.0),
        tl.cmd_log.len(),
        tl.command_bytes(),
        tl.events.len(),
        tl.bookmarks.len()
    ));

    // ------------------------------------------------------------------
    section("2. SNAPSHOT ROUND-TRIP / HASH");
    let kf1200 = tl.keyframe_at(FORK_TICK).expect("kf 1200").clone();
    let kf2000 = tl.keyframe_at(END_TICK).expect("kf 2000").clone();
    let snap_bytes = kf1200.blob.len();
    out("snapshot_bytes", snap_bytes);
    out("snapshot_rle_ratio", format!("{:.3}", (W as usize * H as usize * 16) as f64 / snap_bytes as f64));
    let (load_ms, loaded) = bench_reps(5, || load_snapshot(&kf1200.blob).expect("load"));
    out("snapshot_load_ms", format!("{:.3}", load_ms));
    let (enc_ms, reenc) = bench_reps(3, || save_snapshot(&loaded));
    out("snapshot_encode_ms", format!("{:.3}", enc_ms));
    out("snapshot_reencode_eq", if reenc == kf1200.blob { 1 } else { 0 });
    let base = loaded;
    let wh = base.world_hash();
    out("snapshot_roundtrip_hash_ok", if wh == kf1200.world_hash && base.state_hash() == kf1200.state_hash { 1 } else { 0 });
    let (wh_ms, _) = bench_reps(3, || base.world_hash());
    out("world_hash_ms", format!("{:.3}", wh_ms));
    let (bsh_ms, _) = bench_reps(3, || base.base_state_hash());
    out("base_state_hash_ms", format!("{:.3}", bsh_ms));
    let sh_us = {
        let t = Instant::now();
        let mut acc = 0u8;
        for _ in 0..10_000 {
            acc ^= base.state_hash()[0];
        }
        std::hint::black_box(acc);
        t.elapsed().as_secs_f64() * 1e6 / 10_000.0
    };
    out("state_hash_us", format!("{:.3}", sh_us));
    let kf_lookup_us = {
        let t = Instant::now();
        let mut acc = 0u64;
        for i in 0..10_000u64 {
            acc = acc.wrapping_add(nearest_keyframe_tick(&tl, (i * 7) % TOTAL_TICKS));
        }
        std::hint::black_box(acc);
        t.elapsed().as_secs_f64() * 1e6 / 10_000.0
    };
    out("kf_lookup_us", format!("{:.4}", kf_lookup_us));
    text(&format!(
        "snapshot: {:.2} MiB (RLE {:.2}x) | encode {:.2} ms, load {:.2} ms, world_hash {:.2} ms, base_state_hash {:.2} ms, state_hash {:.2} us",
        snap_bytes as f64 / (1024.0 * 1024.0),
        (W as usize * H as usize * 16) as f64 / snap_bytes as f64,
        enc_ms,
        load_ms,
        wh_ms,
        bsh_ms,
        sh_us
    ));

    // ------------------------------------------------------------------
    section("3. REPLAY 10K TICKS (sequential from start snapshot, verify every StateHash)");
    let rp = replay_all(&tl);
    out("replay_load_ms", format!("{:.3}", rp.load_ms));
    out("replay_step_ms", format!("{:.3}", rp.step_ms));
    out("replay_hash_ms", format!("{:.3}", rp.hash_ms));
    out("replay_total_ms", format!("{:.3}", rp.total_ms));
    out("replay_per_tick_ms", format!("{:.4}", (rp.step_ms + rp.hash_ms) / rp.ticks as f64));
    out("replay_step_per_tick_ms", format!("{:.4}", rp.step_ms / rp.ticks as f64));
    out("replay_ok", if rp.hash_ok { 1 } else { 0 });
    out("replay_final_world_hash", blake3::hex(&rp.final_world_hash));
    out("timeline_world_hash_at_end", blake3::hex(&tl.world_hash_at_end));
    out("replay_world_hash_eq", if rp.final_world_hash == tl.world_hash_at_end { 1 } else { 0 });
    text(&format!(
        "replay 10k ticks: {:.1} ms total ({:.3} ms/tick; step {:.3} + hash {:.4}), load {:.1} ms, hash_ok={}",
        rp.total_ms,
        (rp.step_ms + rp.hash_ms) / rp.ticks as f64,
        rp.step_ms / rp.ticks as f64,
        rp.hash_ms / rp.ticks as f64,
        rp.load_ms,
        rp.hash_ok
    ));

    // ------------------------------------------------------------------
    section("4. TIMELINE SCRUB (from nearest keyframe, verify StateHash)");
    let offsets = [0u64, 1, 10, 25, 40, 50, 60, 75, 90, 99, 100];
    let mut scrub_totals = Vec::new();
    let mut scrub_loads = Vec::new();
    let mut scrub_steps_ms = Vec::new();
    let mut scrub_steps = 0u64;
    let mut scrub_all_ok = true;
    for &o in &offsets {
        let target = FORK_TICK + o;
        let r = scrub(&tl, target);
        scrub_totals.push(r.total_ms);
        scrub_loads.push(r.load_ms);
        scrub_steps_ms.push(r.step_ms);
        scrub_steps += r.steps as u64;
        if !r.hash_ok {
            scrub_all_ok = false;
        }
        text(&format!(
            "scrub tick={} kf={} steps={} total={:.2} ms (load {:.2} + step {:.2}) hash_ok={}",
            target, r.keyframe_tick, r.steps, r.total_ms, r.load_ms, r.step_ms, r.hash_ok
        ));
    }
    let scrub_avg = scrub_totals.iter().sum::<f64>() / scrub_totals.len() as f64;
    let scrub_worst = scrub_totals.iter().cloned().fold(0.0f64, f64::max);
    let scrub_at0 = scrub_totals[0];
    let scrub_at100 = *scrub_totals.last().unwrap();
    let scrub_avg_load = scrub_loads.iter().sum::<f64>() / scrub_loads.len() as f64;
    let scrub_step_per_tick = if scrub_steps > 0 { scrub_steps_ms.iter().sum::<f64>() / scrub_steps as f64 } else { 0.0 };
    out("scrub_avg_ms", format!("{:.3}", scrub_avg));
    out("scrub_worst_ms", format!("{:.3}", scrub_worst));
    out("scrub_at0_ms", format!("{:.3}", scrub_at0));
    out("scrub_at100_ms", format!("{:.3}", scrub_at100));
    out("scrub_avg_load_ms", format!("{:.3}", scrub_avg_load));
    out("scrub_step_ms_per_tick", format!("{:.4}", scrub_step_per_tick));
    out("scrub_hash_ok", if scrub_all_ok { 1 } else { 0 });
    // 远端 tick
    let r_far = scrub(&tl, TOTAL_TICKS - 1);
    out("scrub_9999_ms", format!("{:.3}", r_far.total_ms));
    out("scrub_9999_ok", if r_far.hash_ok { 1 } else { 0 });
    text(&format!(
        "scrub interval 100: avg {:.1} ms, worst {:.1} ms (offset 100 = 0 steps? no: {:.1} ms), load avg {:.1} ms, step {:.3} ms/tick, all hash_ok={}",
        scrub_avg, scrub_worst, scrub_at100, scrub_avg_load, scrub_step_per_tick, scrub_all_ok
    ));

    // 512^2 / kf every 40 ticks（对比关键帧间隔 40）
    let tl40 = record_run(SEED, 512, 512, 2_000, 2_000, 40, ScriptKind::Main);
    let mut s40_totals = Vec::new();
    let mut s40_ok = true;
    for &o in &[0u64, 10, 20, 30, 39, 40] {
        let r = scrub(&tl40, 400 + o);
        s40_totals.push(r.total_ms);
        if !r.hash_ok {
            s40_ok = false;
        }
    }
    let s40_avg = s40_totals.iter().sum::<f64>() / s40_totals.len() as f64;
    let s40_worst = s40_totals.iter().cloned().fold(0.0f64, f64::max);
    out("kf40_record_ms", format!("{:.3}", tl40.record_ms));
    out("kf40_snapshot_bytes", tl40.keyframes[1].blob.len());
    out("scrub_kf40_avg_ms", format!("{:.3}", s40_avg));
    out("scrub_kf40_worst_ms", format!("{:.3}", s40_worst));
    out("scrub_kf40_ok", if s40_ok { 1 } else { 0 });
    text(&format!(
        "scrub 512^2 / kf=40 (2k ticks): avg {:.2} ms, worst {:.2} ms, snapshot {:.2} MiB",
        s40_avg,
        s40_worst,
        tl40.keyframes[1].blob.len() as f64 / (1024.0 * 1024.0)
    ));
    drop(tl40);

    // ------------------------------------------------------------------
    section("5. BRANCH FROM KEYFRAME T=1200 (A full / B sparse / B-cow)");
    let base_load_t = Instant::now();
    let base_chk = load_snapshot(&kf1200.blob).expect("base");
    let base_load_ms = ms(base_load_t.elapsed());
    out("branch_base_load_ms", format!("{:.3}", base_load_ms));
    out("branch_base_hash_ok", if base_chk.world_hash() == kf1200.world_hash { 1 } else { 0 });

    // A: full snapshot copy
    let ra = create_full_branch(&base, 1, "if-no-meteor", Some(kf1200.world_hash));
    out("branchA_create_ms", format!("{:.3}", ra.create_ms));
    out("branchA_encode_ms", format!("{:.3}", ra.encode_ms));
    out("branchA_worldhash_ms", format!("{:.3}", ra.world_hash_ms));
    out("branchA_bytes", ra.branch.extra_bytes());
    let (restore_a_ms, world_a0) = bench_reps(3, || ra.branch.restore().expect("restore A"));
    out("branchA_restore_ms", format!("{:.3}", restore_a_ms));
    out("branchA_restore_ok", if world_a0.state_hash() == ra.branch.state_hash { 1 } else { 0 });

    // B: sparse delta
    let rb = create_sparse_branch(&base, kf1200.world_hash, 1, "if-no-meteor", Some(kf1200.world_hash));
    let mut sb = rb.branch;
    out("branchB_create_ms", format!("{:.4}", rb.create_ms));
    out("branchB_materialize_ms", format!("{:.3}", rb.materialize_ms));
    out("branchB_fork_bytes", rb.extra_bytes);
    // B-cow: chunk copy-on-write
    let rc = create_cow_branch(&base, kf1200.world_hash, 1, "if-no-meteor", Some(kf1200.world_hash));
    let mut cb = rc.branch;
    out("branchCow_create_ms", format!("{:.4}", rc.create_ms));
    out("branchCow_materialize_ms", format!("{:.3}", rc.materialize_ms));
    out("branchCow_fork_bytes", rc.extra_bytes);

    // 演化到 2000（省略陨石）
    let run_b = evolve_world(&mut sb.world, END_TICK, ScriptKind::NoMeteor);
    let t_d = Instant::now();
    sb.refresh_delta(&base, run_b.commands.clone());
    let sparse_delta_ms = ms(t_d.elapsed());
    out("branchB_evolve_ms", format!("{:.3}", run_b.step_ms));
    out("branchB_delta_ms", format!("{:.3}", sparse_delta_ms));
    out("branchB_delta_bytes_200", sb.extra_bytes());
    out("branchB_delta_cells_200", sb.delta.cells.len());
    out("branchB_delta_upsert_200", sb.delta.entities_upsert.len());
    out("branchB_delta_deleted_200", sb.delta.entities_deleted.len());
    out("branchB_delta_events_200", sb.delta.events_added.len());
    out("branchB_delta_commands_200", sb.delta.commands.len());
    out("branchB_ratio_200_pct", format!("{:.3}", sb.extra_bytes() as f64 / snap_bytes as f64 * 100.0));
    out("branchB_fork_ratio_pct", format!("{:.5}", rb.extra_bytes as f64 / snap_bytes as f64 * 100.0));

    let (restore_b_cold_ms, rb_cold) = bench_reps(3, || restore_sparse_cold(&kf1200.blob, &sb.meta_bytes, &sb.delta_bytes).expect("restore B cold"));
    out("branchB_cold_restore_ms", format!("{:.3}", restore_b_cold_ms));
    let (restore_b_warm_ms, rb_warm) = bench_reps(3, || restore_sparse_warm(&base, &sb.meta_bytes, &sb.delta_bytes).expect("restore B warm"));
    out("branchB_warm_restore_ms", format!("{:.3}", restore_b_warm_ms));
    let sb_wh = sb.world.world_hash();
    out("branchB_restore_ok", if rb_cold.0.state_hash() == sb.world.state_hash() && rb_cold.0.world_hash() == sb_wh && rb_warm.state_hash() == sb.world.state_hash() && rb_warm.world_hash() == sb_wh { 1 } else { 0 });

    let run_c = evolve_world(&mut cb.world, END_TICK, ScriptKind::NoMeteor);
    let t_cd = Instant::now();
    cb.refresh_delta(&base, run_c.commands.clone());
    let cow_delta_ms = ms(t_cd.elapsed());
    out("branchCow_evolve_ms", format!("{:.3}", run_c.step_ms));
    out("branchCow_delta_ms", format!("{:.3}", cow_delta_ms));
    out("branchCow_owned_200", cb.owned_chunk_count());
    out("branchCow_bytes_200", cb.extra_bytes());
    out("branchCow_ratio_200_pct", format!("{:.3}", cb.extra_bytes() as f64 / snap_bytes as f64 * 100.0));
    let (restore_cow_ms, r_cow) = bench_reps(3, || {
        restore_cow_cold(&kf1200.blob, &cb.meta_bytes, &cb.dirty_bitmap, &cb.owned_chunks, &cb.tail, &cb.edelta_bytes).expect("restore cow")
    });
    out("branchCow_cold_restore_ms", format!("{:.3}", restore_cow_ms));
    out("branchCow_restore_ok", if r_cow.state_hash() == cb.world.state_hash() && r_cow.world_hash() == cb.world.world_hash() { 1 } else { 0 });

    // A 分支演化后的完整快照大小（参考）
    let mut wa = world_a0;
    let run_a = evolve_world(&mut wa, END_TICK, ScriptKind::NoMeteor);
    let t_as = Instant::now();
    let a_blob_evolved = save_snapshot(&wa);
    let a_evolved_save_ms = ms(t_as.elapsed());
    out("branchA_evolve_ms", format!("{:.3}", run_a.step_ms));
    out("branchA_evolved_bytes", a_blob_evolved.len());
    out("branchA_evolved_save_ms", format!("{:.3}", a_evolved_save_ms));
    out("branchA_evolved_ratio_pct", format!("{:.3}", a_blob_evolved.len() as f64 / snap_bytes as f64 * 100.0));

    // 确定性：同 keyframe + 同 branch_id + 同命令 → 同 world_hash；分支 vs 主线内容一致；主线不受影响
    let mut d1 = create_sparse_branch(&base, kf1200.world_hash, 42, "det", Some(kf1200.world_hash)).branch;
    let mut d2 = create_sparse_branch(&base, kf1200.world_hash, 42, "det", Some(kf1200.world_hash)).branch;
    evolve_world(&mut d1.world, 1700, ScriptKind::NoMeteor);
    evolve_world(&mut d2.world, 1700, ScriptKind::NoMeteor);
    let det_ok = d1.world.world_hash() == d2.world.world_hash() && d1.world.world_hash() != base.world_hash();
    out("branch_determinism_ok", if det_ok { 1 } else { 0 });

    let mut same = create_sparse_branch(&base, kf1200.world_hash, 55, "if-same-as-main", Some(kf1200.world_hash)).branch;
    let run_same = evolve_world(&mut same.world, END_TICK, ScriptKind::Main);
    let main2000 = load_snapshot(&kf2000.blob).expect("main 2000");
    let same_state_ok = same.world.state_hash() == tl.ticks[(END_TICK - 1) as usize].state_hash;
    let same_base_ok = same.world.base_state_hash() == main2000.base_state_hash();
    out("branch_same_cmds_state_eq_main", if same_state_ok { 1 } else { 0 });
    out("branch_same_cmds_base_hash_eq_main", if same_base_ok { 1 } else { 0 });

    // 首分歧：主线 vs 省略陨石分支
    let mut main_hashes: Vec<(u64, [u8; 32])> = Vec::with_capacity((END_TICK - FORK_TICK + 1) as usize);
    main_hashes.push((FORK_TICK, kf1200.state_hash));
    for t in (FORK_TICK + 1)..=END_TICK {
        main_hashes.push((t, tl.ticks[(t - 1) as usize].state_hash));
    }
    let div_no_meteor = first_divergence_tick(&main_hashes, &run_b.state_hashes);
    let div_same = first_divergence_tick(&main_hashes, &run_same.state_hashes);
    out("branch_first_div_tick_no_meteor", div_no_meteor.map(|v| v as i64).unwrap_or(-1));
    out("branch_first_div_tick_same_cmds", div_same.map(|v| v as i64).unwrap_or(-1));
    let iso_ok = base.state_hash() == kf1200.state_hash && scrub(&tl, 1800).hash_ok && scrub(&tl, END_TICK).hash_ok;
    out("branch_isolation_ok", if iso_ok { 1 } else { 0 });

    // ------------------------------------------------------------------
    section("6. BRANCH DIFF");
    let t_diff = Instant::now();
    let diff_main_b = diff_worlds(&main2000, &sb.world, FORK_TICK);
    let diff_ms = ms(t_diff.elapsed());
    out("diff_ms", format!("{:.3}", diff_ms));
    out("diff_pop_a", diff_main_b.pop_a);
    out("diff_pop_b", diff_main_b.pop_b);
    out("diff_pop_delta", diff_main_b.pop_delta);
    out("diff_terrain_cells", diff_main_b.terrain_diff_cells);
    out("diff_terrain_elev_cells", diff_main_b.terrain_diff_elev_cells);
    out("diff_terrain_water_cells", diff_main_b.terrain_diff_water_cells);
    out("diff_events_a", diff_main_b.events_a);
    out("diff_events_b", diff_main_b.events_b);
    out("diff_events_common", diff_main_b.events_common);
    out("diff_first_event_tick", diff_main_b.first_diff_event.map(|v| v as i64).unwrap_or(-1));
    out("diff_first_diff_cell", diff_main_b.first_diff_cell.map(|v| v as i64).unwrap_or(-1));
    text(&format!("diff(main@2000, if-no-meteor@2000): {}", diff_main_b.summary()));

    // 分支 vs 分支：省略陨石 vs 额外 Spawn
    let mut sb2 = create_sparse_branch(&base, kf1200.world_hash, 2, "if-extra-spawn", Some(kf1200.world_hash)).branch;
    let run2 = evolve_world(&mut sb2.world, END_TICK, ScriptKind::ExtraSpawn);
    sb2.refresh_delta(&base, run2.commands.clone());
    let t_diff2 = Instant::now();
    let diff_bb = diff_worlds(&sb.world, &sb2.world, FORK_TICK);
    let diff_bb_ms = ms(t_diff2.elapsed());
    out("diff_bb_ms", format!("{:.3}", diff_bb_ms));
    out("diff_bb_pop_delta", diff_bb.pop_delta);
    out("diff_bb_terrain_cells", diff_bb.terrain_diff_cells);
    out("diff_bb_events_a", diff_bb.events_a);
    out("diff_bb_events_b", diff_bb.events_b);
    out("diff_bb_events_common", diff_bb.events_common);
    out("diff_bb_first_event_tick", diff_bb.first_diff_event.map(|v| v as i64).unwrap_or(-1));
    text(&format!("diff(if-no-meteor, if-extra-spawn)@2000: {}", diff_bb.summary()));

    // ------------------------------------------------------------------
    section("7. 10 BRANCHES x 200 TICKS / 100 BRANCHES x 20 TICKS STORAGE");
    // 10 branches x 200 ticks
    let mut b10_sparse_total = 0usize;
    let mut b10_cow_total = 0usize;
    let mut b10_a_total = 0usize;
    let mut b10_cells = 0usize;
    let mut b10_owned = 0usize;
    let mut b10_sparse_restore = Vec::new();
    let mut b10_cow_restore = Vec::new();
    let mut b10_ok = true;
    for i in 0..10u64 {
        let bid = 1000 + i;
        let script = if i % 2 == 0 { ScriptKind::NoMeteor } else { ScriptKind::ExtraSpawn };
        let mut sp = create_sparse_branch(&base, kf1200.world_hash, bid, "b10", Some(kf1200.world_hash)).branch;
        let run = evolve_world(&mut sp.world, FORK_TICK + 200, script);
        sp.refresh_delta(&base, run.commands.clone());
        b10_sparse_total += sp.extra_bytes();
        b10_cells += sp.delta.cells.len();
        let tr = Instant::now();
        let rw = restore_sparse_cold(&kf1200.blob, &sp.meta_bytes, &sp.delta_bytes).expect("restore b10");
        b10_sparse_restore.push(ms(tr.elapsed()));
        if rw.0.state_hash() != sp.world.state_hash() {
            b10_ok = false;
        }
        let mut cw = create_cow_branch(&base, kf1200.world_hash, bid, "b10", Some(kf1200.world_hash)).branch;
        let run_c = evolve_world(&mut cw.world, FORK_TICK + 200, script);
        cw.refresh_delta(&base, run_c.commands.clone());
        b10_cow_total += cw.extra_bytes();
        b10_owned += cw.owned_chunk_count();
        let tr = Instant::now();
        let rw = restore_cow_cold(&kf1200.blob, &cw.meta_bytes, &cw.dirty_bitmap, &cw.owned_chunks, &cw.tail, &cw.edelta_bytes).expect("restore cow10");
        b10_cow_restore.push(ms(tr.elapsed()));
        if rw.state_hash() != cw.world.state_hash() {
            b10_ok = false;
        }
        let fa = create_full_branch(&base, bid, "b10", Some(kf1200.world_hash));
        b10_a_total += fa.branch.extra_bytes();
    }
    out("branches10_sparse_total_bytes", b10_sparse_total);
    out("branches10_sparse_avg_bytes", b10_sparse_total / 10);
    out("branches10_sparse_avg_cells", b10_cells / 10);
    out("branches10_cow_total_bytes", b10_cow_total);
    out("branches10_cow_avg_bytes", b10_cow_total / 10);
    out("branches10_cow_avg_owned", b10_owned / 10);
    out("branches10_A_total_bytes", b10_a_total);
    out("branches10_sparse_restore_avg_ms", format!("{:.3}", b10_sparse_restore.iter().sum::<f64>() / 10.0));
    out("branches10_cow_restore_avg_ms", format!("{:.3}", b10_cow_restore.iter().sum::<f64>() / 10.0));
    out("branches10_restore_ok", if b10_ok { 1 } else { 0 });
    text(&format!(
        "10 branches x 200 ticks: A full {:.1} MiB | sparse {:.2} MiB ({:.2}% of A) | cow {:.1} MiB ({:.1}% of A)",
        b10_a_total as f64 / 1048576.0,
        b10_sparse_total as f64 / 1048576.0,
        b10_sparse_total as f64 / b10_a_total as f64 * 100.0,
        b10_cow_total as f64 / 1048576.0,
        b10_cow_total as f64 / b10_a_total as f64 * 100.0
    ));

    // 100 branches x 20 ticks
    let mut b100_sparse_total = 0usize;
    let mut b100_cow_total = 0usize;
    let mut b100_cells = 0usize;
    let mut b100_owned = 0usize;
    let mut b100_sparse_create_ms = 0.0;
    let mut b100_cow_refresh_ms = 0.0;
    let mut b100_sparse_refresh_ms = 0.0;
    let mut b100_restore = Vec::new();
    let mut b100_ok = true;
    for i in 0..100u64 {
        let bid = 2000 + i;
        let script = if i % 2 == 0 { ScriptKind::NoMeteor } else { ScriptKind::ExtraSpawn };
        let cr = create_sparse_branch(&base, kf1200.world_hash, bid, "b100", Some(kf1200.world_hash));
        b100_sparse_create_ms += cr.create_ms;
        let mut sp = cr.branch;
        let run = evolve_world(&mut sp.world, FORK_TICK + 20, script);
        let tr = Instant::now();
        sp.refresh_delta(&base, run.commands.clone());
        b100_sparse_refresh_ms += ms(tr.elapsed());
        b100_sparse_total += sp.extra_bytes();
        b100_cells += sp.delta.cells.len();
        if i < 5 {
            let tr2 = Instant::now();
            let rw = restore_sparse_cold(&kf1200.blob, &sp.meta_bytes, &sp.delta_bytes).expect("restore b100");
            b100_restore.push(ms(tr2.elapsed()));
            if rw.0.state_hash() != sp.world.state_hash() {
                b100_ok = false;
            }
        }
        let mut cw = create_cow_branch(&base, kf1200.world_hash, bid, "b100", Some(kf1200.world_hash)).branch;
        let run_c = evolve_world(&mut cw.world, FORK_TICK + 20, script);
        let tc = Instant::now();
        cw.refresh_delta(&base, run_c.commands.clone());
        b100_cow_refresh_ms += ms(tc.elapsed());
        b100_cow_total += cw.extra_bytes();
        b100_owned += cw.owned_chunk_count();
    }
    let b100_a_total = b10_a_total / 10 * 100; // 每个全量分支快照大小相同；10 分支实测均值 ×100 [推算]
    out("branches100_sparse_total_bytes", b100_sparse_total);
    out("branches100_sparse_avg_bytes", b100_sparse_total / 100);
    out("branches100_sparse_avg_cells", b100_cells / 100);
    out("branches100_cow_total_bytes", b100_cow_total);
    out("branches100_cow_avg_bytes", b100_cow_total / 100);
    out("branches100_cow_avg_owned", b100_owned / 100);
    out("branches100_A_total_bytes", b100_a_total);
    out("branches100_sparse_create_total_ms", format!("{:.3}", b100_sparse_create_ms));
    out("branches100_sparse_refresh_total_ms", format!("{:.3}", b100_sparse_refresh_ms));
    out("branches100_cow_refresh_total_ms", format!("{:.3}", b100_cow_refresh_ms));
    out("branches100_sparse_restore_avg_ms", format!("{:.3}", b100_restore.iter().sum::<f64>() / b100_restore.len().max(1) as f64));
    out("branches100_restore_ok", if b100_ok { 1 } else { 0 });
    out("branches100_sparse_vs_A_pct", format!("{:.3}", b100_sparse_total as f64 / b100_a_total as f64 * 100.0));
    text(&format!(
        "100 branches x 20 ticks: A full {:.1} MiB (extrapolated from 10-branch measured mean) | sparse {:.1} MiB ({:.2}% of A) | cow {:.1} MiB ({:.1}% of A)",
        b100_a_total as f64 / 1048576.0,
        b100_sparse_total as f64 / 1048576.0,
        b100_sparse_total as f64 / b100_a_total as f64 * 100.0,
        b100_cow_total as f64 / 1048576.0,
        b100_cow_total as f64 / b100_a_total as f64 * 100.0
    ));

    // ------------------------------------------------------------------
    section("8. EVENT / BOOKMARK QUERIES");
    let q_ev = {
        let t = Instant::now();
        let mut n = 0usize;
        for _ in 0..1000 {
            n += events_in_range(&tl, 5000, 6000).len();
        }
        std::hint::black_box(n);
        t.elapsed().as_secs_f64() * 1e6 / 1000.0
    };
    let q_bm = {
        let t = Instant::now();
        let mut n = 0usize;
        for _ in 0..1000 {
            n += bookmarks_in_range(&tl, 0, TOTAL_TICKS).len();
        }
        std::hint::black_box(n);
        t.elapsed().as_secs_f64() * 1e6 / 1000.0
    };
    let q_nx = {
        let t = Instant::now();
        let mut n = 0usize;
        for i in 0..1000u64 {
            if next_bookmark(&tl, (i * 10) % TOTAL_TICKS).is_some() {
                n += 1;
            }
        }
        std::hint::black_box(n);
        t.elapsed().as_secs_f64() * 1e6 / 1000.0
    };
    let q_bk = {
        let t = Instant::now();
        let mut n = 0u64;
        for _ in 0..1000 {
            n = n.wrapping_add(bucket_event_count(&tl, 0, 99));
        }
        std::hint::black_box(n);
        t.elapsed().as_secs_f64() * 1e6 / 1000.0
    };
    out("query_events_range_us", format!("{:.3}", q_ev));
    out("query_bookmarks_range_us", format!("{:.3}", q_bm));
    out("query_next_bookmark_us", format!("{:.3}", q_nx));
    out("query_bucket_count_us", format!("{:.3}", q_bk));

    // 10k keyframes synthetic binary search
    let big_kf: Vec<u64> = (0..10_000u64).map(|i| i * 100).collect();
    let q_kf10k = {
        let t = Instant::now();
        let mut acc = 0u64;
        for i in 0..10_000u64 {
            let target = (i * 997) % 1_000_000;
            let idx = big_kf.partition_point(|&k| k <= target).saturating_sub(1);
            acc = acc.wrapping_add(big_kf[idx]);
        }
        std::hint::black_box(acc);
        t.elapsed().as_secs_f64() * 1e6 / 10_000.0
    };
    out("kf_lookup_10k_us", format!("{:.4}", q_kf10k));

    // ------------------------------------------------------------------
    section("9. 10M-TICK EXTRAPOLATION & P1 GATE");
    let step_ms_toy = scrub_step_per_tick;
    let cmds_per_tick = tl.cmd_log.len() as f64 / TOTAL_TICKS as f64;
    let events_per_tick = tl.events.len() as f64 / TOTAL_TICKS as f64;
    let bm_per_tick = tl.bookmarks.len() as f64 / TOTAL_TICKS as f64;
    let tenm = 10_000_000.0f64;
    let tenm_cmd_bytes = cmds_per_tick * CMD_BYTES as f64 * tenm;
    let tenm_statehash_full_bytes = 40.0 * tenm;
    let tenm_statehash_sampled_bytes = 40.0 * tenm / 50.0;
    let tenm_events_bytes = events_per_tick * EVENT_BYTES as f64 * tenm;
    let tenm_bookmark_bytes = bm_per_tick * 64.0 * tenm;
    let tenm_naive_kf_bytes = (tenm / KF_INTERVAL as f64) * snap_bytes as f64;
    let anchors_in_budget = ((64.0 * 1024.0 * 1024.0) / snap_bytes as f64).floor().max(1.0);
    let spacing_old = tenm / anchors_in_budget;
    let tenm_worst_seek_old_toy_ms = spacing_old * step_ms_toy;
    let tenm_worst_seek_old_prod_ms = spacing_old * 2.32;
    let tenm_record_sec_toy = tenm * (step_ms_toy + sh_us / 1000.0) / 1000.0;
    out("tenm_cmd_bytes", format!("{:.0}", tenm_cmd_bytes));
    out("tenm_statehash_full_bytes", format!("{:.0}", tenm_statehash_full_bytes));
    out("tenm_statehash_sampled50_bytes", format!("{:.0}", tenm_statehash_sampled_bytes));
    out("tenm_events_bytes", format!("{:.0}", tenm_events_bytes));
    out("tenm_bookmark_bytes", format!("{:.0}", tenm_bookmark_bytes));
    out("tenm_naive_kf_bytes", format!("{:.0}", tenm_naive_kf_bytes));
    out("tenm_budget_anchors", anchors_in_budget);
    out("tenm_old_anchor_spacing_ticks", format!("{:.0}", spacing_old));
    out("tenm_worst_seek_old_toy_ms", format!("{:.1}", tenm_worst_seek_old_toy_ms));
    out("tenm_worst_seek_old_prod232_ms", format!("{:.1}", tenm_worst_seek_old_prod_ms));
    out("tenm_record_sec_toy", format!("{:.1}", tenm_record_sec_toy));
    out("tenm_recent_seek_400_toy_ms", format!("{:.2}", 400.0 * step_ms_toy));
    out("tenm_recent_seek_400_prod232_ms", format!("{:.1}", 400.0 * 2.32));
    text(&format!(
        "10M ticks: cmds {:.1} MiB; StateHash full {:.0} MiB (50-tick sampled {:.1} MiB); events {:.0} MiB; naive kf/100 = {:.1} TiB; Balanced budget 64 MiB -> {:.0} anchors, old spacing {:.0} ticks, worst seek toy {:.0} ms / prod@2.32ms {:.1} s; toy record time {:.0} s",
        tenm_cmd_bytes / 1048576.0,
        tenm_statehash_full_bytes / 1048576.0,
        tenm_statehash_sampled_bytes / 1048576.0,
        tenm_events_bytes / 1048576.0,
        tenm_naive_kf_bytes / (1024.0f64.powi(4)),
        anchors_in_budget,
        spacing_old,
        tenm_worst_seek_old_toy_ms,
        tenm_worst_seek_old_prod_ms / 1000.0,
        tenm_record_sec_toy
    ));

    // Gate thresholds (I-06 verdict: branch increment >= 50% of full snapshot OR restore > 200 ms -> fallback to P0)
    let ratio_fork = rb.extra_bytes as f64 / snap_bytes as f64 * 100.0;
    let ratio_200 = sb.extra_bytes() as f64 / snap_bytes as f64 * 100.0;
    let cow_ratio_200 = cb.extra_bytes() as f64 / snap_bytes as f64 * 100.0;
    let gate_ratio_ok = ratio_fork < 50.0 && ratio_200 < 50.0;
    let gate_cow_ok = cow_ratio_200 < 50.0;
    let gate_restore_ok = restore_b_cold_ms <= 200.0 && restore_b_warm_ms <= 200.0 && restore_a_ms <= 200.0;
    let gate_100_ok = (b100_sparse_total as f64 / b100_a_total as f64 * 100.0) < 50.0;
    let gate_ok = gate_ratio_ok && gate_restore_ok && gate_100_ok && det_ok && iso_ok && sb_restore_ok_flag(&rb_cold, &sb, &sb_wh);
    out("gate_ratio_fork_pct", format!("{:.5}", ratio_fork));
    out("gate_ratio_200_pct", format!("{:.3}", ratio_200));
    out("gate_cow_ratio_200_pct", format!("{:.3}", cow_ratio_200));
    out("gate_restore_B_cold_ms", format!("{:.3}", restore_b_cold_ms));
    out("gate_restore_B_warm_ms", format!("{:.3}", restore_b_warm_ms));
    out("gate_restore_A_ms", format!("{:.3}", restore_a_ms));
    out("gate_restore_cow_ms", format!("{:.3}", restore_cow_ms));
    out("gate_sparse_ratio_ok", if gate_ratio_ok { 1 } else { 0 });
    out("gate_cow_ratio_ok", if gate_cow_ok { 1 } else { 0 });
    out("gate_restore_ok", if gate_restore_ok { 1 } else { 0 });
    out("gate_branches100_sparse_ok", if gate_100_ok { 1 } else { 0 });
    out("gate_p1_go", if gate_ok { 1 } else { 0 });
    text(&format!(
        "GATE P1 (thresholds: branch increment < 50% of full snapshot; restore <= 200 ms): sparse fork {:.4}% / +200t {:.2}% / 100-branch {:.2}% of full -> {}; restore sparse cold {:.1} ms / warm {:.1} ms / full {:.1} ms -> {}; cow +200t {:.1}% -> {}",
        ratio_fork,
        ratio_200,
        b100_sparse_total as f64 / b100_a_total as f64 * 100.0,
        if gate_ratio_ok && gate_100_ok { "PASS" } else { "FAIL" },
        restore_b_cold_ms,
        restore_b_warm_ms,
        restore_a_ms,
        if gate_restore_ok { "PASS" } else { "FAIL" },
        cow_ratio_200,
        if gate_cow_ok { "PASS" } else { "FAIL (use sparse, not chunk COW)" }
    ));
    text(&format!(
        "VERDICT: {}",
        if gate_ok {
            "GO for P1 If-world branch using SPARSE delta (keyframe ref + meta + sparse cell/entity/event delta), conditional on R0 v0.4 + production gates E-Z/E-STEP; chunk-level COW is NO-GO under diffuse writes"
        } else {
            "NO-GO: fallback to P0 replay-only"
        }
    ));
}

fn sb_restore_ok_flag(rb_cold: &(World, BranchMeta), sb: &SparseBranch, sb_wh: &[u8; 32]) -> bool {
    rb_cold.0.state_hash() == sb.world.state_hash() && &rb_cold.0.world_hash() == sb_wh
}
