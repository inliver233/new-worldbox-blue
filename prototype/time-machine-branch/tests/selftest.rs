//! time-machine-branch 自测（>=20 项）：快照/回放/scrub/分支/增量/COW/diff/边界/确定性。

use std::sync::OnceLock;

use time_machine_branch::blake3;
use time_machine_branch::branch::*;
use time_machine_branch::snapshot::*;
use time_machine_branch::timeline::*;
use time_machine_branch::world::*;

const T_SEED: u64 = 0xABCD_2026_1217;
const T_W: u16 = 256;
const T_H: u16 = 256;
const T_ENT: u32 = 400;
const T_TICKS: u64 = 1800;
const T_KF: u64 = 100;

fn tl() -> &'static Timeline {
    static TL: OnceLock<Timeline> = OnceLock::new();
    TL.get_or_init(|| record_run(T_SEED, T_W, T_H, T_ENT, T_TICKS, T_KF, ScriptKind::Main))
}

fn load_kf(tick: u64) -> World {
    let kf = tl().keyframe_at(tick).expect("keyframe");
    load_snapshot(&kf.blob).expect("load keyframe")
}

// ---------------------------------------------------------------------------
// 1. 快照 round-trip / 损坏 / 版本 / RLE
// ---------------------------------------------------------------------------
#[test]
fn t01_snapshot_roundtrip_world_hash() {
    let w = World::new(0x1111, 256, 256, 300);
    let blob = save_snapshot(&w);
    let w2 = load_snapshot(&blob).expect("load");
    assert_eq!(w.world_hash(), w2.world_hash());
    assert_eq!(w.base_state_hash(), w2.base_state_hash());
    assert_eq!(w.state_hash(), w2.state_hash());
    assert_eq!(w.terrain, w2.terrain);
    assert_eq!(w.entities, w2.entities);
    assert_eq!(w.events, w2.events);
    assert_eq!(w.tick, w2.tick);
    assert_eq!(w.world_id, w2.world_id);
}

#[test]
fn t02_snapshot_reencode_bytes_identical() {
    let w = load_kf(300);
    let blob = save_snapshot(&w);
    let w2 = load_snapshot(&blob).unwrap();
    let blob2 = save_snapshot(&w2);
    assert_eq!(blob, blob2);
    let raw = 256usize * 256 * 16;
    assert!(blob.len() < raw, "RLE should compress toy terrain: {} vs {}", blob.len(), raw);
}

#[test]
fn t03_snapshot_corruption_version_truncation() {
    let w = World::new(0x2222, 256, 256, 100);
    let blob = save_snapshot(&w);
    // 1 bit in body
    let mut bad = blob.clone();
    let mid = bad.len() / 2;
    bad[mid] ^= 0x01;
    assert_eq!(load_snapshot(&bad).err(), Some(LoadError::BadChecksum));
    // bad magic (checked before checksum)
    let mut bad_magic = blob.clone();
    bad_magic[0] = b'X';
    assert_eq!(load_snapshot(&bad_magic).err(), Some(LoadError::BadMagic));
    // truncated
    let trunc = &blob[..blob.len() - 10];
    assert!(matches!(load_snapshot(trunc), Err(LoadError::BadChecksum) | Err(LoadError::Truncated)));
    // higher version with valid checksum
    let mut v2 = blob[..blob.len() - 32].to_vec();
    v2[4..6].copy_from_slice(&2u16.to_le_bytes());
    let sum = blake3::hash(&v2);
    v2.extend_from_slice(&sum);
    assert_eq!(load_snapshot(&v2).err(), Some(LoadError::UnsupportedVersion(2)));
}

#[test]
fn t28_rle_terrain_roundtrip() {
    for (w, h, seed) in [(256u16, 256u16, 1u64), (512, 512, 2), (256, 512, 3)] {
        let world = World::new(seed, w, h, 10);
        let enc = encode_terrain(&world.terrain, w as usize, h as usize);
        let dec = decode_terrain(&enc, w as usize, h as usize).unwrap();
        assert_eq!(world.terrain, dec);
        assert!(enc.len() < world.terrain.len());
    }
}

// ---------------------------------------------------------------------------
// 2. 回放 / 时间轴 / scrub
// ---------------------------------------------------------------------------
#[test]
fn t04_replay_all_matches_timeline() {
    let t = tl();
    let rp = replay_all(t);
    assert!(rp.hash_ok, "mismatches={}", rp.mismatches);
    assert_eq!(rp.ticks, T_TICKS);
    assert_eq!(rp.final_world_hash, t.world_hash_at_end);
    assert_eq!(rp.final_world_hash, load_kf(T_TICKS).world_hash());
}

#[test]
fn t05_scrub_any_tick_matches_recorded() {
    let t = tl();
    for target in [0u64, 1, 17, 100, 101, 250, 399, 400, 401, 550, 799, 800, 1200, 1600, 1601, 1799, 1800] {
        let r = scrub(t, target);
        assert_eq!(r.world.tick, target);
        assert!(r.hash_ok, "scrub target {} hash mismatch", target);
        assert!(r.hash_checked);
    }
}

#[test]
fn t06_scrub_from_nearest_keyframe() {
    let t = tl();
    let r = scrub(t, 457);
    assert_eq!(r.keyframe_tick, 400);
    assert_eq!(r.steps, 57);
    assert!(r.hash_ok);
    let r2 = scrub(t, 400);
    assert_eq!(r2.keyframe_tick, 400);
    assert_eq!(r2.steps, 0);
    assert!(r2.hash_ok);
    let r3 = scrub(t, 0);
    assert_eq!(r3.keyframe_tick, 0);
    assert_eq!(r3.steps, 0);
    assert!(r3.hash_ok);
}

#[test]
fn t07_scrub_deterministic_two_instances() {
    let t = tl();
    let a = scrub(t, 777);
    let b = scrub(t, 777);
    assert_eq!(a.world.world_hash(), b.world.world_hash());
    assert_eq!(a.world.state_hash(), b.world.state_hash());
    assert_eq!(a.world.terrain, b.world.terrain);
    assert_eq!(a.world.entities, b.world.entities);
}

#[test]
fn t08_timeline_determinism_two_records() {
    let a = record_run(0x777, 256, 256, 150, 300, 100, ScriptKind::Main);
    let b = record_run(0x777, 256, 256, 150, 300, 100, ScriptKind::Main);
    assert_eq!(a.world_hash_at_end, b.world_hash_at_end);
    assert_eq!(a.ticks.len(), b.ticks.len());
    for i in 0..a.ticks.len() {
        assert_eq!(a.ticks[i].state_hash, b.ticks[i].state_hash);
    }
    assert_eq!(a.keyframes.len(), b.keyframes.len());
    for i in 0..a.keyframes.len() {
        assert_eq!(a.keyframes[i].blob, b.keyframes[i].blob);
        assert_eq!(a.keyframes[i].world_hash, b.keyframes[i].world_hash);
    }
}

#[test]
fn t09_events_bookmark_index_queries() {
    let t = tl();
    // 全量 vs 暴力过滤
    for (lo, hi) in [(0u64, 0u64), (0, 100), (99, 101), (100, 200), (500, 700), (1590, 1620), (1700, 1800), (2000, 3000)] {
        let got = events_in_range(t, lo, hi);
        let brute: Vec<Event> = t.events.iter().cloned().filter(|e| e.tick >= lo && e.tick <= hi).collect();
        assert_eq!(got.len(), brute.len(), "range {}..{}", lo, hi);
        assert_eq!(got, &brute[..]);
        let bm = bookmarks_in_range(t, lo, hi);
        let bm_brute: Vec<Bookmark> = t.bookmarks.iter().cloned().filter(|b| b.tick >= lo && b.tick <= hi).collect();
        assert_eq!(bm.len(), bm_brute.len());
    }
    // 书签有序
    for w in t.bookmarks.windows(2) {
        assert!(w[0].tick < w[1].tick || (w[0].tick == w[1].tick && w[0].event_id < w[1].event_id));
        assert!(w[0].importance >= BOOKMARK_IMPORTANCE);
    }
    // 桶计数总和 == 事件总数
    let sum: u64 = t.event_buckets.iter().map(|&x| x as u64).sum();
    assert_eq!(sum, t.events.len() as u64);
    assert_eq!(bucket_event_count(t, 0, t.event_buckets.len() - 1), t.events.len() as u64);
    // 所有事件按 tick 非降序
    for w in t.events.windows(2) {
        assert!(w[0].tick <= w[1].tick);
    }
}

#[test]
fn t10_bookmark_navigation_boundaries() {
    let t = tl();
    assert!(t.bookmarks.len() >= 10, "expected chronicle bookmarks, got {}", t.bookmarks.len());
    let first = t.bookmarks[0].tick;
    let last = t.bookmarks.last().unwrap().tick;
    assert!(next_bookmark(t, 0).is_some());
    assert_eq!(next_bookmark(t, first).unwrap().tick, first);
    // 书签含 tick 0 编年史事件：first == 0 时 prev(0) 即首书签；否则 first-1 无书签
    if first == 0 {
        assert_eq!(prev_bookmark(t, 0).unwrap().tick, 0);
    } else {
        assert!(prev_bookmark(t, first - 1).is_none());
        assert_eq!(prev_bookmark(t, first).unwrap().tick, first);
    }
    assert_eq!(prev_bookmark(t, last).unwrap().tick, last);
    assert!(next_bookmark(t, last + 1).is_none());
    assert!(next_bookmark(t, T_TICKS + 1).is_none());
    assert!(bookmarks_in_range(t, T_TICKS + 5, T_TICKS + 10).is_empty());
    assert!(events_in_range(t, 9999, 10000).is_empty());
    assert!(events_in_range(t, 100, 50).is_empty());
    assert_eq!(nearest_keyframe_tick(t, 0), 0);
    assert_eq!(nearest_keyframe_tick(t, 99), 0);
    assert_eq!(nearest_keyframe_tick(t, 100), 100);
    assert_eq!(nearest_keyframe_tick(t, T_TICKS), T_TICKS);
}

#[test]
fn t30_clean_script_zero_commands() {
    let t = record_run(0x999, 256, 256, 100, 300, 100, ScriptKind::Clean);
    assert!(t.cmd_log.is_empty());
    assert_eq!(t.ticks.len(), 300);
    let rp = replay_all(&t);
    assert!(rp.hash_ok);
    let r = scrub(&t, 250);
    assert!(r.hash_ok);
    assert_eq!(r.steps, 50);
    let base = load_snapshot(&t.keyframe_at(100).unwrap().blob).unwrap();
    let mut sb = create_sparse_branch(&base, tl_key_hash(&t, 100), 5, "clean", None).branch;
    evolve_world(&mut sb.world, 200, ScriptKind::Clean);
    sb.refresh_delta(&base, Vec::new());
    let (rw, _) = restore_sparse_cold(&t.keyframe_at(100).unwrap().blob, &sb.meta_bytes, &sb.delta_bytes).unwrap();
    assert_eq!(rw.world_hash(), sb.world.world_hash());
}

fn tl_key_hash(t: &Timeline, tick: u64) -> [u8; 32] {
    t.keyframe_at(tick).unwrap().world_hash
}

// ---------------------------------------------------------------------------
// 3. 分支：身份 / 基线等价 / 确定性 / 隔离 / 同命令等价
// ---------------------------------------------------------------------------
#[test]
fn t11_branch_identity_and_base_hash_equivalence() {
    let base = load_kf(300);
    let kf_wh = tl().keyframe_at(300).unwrap().world_hash;
    let (b, meta) = branch_world_from_base(&base, 7, "if-x", Some(kf_wh));
    assert_ne!(b.world_id, base.world_id);
    assert_eq!(b.branch_id, 7);
    assert_eq!(b.world_seed, base.world_seed);
    assert_eq!(b.tick, base.tick);
    assert_eq!(b.epoch, 0);
    assert_eq!(b.seq, 0);
    assert_eq!(b.state_hash(), base.state_hash(), "content state hash excludes identity");
    assert_eq!(b.base_state_hash(), base.base_state_hash(), "base_state_hash excludes identity");
    assert_ne!(b.world_hash(), base.world_hash(), "world_hash includes identity");
    assert_eq!(meta.parent_world_id, base.world_id);
    assert_eq!(meta.parent_tick, 300);
    assert_eq!(meta.parent_world_hash, kf_wh);
    assert_eq!(meta.parent_state_hash, base.state_hash());
    assert_eq!(meta.world_id, b.world_id);
    assert_eq!(meta.seed_policy, SEED_POLICY_SAME);
}

#[test]
fn t12_branch_determinism_same_keyframe_same_cmds() {
    let base = load_kf(300);
    let kf_wh = tl().keyframe_at(300).unwrap().world_hash;
    let mut a = create_sparse_branch(&base, kf_wh, 11, "det", Some(kf_wh)).branch;
    let mut b = create_sparse_branch(&base, kf_wh, 11, "det", Some(kf_wh)).branch;
    evolve_world(&mut a.world, 600, ScriptKind::NoMeteor);
    evolve_world(&mut b.world, 600, ScriptKind::NoMeteor);
    assert_eq!(a.world.world_hash(), b.world.world_hash());
    // 不同 branch_id：身份不同 → world_hash 不同；内容相同 → base_state_hash/state_hash 相同
    let mut c = create_sparse_branch(&base, kf_wh, 12, "det2", Some(kf_wh)).branch;
    evolve_world(&mut c.world, 600, ScriptKind::NoMeteor);
    assert_ne!(c.world.world_hash(), a.world.world_hash());
    assert_eq!(c.world.base_state_hash(), a.world.base_state_hash());
    assert_eq!(c.world.state_hash(), a.world.state_hash());
    assert_ne!(c.world.world_id, a.world.world_id);
}

#[test]
fn t13_branch_does_not_affect_main() {
    let t = tl();
    let before = scrub(t, 500);
    assert!(before.hash_ok);
    let base = load_kf(300);
    let kf_wh = t.keyframe_at(300).unwrap().world_hash;
    let base_sh = base.state_hash();
    let mut sb = create_sparse_branch(&base, kf_wh, 3, "if", Some(kf_wh)).branch;
    evolve_world(&mut sb.world, 700, ScriptKind::ExtraSpawn);
    sb.refresh_delta(&base, Vec::new());
    // 主线：scrub 结果不变
    let after = scrub(t, 500);
    assert!(after.hash_ok);
    assert_eq!(before.world.state_hash(), after.world.state_hash());
    assert_eq!(before.world.world_hash(), after.world.world_hash());
    assert_eq!(t.ticks[499].state_hash, after.world.state_hash());
    // base 世界未被修改
    assert_eq!(base.state_hash(), base_sh);
    // 主线最终哈希不变
    assert_eq!(replay_all(t).final_world_hash, t.world_hash_at_end);
}

#[test]
fn t14_branch_same_cmds_matches_main_content() {
    let t = tl();
    let base = load_kf(300);
    let kf_wh = t.keyframe_at(300).unwrap().world_hash;
    let mut sb = create_sparse_branch(&base, kf_wh, 20, "same", Some(kf_wh)).branch;
    let run = evolve_world(&mut sb.world, 600, ScriptKind::Main);
    assert_eq!(run.state_hashes.len(), 301);
    assert_eq!(sb.world.state_hash(), t.ticks[599].state_hash);
    let main600 = load_kf(600);
    // 内容等价看 base_state_hash；world_hash 含身份（world_id/branch_id），分支必然不同
    assert_eq!(sb.world.base_state_hash(), main600.base_state_hash());
    assert_ne!(sb.world.world_hash(), main600.world_hash());
    assert_eq!(sb.world.state_hash(), main600.state_hash());
    // 稀疏恢复后一致（恢复出的分支身份与分支自身一致、内容与主线 600 一致）
    sb.refresh_delta(&base, run.commands);
    let (rw, _) = restore_sparse_cold(&t.keyframe_at(300).unwrap().blob, &sb.meta_bytes, &sb.delta_bytes).unwrap();
    assert_eq!(rw.world_hash(), sb.world.world_hash());
    assert_eq!(rw.base_state_hash(), main600.base_state_hash());
}

#[test]
fn t15_branch_first_divergence_no_meteor() {
    let t = tl();
    let base = load_kf(1500);
    let kf_wh = t.keyframe_at(1500).unwrap().world_hash;
    let mut sb = create_sparse_branch(&base, kf_wh, 30, "no-meteor", Some(kf_wh)).branch;
    let run = evolve_world(&mut sb.world, 1700, ScriptKind::NoMeteor);
    let mut main_hashes: Vec<(u64, [u8; 32])> = Vec::new();
    main_hashes.push((1500, t.keyframe_at(1500).unwrap().state_hash));
    for tk in 1501..=1700u64 {
        main_hashes.push((tk, t.ticks[(tk - 1) as usize].state_hash));
    }
    let div = first_divergence_tick(&main_hashes, &run.state_hashes);
    assert_eq!(div, Some(1601), "meteor applied during tick 1600 -> state at 1601 differs");
    // 同命令（Main）分支无分歧
    let mut sm = create_sparse_branch(&base, kf_wh, 31, "same", Some(kf_wh)).branch;
    let run_same = evolve_world(&mut sm.world, 1700, ScriptKind::Main);
    assert_eq!(first_divergence_tick(&main_hashes, &run_same.state_hashes), None);
}

// ---------------------------------------------------------------------------
// 4. 增量 = 全量一致性 / COW / 边界
// ---------------------------------------------------------------------------
#[test]
fn t16_sparse_delta_equals_full_snapshot() {
    let t = tl();
    let kf = t.keyframe_at(300).unwrap().clone();
    let base = load_snapshot(&kf.blob).unwrap();
    let mut sb = create_sparse_branch(&base, kf.world_hash, 40, "if", Some(kf.world_hash)).branch;
    let run = evolve_world(&mut sb.world, 500, ScriptKind::NoMeteor);
    sb.refresh_delta(&base, run.commands.clone());
    assert!(sb.delta.cells.len() > 0);
    assert!(sb.delta.entities_upsert.len() > 0);
    assert!(sb.extra_bytes() > 0);
    let (cold, _) = restore_sparse_cold(&kf.blob, &sb.meta_bytes, &sb.delta_bytes).unwrap();
    assert_eq!(cold.world_hash(), sb.world.world_hash());
    assert_eq!(cold.state_hash(), sb.world.state_hash());
    let warm = restore_sparse_warm(&base, &sb.meta_bytes, &sb.delta_bytes).unwrap();
    assert_eq!(warm.world_hash(), sb.world.world_hash());
    // 全量快照（同一终点状态 save→load）恢复也一致
    let full_blob = save_snapshot(&sb.world);
    let full_restored = load_snapshot(&full_blob).unwrap();
    assert_eq!(full_restored.world_hash(), sb.world.world_hash());
    assert_eq!(full_restored.state_hash(), sb.world.state_hash());
    assert_eq!(full_restored.base_state_hash(), sb.world.base_state_hash());
    // 稀疏增量远小于全量快照（meta + 全量 blob）
    let full = create_full_branch(&base, 40, "if", Some(kf.world_hash));
    assert_eq!(full.branch.meta_bytes.len(), sb.meta_bytes.len());
    assert!(sb.extra_bytes() < full.branch.extra_bytes() / 2, "sparse {} vs full {}", sb.extra_bytes(), full.branch.extra_bytes());
}

#[test]
fn t17_sparse_delta_at_fork_empty_and_exact() {
    let t = tl();
    let kf = t.keyframe_at(300).unwrap().clone();
    let base = load_snapshot(&kf.blob).unwrap();
    let r = create_sparse_branch(&base, kf.world_hash, 41, "fork", Some(kf.world_hash));
    let sb = &r.branch;
    assert!(sb.delta.cells.is_empty());
    assert!(sb.delta.entities_upsert.is_empty());
    assert!(sb.delta.entities_deleted.is_empty());
    assert!(sb.delta.events_added.is_empty());
    assert!(sb.delta.commands.is_empty());
    assert!(r.extra_bytes < 1024, "fork branch meta+empty delta should be tiny: {}", r.extra_bytes);
    let (rw, meta) = restore_sparse_cold(&kf.blob, &sb.meta_bytes, &sb.delta_bytes).unwrap();
    assert_eq!(rw.state_hash(), base.state_hash());
    assert_eq!(rw.base_state_hash(), base.base_state_hash());
    assert_eq!(rw.world_id, sb.world.world_id);
    assert_eq!(rw.branch_id, 41);
    assert_eq!(meta.name, "fork");
    assert_ne!(rw.world_hash(), base.world_hash());
    assert_eq!(rw.world_hash(), sb.world.world_hash());
}

#[test]
fn t18_cow_restore_equals_full() {
    let t = tl();
    let kf = t.keyframe_at(300).unwrap().clone();
    let base = load_snapshot(&kf.blob).unwrap();
    let mut cb = create_cow_branch(&base, kf.world_hash, 50, "cow", Some(kf.world_hash)).branch;
    let run = evolve_world(&mut cb.world, 400, ScriptKind::NoMeteor);
    cb.refresh_delta(&base, run.commands);
    assert!(cb.owned_chunk_count() > 0);
    assert!(cb.extra_bytes() > 0);
    let rw = restore_cow_cold(&kf.blob, &cb.meta_bytes, &cb.dirty_bitmap, &cb.owned_chunks, &cb.tail, &cb.edelta_bytes).unwrap();
    assert_eq!(rw.world_hash(), cb.world.world_hash());
    assert_eq!(rw.state_hash(), cb.world.state_hash());
    // 每块 64 KiB raw（16 平面 × 4096 B）
    assert_eq!(CHUNK_RAW_BYTES, 64 * 1024);
    assert_eq!(cb.owned_chunk_count() * CHUNK_RAW_BYTES, cb.owned_chunks.iter().map(|(_, b)| b.len()).sum::<usize>());
    assert_eq!(cb.extra_bytes(), cb.meta_bytes.len() + cb.dirty_bitmap.len() + cb.owned_chunks.len() * CHUNK_RAW_BYTES + TAIL_BYTES + cb.edelta_bytes.len());
}

#[test]
fn t22_keyframe_boundary_cases() {
    let t = record_run(0x333, 256, 256, 100, 200, 40, ScriptKind::Main);
    for target in [0u64, 1, 39, 40, 41, 79, 80, 80, 120, 199, 200] {
        let r = scrub(&t, target);
        assert!(r.hash_ok, "target {} kf {} steps {}", target, r.keyframe_tick, r.steps);
        if target % 40 == 0 {
            assert_eq!(r.steps, 0);
            assert_eq!(r.keyframe_tick, target);
        } else {
            assert_eq!(r.keyframe_tick, target / 40 * 40);
            assert_eq!(r.steps as u64, target - r.keyframe_tick);
        }
    }
    assert_eq!(t.keyframes.len(), 6); // 0,40,80,120,160,200
    assert_eq!(replay_all(&t).mismatches, 0);
}

#[test]
fn t23_branch_from_non_keyframe_tick() {
    let t = tl();
    let r357 = scrub(&t, 357);
    assert!(r357.hash_ok);
    let base = r357.world;
    let base_blob = save_snapshot(&base);
    let base_wh = base.world_hash();
    let mut sb = create_sparse_branch(&base, base_wh, 60, "from-357", Some(base_wh)).branch;
    assert_eq!(sb.meta.fork_tick, 357);
    assert_eq!(sb.base_kf_tick, 357);
    let run = evolve_world(&mut sb.world, 407, ScriptKind::NoMeteor);
    sb.refresh_delta(&base, run.commands);
    let (rw, _) = restore_sparse_cold(&base_blob, &sb.meta_bytes, &sb.delta_bytes).unwrap();
    assert_eq!(rw.world_hash(), sb.world.world_hash());
    assert_eq!(rw.tick, 407);
}

#[test]
fn t25_multi_branch_same_keyframe_isolated() {
    let t = tl();
    let kf = t.keyframe_at(300).unwrap().clone();
    let base = load_snapshot(&kf.blob).unwrap();
    let base_sh = base.state_hash();
    let scripts = [ScriptKind::NoMeteor, ScriptKind::ExtraSpawn, ScriptKind::Clean];
    let mut results = Vec::new();
    for (i, sc) in scripts.iter().enumerate() {
        let mut sb = create_sparse_branch(&base, kf.world_hash, 70 + i as u64, "mb", Some(kf.world_hash)).branch;
        let run = evolve_world(&mut sb.world, 500, *sc);
        sb.refresh_delta(&base, run.commands);
        let (rw, _) = restore_sparse_cold(&kf.blob, &sb.meta_bytes, &sb.delta_bytes).unwrap();
        assert_eq!(rw.world_hash(), sb.world.world_hash(), "script {:?}", sc);
        results.push(sb.world.world_hash());
    }
    assert_ne!(results[0], results[1]);
    assert_ne!(results[0], results[2]);
    assert_eq!(base.state_hash(), base_sh, "base must be untouched");
    assert_eq!(load_kf(300).state_hash(), base_sh);
}

// ---------------------------------------------------------------------------
// 5. diff / 哈希口径 / 元数据往返
// ---------------------------------------------------------------------------
#[test]
fn t19_branch_diff_no_meteor_vs_main() {
    let t = tl();
    let base = load_kf(1500);
    let kf_wh = t.keyframe_at(1500).unwrap().world_hash;
    let mut sb = create_sparse_branch(&base, kf_wh, 80, "no-meteor", Some(kf_wh)).branch;
    evolve_world(&mut sb.world, 1700, ScriptKind::NoMeteor);
    let main1700 = load_kf(1700);
    let d = diff_worlds(&main1700, &sb.world, 1500);
    assert_eq!(d.tick, 1700);
    assert_eq!(d.fork_tick, 1500);
    assert!(d.terrain_diff_cells > 0);
    assert!(d.terrain_diff_elev_cells > 0);
    assert!(d.terrain_diff_veg_cells > 0);
    assert!(d.first_diff_cell.is_some());
    assert_eq!(d.first_diff_event, Some(1600));
    assert_eq!(d.first_diff_event_kind, Some(EV_METEOR));
    assert!(d.events_a > d.events_b, "main has meteor event + kills: {} vs {}", d.events_a, d.events_b);
    assert!(d.events_common > 0);
    assert_eq!(d.events_only_a + d.events_common, d.events_a);
    assert_eq!(d.events_only_b + d.events_common, d.events_b);
    assert!(!d.summary().is_empty());
}

#[test]
fn t20_branch_diff_identical_is_empty() {
    let base = load_kf(300);
    let kf_wh = tl().keyframe_at(300).unwrap().world_hash;
    let mut a = create_sparse_branch(&base, kf_wh, 81, "a", Some(kf_wh)).branch;
    let mut b = create_sparse_branch(&base, kf_wh, 82, "b", Some(kf_wh)).branch;
    evolve_world(&mut a.world, 500, ScriptKind::NoMeteor);
    evolve_world(&mut b.world, 500, ScriptKind::NoMeteor);
    let d = diff_worlds(&a.world, &b.world, 300);
    assert_eq!(d.pop_delta, 0);
    assert_eq!(d.terrain_diff_cells, 0);
    assert_eq!(d.entity_changed, 0);
    assert_eq!(d.entity_only_a_alive, 0);
    assert_eq!(d.entity_only_b_alive, 0);
    assert_eq!(d.events_common, d.events_a);
    assert_eq!(d.events_common, d.events_b);
    assert_eq!(d.events_only_a, 0);
    assert_eq!(d.events_only_b, 0);
    assert_eq!(d.first_diff_event, None);
    assert_eq!(d.first_diff_cell, None);
    assert_eq!(d.food_delta, 0);
    assert_eq!(d.elev_delta, 0);
}

#[test]
fn t21_branch_diff_detects_extra_spawn() {
    let base = load_kf(1200);
    let kf_wh = tl().keyframe_at(1200).unwrap().world_hash;
    let mut a = create_sparse_branch(&base, kf_wh, 83, "no-meteor", Some(kf_wh)).branch;
    let mut b = create_sparse_branch(&base, kf_wh, 84, "extra-spawn", Some(kf_wh)).branch;
    evolve_world(&mut a.world, 1500, ScriptKind::NoMeteor);
    evolve_world(&mut b.world, 1500, ScriptKind::ExtraSpawn);
    let d = diff_worlds(&a.world, &b.world, 1200);
    assert!(d.pop_b > d.pop_a, "extra spawns increase population: {} vs {}", d.pop_a, d.pop_b);
    assert_eq!(d.pop_delta, d.pop_a as i64 - d.pop_b as i64);
    assert!(d.pop_delta <= -40, "expected ~50 extra spawns, pop_delta={}", d.pop_delta);
    assert!(d.events_only_b > d.events_only_a);
    assert!(d.entity_only_b_alive >= 40);
}

#[test]
fn t27_world_hash_vs_base_hash_identity_sensitivity() {
    let base = load_kf(300);
    let wh0 = base.world_hash();
    let bsh0 = base.base_state_hash();
    let mut w = base.clone();
    w.world_id[0] ^= 0xFF;
    assert_ne!(w.world_hash(), wh0);
    assert_eq!(w.base_state_hash(), bsh0);
    let mut w = base.clone();
    w.epoch = 9;
    w.seq = 12345;
    w.branch_id = 77;
    assert_ne!(w.world_hash(), wh0);
    assert_eq!(w.base_state_hash(), bsh0);
    // 状态/事实/时钟/种子变化 → base_state_hash 必变
    let mut w = base.clone();
    let cell = w.cell_idx(1000);
    let mut c2 = cell;
    c2[P_MOIST] ^= 1;
    w.write_cell_idx(1000, &c2);
    assert_ne!(w.base_state_hash(), bsh0);
    assert_ne!(w.state_hash(), base.state_hash());
    let mut w = base.clone();
    w.entities[0].energy ^= 1;
    w.entity_acc[0] ^= 1; // 手动破坏累加器以反映实体变化（此处仅测 base_state_hash 全量）
    assert_ne!(w.base_state_hash(), bsh0);
    let mut w = base.clone();
    w.tick += 1;
    assert_ne!(w.base_state_hash(), bsh0);
    let mut w = base.clone();
    w.world_seed ^= 1;
    assert_ne!(w.base_state_hash(), bsh0);
}

#[test]
fn t29_meta_and_delta_roundtrip() {
    let base = load_kf(300);
    let kf_wh = tl().keyframe_at(300).unwrap().world_hash;
    let mut sb = create_sparse_branch(&base, kf_wh, 90, "roundtrip-分支", Some(kf_wh)).branch;
    let run = evolve_world(&mut sb.world, 360, ScriptKind::NoMeteor);
    sb.refresh_delta(&base, run.commands.clone());
    let m2 = BranchMeta::decode(&sb.meta_bytes).unwrap();
    assert_eq!(m2, sb.meta);
    let (tail, d) = decode_sparse_delta(&sb.delta_bytes).unwrap();
    assert_eq!(d.cells, sb.delta.cells);
    assert_eq!(d.entities_upsert, sb.delta.entities_upsert);
    assert_eq!(d.entities_deleted, sb.delta.entities_deleted);
    assert_eq!(d.events_added, sb.delta.events_added);
    assert_eq!(d.commands, sb.delta.commands);
    assert_eq!(tail.tick, sb.world.tick);
    assert_eq!(tail.branch_id, 90);
    assert_eq!(tail.world_id, sb.world.world_id);
    // 截断/坏字节报错
    assert!(BranchMeta::decode(&sb.meta_bytes[..10]).is_err());
    assert!(decode_sparse_delta(&sb.delta_bytes[..20]).is_err());
}

#[test]
fn t26_large_world_512_smoke() {
    let t = record_run(0x555, 512, 512, 800, 400, 100, ScriptKind::Main);
    assert_eq!(replay_all(&t).mismatches, 0);
    let r = scrub(&t, 257);
    assert!(r.hash_ok);
    assert_eq!(r.keyframe_tick, 200);
    assert_eq!(r.steps, 57);
    let kf = t.keyframe_at(200).unwrap().clone();
    let base = load_snapshot(&kf.blob).unwrap();
    let mut sb = create_sparse_branch(&base, kf.world_hash, 95, "smoke", Some(kf.world_hash)).branch;
    let run = evolve_world(&mut sb.world, 350, ScriptKind::NoMeteor);
    sb.refresh_delta(&base, run.commands);
    let (rw, _) = restore_sparse_cold(&kf.blob, &sb.meta_bytes, &sb.delta_bytes).unwrap();
    assert_eq!(rw.world_hash(), sb.world.world_hash());
    let full = create_full_branch(&base, 95, "smoke", Some(kf.world_hash));
    assert!(sb.extra_bytes() < full.branch.extra_bytes() / 2);
}
