//! 集成测试（一）：锁步一致性、延迟/抖动/丢包、去重、epoch 门控、失步检测、Resync、重连。

use net_loopback_bench::host::SessionState;
use net_loopback_bench::net::{Lane, Net};
use net_loopback_bench::peer::{Peer, PeerState};
use net_loopback_bench::sim::*;
use net_loopback_bench::wire::{self, Msg, reject};
use net_loopback_bench::world::*;

fn cfg_peers(peers: u32) -> SimConfig {
    SimConfig {
        peers,
        ..Default::default()
    }
}

fn base_sim(peers: u32, delay: u8, hash_every: u64, latency: u32, jitter: u32) -> Sim {
    let c = SimConfig {
        peers,
        delay,
        hash_every,
        latency,
        jitter,
        ..Default::default()
    };
    Sim::new(c)
}

#[test]
fn t01_two_peers_no_input_hash_equal() {
    let mut sim = base_sim(2, 2, 50, 0, 0);
    sim.enable_fingerprint();
    sim.run(1000);
    let r = sim.report();
    assert!(r.all_equal, "peers diverged without input");
    assert_eq!(r.final_host_tick, 1000);
    assert_eq!(r.commands, 0);
    assert_eq!(sim.host.host_hashes.len(), 20);
    let p = sim.peers.get(&1).unwrap();
    assert_eq!(p.state, PeerState::Synced);
    for (tick, wh) in &sim.host.host_hashes {
        assert_eq!(
            p.hash_history.get(tick).map(|x| x.0),
            Some(*wh),
            "tick {}",
            tick
        );
    }
    assert!(sim.all_mismatches().is_empty());
}

#[test]
fn t02_four_peers_with_inputs_hash_equal() {
    let mut sim = base_sim(4, 2, 50, 0, 0);
    sim.set_script(standard_script(4, 3000, 25));
    sim.run(3000);
    let r = sim.report();
    assert!(r.all_equal);
    assert!(
        r.commands > 100,
        "expected scripted commands, got {}",
        r.commands
    );
    assert!(sim.all_mismatches().is_empty());
    assert_eq!(r.stale_dropped, 0);
    assert_eq!(r.seq_gaps, 0);
    assert_eq!(r.late_commands, 0);
    // 每个对端在每个校验点都与主机一致
    let host_hist = sim.host.hash_history.clone();
    for p in sim.peers.values() {
        assert_eq!(p.state, PeerState::Synced);
        for (tick, (wh, _)) in &host_hist {
            assert_eq!(
                p.hash_history.get(tick).map(|x| x.0),
                Some(*wh),
                "peer {} tick {}",
                p.id,
                tick
            );
        }
    }
}

#[test]
fn t03_latency2_jitter1_consistent() {
    let mut sim = base_sim(4, 4, 50, 2, 1);
    sim.set_script(standard_script(4, 3000, 25));
    sim.run(3000);
    let r = sim.report();
    assert!(r.all_equal);
    assert!(r.commands > 100);
    assert!(sim.all_mismatches().is_empty());
    assert_eq!(r.retransmits, 0);
    assert_eq!(r.wire_errors, 0);
    assert_eq!(r.stale_dropped, 0);
}

#[test]
fn t04_latency5_jitter1_d7_consistent() {
    // 高延迟：D 必须 ≥ 回程延迟 + 抖动（5 + 1 = 6；取 D = 7 留 1 tick 余量）。
    let mut sim = base_sim(2, 7, 50, 5, 1);
    sim.set_script(standard_script(2, 1500, 20));
    sim.run(1500);
    let r = sim.report();
    assert!(r.all_equal, "mismatches: {:?}", sim.all_mismatches());
    assert!(r.commands > 20);
    assert!(sim.all_mismatches().is_empty());
}

#[test]
fn t05_loss_retransmit_consistent() {
    let c = SimConfig {
        peers: 4,
        delay: 12,
        hash_every: 50,
        latency: 1,
        jitter: 1,
        loss_ppm: 20_000,    // 2%
        retransmit_ticks: 5, // RTO > 往返最大延迟 2×(L+J)=4；D=12 覆盖 2 次连续丢包 (2×5+2)
        ..Default::default()
    };
    let mut sim = Sim::new(c);
    sim.set_script(standard_script(4, 2000, 25));
    sim.run(2000);
    let r = sim.report();
    assert!(r.frames_dropped > 0, "expected drops under 2% loss");
    assert!(r.retransmits > 0, "expected retransmits under 2% loss");
    assert!(
        r.all_equal,
        "diverged under loss; mismatches={:?}",
        sim.all_mismatches()
    );
    assert!(r.commands > 50);
    assert_eq!(r.wire_errors, 0);
    assert!(sim.all_mismatches().is_empty());
}

#[test]
fn t06_duplicate_intent_idempotent() {
    let mut sim = base_sim(2, 2, 50, 0, 0);
    sim.run_until(10);
    let op = PlayerOp::SetCell {
        x: 4,
        y: 5,
        value: 4,
    };
    {
        let p = sim.peers.get_mut(&1).unwrap();
        p.send_intent_with_seq(&mut sim.net, 100, op.clone());
        p.send_intent_with_seq(&mut sim.net, 100, op.clone()); // 同一 client_seq 重发
        p.send_intent_with_seq(&mut sim.net, 100, op);
    }
    sim.run_until(60);
    let r = sim.report();
    assert!(r.all_equal);
    assert!(
        sim.host.duplicates_seen >= 2,
        "duplicates seen {}",
        sim.host.duplicates_seen
    );
    let n = sim
        .host
        .command_log
        .iter()
        .filter(|c| c.issuer == Issuer::Player(1) && c.client_seq == 100)
        .count();
    assert_eq!(
        n, 1,
        "duplicate client_seq must produce exactly one Command"
    );
}

#[test]
fn t07_stale_epoch_intent_rejected() {
    let mut sim = base_sim(2, 2, 50, 0, 0);
    sim.run_until(10);
    // 手动触发一次 cut-over 让 host epoch 递增（旧 epoch 意图必须被拒）。
    sim.host
        .begin_cutover(1, wire::invalidate_reason::RESYNC, &mut sim.net, 10, false);
    sim.run_until(12);
    assert_eq!(sim.host.epoch, 1);
    let stale = IntentEnvelope {
        client: 1,
        client_seq: 500,
        sent_tick: 12,
        epoch: 0,
        op: PlayerOp::Ping { cell: 3 },
    };
    let payload = wire::encode(0, &Msg::Intent(stale));
    sim.net.send(1, 0, Lane::Control, payload, true);
    sim.run_until(40);
    assert_eq!(sim.host.stale_intents, 1);
    let p1 = sim.peers.get(&1).unwrap();
    assert!(
        p1.rejects
            .iter()
            .any(|(cs, r)| *cs == 500 && *r == reject::STALE_EPOCH),
        "rejects: {:?}",
        p1.rejects
    );
    assert!(sim.report().all_equal);
}

#[test]
fn t08_epoch_gate_drops_old_epoch_batch() {
    let mut peer = Peer::new(1, 3271, 2, 50);
    let mut net = Net::new(1, Default::default(), 4);
    peer.on_msg(
        0,
        5,
        Msg::Invalidate {
            new_epoch: 5,
            reason: wire::invalidate_reason::RESYNC,
            from_tick: 0,
        },
        &mut net,
        0,
    );
    assert_eq!(peer.epoch, 5);
    let before = peer.world.world_hash();
    let head = wire::BatchHeader {
        world_id: peer.world.world_id,
        epoch: 4, // 旧 epoch
        seq: 1,
        prev_seq: 0,
        commit_tick: 0,
    };
    let cmd = Command {
        seq: 1,
        commit_tick: 0,
        issuer: Issuer::Player(1),
        client_seq: 1,
        kind: CommandKind::SetCell {
            x: 0,
            y: 0,
            value: 4,
        },
    };
    peer.on_msg(
        0,
        4,
        Msg::CommandBatch {
            head,
            cmds: vec![cmd.clone()],
        },
        &mut net,
        0,
    );
    assert_eq!(peer.stale_dropped, 1);
    assert_eq!(
        peer.world.world_hash(),
        before,
        "old-epoch batch must not change world"
    );
    assert!(peer.pending_cmds.is_empty());
    // 新 epoch 的同 seq 批次被接受
    let head2 = wire::BatchHeader {
        world_id: peer.world.world_id,
        epoch: 5,
        seq: 1,
        prev_seq: 0,
        commit_tick: 1,
    };
    peer.on_msg(
        0,
        5,
        Msg::CommandBatch {
            head: head2,
            cmds: vec![cmd],
        },
        &mut net,
        1,
    );
    assert_eq!(peer.pending_cmds.len(), 1);
    assert_eq!(peer.state, PeerState::Synced);
}

#[test]
fn t09_seq_gap_enters_desynced() {
    let mut peer = Peer::new(1, 3271, 2, 50);
    let mut net = Net::new(1, Default::default(), 4);
    // prev_seq + cmds.len() != seq：协议/序号缺口
    let head = wire::BatchHeader {
        world_id: peer.world.world_id,
        epoch: 0,
        seq: 2,
        prev_seq: 0,
        commit_tick: 5,
    };
    let cmd = Command {
        seq: 1,
        commit_tick: 5,
        issuer: Issuer::Player(1),
        client_seq: 1,
        kind: CommandKind::Nudge {
            unit: 1,
            dx: 1,
            dy: 0,
        },
    };
    peer.on_msg(
        0,
        0,
        Msg::CommandBatch {
            head,
            cmds: vec![cmd],
        },
        &mut net,
        0,
    );
    assert_eq!(peer.state, PeerState::Desynced);
    assert_eq!(peer.seq_gap_detected, 1);
    assert_eq!(peer.wbd_jsons.len(), 1);
    assert!(peer.wbd_jsons[0].contains("\"reason\": \"SeqGap\""));
    assert!(net.unacked_count() > 0, "ResyncRequest should be sent");
}

#[test]
fn t10_tamper_cell_detected_next_checkpoint_terrain_part() {
    let mut sim = base_sim(4, 2, 50, 1, 0);
    sim.set_script(standard_script(4, 400, 25));
    sim.schedule(103, Injection::Tamper(2, TamperKind::Cell(17)));
    sim.run(400);
    let r = sim.report();
    assert!(r.all_equal, "must re-converge after resync");
    let hm = &sim.host.mismatches;
    assert_eq!(hm.len(), 1, "expected exactly one host mismatch: {:?}", hm);
    assert_eq!(hm[0].tick, 150, "detected at next hash checkpoint");
    assert_eq!(hm[0].peer, 2);
    assert_eq!(hm[0].diff_parts, vec![PART_TERRAIN]);
    let p2 = sim.peers.get(&2).unwrap();
    assert_eq!(p2.mismatches.len(), 1);
    assert!(p2.resync_count >= 1);
    assert_eq!(p2.state, PeerState::Synced);
    assert_eq!(p2.mismatches[0].tick, 150);
    assert_eq!(p2.mismatches[0].diff_parts, vec![PART_TERRAIN]);
    assert_eq!(sim.host.epoch, 1, "epoch increments on resync");
    // 其他端不受影响
    assert!(sim.peers.get(&1).unwrap().mismatches.is_empty());
    assert!(sim.peers.get(&3).unwrap().mismatches.is_empty());
    assert!(sim.peers.get(&1).unwrap().resync_count == 0);
    // .wbd 摘要字段
    let wbd = &p2.wbd_jsons[0];
    assert!(wbd.contains("\"tick\": 150"));
    assert!(wbd.contains("\"peer\": 2"));
    assert!(wbd.contains("\"diff_parts\": [\"terrain\"]"));
    assert!(wbd.contains("\"sync_ring\""));
    assert!(wbd.contains("\"commands_tail\""));
    assert!(wbd.contains("\"perf\""));
    assert_eq!(r.host_mismatches, 1);
}

#[test]
fn t11_tamper_unit_detected_roster_part() {
    let mut sim = base_sim(4, 2, 50, 1, 0);
    sim.set_script(standard_script(4, 500, 25));
    sim.schedule(230, Injection::Tamper(1, TamperKind::UnitEnergy(3)));
    sim.run(500);
    let r = sim.report();
    assert!(r.all_equal);
    let hm = &sim.host.mismatches;
    assert_eq!(hm.len(), 1, "{:?}", hm);
    assert_eq!(hm[0].tick, 250);
    assert_eq!(hm[0].peer, 1);
    assert_eq!(hm[0].diff_parts, vec![PART_ROSTER]);
    let p1 = sim.peers.get(&1).unwrap();
    assert_eq!(p1.mismatches.len(), 1);
    assert_eq!(p1.mismatches[0].diff_parts, vec![PART_ROSTER]);
    assert!(p1.resync_count >= 1);
    assert!(sim.peers.get(&2).unwrap().mismatches.is_empty());
    assert!(sim.peers.get(&3).unwrap().mismatches.is_empty());
}

#[test]
fn t12_resync_restores_and_other_peers_unaffected() {
    let mut sim = base_sim(4, 2, 50, 1, 0);
    sim.set_script(standard_script(4, 600, 25));
    sim.schedule(203, Injection::Tamper(3, TamperKind::Cell(5)));
    sim.run(600);
    let r = sim.report();
    assert!(r.all_equal);
    assert_eq!(r.final_host_tick, 600);
    assert_eq!(r.host_epoch, 1);
    assert_eq!(r.resyncs_served, 1);
    assert_eq!(r.snapshot_transfers, 1);
    assert!(r.snapshot_ack_latency_ticks.is_some());
    let lat = r.snapshot_ack_latency_ticks.unwrap();
    assert!(lat <= 15, "resync ack latency {} ticks", lat);
    // 未失步端全程无 mismatch、hash 历史覆盖所有校验点
    for id in [1u32, 2u32] {
        let p = sim.peers.get(&id).unwrap();
        assert!(p.mismatches.is_empty());
        assert_eq!(p.resync_count, 0);
        assert_eq!(p.hash_history.len(), 12, "peer {} hash checkpoints", id);
    }
    let p3 = sim.peers.get(&3).unwrap();
    assert_eq!(p3.resync_count, 1);
    assert!(p3.hash_history.len() >= 11, "hash history after resync");
    assert_eq!(sim.host.epoch, 1);
}

#[test]
fn t13_resync_replay_buffer_no_dup_or_loss() {
    // 拉长快照传输（128 B/块、1 块/tick），期间命令持续流入 → 缓冲重放不重不漏。
    let c = SimConfig {
        peers: 4,
        delay: 2,
        hash_every: 50,
        latency: 1,
        snapshot_chunk_bytes: 128,
        snapshot_chunks_per_tick: 1,
        ..Default::default()
    };
    let mut sim = Sim::new(c);
    sim.set_script(standard_script(4, 700, 5));
    sim.schedule(203, Injection::Tamper(2, TamperKind::Cell(9)));
    sim.run(700);
    let r = sim.report();
    assert!(r.all_equal, "mismatches {:?}", sim.all_mismatches());
    assert!(
        r.snapshot_chunks >= 10,
        "expected multi-tick snapshot transfer, chunks={}",
        r.snapshot_chunks
    );
    assert!(r.snapshot_ack_latency_ticks.unwrap() >= 5);
    assert_eq!(
        r.resyncs_served,
        1,
        "single resync expected; mismatches={:?}",
        sim.all_mismatches()
    );
    // 命令日志 seq 连续无重复
    let seqs: Vec<u64> = sim.host.command_log.iter().map(|c| c.seq).collect();
    let expect: Vec<u64> = (1..=seqs.len() as u64).collect();
    assert_eq!(seqs, expect, "host command log seq must be contiguous");
    assert_eq!(
        sim.peers.get(&2).unwrap().applied_seq,
        *seqs.last().unwrap()
    );
    assert_eq!(sim.host.applied_seq, *seqs.last().unwrap());
    assert!(r.commands > 100);
}

#[test]
fn t14_disconnect_reconnect_snapshot_cutover() {
    let mut sim = base_sim(4, 2, 50, 1, 0);
    sim.set_script(standard_script(4, 2500, 20));
    sim.schedule(1000, Injection::Disconnect(2));
    sim.schedule(1200, Injection::Reconnect(2));
    sim.run(2500);
    let r = sim.report();
    assert!(r.all_equal, "mismatches {:?}", sim.all_mismatches());
    let p2 = sim.peers.get(&2).unwrap();
    assert_eq!(p2.state, PeerState::Synced);
    assert_eq!(p2.world.tick, 2500);
    assert!(p2.resync_count >= 1);
    assert!(p2.snapshot_transfers_done >= 1);
    assert!(
        sim.host
            .snapshot_records
            .iter()
            .any(|s| s.peer == 2 && s.reason == "Reconnect")
    );
    assert!(
        sim.host
            .snapshot_records
            .iter()
            .any(|s| s.peer == 2 && s.acked_tick.is_some())
    );
    // 断线期间主机与其余端继续推进；未失步端无 mismatch
    assert!(sim.peers.get(&1).unwrap().mismatches.is_empty());
    assert!(sim.peers.get(&3).unwrap().mismatches.is_empty());
    assert!(sim.host.sessions.get(&2).map(|s| s.state) == Some(SessionState::Synced));
    // 重连期间快照字节量远小于"命令+哈希"总量并不相关；快照 ≤ 64 MiB 上限
    assert!(r.snapshot_bytes_total > 0 && r.snapshot_bytes_total < 64 * 1024 * 1024);
}
