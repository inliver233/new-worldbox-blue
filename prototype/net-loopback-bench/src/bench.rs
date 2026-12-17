//! 基准与场景驱动（`cargo run --release`）。输出 `[info]`/`[bench]` 行；3 次运行取中位见 `results/run*.txt`。

use std::hint::black_box;
use std::time::Instant;

use crate::host::SessionState;
use crate::peer::PeerState;
use crate::sim::*;
use crate::wire::{self, BatchHeader, Msg, reject};
use crate::world::*;

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn median_ns<F: FnMut()>(iters: usize, rounds: usize, mut f: F) -> (f64, f64) {
    let mut v = Vec::with_capacity(rounds);
    for _ in 0..rounds {
        let t = Instant::now();
        for _ in 0..iters {
            f();
        }
        v.push(t.elapsed().as_secs_f64() * 1e9 / iters as f64);
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (v[v.len() / 2], v[0])
}

fn run_secs<F: FnOnce() -> Sim>(f: F) -> (Sim, f64) {
    let t = Instant::now();
    let sim = f();
    let secs = t.elapsed().as_secs_f64();
    (sim, secs)
}

fn print_report(prefix: &str, r: &SimReport, secs: f64) {
    println!("[bench] {}.wall_ms = {:.3}", prefix, secs * 1000.0);
    println!("[bench] {}.all_equal = {}", prefix, r.all_equal);
    println!("[bench] {}.commands = {}", prefix, r.commands);
    println!(
        "[bench] {}.final_host_hash = {}",
        prefix,
        r.final_host_hash.to_hex()
    );
    println!(
        "[bench] {}.synced_peers = {}/{}",
        prefix,
        r.synced_peers,
        r.peers.saturating_sub(1)
    );
    println!("[bench] {}.frames_sent = {}", prefix, r.frames_sent);
    println!("[bench] {}.bytes_sent = {}", prefix, r.bytes_sent);
    println!(
        "[bench] {}.data_frames_sent = {}",
        prefix, r.data_frames_sent
    );
    println!("[bench] {}.data_bytes_sent = {}", prefix, r.data_bytes_sent);
    println!("[bench] {}.ack_frames_sent = {}", prefix, r.ack_frames_sent);
    println!(
        "[bench] {}.avg_frames_per_tick = {:.3}",
        prefix, r.avg_frames_per_tick
    );
    println!(
        "[bench] {}.avg_bytes_per_tick = {:.2}",
        prefix, r.avg_bytes_per_tick
    );
    println!(
        "[bench] {}.avg_data_frames_per_tick = {:.3}",
        prefix, r.avg_data_frames_per_tick
    );
    println!(
        "[bench] {}.avg_data_bytes_per_tick = {:.2}",
        prefix, r.avg_data_bytes_per_tick
    );
    println!(
        "[bench] {}.max_frames_per_tick = {}",
        prefix, r.max_frames_per_tick
    );
    println!(
        "[bench] {}.max_bytes_per_tick = {}",
        prefix, r.max_bytes_per_tick
    );
    println!("[bench] {}.retransmits = {}", prefix, r.retransmits);
    println!("[bench] {}.frames_dropped = {}", prefix, r.frames_dropped);
    println!("[bench] {}.duplicate_drops = {}", prefix, r.duplicate_drops);
    println!("[bench] {}.host_mismatches = {}", prefix, r.host_mismatches);
    println!("[bench] {}.peer_mismatches = {}", prefix, r.peer_mismatches);
    println!("[bench] {}.resyncs_served = {}", prefix, r.resyncs_served);
    println!(
        "[bench] {}.snapshot_transfers = {}",
        prefix, r.snapshot_transfers
    );
    println!(
        "[bench] {}.snapshot_bytes_total = {}",
        prefix, r.snapshot_bytes_total
    );
    println!("[bench] {}.host_mem_bytes = {}", prefix, r.host_mem);
    println!("[bench] {}.peer_mem_max_bytes = {}", prefix, r.peer_mem_max);
    println!("[bench] {}.peer_mem_avg_bytes = {}", prefix, r.peer_mem_avg);
    println!(
        "[bench] {}.host_hash_us_last = {:.3}",
        prefix, r.host_hash_us_last
    );
    println!(
        "[bench] {}.host_parts_us_last = {:.3}",
        prefix, r.host_parts_us_last
    );
}

pub fn run_main() {
    println!(
        "=== net-loopback-bench 联机锁步/失步/重连原型（《新世界盒》23 章 P2 + 12 章哈希/回放口径）==="
    );
    println!(
        "[info] host: OS={} ARCH={} logical_cpus={} PROCESSOR_IDENTIFIER={}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(0),
        env_or("PROCESSOR_IDENTIFIER", "n/a")
    );
    println!(
        "[info] profile: release(opt-level=3, lto=thin, codegen-units=1) | deps: none (std-only) | forbid(unsafe_code)"
    );
    println!(
        "[info] world: 32x32 torus (1024 cells) + 64 initial units; hash = self-written 128-bit mix (prototype only; production BLAKE3 via wb_save)"
    );
    println!(
        "[info] note: all numbers are [prototype-measured, dev machine] + [not migrated to production]; see README for simplifications"
    );

    // ------------------------------------------------------------------
    // 1. 微基准：哈希 / 编解码 / 快照
    // ------------------------------------------------------------------
    let mut w = World::new(3271);
    for t in 0..100u64 {
        w.step(t, &[]);
    }
    let (wh_med, wh_min) = median_ns(20_000, 5, || {
        black_box(black_box(&w).world_hash());
    });
    let (ph_med, ph_min) = median_ns(20_000, 5, || {
        black_box(black_box(&w).parts_hash());
    });
    println!(
        "[bench] micro.world_hash_ns = {:.1} (min {:.1})",
        wh_med, wh_min
    );
    println!(
        "[bench] micro.parts_hash_ns = {:.1} (min {:.1})",
        ph_med, ph_min
    );
    println!("[bench] micro.world_hash_us = {:.4}", wh_med / 1000.0);
    println!("[bench] micro.parts_hash_us = {:.4}", ph_med / 1000.0);

    let cmds1 = vec![Command {
        seq: 1,
        commit_tick: 100,
        issuer: Issuer::Player(1),
        client_seq: 1,
        kind: CommandKind::SetCell {
            x: 3,
            y: 4,
            value: 4,
        },
    }];
    let cmds4 = vec![
        Command {
            seq: 1,
            commit_tick: 100,
            issuer: Issuer::Player(1),
            client_seq: 1,
            kind: CommandKind::SetCell {
                x: 3,
                y: 4,
                value: 4,
            },
        },
        Command {
            seq: 2,
            commit_tick: 100,
            issuer: Issuer::Player(2),
            client_seq: 2,
            kind: CommandKind::Spawn {
                x: 5,
                y: 6,
                pop: 12,
                energy: 200,
            },
        },
        Command {
            seq: 3,
            commit_tick: 100,
            issuer: Issuer::Player(3),
            client_seq: 3,
            kind: CommandKind::Nudge {
                unit: 7,
                dx: 1,
                dy: -1,
            },
        },
        Command {
            seq: 4,
            commit_tick: 100,
            issuer: Issuer::Host,
            client_seq: 4,
            kind: CommandKind::SetCell {
                x: 9,
                y: 9,
                value: 2,
            },
        },
    ];
    let cmds16: Vec<Command> = (0..16u64)
        .map(|i| Command {
            seq: i + 1,
            commit_tick: 200,
            issuer: Issuer::Player((i % 3 + 1) as u32),
            client_seq: i + 1,
            kind: match i % 3 {
                0 => CommandKind::SetCell {
                    x: (i * 7) as u16 % 32,
                    y: (i * 3) as u16 % 32,
                    value: 4,
                },
                1 => CommandKind::Spawn {
                    x: (i * 5) as u16 % 32,
                    y: (i * 11) as u16 % 32,
                    pop: 10,
                    energy: 200,
                },
                _ => CommandKind::Nudge {
                    unit: (i + 1) as u32,
                    dx: 1,
                    dy: 0,
                },
            },
        })
        .collect();
    for (label, cmds) in [("1cmd", &cmds1), ("4cmd", &cmds4), ("16cmd", &cmds16)] {
        let head = BatchHeader {
            world_id: w.world_id,
            epoch: 3,
            seq: cmds.last().unwrap().seq,
            prev_seq: cmds.first().unwrap().seq - 1,
            commit_tick: cmds[0].commit_tick,
        };
        let msg = Msg::CommandBatch {
            head,
            cmds: cmds.clone(),
        };
        let bytes = wire::encode(3, &msg);
        let (enc, _) = median_ns(20_000, 5, || {
            black_box(wire::encode(3, black_box(&msg)));
        });
        let (dec, _) = median_ns(20_000, 5, || {
            black_box(wire::decode(black_box(&bytes)).unwrap());
        });
        println!("[bench] micro.batch_{}_bytes = {}", label, bytes.len());
        println!("[bench] micro.batch_{}_encode_ns = {:.1}", label, enc);
        println!("[bench] micro.batch_{}_decode_ns = {:.1}", label, dec);
    }
    // 其它消息尺寸
    let intent = Msg::Intent(IntentEnvelope {
        client: 1,
        client_seq: 42,
        sent_tick: 100,
        epoch: 3,
        op: PlayerOp::SetCell {
            x: 3,
            y: 4,
            value: 4,
        },
    });
    let hr = Msg::HashReport(wire::HashReport {
        epoch: 3,
        tick: 400,
        world_hash: w.world_hash(),
        parts: Some(w.parts_hash()),
    });
    let chunk = Msg::SnapshotChunk {
        transfer_id: 1,
        index: 0,
        data: vec![0u8; 512],
    };
    let inv = Msg::Invalidate {
        new_epoch: 4,
        reason: wire::invalidate_reason::RESYNC,
        from_tick: 400,
    };
    println!(
        "[bench] micro.msg_intent_bytes = {}",
        wire::encode(3, &intent).len()
    );
    println!(
        "[bench] micro.msg_intent_ack_bytes = {}",
        wire::encode(
            3,
            &Msg::IntentAck {
                client_seq: 42,
                seq: 7,
                commit_tick: 102,
                accepted: true
            }
        )
        .len()
    );
    println!(
        "[bench] micro.msg_hash_report_bytes = {}",
        wire::encode(3, &hr).len()
    );
    println!(
        "[bench] micro.msg_hash_report_noparts_bytes = {}",
        wire::encode(
            3,
            &Msg::HashReport(wire::HashReport {
                epoch: 3,
                tick: 400,
                world_hash: w.world_hash(),
                parts: None
            })
        )
        .len()
    );
    println!(
        "[bench] micro.msg_snapshot_chunk512_bytes = {}",
        wire::encode(3, &chunk).len()
    );
    println!(
        "[bench] micro.msg_invalidate_bytes = {}",
        wire::encode(4, &inv).len()
    );
    println!(
        "[bench] micro.wbn1_overhead_bytes = {}",
        wire::WBN_HEADER_LEN + wire::WBN_SUM_LEN
    );

    let snap = encode_snapshot(3, 123, &w);
    let (snap_enc, _) = median_ns(2_000, 5, || {
        black_box(encode_snapshot(3, 123, black_box(&w)));
    });
    let (snap_dec, _) = median_ns(2_000, 5, || {
        black_box(decode_snapshot(black_box(&snap)).unwrap());
    });
    println!("[bench] micro.snapshot_bytes = {}", snap.len());
    println!(
        "[bench] micro.snapshot_encode_us = {:.3}",
        snap_enc / 1000.0
    );
    println!(
        "[bench] micro.snapshot_decode_us = {:.3}",
        snap_dec / 1000.0
    );

    // ------------------------------------------------------------------
    // 2. S1：2 peer 无输入 1000 tick（基线，零命令）
    // ------------------------------------------------------------------
    let (sim, secs) = run_secs(|| {
        let mut s = Sim::new(SimConfig {
            peers: 2,
            delay: 2,
            hash_every: 50,
            latency: 0,
            ..Default::default()
        });
        s.run(1000);
        s
    });
    let r = sim.report();
    assert!(r.all_equal, "S1 diverged");
    print_report("s1_n2_noinput", &r, secs);

    // ------------------------------------------------------------------
    // 3. S2：4 peer × 10,000 tick，密集脚本（每 5 tick/客户端），latency 0
    // ------------------------------------------------------------------
    let (sim, secs) = run_secs(|| {
        let mut s = Sim::new(SimConfig {
            peers: 4,
            delay: 2,
            hash_every: 50,
            latency: 0,
            ..Default::default()
        });
        s.set_script(standard_script(4, 10_000, 5));
        s.run(10_000);
        s
    });
    let r = sim.report();
    assert!(r.all_equal, "S2 diverged");
    print_report("s2_n4_dense_10k", &r, secs);
    println!(
        "[bench] s2_n4_dense_10k.units_end = {}",
        sim.host.world.units.len()
    );
    println!(
        "[bench] s2_n4_dense_10k.msgs_per_cmd = {:.2}",
        r.frames_sent as f64 / r.commands.max(1) as f64
    );
    println!(
        "[bench] s2_n4_dense_10k.bytes_per_cmd = {:.2}",
        r.bytes_sent as f64 / r.commands.max(1) as f64
    );

    // ------------------------------------------------------------------
    // 4. S3：4 peer × 10,000 tick，latency 1 / jitter 1 / loss 2% / RTO 5 / D=12
    //    （逐帧 ack 模型：RTO 须 > 往返最大延迟 2×(L+J)=4；D 须覆盖 2 次连续丢包：2×RTO + L + J = 12）
    // ------------------------------------------------------------------
    let (sim, secs) = run_secs(|| {
        let mut s = Sim::new(SimConfig {
            peers: 4,
            delay: 12,
            hash_every: 50,
            latency: 1,
            jitter: 1,
            loss_ppm: 20_000,
            retransmit_ticks: 5,
            ..Default::default()
        });
        s.set_script(standard_script(4, 10_000, 5));
        s.run(10_000);
        s
    });
    let r = sim.report();
    assert!(r.all_equal, "S3 diverged: {:?}", sim.all_mismatches());
    print_report("s3_n4_lossy_10k", &r, secs);
    println!(
        "[bench] s3_n4_lossy_10k.drop_pct = {:.3}",
        100.0 * r.frames_dropped as f64 / (r.frames_sent + r.frames_dropped).max(1) as f64
    );
    println!(
        "[bench] s3_n4_lossy_10k.retrans_pct = {:.3}",
        100.0 * r.retransmits as f64 / (r.frames_sent + r.frames_dropped).max(1) as f64
    );
    println!(
        "[bench] s3_n4_lossy_10k.units_end = {}",
        sim.host.world.units.len()
    );

    // ------------------------------------------------------------------
    // 5. S4：失步注入 → 下一个校验点检出 → Resync → 重新一致（4 peer，5000 tick）
    // ------------------------------------------------------------------
    let (sim, secs) = run_secs(|| {
        let mut s = Sim::new(SimConfig {
            peers: 4,
            delay: 2,
            hash_every: 50,
            latency: 1,
            snapshot_chunk_bytes: 512,
            snapshot_chunks_per_tick: 2,
            ..Default::default()
        });
        s.set_script(standard_script(4, 5000, 20));
        s.schedule(3003, Injection::Tamper(2, TamperKind::Cell(17)));
        s.run(5000);
        s
    });
    let r = sim.report();
    assert!(r.all_equal, "S4 diverged: {:?}", sim.all_mismatches());
    print_report("s4_resync", &r, secs);
    let hm = &sim.host.mismatches;
    assert_eq!(hm.len(), 1, "expected 1 host mismatch: {:?}", hm);
    println!("[bench] s4_resync.detect_tick = {}", hm[0].tick);
    println!(
        "[bench] s4_resync.detect_latency_ticks = {}",
        hm[0].tick - 3003
    );
    println!(
        "[bench] s4_resync.diff_parts = {:?}",
        hm[0]
            .diff_parts
            .iter()
            .map(|&i| PART_NAMES[i])
            .collect::<Vec<_>>()
    );
    let rec = &sim.host.snapshot_records[0];
    println!("[bench] s4_resync.snapshot_tick = {}", rec.tick);
    println!("[bench] s4_resync.snapshot_bytes = {}", rec.bytes);
    println!("[bench] s4_resync.snapshot_chunks = {}", rec.chunks);
    println!(
        "[bench] s4_resync.ack_latency_ticks = {}",
        rec.ack_latency_ticks.unwrap_or(0)
    );
    println!("[bench] s4_resync.epoch_after = {}", sim.host.epoch);
    let p2 = sim.peers.get(&2).unwrap();
    println!("[bench] s4_resync.peer2_resync_count = {}", p2.resync_count);
    println!(
        "[bench] s4_resync.peer1_mismatches = {}",
        sim.peers.get(&1).unwrap().mismatches.len()
    );
    println!(
        "[bench] s4_resync.peer3_mismatches = {}",
        sim.peers.get(&3).unwrap().mismatches.len()
    );
    // 落盘 `.wbd` 风格证据包
    let _ = std::fs::create_dir_all("results/wbd");
    let tick = hm[0].tick;
    let wid = sim.host.world.world_id;
    let host_json = &sim.host.wbd_jsons[0];
    let peer_json = &p2.wbd_jsons[0];
    let host_path = format!("results/wbd/desync-{}-{}-host.json", wid, tick);
    let peer_path = format!("results/wbd/desync-{}-{}-peer2.json", wid, tick);
    std::fs::write(&host_path, host_json).unwrap();
    std::fs::write(&peer_path, peer_json).unwrap();
    println!(
        "[bench] s4_resync.wbd_host = {} ({} B)",
        host_path,
        host_json.len()
    );
    println!(
        "[bench] s4_resync.wbd_peer = {} ({} B)",
        peer_path,
        peer_json.len()
    );

    // ------------------------------------------------------------------
    // 6. S5：中途加入 + 断线重连（快照 cut-over）
    // ------------------------------------------------------------------
    let (sim, secs) = run_secs(|| {
        let mut s = Sim::new(SimConfig {
            peers: 3,
            delay: 2,
            hash_every: 50,
            latency: 1,
            ..Default::default()
        });
        s.set_script(standard_script(4, 5000, 20));
        s.schedule(1200, Injection::Join(3));
        s.schedule(2000, Injection::Disconnect(2));
        s.schedule(2300, Injection::Reconnect(2));
        s.run(5000);
        s
    });
    let r = sim.report();
    assert!(r.all_equal, "S5 diverged: {:?}", sim.all_mismatches());
    print_report("s5_join_reconnect", &r, secs);
    for rec in &sim.host.snapshot_records {
        println!(
            "[bench] s5_join_reconnect.transfer peer={} reason={} tick={} seq={} bytes={} chunks={} end_sent={:?} acked={:?} ack_latency={:?}",
            rec.peer,
            rec.reason,
            rec.tick,
            rec.seq,
            rec.bytes,
            rec.chunks,
            rec.end_sent_tick,
            rec.acked_tick,
            rec.ack_latency_ticks
        );
    }
    println!(
        "[bench] s5_join_reconnect.snapshot_bytes_total = {}",
        r.snapshot_bytes_total
    );
    println!(
        "[bench] s5_join_reconnect.snapshot_frames = {}",
        r.snapshot_frames_sent
    );
    println!(
        "[bench] s5_join_reconnect.peer3_resyncs = {}",
        sim.peers.get(&3).unwrap().resync_count
    );
    println!(
        "[bench] s5_join_reconnect.peer2_resyncs = {}",
        sim.peers.get(&2).unwrap().resync_count
    );
    println!(
        "[bench] s5_join_reconnect.peer1_mismatches = {}",
        sim.peers.get(&1).unwrap().mismatches.len()
    );

    // ------------------------------------------------------------------
    // 7. S6：暂停/加速不变性（同一命令脚本、不同速度/暂停调度）
    // ------------------------------------------------------------------
    let c = SimConfig {
        peers: 4,
        delay: 2,
        hash_every: 50,
        latency: 1,
        ..Default::default()
    };
    let mut a = Sim::new(c.clone());
    a.set_script(standard_script(4, 2000, 20));
    let t0 = Instant::now();
    a.run(2000);
    let secs_a = t0.elapsed().as_secs_f64();
    let mut b = Sim::new(c);
    b.set_script(standard_script(4, 2000, 20));
    let t0 = Instant::now();
    // 250 帧：0..99 ×10=1000；100..124 ×20=500；125..174 ×5=250；175..199 ×10=250；200..249 暂停=0 → 共 2000 tick。
    b.run_frames(
        250,
        &[
            (0, TimeAction::Speed(10)),
            (100, TimeAction::Speed(20)),
            (125, TimeAction::Speed(5)),
            (175, TimeAction::Speed(10)),
            (200, TimeAction::Pause(true)),
        ],
    );
    let secs_b = t0.elapsed().as_secs_f64();
    let ra = a.report();
    let rb = b.report();
    let same_hash = ra.final_host_hash == rb.final_host_hash;
    let same_log = command_log_bytes(&a.host.command_log) == command_log_bytes(&b.host.command_log);
    println!(
        "[bench] s6_time_ctrl.a_ticks = {} (wall {:.1} ms)",
        a.ticks_run,
        secs_a * 1000.0
    );
    println!(
        "[bench] s6_time_ctrl.b_ticks = {} paused_frames = {} (wall {:.1} ms)",
        b.ticks_run,
        b.paused_frames,
        secs_b * 1000.0
    );
    println!("[bench] s6_time_ctrl.same_hash = {}", same_hash);
    println!("[bench] s6_time_ctrl.same_command_log = {}", same_log);
    println!(
        "[bench] s6_time_ctrl.a_all_equal = {} b_all_equal = {}",
        ra.all_equal, rb.all_equal
    );
    assert_eq!(a.ticks_run, 2000);
    assert_eq!(b.ticks_run, 2000);
    assert!(same_hash && same_log && ra.all_equal && rb.all_equal);

    // ------------------------------------------------------------------
    // 8. S7：规模扫描 2/3/4 peers × 10,000 tick（每 10 tick/客户端）
    // ------------------------------------------------------------------
    for peers in [2u32, 3, 4] {
        let (sim, secs) = run_secs(|| {
            let mut s = Sim::new(SimConfig {
                peers,
                delay: 2,
                hash_every: 50,
                latency: 0,
                ..Default::default()
            });
            s.set_script(standard_script(peers, 10_000, 10));
            s.run(10_000);
            s
        });
        let r = sim.report();
        assert!(r.all_equal, "S7 peers={} diverged", peers);
        println!(
            "[bench] s7_scale.p{}_10k wall_ms = {:.2} | cmds = {} | frames/tick = {:.3} | bytes/tick = {:.2} | peer_mem_avg = {} B | host_mem = {} B | all_equal = {}",
            peers,
            secs * 1000.0,
            r.commands,
            r.avg_frames_per_tick,
            r.avg_bytes_per_tick,
            r.peer_mem_avg,
            r.host_mem,
            r.all_equal
        );
    }

    // ------------------------------------------------------------------
    // 9. S8：确定性双实例（含 2% 丢包/抖动/重传）逐字节对拍
    // ------------------------------------------------------------------
    let dc = SimConfig {
        peers: 4,
        delay: 12,
        hash_every: 50,
        latency: 1,
        jitter: 1,
        loss_ppm: 20_000,
        retransmit_ticks: 5,
        ..Default::default()
    };
    let run_det = || {
        let mut s = Sim::new(dc.clone());
        s.set_script(standard_script(4, 3000, 20));
        s.enable_fingerprint();
        s.set_log_deliveries(true);
        s.run(3000);
        s
    };
    let d1 = run_det();
    let d2 = run_det();
    let fp_same = d1.fingerprint.finish() == d2.fingerprint.finish();
    let log_same = d1.net.delivery_log == d2.net.delivery_log;
    let cmd_same =
        command_log_bytes(&d1.host.command_log) == command_log_bytes(&d2.host.command_log);
    let tl_same = d1.tick_log == d2.tick_log;
    println!(
        "[bench] s8_determinism.fingerprint = {}",
        d1.fingerprint.finish().to_hex()
    );
    println!("[bench] s8_determinism.same_fingerprint = {}", fp_same);
    println!(
        "[bench] s8_determinism.same_delivery_log = {} ({} deliveries)",
        log_same,
        d1.net.delivery_log.len()
    );
    println!("[bench] s8_determinism.same_command_log = {}", cmd_same);
    println!("[bench] s8_determinism.same_tick_hash_log = {}", tl_same);
    println!(
        "[bench] s8_determinism.all_equal = {}",
        d1.report().all_equal && d2.report().all_equal
    );
    assert!(fp_same && log_same && cmd_same && tl_same);
    assert!(d1.report().all_equal);

    // ------------------------------------------------------------------
    // 10. S9：D 扫描（D=1/2/4，latency 0；含"广播时刻 vs commit_tick 时刻"语义验证）
    // ------------------------------------------------------------------
    for d in [1u8, 2, 4] {
        let (sim, secs) = run_secs(|| {
            let mut s = Sim::new(SimConfig {
                peers: 4,
                delay: d,
                hash_every: 50,
                latency: 0,
                ..Default::default()
            });
            s.set_script(standard_script(4, 3000, 20));
            s.run(3000);
            s
        });
        let r = sim.report();
        assert!(r.all_equal, "S9 D={} diverged", d);
        println!(
            "[bench] s9_delay_sweep.D{} wall_ms = {:.2} | all_equal = {} | cmds = {} | frames/tick = {:.3} | bytes/tick = {:.2} | perceived_latency_ticks(1x,100ms/tick) = {}",
            d,
            secs * 1000.0,
            r.all_equal,
            r.commands,
            r.avg_frames_per_tick,
            r.avg_bytes_per_tick,
            d as u64 + 1
        );
    }

    // ------------------------------------------------------------------
    // 11. S10：重复意图/旧 epoch/非排序者时间控制/静默丢弃计数（行为验证汇总）
    // ------------------------------------------------------------------
    let mut sim = Sim::new(SimConfig {
        peers: 2,
        delay: 2,
        hash_every: 50,
        latency: 0,
        ..Default::default()
    });
    sim.run_until(10);
    {
        let p = sim.peers.get_mut(&1).unwrap();
        let op = PlayerOp::SetCell {
            x: 4,
            y: 5,
            value: 4,
        };
        p.send_intent_with_seq(&mut sim.net, 100, op.clone());
        p.send_intent_with_seq(&mut sim.net, 100, op.clone());
        p.send_intent_with_seq(&mut sim.net, 100, op);
    }
    sim.run_until(60);
    println!(
        "[bench] s10_protocol.duplicates_seen = {}",
        sim.host.duplicates_seen
    );
    println!(
        "[bench] s10_protocol.cmds_from_dup = {}",
        sim.host.command_log.len()
    );
    assert_eq!(sim.host.command_log.len(), 1);
    let r = sim.report();
    assert!(r.all_equal);

    // 静默丢弃/拒绝统计（脚本外直接注入）
    let mut sim = Sim::new(SimConfig {
        peers: 2,
        delay: 2,
        hash_every: 50,
        latency: 0,
        ..Default::default()
    });
    sim.set_script(vec![ScriptEvent {
        tick: 20,
        peer: 1,
        op: PlayerOp::SetSpeed(50),
    }]);
    sim.run(40);
    let p1 = sim.peers.get(&1).unwrap();
    println!(
        "[bench] s10_protocol.not_sequencer_rejected = {}",
        p1.rejects
            .iter()
            .filter(|(_, r)| *r == reject::NOT_SEQUENCER)
            .count()
    );
    assert!(p1.rejects.iter().any(|(_, r)| *r == reject::NOT_SEQUENCER));
    let _ = PeerState::Synced;
    let _ = SessionState::Synced;

    // ------------------------------------------------------------------
    // 12. S11：RTO 与往返延迟关系（0% 丢包；latency 2 + jitter 1 → 最大单向 3、最大 RTT 6）
    //    逐帧 ack 模型下 RTO ≤ 6 会产生虚假重传；RTO ≥ 7 为 0。
    // ------------------------------------------------------------------
    for rto in [4u64, 5, 6, 7] {
        let (sim, _) = run_secs(|| {
            let mut s = Sim::new(SimConfig {
                peers: 4,
                delay: 10,
                hash_every: 50,
                latency: 2,
                jitter: 1,
                loss_ppm: 0,
                retransmit_ticks: rto,
                ..Default::default()
            });
            s.set_script(standard_script(4, 2000, 10));
            s.run(2000);
            s
        });
        let r = sim.report();
        assert!(r.all_equal, "S11 rto={} diverged", rto);
        println!(
            "[bench] s11_rto.rto{} frames_sent = {} retransmits = {} duplicate_drops = {} all_equal = {}",
            rto, r.frames_sent, r.retransmits, r.duplicate_drops, r.all_equal
        );
    }

    println!("[bench] done = true");
}
