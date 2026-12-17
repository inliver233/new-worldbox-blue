//! 对端会话状态机（23 §2.3–§2.5、§7.3 客户端侧原型）。

use std::collections::{BTreeMap, VecDeque};
use std::time::Instant;

use crate::net::{Lane, Net};
use crate::wbd::{
    CMD_TAIL_CAP, DesyncEvent, HASH_REPORT_TAIL_CAP, SYNC_RING_CAP, SyncRingEntry, TimeState,
    WbdInput, wbd_to_json,
};
use crate::wire::{self, BatchHeader, HashReport, Msg, WBN_VER};
use crate::world::{
    Command, Hash128, IntentEnvelope, N_PARTS, PlayerOp, World, decode_snapshot, diff_mask,
    diff_parts, encode_snapshot, hash_bytes,
};

pub const PEER_SNAPSHOT_MAX_BYTES: u64 = 64 * 1024 * 1024;
pub const PEER_SNAPSHOT_BUFFER_MAX: usize = 50_000;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum PeerState {
    Connecting,
    Synced,
    Desynced,
    AwaitingSnapshot,
    Disconnected,
}

pub struct IncomingSnapshot {
    pub transfer_id: u32,
    pub tick: u64,
    pub seq: u64,
    pub epoch: u64,
    pub total_bytes: u64,
    pub hash: Hash128,
    pub chunk_count: u32,
    pub chunk_bytes: u32,
    pub chunks: Vec<Option<Vec<u8>>>,
    pub received: u32,
    pub bytes_received: u64,
    pub started_tick: u64,
    pub buffer: Vec<(BatchHeader, Vec<Command>)>,
}

pub struct Peer {
    pub id: u32,
    pub world: World,
    pub epoch: u64,
    pub state: PeerState,
    /// 已应用的最后一个批次 seq（= 该批次最后一条命令 seq）。
    pub applied_seq: u64,
    /// 已按序并入 `pending_cmds` 的最后一个批次 seq（用于乱序/重复过滤）。
    pub drained_seq: u64,
    pub pending_cmds: Vec<Command>,
    pub reorder: BTreeMap<u64, (BatchHeader, Vec<Command>)>,
    pub hash_history: BTreeMap<u64, (Hash128, [Hash128; N_PARTS])>,
    pub host_reports: BTreeMap<u64, HashReport>,
    pub sync_ring: VecDeque<SyncRingEntry>,
    pub recent_commands: VecDeque<Command>,
    pub snapshot: Option<IncomingSnapshot>,
    pub buffer_batches: Vec<(BatchHeader, Vec<Command>)>,
    pub resync_sent: bool,
    pub resync_count: u64,
    pub delay: u8,
    pub hash_every: u64,
    pub snap_buffer_max: usize,
    pub snap_max_bytes: u64,
    pub next_client_seq: u64,
    pub time: TimeState,
    pub mismatches: Vec<DesyncEvent>,
    pub wbd_jsons: Vec<String>,
    pub last_good_tick: u64,
    pub stale_dropped: u64,
    pub seq_gap_detected: u64,
    pub late_commands: u64,
    pub snapshot_bytes_received: u64,
    pub snapshot_chunks_received: u64,
    pub snapshot_transfers_done: u64,
    pub acks: Vec<(u64, u64, u64, bool)>,
    pub rejects: Vec<(u64, u16)>,
    pub last_world_hash_us: f64,
    pub last_parts_hash_us: f64,
    pub host_tick_hint: u64,
}

impl Peer {
    pub fn new(id: u32, seed: u64, delay: u8, hash_every: u64) -> Self {
        Peer {
            id,
            world: World::new(seed),
            epoch: 0,
            state: PeerState::Synced,
            applied_seq: 0,
            drained_seq: 0,
            pending_cmds: Vec::new(),
            reorder: BTreeMap::new(),
            hash_history: BTreeMap::new(),
            host_reports: BTreeMap::new(),
            sync_ring: VecDeque::with_capacity(SYNC_RING_CAP),
            recent_commands: VecDeque::with_capacity(CMD_TAIL_CAP),
            snapshot: None,
            buffer_batches: Vec::new(),
            resync_sent: false,
            resync_count: 0,
            delay,
            hash_every: hash_every.max(1),
            snap_buffer_max: PEER_SNAPSHOT_BUFFER_MAX,
            snap_max_bytes: PEER_SNAPSHOT_MAX_BYTES,
            next_client_seq: 1,
            time: TimeState::default(),
            mismatches: Vec::new(),
            wbd_jsons: Vec::new(),
            last_good_tick: 0,
            stale_dropped: 0,
            seq_gap_detected: 0,
            late_commands: 0,
            snapshot_bytes_received: 0,
            snapshot_chunks_received: 0,
            snapshot_transfers_done: 0,
            acks: Vec::new(),
            rejects: Vec::new(),
            last_world_hash_us: 0.0,
            last_parts_hash_us: 0.0,
            host_tick_hint: 0,
        }
    }

    pub fn reset_for_connect(&mut self) {
        self.state = PeerState::Connecting;
        self.epoch = 0;
        self.applied_seq = 0;
        self.drained_seq = 0;
        self.pending_cmds.clear();
        self.reorder.clear();
        self.hash_history.clear();
        self.host_reports.clear();
        self.sync_ring.clear();
        self.recent_commands.clear();
        self.snapshot = None;
        self.buffer_batches.clear();
        self.resync_sent = false;
        self.last_good_tick = 0;
    }

    pub fn push_sync_ring(&mut self, tick: u64, cmds: &[Command]) {
        let seqs: Vec<u64> = cmds.iter().map(|c| c.seq).collect();
        if self.sync_ring.len() >= SYNC_RING_CAP {
            self.sync_ring.pop_front();
        }
        self.sync_ring.push_back(SyncRingEntry::new(tick, seqs));
    }

    pub fn push_recent(&mut self, cmds: &[Command]) {
        for c in cmds {
            if self.recent_commands.len() >= CMD_TAIL_CAP {
                self.recent_commands.pop_front();
            }
            self.recent_commands.push_back(c.clone());
        }
    }

    pub fn send_intent(&mut self, net: &mut Net, op: PlayerOp) -> u64 {
        let cs = self.next_client_seq;
        self.next_client_seq += 1;
        self.send_intent_with_seq(net, cs, op);
        cs
    }

    pub fn send_intent_with_seq(&mut self, net: &mut Net, client_seq: u64, op: PlayerOp) {
        let env = IntentEnvelope {
            client: self.id,
            client_seq,
            sent_tick: self.world.tick,
            epoch: self.epoch,
            op,
        };
        let payload = wire::encode(self.epoch, &Msg::Intent(env));
        net.send(self.id, 0, Lane::Control, payload, true);
    }

    pub fn send_hello(&mut self, net: &mut Net) {
        let msg = Msg::Hello {
            peer: self.id,
            proto: WBN_VER,
            content_hash: self.world.seed.to_le_bytes(),
            rule_hash: 0x5255_4c45_0000_0001u64.to_le_bytes(),
            last_tick: self.world.tick,
        };
        let payload = wire::encode(self.epoch, &msg);
        net.send(self.id, 0, Lane::Control, payload, true);
    }

    fn build_wbd(&self, tick: u64, detected_by: &'static str, reason: &'static str, expected: Hash128, got: Hash128, diff: &[usize]) -> String {
        let tail: Vec<Command> = self.recent_commands.iter().cloned().collect();
        let reports: Vec<(u64, Hash128)> = self
            .hash_history
            .iter()
            .rev()
            .take(HASH_REPORT_TAIL_CAP)
            .map(|(t, (h, _))| (*t, *h))
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let input = WbdInput {
            world_id: self.world.world_id,
            seed: self.world.seed,
            tick,
            peer: self.id,
            detected_by,
            reason,
            expected,
            got,
            diff_parts: diff,
            sync_ring: &self.sync_ring,
            commands_tail: &tail,
            hash_reports_tail: &reports,
            world_hash_us: self.last_world_hash_us,
            parts_hash_us: self.last_parts_hash_us,
        };
        wbd_to_json(&input)
    }

    fn request_resync(&mut self, net: &mut Net) {
        if self.resync_sent {
            return;
        }
        self.resync_sent = true;
        let payload = wire::encode(
            self.epoch,
            &Msg::ResyncRequest {
                last_good_tick: self.last_good_tick,
            },
        );
        net.send(self.id, 0, Lane::Control, payload, true);
    }

    /// 进入 Desynced：冻结应用、落 `.wbd` 摘要、发 `ResyncRequest`（仅本端；不影响其他端）。
    pub fn enter_desync(
        &mut self,
        reason: &'static str,
        detected_by: &'static str,
        tick: u64,
        expected: Hash128,
        got: Hash128,
        diff: &[usize],
        net: &mut Net,
    ) {
        if self.state != PeerState::Synced {
            return;
        }
        self.state = PeerState::Desynced;
        self.pending_cmds.clear();
        self.reorder.clear();
        self.drained_seq = self.applied_seq;
        let mask = if diff.is_empty() {
            0
        } else {
            let mut m = 0u32;
            for &p in diff {
                m |= 1 << p;
            }
            m
        };
        self.mismatches.push(DesyncEvent {
            tick,
            peer: self.id,
            detected_by,
            reason,
            expected,
            got,
            diff_parts: diff.to_vec(),
            diff_mask: mask,
        });
        let json = self.build_wbd(tick, detected_by, reason, expected, got, diff);
        self.wbd_jsons.push(json);
        self.request_resync(net);
    }

    fn check_against_report(&mut self, rep: &HashReport, net: &mut Net, detected_by: &'static str) {
        if let Some((wh, parts)) = self.hash_history.get(&rep.tick).copied() {
            let rp = rep.parts.unwrap_or(parts);
            if rep.world_hash != wh || rp != parts {
                let d = diff_parts(&rp, &parts);
                self.enter_desync(
                    "HashMismatch",
                    detected_by,
                    rep.tick,
                    rep.world_hash,
                    wh,
                    &d,
                    net,
                );
            } else {
                self.last_good_tick = self.last_good_tick.max(rep.tick);
            }
        }
    }

    pub fn on_msg(&mut self, from: u32, frame_epoch: u64, msg: Msg, net: &mut Net, now: u64) {
        let _ = from;
        match msg {
            Msg::Welcome {
                peer: _,
                epoch,
                tick,
                delay,
                hash_every,
                world_hash: _,
            } => {
                if epoch > self.epoch {
                    self.epoch = epoch;
                }
                self.delay = delay;
                self.hash_every = (hash_every as u64).max(1);
                self.host_tick_hint = tick;
            }
            Msg::Invalidate {
                new_epoch,
                reason,
                from_tick,
            } => {
                if new_epoch > self.epoch {
                    self.epoch = new_epoch;
                    if self.state == PeerState::Synced {
                        // 已同步端：已收到的在途命令保留（seq 全局连续），旧 epoch 迟到消息由 epoch 门控丢弃。
                    } else if self.state == PeerState::Desynced || self.state == PeerState::AwaitingSnapshot {
                        self.pending_cmds.clear();
                        self.reorder.clear();
                        self.drained_seq = self.applied_seq;
                    }
                }
                let _ = (reason, from_tick);
            }
            Msg::SnapshotBegin {
                transfer_id,
                tick,
                seq,
                total_bytes,
                hash,
                chunk_count,
                chunk_bytes,
            } => {
                if frame_epoch > self.epoch {
                    self.epoch = frame_epoch;
                }
                if frame_epoch != self.epoch {
                    return;
                }
                let valid = chunk_bytes > 0
                    && total_bytes <= self.snap_max_bytes
                    && chunk_count <= 1_000_000
                    && (if total_bytes == 0 {
                        0
                    } else {
                        (total_bytes + chunk_bytes as u64 - 1) / chunk_bytes as u64
                    }) == chunk_count as u64;
                if !valid {
                    return;
                }
                self.pending_cmds.clear();
                self.reorder.clear();
                let buf = std::mem::take(&mut self.buffer_batches);
                self.snapshot = Some(IncomingSnapshot {
                    transfer_id,
                    tick,
                    seq,
                    epoch: frame_epoch,
                    total_bytes,
                    hash,
                    chunk_count,
                    chunk_bytes,
                    chunks: vec![None; chunk_count as usize],
                    received: 0,
                    bytes_received: 0,
                    started_tick: now,
                    buffer: buf,
                });
                self.state = PeerState::AwaitingSnapshot;
            }
            Msg::SnapshotChunk {
                transfer_id,
                index,
                data,
            } => {
                let mut abort = false;
                if let Some(s) = &mut self.snapshot {
                    if s.transfer_id != transfer_id
                        || index >= s.chunk_count
                        || data.len() > s.chunk_bytes as usize
                        || s.chunks[index as usize].is_some()
                        || s.bytes_received + data.len() as u64 > s.total_bytes
                    {
                        abort = true;
                    } else {
                        s.bytes_received += data.len() as u64;
                        s.received += 1;
                        s.chunks[index as usize] = Some(data);
                    }
                }
                if abort {
                    self.snapshot = None;
                    self.state = PeerState::Desynced;
                    self.resync_sent = false;
                    self.request_resync(net);
                }
            }
            Msg::SnapshotEnd { transfer_id, hash } => {
                let Some(snap) = self.snapshot.take() else {
                    return;
                };
                if snap.transfer_id != transfer_id {
                    self.snapshot = Some(snap);
                    return;
                }
                let mut ok = snap.received == snap.chunk_count;
                let mut bytes = Vec::with_capacity(snap.total_bytes as usize);
                if ok {
                    for c in &snap.chunks {
                        match c {
                            Some(d) => bytes.extend_from_slice(d),
                            None => {
                                ok = false;
                                break;
                            }
                        }
                    }
                }
                if ok && bytes.len() as u64 != snap.total_bytes {
                    ok = false;
                }
                if ok {
                    let h = hash_bytes(b"WBSVsum", &bytes);
                    if h != snap.hash || h != hash {
                        ok = false;
                    }
                }
                let decoded: Result<crate::world::Snapshot, String> = if ok {
                    decode_snapshot(&bytes)
                } else {
                    Err("snapshot integrity failed".into())
                };
                let decoded = match decoded {
                    Ok(d) => d,
                    Err(_) => {
                        self.state = PeerState::Desynced;
                        self.resync_sent = false;
                        self.request_resync(net);
                        return;
                    }
                };
                self.finish_snapshot(snap.transfer_id, snap.tick, snap.seq, snap.started_tick, decoded, net, now);
            }
            Msg::CommandBatch { head, cmds } => {
                if frame_epoch != self.epoch || head.epoch != self.epoch {
                    self.stale_dropped += 1;
                    return;
                }
                match self.state {
                    PeerState::AwaitingSnapshot => {
                        let mut over = false;
                        if let Some(s) = &mut self.snapshot {
                            s.buffer.push((head, cmds));
                            over = s.buffer.len() > self.snap_buffer_max;
                        }
                        if over {
                            self.snapshot = None;
                            self.state = PeerState::Desynced;
                            self.resync_sent = false;
                            self.request_resync(net);
                        }
                    }
                    PeerState::Desynced => {
                        self.buffer_batches.push((head, cmds));
                        if self.buffer_batches.len() > self.snap_buffer_max {
                            self.buffer_batches.clear();
                            self.resync_sent = false;
                            self.request_resync(net);
                        }
                    }
                    PeerState::Synced => {
                        self.on_batch_synced(head, cmds, net);
                    }
                    PeerState::Connecting | PeerState::Disconnected => {}
                }
            }
            Msg::HashReport(rep) => {
                if rep.epoch != self.epoch {
                    return;
                }
                if let Some((wh, parts)) = self.hash_history.get(&rep.tick).copied() {
                    let rp = rep.parts.unwrap_or(parts);
                    if rep.world_hash != wh || rp != parts {
                        let d = diff_parts(&rp, &parts);
                        self.enter_desync("HashMismatch", "peer", rep.tick, rep.world_hash, wh, &d, net);
                        return;
                    }
                    self.last_good_tick = self.last_good_tick.max(rep.tick);
                }
                self.host_reports.insert(rep.tick, rep);
            }
            Msg::HashMismatch {
                tick,
                expected,
                got,
                diff_mask: mask,
            } => {
                if self.state != PeerState::Synced {
                    return;
                }
                let d = crate::world::part_names_from_mask(mask)
                    .iter()
                    .filter_map(|n| crate::world::PART_NAMES.iter().position(|x| x == n))
                    .collect::<Vec<_>>();
                self.enter_desync("HashMismatch", "host", tick, expected, got, &d, net);
            }
            Msg::TimeCtrl {
                paused,
                speed,
                host_tick,
            } => {
                self.time = TimeState { paused, speed };
                self.host_tick_hint = host_tick;
            }
            Msg::IntentAck {
                client_seq,
                seq,
                commit_tick,
                accepted,
            } => {
                self.acks.push((client_seq, seq, commit_tick, accepted));
            }
            Msg::RejectIntent { client_seq, reason } => {
                self.rejects.push((client_seq, reason));
                self.acks.push((client_seq, 0, 0, false));
            }
            Msg::Bye { .. } => {
                self.state = PeerState::Disconnected;
            }
            _ => {}
        }
    }

    fn on_batch_synced(&mut self, head: BatchHeader, cmds: Vec<Command>, net: &mut Net) {
        if head.seq <= self.drained_seq {
            return; // 重复/陈旧批次（seq 幂等）
        }
        if head.prev_seq + cmds.len() as u64 != head.seq || cmds.is_empty() {
            self.seq_gap_detected += 1;
            self.enter_desync(
                "SeqGap",
                "peer",
                self.world.tick,
                Hash128::default(),
                Hash128::default(),
                &[],
                net,
            );
            return;
        }
        if head.prev_seq == self.drained_seq {
            self.apply_chain(head, cmds, net);
            loop {
                let key = self.drained_seq;
                let Some((h, c)) = self.reorder.remove(&key) else {
                    break;
                };
                if h.prev_seq != key || h.prev_seq + c.len() as u64 != h.seq {
                    self.seq_gap_detected += 1;
                    self.enter_desync(
                        "SeqGap",
                        "peer",
                        self.world.tick,
                        Hash128::default(),
                        Hash128::default(),
                        &[],
                        net,
                    );
                    return;
                }
                self.apply_chain(h, c, net);
                if self.state != PeerState::Synced {
                    return;
                }
            }
            if let Some((h, _)) = self.reorder.get(&self.drained_seq) {
                if h.commit_tick < self.world.tick {
                    self.late_commands += 1;
                    self.enter_desync(
                        "LateCommand",
                        "peer",
                        self.world.tick,
                        Hash128::default(),
                        Hash128::default(),
                        &[],
                        net,
                    );
                }
            }
        } else if head.prev_seq > self.drained_seq {
            self.reorder.insert(head.prev_seq, (head, cmds));
        }
        // head.prev_seq < drained_seq 且 seq > drained_seq：重叠/不一致，忽略。
    }

    fn apply_chain(&mut self, head: BatchHeader, cmds: Vec<Command>, net: &mut Net) {
        if let Some(c) = cmds.first() {
            if c.commit_tick < self.world.tick {
                self.late_commands += 1;
                self.enter_desync(
                    "LateCommand",
                    "peer",
                    self.world.tick,
                    Hash128::default(),
                    Hash128::default(),
                    &[],
                    net,
                );
                return;
            }
        }
        self.drained_seq = head.seq;
        self.push_recent(&cmds);
        self.pending_cmds.extend(cmds);
        self.pending_cmds.sort_by_key(|c| (c.commit_tick, c.seq));
    }

    fn take_cmds_for_tick(&mut self, t: u64) -> (Vec<Command>, bool) {
        let mut cmds = Vec::new();
        let mut rest = Vec::new();
        let mut late = false;
        for c in self.pending_cmds.drain(..) {
            if c.commit_tick < t {
                late = true;
            } else if c.commit_tick == t {
                cmds.push(c);
            } else {
                rest.push(c);
            }
        }
        self.pending_cmds = rest;
        cmds.sort_by_key(|c| c.seq);
        (cmds, late)
    }

    fn hash_and_report(&mut self, net: &mut Net) {
        let t0 = Instant::now();
        let wh = self.world.world_hash();
        let t1 = Instant::now();
        let parts = self.world.parts_hash();
        let t2 = Instant::now();
        self.last_world_hash_us = (t1 - t0).as_secs_f64() * 1e6;
        self.last_parts_hash_us = (t2 - t1).as_secs_f64() * 1e6;
        let tick = self.world.tick;
        self.hash_history.insert(tick, (wh, parts));
        let rep = HashReport {
            epoch: self.epoch,
            tick,
            world_hash: wh,
            parts: Some(parts),
        };
        let payload = wire::encode(self.epoch, &Msg::HashReport(rep.clone()));
        net.send(self.id, 0, Lane::Control, payload, true);
        if let Some(hr) = self.host_reports.get(&tick) {
            let rp = hr.parts.unwrap_or(parts);
            if hr.world_hash != wh || rp != parts {
                let d = diff_parts(&rp, &parts);
                self.enter_desync("HashMismatch", "peer", tick, hr.world_hash, wh, &d, net);
            } else {
                self.last_good_tick = self.last_good_tick.max(tick);
            }
        }
    }

    /// 正常 tick：应用 `commit_tick == now` 的命令 → 步进 → 校验点哈希上报。
    pub fn tick_once(&mut self, net: &mut Net, now: u64) {
        if self.state != PeerState::Synced {
            return;
        }
        debug_assert_eq!(self.world.tick, now, "peer {} tick drift", self.id);
        if self.world.tick != now {
            return;
        }
        let (cmds, late) = self.take_cmds_for_tick(now);
        if late {
            self.late_commands += 1;
            self.enter_desync(
                "LateCommand",
                "peer",
                now,
                Hash128::default(),
                Hash128::default(),
                &[],
                net,
            );
            return;
        }
        if let Some(first) = cmds.first() {
            if first.seq != self.applied_seq + 1 {
                self.seq_gap_detected += 1;
                self.enter_desync(
                    "SeqGap",
                    "peer",
                    now,
                    Hash128::default(),
                    Hash128::default(),
                    &[],
                    net,
                );
                return;
            }
        }
        self.world.step(now, &cmds);
        if let Some(last) = cmds.last() {
            self.applied_seq = last.seq;
        }
        self.push_sync_ring(now + 1, &cmds);
        if self.world.tick % self.hash_every == 0 {
            self.hash_and_report(net);
        }
        if self.state == PeerState::Synced {
            if let Some((h, _)) = self.reorder.get(&self.drained_seq) {
                if h.commit_tick < self.world.tick {
                    self.late_commands += 1;
                    self.enter_desync(
                        "LateCommand",
                        "peer",
                        self.world.tick,
                        Hash128::default(),
                        Hash128::default(),
                        &[],
                        net,
                    );
                }
            }
        }
    }

    /// 快照加载后的追帧：从当前 `world.tick` 步进到 `target`（应用已缓冲的命令）。
    pub fn catch_up_to(&mut self, target: u64, net: &mut Net) {
        let mut guard = 0u32;
        while self.state == PeerState::Synced && self.world.tick < target {
            guard += 1;
            if guard > 1_000_000 {
                break;
            }
            let t = self.world.tick;
            let (cmds, late) = self.take_cmds_for_tick(t);
            if late {
                self.late_commands += 1;
                self.enter_desync(
                    "LateCommand",
                    "peer",
                    t,
                    Hash128::default(),
                    Hash128::default(),
                    &[],
                    net,
                );
                return;
            }
            if let Some(first) = cmds.first() {
                if first.seq != self.applied_seq + 1 {
                    self.seq_gap_detected += 1;
                    self.enter_desync(
                        "SeqGap",
                        "peer",
                        t,
                        Hash128::default(),
                        Hash128::default(),
                        &[],
                        net,
                    );
                    return;
                }
            }
            self.world.step(t, &cmds);
            if let Some(last) = cmds.last() {
                self.applied_seq = last.seq;
            }
            self.push_sync_ring(t + 1, &cmds);
            if self.world.tick % self.hash_every == 0 {
                let t0 = Instant::now();
                let wh = self.world.world_hash();
                let t1 = Instant::now();
                let parts = self.world.parts_hash();
                let t2 = Instant::now();
                self.last_world_hash_us = (t1 - t0).as_secs_f64() * 1e6;
                self.last_parts_hash_us = (t2 - t1).as_secs_f64() * 1e6;
                let tick = self.world.tick;
                self.hash_history.insert(tick, (wh, parts));
                if let Some(hr) = self.host_reports.get(&tick) {
                    let rp = hr.parts.unwrap_or(parts);
                    if hr.world_hash != wh || rp != parts {
                        let d = diff_parts(&rp, &parts);
                        self.enter_desync("HashMismatch", "peer", tick, hr.world_hash, wh, &d, net);
                        return;
                    }
                    self.last_good_tick = self.last_good_tick.max(tick);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn finish_snapshot(
        &mut self,
        transfer_id: u32,
        tick: u64,
        seq: u64,
        started_tick: u64,
        snap: crate::world::Snapshot,
        net: &mut Net,
        now: u64,
    ) {
        self.world = snap.world;
        self.applied_seq = snap.seq;
        self.drained_seq = snap.seq;
        self.pending_cmds.clear();
        self.reorder.clear();
        self.epoch = snap.epoch;
        self.resync_sent = false;
        self.resync_count += 1;
        self.snapshot_transfers_done += 1;
        self.last_good_tick = tick;
        // Ack（I-NET-6：Ack 之后排序者才把本端 HashReport 纳入一致性判定）
        let ack = Msg::Ack {
            transfer_id,
            tick,
            seq,
        };
        net.send(self.id, 0, Lane::Control, wire::encode(self.epoch, &ack), true);
        // 重放缓冲批次：只收当前 epoch；丢弃 commit_tick < snap.tick（已在快照中）；按 seq 连续重放。
        let mut batches = std::mem::take(&mut self.buffer_batches);
        if let Some(s) = &mut self.snapshot {
            batches.extend(std::mem::take(&mut s.buffer));
        }
        self.snapshot = None;
        batches.retain(|(h, _)| h.epoch == self.epoch);
        batches.sort_by_key(|(h, _)| h.seq);
        for (head, cmds) in batches {
            if head.seq <= self.drained_seq {
                continue;
            }
            if head.prev_seq != self.drained_seq {
                continue;
            }
            if head.prev_seq + cmds.len() as u64 != head.seq {
                continue;
            }
            let cmds: Vec<Command> = cmds
                .into_iter()
                .filter(|c| c.commit_tick >= snap.tick)
                .collect();
            self.drained_seq = head.seq;
            self.push_recent(&cmds);
            self.pending_cmds.extend(cmds);
            self.pending_cmds.sort_by_key(|c| (c.commit_tick, c.seq));
        }
        let _ = (started_tick, now);
        self.state = PeerState::Synced;
    }

    /// 粗略常驻内存估算（字节）。
    pub fn mem_estimate(&self) -> usize {
        let mut m = std::mem::size_of::<Peer>();
        m += self.world.cells.capacity();
        m += self.world.units.capacity() * std::mem::size_of::<crate::world::Unit>();
        m += self.pending_cmds.capacity() * std::mem::size_of::<Command>();
        m += self.sync_ring.capacity() * std::mem::size_of::<SyncRingEntry>();
        m += self.recent_commands.capacity() * std::mem::size_of::<Command>();
        m += self.hash_history.len() * (std::mem::size_of::<u64>() + 2 * 16 + 24);
        m += self.host_reports.len() * (std::mem::size_of::<HashReport>() + 48);
        m += self.reorder.len() * 96;
        m += self.wbd_jsons.iter().map(|s| s.len()).sum::<usize>();
        m += self.buffer_batches.len() * 96;
        if let Some(s) = &self.snapshot {
            m += s.chunks.len() * 24 + s.bytes_received as usize;
        }
        m
    }
}
