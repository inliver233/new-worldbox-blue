//! 集成测试（二）：中途加入、快照完整性、时间控制、边界（solo/D=0/空命令）、确定性对拍、
//! 同 tick 排序、统计口径、缓冲上限。

use net_loopback_bench::net::Net;
use net_loopback_bench::peer::{Peer, PeerState};
use net_loopback_bench::sim::*;
use net_loopback_bench::wire::{self, Msg, reject};
use net_loopback_bench::world::*;

fn base_sim(peers: u32, delay: u8, hash_every: u64, latency: u32, jitter: u32) -> Sim {
    Sim::new(SimConfig {
        peers,
        delay,
        hash_every,
        latency,
        jitter,
        ..Default::default()
    })
}

#[test]
fn t15_mid_join_peer_gets_snapshot_equal() {
    let mut sim = base_sim(3, 2, 50, 1, 0); // 初始 peers 1,2；tick 800 时 peer 3 中途加入
    sim.set_script(standard_script(4, 2000, 20));
    sim.schedule(800, Injection::Join(3));
    sim.run(2000);
    let r = sim.report();
    assert!(r.all_equal, "mismatches {:?}", sim.all_mismatches());
    let p3 = sim.peers.get(&3).unwrap();
    assert_eq!(p3.state, PeerState::Synced);
    assert_eq!(p3.world.tick, 2000);
    assert!(p3.snapshot_transfers_done >= 1);
    assert!(p3.resync_count >= 1);
    assert!(
        p3.hash_history.len() >= 20,
        "joined peer reports after Ack: {}",
        p3.hash_history.len()
    );
    assert!(
        sim.host
            .snapshot_records
            .iter()
            .any(|s| s.peer == 3 && s.reason == "Reconnect")
    );
    assert!(
        sim.host
            .snapshot_records
            .iter()
            .any(|s| s.peer == 3 && s.acked_tick.is_some())
    );
    assert!(sim.peers.get(&1).unwrap().mismatches.is_empty());
    assert!(sim.peers.get(&2).unwrap().mismatches.is_empty());
    assert_eq!(r.resyncs_served, 1);
}

#[test]
fn t16_snapshot_bad_hash_rejected_and_dup_chunk_aborts() {
    // 场景 A：分块重组后哈希不符 → 丢弃整次传输、不 swap、重新请求
    let mut peer = Peer::new(1, 3271, 2, 50);
    let mut net = Net::new(1, Default::default(), 4);
    let mut w = World::new(3271);
    w.step(0, &[]);
    let bytes = encode_snapshot(3, 42, &w);
    let good_hash = hash_bytes(b"WBSVsum", &bytes);
    let mut bad = bytes.clone();
    let mid = bad.len() / 2;
    bad[mid] ^= 0x55;
    let chunk_bytes = 256u32;
    let chunk_count = ((bad.len() as u64 + chunk_bytes as u64 - 1) / chunk_bytes as u64) as u32;
    peer.on_msg(
        0,
        3,
        Msg::Invalidate {
            new_epoch: 3,
            reason: wire::invalidate_reason::RESYNC,
            from_tick: 1,
        },
        &mut net,
        0,
    );
    peer.on_msg(
        0,
        3,
        Msg::SnapshotBegin {
            transfer_id: 7,
            tick: 1,
            seq: 42,
            total_bytes: bad.len() as u64,
            hash: good_hash,
            chunk_count,
            chunk_bytes,
        },
        &mut net,
        0,
    );
    assert_eq!(peer.state, PeerState::AwaitingSnapshot);
    for i in 0..chunk_count {
        let s = i as usize * chunk_bytes as usize;
        let e = ((i as usize + 1) * chunk_bytes as usize).min(bad.len());
        peer.on_msg(
            0,
            3,
            Msg::SnapshotChunk {
                transfer_id: 7,
                index: i,
                data: bad[s..e].to_vec(),
            },
            &mut net,
            1,
        );
    }
    assert_eq!(peer.snapshot.as_ref().unwrap().received, chunk_count);
    peer.on_msg(
        0,
        3,
        Msg::SnapshotEnd {
            transfer_id: 7,
            hash: good_hash,
        },
        &mut net,
        2,
    );
    assert_eq!(
        peer.state,
        PeerState::Desynced,
        "bad snapshot hash must not be applied"
    );
    assert!(peer.snapshot.is_none());
    assert_eq!(peer.world.tick, 0, "world must not be swapped");
    assert!(net.unacked_count() > 0, "ResyncRequest re-sent");

    // 场景 B：重复块 / 越界块 → 整次传输中止
    let mut peer2 = Peer::new(1, 3271, 2, 50);
    let mut net2 = Net::new(1, Default::default(), 4);
    peer2.on_msg(
        0,
        3,
        Msg::SnapshotBegin {
            transfer_id: 9,
            tick: 1,
            seq: 42,
            total_bytes: bytes.len() as u64,
            hash: good_hash,
            chunk_count,
            chunk_bytes,
        },
        &mut net2,
        0,
    );
    peer2.on_msg(
        0,
        3,
        Msg::SnapshotChunk {
            transfer_id: 9,
            index: 0,
            data: vec![0u8; chunk_bytes as usize],
        },
        &mut net2,
        1,
    );
    peer2.on_msg(
        0,
        3,
        Msg::SnapshotChunk {
            transfer_id: 9,
            index: 0,
            data: vec![0u8; chunk_bytes as usize],
        },
        &mut net2,
        1,
    );
    assert!(peer2.snapshot.is_none());
    assert_eq!(peer2.state, PeerState::Desynced);
}

#[test]
fn t17_pause_speed_invariance_and_sync() {
    let c = SimConfig {
        peers: 4,
        delay: 2,
        hash_every: 50,
        latency: 1,
        ..Default::default()
    };
    let mut a = Sim::new(c.clone());
    a.set_script(standard_script(4, 1200, 20));
    a.run(1200);

    let mut b = Sim::new(c);
    b.set_script(standard_script(4, 1200, 20));
    // 150 帧 × 10 tick/帧 − 30 帧暂停 × 10 = 1200 tick
    b.run_frames(
        150,
        &[
            (0, TimeAction::Speed(10)),
            (50, TimeAction::Pause(true)),
            (80, TimeAction::Pause(false)),
        ],
    );
    assert_eq!(b.ticks_run, 1200);
    assert_eq!(b.paused_frames, 30);
    let ra = a.report();
    let rb = b.report();
    assert!(ra.all_equal && rb.all_equal);
    assert_eq!(
        ra.final_host_hash, rb.final_host_hash,
        "speed/pause must not change world_hash"
    );
    assert_eq!(
        command_log_bytes(&a.host.command_log),
        command_log_bytes(&b.host.command_log)
    );
    assert_eq!(ra.commands, rb.commands);
    // TimeCtrl 同步到各端
    for p in b.peers.values() {
        assert_eq!(p.time.speed, 10);
        assert!(!p.time.paused);
    }
    assert!(b.all_mismatches().is_empty());
}

#[test]
fn t18_non_host_time_control_rejected() {
    let mut sim = base_sim(2, 2, 50, 0, 0);
    sim.set_script(vec![
        ScriptEvent {
            tick: 20,
            peer: 1,
            op: PlayerOp::SetSpeed(50),
        },
        ScriptEvent {
            tick: 21,
            peer: 1,
            op: PlayerOp::SetPaused(true),
        },
    ]);
    sim.run(60);
    assert_eq!(sim.host.time.speed, 1);
    assert!(!sim.host.time.paused);
    let p1 = sim.peers.get(&1).unwrap();
    assert_eq!(p1.rejects.len(), 2);
    assert!(p1.rejects.iter().all(|(_, r)| *r == reject::NOT_SEQUENCER));
    let r = sim.report();
    assert_eq!(r.commands, 0);
    assert!(r.all_equal);
}

#[test]
fn t19_edge_single_peer_solo_d0_matches_direct_step() {
    let ops = vec![
        (
            5u64,
            PlayerOp::SetCell {
                x: 3,
                y: 3,
                value: 4,
            },
        ),
        (
            10,
            PlayerOp::Spawn {
                x: 7,
                y: 8,
                pop: 15,
                energy: 250,
            },
        ),
        (
            20,
            PlayerOp::Nudge {
                unit: 1,
                dx: 1,
                dy: 0,
            },
        ),
    ];
    let c = SimConfig {
        peers: 1,
        delay: 0,
        hash_every: 50,
        ..Default::default()
    };
    let mut sim = Sim::new(c);
    sim.set_script(
        ops.iter()
            .map(|(t, op)| ScriptEvent {
                tick: *t,
                peer: 0,
                op: op.clone(),
            })
            .collect(),
    );
    sim.run(100);
    // 参考：直接以同一 step_world 路径推进（单机 is_solo()）
    let mut w = World::new(3271);
    for t in 0..100u64 {
        let mut cmds = Vec::new();
        for (k, (tt, op)) in ops.iter().enumerate() {
            if *tt == t {
                cmds.push(Command {
                    seq: k as u64 + 1,
                    commit_tick: t,
                    issuer: Issuer::Host,
                    client_seq: k as u64 + 1,
                    kind: op.to_kind().unwrap(),
                });
            }
        }
        w.step(t, &cmds);
    }
    assert_eq!(sim.host.world.world_hash(), w.world_hash());
    assert_eq!(sim.host.command_log.len(), 3);
    let cts: Vec<u64> = sim.host.command_log.iter().map(|c| c.commit_tick).collect();
    assert_eq!(cts, vec![5, 10, 20], "solo D=0: commit_tick == 当前 tick");
    let r = sim.report();
    assert!(r.all_equal);
    assert_eq!(r.synced_peers, 0);
}

#[test]
fn t20_edge_d0_two_peers_no_input_ok() {
    let mut sim = base_sim(2, 0, 50, 0, 0);
    sim.run(300);
    let r = sim.report();
    assert!(r.all_equal);
    assert_eq!(r.commands, 0);
    assert!(sim.all_mismatches().is_empty());
}

#[test]
fn t21_edge_d0_two_peers_with_input_desync_detected() {
    // D=0 且存在输入：批次在 commit_tick 当刻才到达对端 → 必迟到 → 必须被检测（不能静默跳过）。
    let mut sim = base_sim(2, 0, 50, 0, 0);
    sim.set_script(standard_script(2, 200, 20));
    sim.run(200);
    let r = sim.report();
    assert!(
        !sim.all_mismatches().is_empty() || r.late_commands > 0 || r.seq_gaps > 0,
        "D=0 networked input must trigger desync detection"
    );
}

#[test]
fn t22_empty_commands_noop_and_hash_reports() {
    let mut sim = base_sim(4, 2, 50, 1, 0);
    sim.run(301); // +1 tick 让 tick 300 的 HashReport 送达主机并完成比对
    let r = sim.report();
    assert_eq!(r.commands, 0);
    assert!(sim.host.command_log.is_empty());
    assert!(sim.host.intents.is_empty());
    assert!(r.all_equal);
    assert_eq!(sim.host.host_hashes.len(), 6);
    assert_eq!(r.hash_reports_in, 6 * 3, "3 clients × 6 checkpoints");
    assert_eq!(r.snapshot_transfers, 0);
    assert!(r.data_frames_sent > 0, "hash reports + acks still flow");
}

#[test]
fn t23_deterministic_two_instances_byte_identical() {
    let c = SimConfig {
        peers: 4,
        delay: 12,
        hash_every: 50,
        latency: 1,
        jitter: 1,
        loss_ppm: 20_000,
        retransmit_ticks: 5,
        ..Default::default()
    };
    let run = || {
        let mut s = Sim::new(c.clone());
        s.set_script(standard_script(4, 1200, 25));
        s.enable_fingerprint();
        s.set_log_deliveries(true);
        s.run(1200);
        s
    };
    let a = run();
    let b = run();
    assert!(a.report().all_equal && b.report().all_equal);
    assert_eq!(a.fingerprint.finish(), b.fingerprint.finish());
    assert_eq!(a.tick_log, b.tick_log, "per-checkpoint hash log");
    assert_eq!(
        command_log_bytes(&a.host.command_log),
        command_log_bytes(&b.host.command_log)
    );
    assert_eq!(
        a.net.delivery_log, b.net.delivery_log,
        "wire event sequence"
    );
    assert_eq!(a.report().final_host_hash, b.report().final_host_hash);
    assert!(a.net.stats.retransmits > 0);
}

#[test]
fn t24_snapshot_bytes_roundtrip_via_sim() {
    let mut sim = base_sim(2, 2, 50, 0, 0);
    sim.set_script(standard_script(2, 100, 10));
    sim.run(100);
    let bytes = sim.snapshot_bytes(sim.host.epoch, sim.host.applied_seq);
    let snap = decode_snapshot(&bytes).unwrap();
    assert_eq!(snap.tick, 100);
    assert_eq!(snap.seq, sim.host.applied_seq);
    assert_eq!(snap.epoch, sim.host.epoch);
    assert_eq!(snap.world.world_hash(), sim.host.world.world_hash());
    assert_eq!(Sim::snapshot_hash(&bytes), hash_bytes(b"WBSVsum", &bytes));
    assert!(bytes.len() > 1024 && bytes.len() < 64 * 1024);
}

#[test]
fn t25_single_mismatch_no_cascade() {
    let mut sim = base_sim(4, 2, 50, 1, 0);
    sim.set_script(standard_script(4, 700, 25));
    sim.schedule(303, Injection::Tamper(2, TamperKind::UnitEnergy(1)));
    sim.run(700);
    let r = sim.report();
    assert!(r.all_equal);
    assert_eq!(r.host_mismatches, 1, "no cascade mismatches after resync");
    assert_eq!(r.resyncs_served, 1);
    assert_eq!(sim.peers.get(&2).unwrap().mismatches.len(), 1);
    assert_eq!(r.final_host_tick, 700);
    assert!(sim.peers.get(&1).unwrap().mismatches.is_empty());
    assert!(sim.peers.get(&3).unwrap().mismatches.is_empty());
}

#[test]
fn t26_order_tie_break_multi_client_same_tick() {
    let mut sim = base_sim(4, 2, 50, 0, 0);
    sim.set_script(vec![
        ScriptEvent {
            tick: 100,
            peer: 3,
            op: PlayerOp::SetCell {
                x: 1,
                y: 1,
                value: 4,
            },
        },
        ScriptEvent {
            tick: 100,
            peer: 1,
            op: PlayerOp::SetCell {
                x: 2,
                y: 2,
                value: 4,
            },
        },
        ScriptEvent {
            tick: 100,
            peer: 2,
            op: PlayerOp::Spawn {
                x: 3,
                y: 3,
                pop: 5,
                energy: 100,
            },
        },
        ScriptEvent {
            tick: 100,
            peer: 1,
            op: PlayerOp::Nudge {
                unit: 1,
                dx: 1,
                dy: 0,
            },
        },
    ]);
    sim.run(150);
    let cmds: Vec<&Command> = sim
        .host
        .command_log
        .iter()
        .filter(|c| c.commit_tick == 102)
        .collect();
    assert_eq!(cmds.len(), 4);
    let order: Vec<(Issuer, u64)> = cmds.iter().map(|c| (c.issuer, c.client_seq)).collect();
    assert_eq!(
        order,
        vec![
            (Issuer::Player(1), 1),
            (Issuer::Player(1), 2),
            (Issuer::Player(2), 1),
            (Issuer::Player(3), 1),
        ],
        "全序 = (issuer_rank, client_seq, kind_tag)"
    );
    let seqs: Vec<u64> = cmds.iter().map(|c| c.seq).collect();
    assert_eq!(seqs, vec![1, 2, 3, 4]);
    assert!(sim.report().all_equal);
    assert!(sim.all_mismatches().is_empty());
}

#[test]
fn t27_net_stats_and_memory_sanity() {
    let mut sim = base_sim(4, 2, 50, 1, 0);
    sim.set_script(standard_script(4, 1000, 20));
    sim.run(1000);
    let r = sim.report();
    assert!(r.all_equal);
    assert_eq!(r.wire_errors, 0);
    assert!(r.frames_sent > 0 && r.bytes_sent > 0);
    assert!(r.data_frames_sent > 0 && r.data_frames_sent < r.frames_sent);
    assert!(
        r.avg_bytes_per_tick > 0.0 && r.avg_bytes_per_tick < 2000.0,
        "avg B/tick {}",
        r.avg_bytes_per_tick
    );
    assert!(r.avg_frames_per_tick > 0.0 && r.avg_frames_per_tick < 20.0);
    assert!(r.max_frames_per_tick >= 1);
    assert!(r.host_mem > 0 && r.peer_mem_max > 0 && r.peer_mem_avg > 0);
    assert!(r.host_hash_us_last > 0.0 && r.host_parts_us_last > 0.0);
    assert_eq!(r.commands > 100, true);
    assert!(
        sim.host
            .command_log
            .windows(2)
            .all(|w| w[1].seq == w[0].seq + 1)
    );
}

#[test]
fn t28_snapshot_buffer_limit_triggers_resync() {
    let mut peer = Peer::new(1, 3271, 2, 50);
    peer.snap_buffer_max = 2;
    let mut net = Net::new(1, Default::default(), 4);
    let w = World::new(3271);
    let bytes = encode_snapshot(2, 10, &w);
    let hash = hash_bytes(b"WBSVsum", &bytes);
    let chunk_bytes = 512u32;
    let chunk_count = ((bytes.len() as u64 + chunk_bytes as u64 - 1) / chunk_bytes as u64) as u32;
    peer.on_msg(
        0,
        2,
        Msg::SnapshotBegin {
            transfer_id: 3,
            tick: 0,
            seq: 10,
            total_bytes: bytes.len() as u64,
            hash,
            chunk_count,
            chunk_bytes,
        },
        &mut net,
        0,
    );
    assert_eq!(peer.state, PeerState::AwaitingSnapshot);
    for k in 0..3u64 {
        let head = wire::BatchHeader {
            world_id: w.world_id,
            epoch: 2,
            seq: 11 + k,
            prev_seq: 10 + k,
            commit_tick: 5 + k,
        };
        let cmd = Command {
            seq: 11 + k,
            commit_tick: 5 + k,
            issuer: Issuer::Player(1),
            client_seq: 1 + k,
            kind: CommandKind::Nudge {
                unit: 1,
                dx: 1,
                dy: 0,
            },
        };
        peer.on_msg(
            0,
            2,
            Msg::CommandBatch {
                head,
                cmds: vec![cmd],
            },
            &mut net,
            1,
        );
    }
    assert_eq!(
        peer.state,
        PeerState::Desynced,
        "buffer over limit must abort cut-over"
    );
    assert!(peer.snapshot.is_none());
    assert!(net.unacked_count() > 0);
}

#[test]
fn t29_solo_equals_multi_peer_no_input() {
    let mut solo = Sim::new(SimConfig {
        peers: 1,
        delay: 0,
        ..Default::default()
    });
    solo.run(300);
    let mut multi = base_sim(4, 2, 50, 1, 0);
    multi.run(300);
    assert_eq!(solo.host.world.world_hash(), multi.host.world.world_hash());
    assert!(multi.report().all_equal);
}

#[test]
fn t30_wbd_bundle_host_and_peer_both_saved() {
    let mut sim = base_sim(4, 2, 50, 1, 0);
    sim.set_script(standard_script(4, 300, 25));
    sim.schedule(103, Injection::Tamper(2, TamperKind::Cell(17)));
    sim.run(300);
    assert!(sim.report().all_equal);
    let host_wbd = &sim.host.wbd_jsons;
    let peer_wbd = &sim.peers.get(&2).unwrap().wbd_jsons;
    assert_eq!(host_wbd.len(), 1, "host .wbd saved on mismatch");
    assert_eq!(peer_wbd.len(), 1, "peer .wbd saved on desync");
    for w in [&host_wbd[0], &peer_wbd[0]] {
        assert!(w.contains("\"proto\": \"wbd-proto-1\""));
        assert!(w.contains("\"tick\": 150"));
        assert!(w.contains("\"diff_parts\": [\"terrain\"]"));
        assert!(w.contains("\"sync_ring\": ["));
        assert!(w.contains("\"commands_tail\": ["));
        assert!(w.contains("\"hash_reports\": ["));
        assert!(w.contains("\"perf\": {"));
    }
    assert!(host_wbd[0].contains("\"detected_by\": \"host\""));
    assert!(peer_wbd[0].contains("\"peer\": 2"));
    assert!(
        peer_wbd[0].contains("\"detected_by\": \"peer\"")
            || peer_wbd[0].contains("\"detected_by\": \"host\"")
    );
}
