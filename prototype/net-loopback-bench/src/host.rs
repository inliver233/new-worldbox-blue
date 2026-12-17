//! 排序者/主机（23 §2.2、§7.3 主机侧原型）：收集意图 → 校验/去重/排序 → 赋 `seq` 与
//! `commit_tick = host.tick + D` → 广播 `CommandBatch` → 应用本 tick 批次 → 步进 → 周期 `HashReport`；
//! 处理 `ResyncRequest` / `Hello`（快照 cut-over）、`Ack`、`HashReport` 失步比对。

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::time::Instant;

use crate::net::{Lane, Net};
use crate::wbd::{
    CMD_TAIL_CAP, DesyncEvent, HASH_REPORT_TAIL_CAP, SYNC_RING_CAP, SyncRingEntry, TimeState,
    WbdInput, wbd_to_json,
};
use crate::wire::{
    self, BatchHeader, HashReport, Msg, invalidate_reason, reject,
};
use crate::world::{
    Command, Hash128, IntentEnvelope, Issuer, PartsHash, PlayerOp, World, diff_mask,
    diff_parts, encode_snapshot, hash_bytes,
};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SessionState {
    Synced,
    Cutover,
}

#[derive(Clone, Debug)]
pub struct PeerSession {
    pub peer: u32,
    pub state: SessionState,
    /// 该 peer 的 HashReport 只接受 `tick > resume_tick`（Ack 之后 / 失步后忽略）。
    pub resume_tick: u64,
    pub mismatch_pending: bool,
    pub join_order: u32,
}

pub struct SnapshotTransfer {
    pub transfer_id: u32,
    pub to: u32,
    pub epoch: u64,
    pub tick: u64,
    pub seq: u64,
    pub bytes: Vec<u8>,
    pub hash: Hash128,
    pub chunk_bytes: u32,
    pub chunk_count: u32,
    pub next_chunk: u32,
    pub started_tick: u64,
    pub end_sent_tick: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct SnapshotRecord {
    pub peer: u32,
    pub transfer_id: u32,
    pub reason: &'static str,
    pub tick: u64,
    pub seq: u64,
    pub bytes: u64,
    pub chunks: u32,
    pub started_tick: u64,
    pub end_sent_tick: Option<u64>,
    pub acked_tick: Option<u64>,
    pub ack_latency_ticks: Option<u64>,
}

pub struct Host {
    pub id: u32,
    pub world: World,
    pub epoch: u64,
    /// 已应用的最后一个批次 seq。
    pub applied_seq: u64,
    pub next_seq: u64,
    pub delay: u8,
    pub hash_every: u64,
    pub pending_by_tick: BTreeMap<u64, Vec<Command>>,
    pub intents: Vec<IntentEnvelope>,
    pub dedupe: HashMap<(u32, u64), (u64, u64, bool)>,
    pub hash_history: BTreeMap<u64, (Hash128, PartsHash)>,
    /// 早于主机 hash 计算的客户端 HashReport 暂存（到达顺序不同）。
    pub client_reports: BTreeMap<(u32, u64), HashReport>,
    pub sync_ring: VecDeque<SyncRingEntry>,
    pub recent_commands: VecDeque<Command>,
    pub sessions: BTreeMap<u32, PeerSession>,
    pub snapshots: BTreeMap<u32, SnapshotTransfer>,
    pub snapshot_records: Vec<SnapshotRecord>,
    pub mismatches: Vec<DesyncEvent>,
    pub wbd_jsons: Vec<String>,
    pub command_log: Vec<Command>,
    pub time: TimeState,
    pub next_transfer_id: u32,
    pub reissue_ticks_left: u32,
    pub next_local_seq: u64,
    pub peer_join_counter: u32,
    pub snapshot_chunk_bytes: u32,
    pub snapshot_chunks_per_tick: u32,
    pub snapshot_buffer_max: usize,
    pub stale_intents: u64,
    pub rejects_sent: u64,
    pub intent_acks_sent: u64,
    pub duplicates_seen: u64,
    pub resync_served: u64,
    pub snapshot_bytes_sent: u64,
    pub hash_reports_in: u64,
    pub last_world_hash_us: f64,
    pub last_parts_hash_us: f64,
    pub host_hashes: Vec<(u64, Hash128)>,
}

impl Host {
    pub fn new(
        id: u32,
        world: World,
        delay: u8,
        hash_every: u64,
        snapshot_chunk_bytes: u32,
        snapshot_chunks_per_tick: u32,
        snapshot_buffer_max: usize,
    ) -> Self {
        Host {
            id,
            world,
            epoch: 0,
            applied_seq: 0,
            next_seq: 1,
            delay,
            hash_every: hash_every.max(1),
            pending_by_tick: BTreeMap::new(),
            intents: Vec::new(),
            dedupe: HashMap::new(),
            hash_history: BTreeMap::new(),
            client_reports: BTreeMap::new(),
            sync_ring: VecDeque::with_capacity(SYNC_RING_CAP),
            recent_commands: VecDeque::with_capacity(CMD_TAIL_CAP),
            sessions: BTreeMap::new(),
            snapshots: BTreeMap::new(),
            snapshot_records: Vec::new(),
            mismatches: Vec::new(),
            wbd_jsons: Vec::new(),
            command_log: Vec::new(),
            time: TimeState::default(),
            next_transfer_id: 1,
            reissue_ticks_left: 0,
            next_local_seq: 1,
            peer_join_counter: 1,
            snapshot_chunk_bytes: snapshot_chunk_bytes.max(64),
            snapshot_chunks_per_tick: snapshot_chunks_per_tick.max(1),
            snapshot_buffer_max,
            stale_intents: 0,
            rejects_sent: 0,
            intent_acks_sent: 0,
            duplicates_seen: 0,
            resync_served: 0,
            snapshot_bytes_sent: 0,
            hash_reports_in: 0,
            last_world_hash_us: 0.0,
            last_parts_hash_us: 0.0,
            host_hashes: Vec::new(),
        }
    }

    /// 注册一个对端会话（初始同步端）。`join_order` 决定 `issuer_rank`。
    pub fn add_session(&mut self, peer: u32) {
        let join_order = self.peer_join_counter;
        self.peer_join_counter += 1;
        self.sessions.insert(
            peer,
            PeerSession {
                peer,
                state: SessionState::Synced,
                resume_tick: 0,
                mismatch_pending: false,
                join_order,
            },
        );
    }

    pub fn drop_peer(&mut self, peer: u32) {
        self.sessions.remove(&peer);
        self.snapshots.remove(&peer);
        self.client_reports.retain(|(p, _), _| *p != peer);
    }

    pub fn submit_local(&mut self, op: PlayerOp) -> u64 {
        let cs = self.next_local_seq;
        self.next_local_seq += 1;
        self.intents.push(IntentEnvelope {
            client: 0,
            client_seq: cs,
            sent_tick: self.world.tick,
            epoch: self.epoch,
            op,
        });
        cs
    }

    pub fn broadcast_time(&mut self, net: &mut Net) {
        let m = Msg::TimeCtrl {
            paused: self.time.paused,
            speed: self.time.speed,
            host_tick: self.world.tick,
        };
        let payload = wire::encode(self.epoch, &m);
        let peers: Vec<u32> = self.sessions.keys().copied().collect();
        for p in peers {
            net.send(0, p, Lane::Control, payload.clone(), true);
        }
    }

    fn send_reject(&mut self, net: &mut Net, client: u32, client_seq: u64, reason: u16) {
        self.rejects_sent += 1;
        if client != 0 {
            let m = Msg::RejectIntent { client_seq, reason };
            net.send(0, client, Lane::Control, wire::encode(self.epoch, &m), true);
        }
    }

    fn push_ring(&mut self, tick: u64, cmds: &[Command]) {
        let seqs: Vec<u64> = cmds.iter().map(|c| c.seq).collect();
        if self.sync_ring.len() >= SYNC_RING_CAP {
            self.sync_ring.pop_front();
        }
        self.sync_ring.push_back(SyncRingEntry::new(tick, seqs));
    }

    fn push_recent(&mut self, cmds: &[Command]) {
        for c in cmds {
            if self.recent_commands.len() >= CMD_TAIL_CAP {
                self.recent_commands.pop_front();
            }
            self.recent_commands.push_back(c.clone());
        }
    }

    fn broadcast_batch(&mut self, net: &mut Net, ct: u64, cmds: &[Command]) {
        if cmds.is_empty() {
            return;
        }
        let head = BatchHeader {
            world_id: self.world.world_id,
            epoch: self.epoch,
            seq: cmds.last().unwrap().seq,
            prev_seq: cmds.first().unwrap().seq - 1,
            commit_tick: ct,
        };
        let payload = wire::encode(
            self.epoch,
            &Msg::CommandBatch {
                head,
                cmds: cmds.to_vec(),
            },
        );
        let peers: Vec<u32> = self.sessions.keys().copied().collect();
        for p in peers {
            net.send(0, p, Lane::Control, payload.clone(), true);
        }
    }

    fn reissue_pending(&mut self, net: &mut Net) {
        let buckets: Vec<(u64, Vec<Command>)> = self
            .pending_by_tick
            .iter()
            .map(|(ct, c)| (*ct, c.clone()))
            .collect();
        for (ct, cmds) in buckets {
            self.broadcast_batch(net, ct, &cmds);
        }
    }

    fn process_intents(&mut self, net: &mut Net, now: u64) {
        let intents = std::mem::take(&mut self.intents);
        // (commit_tick, issuer_rank, client_seq, kind_tag, issuer, client, env)
        let mut accepted: Vec<(u64, u8, u64, u16, Issuer, u32, IntentEnvelope)> = Vec::new();
        let mut seen_this_tick: Vec<(u32, u64)> = Vec::new();
        let mut reacks: Vec<(u32, u64)> = Vec::new();
        for env in intents {
            if env.epoch != self.epoch {
                self.stale_intents += 1;
                self.send_reject(net, env.client, env.client_seq, reject::STALE_EPOCH);
                continue;
            }
            if env.client != 0 && !self.sessions.contains_key(&env.client) {
                self.send_reject(net, env.client, env.client_seq, reject::UNKNOWN_PEER);
                continue;
            }
            if let Some(&(seq, ct, ok)) = self.dedupe.get(&(env.client, env.client_seq)) {
                self.duplicates_seen += 1;
                if env.client != 0 {
                    let m = Msg::IntentAck {
                        client_seq: env.client_seq,
                        seq,
                        commit_tick: ct,
                        accepted: ok,
                    };
                    net.send(0, env.client, Lane::Control, wire::encode(self.epoch, &m), true);
                    self.intent_acks_sent += 1;
                }
                continue;
            }
            if seen_this_tick.contains(&(env.client, env.client_seq)) {
                // 同一 tick 内重复（同一批到达）：幂等丢弃，待 seq 分配后补发 IntentAck
                self.duplicates_seen += 1;
                if env.client != 0 {
                    reacks.push((env.client, env.client_seq));
                }
                continue;
            }
            seen_this_tick.push((env.client, env.client_seq));
            match &env.op {
                PlayerOp::SetPaused(p) => {
                    if env.client != 0 {
                        self.send_reject(net, env.client, env.client_seq, reject::NOT_SEQUENCER);
                        continue;
                    }
                    self.time.paused = *p;
                    self.broadcast_time(net);
                    self.dedupe.insert((env.client, env.client_seq), (0, 0, true));
                    continue;
                }
                PlayerOp::SetSpeed(s) => {
                    if env.client != 0 {
                        self.send_reject(net, env.client, env.client_seq, reject::NOT_SEQUENCER);
                        continue;
                    }
                    self.time.speed = (*s).clamp(1, 100);
                    self.broadcast_time(net);
                    self.dedupe.insert((env.client, env.client_seq), (0, 0, true));
                    continue;
                }
                PlayerOp::Ping { .. } => {
                    self.dedupe.insert((env.client, env.client_seq), (0, 0, true));
                    if env.client != 0 {
                        let m = Msg::IntentAck {
                            client_seq: env.client_seq,
                            seq: 0,
                            commit_tick: 0,
                            accepted: true,
                        };
                        net.send(0, env.client, Lane::Control, wire::encode(self.epoch, &m), true);
                        self.intent_acks_sent += 1;
                    }
                    continue;
                }
                _ => {}
            }
            let issuer = if env.client == 0 {
                Issuer::Host
            } else {
                Issuer::Player(env.client)
            };
            let commit_tick = now + self.delay as u64;
            let rank = issuer.rank();
            let kt = env.op.tag();
            let cs = env.client_seq;
            let client = env.client;
            accepted.push((commit_tick, rank, cs, kt, issuer, client, env));
        }
        accepted.sort_by_key(|x| (x.0, x.1, x.2, x.3));
        let mut i = 0;
        while i < accepted.len() {
            let ct = accepted[i].0;
            let mut cmds: Vec<Command> = Vec::new();
            let mut acks: Vec<(u32, u64, u64)> = Vec::new();
            while i < accepted.len() && accepted[i].0 == ct {
                let seq = self.next_seq;
                self.next_seq += 1;
                let (_, _, cseq, _, issuer, client, ref env) = accepted[i];
                if let Some(kind) = env.op.to_kind() {
                    cmds.push(Command {
                        seq,
                        commit_tick: ct,
                        issuer,
                        client_seq: cseq,
                        kind,
                    });
                    self.dedupe.insert((client, cseq), (seq, ct, true));
                    if client != 0 {
                        acks.push((client, cseq, seq));
                    }
                }
                i += 1;
            }
            if !cmds.is_empty() {
                self.broadcast_batch(net, ct, &cmds);
                self.pending_by_tick.entry(ct).or_default().extend(cmds);
                for (client, cseq, seq) in acks {
                    let m = Msg::IntentAck {
                        client_seq: cseq,
                        seq,
                        commit_tick: ct,
                        accepted: true,
                    };
                    net.send(0, client, Lane::Control, wire::encode(self.epoch, &m), true);
                    self.intent_acks_sent += 1;
                }
            }
        }
        for (client, cseq) in reacks {
            if let Some(&(seq, ct, ok)) = self.dedupe.get(&(client, cseq)) {
                let m = Msg::IntentAck {
                    client_seq: cseq,
                    seq,
                    commit_tick: ct,
                    accepted: ok,
                };
                net.send(0, client, Lane::Control, wire::encode(self.epoch, &m), true);
                self.intent_acks_sent += 1;
            }
        }
    }

    fn send_snapshot_chunks(&mut self, net: &mut Net, now: u64) {
        let keys: Vec<u32> = self.snapshots.keys().copied().collect();
        let mut done: Vec<u32> = Vec::new();
        for peer in keys {
            let (transfer_id, epoch, chunk_count, chunk_bytes, mut nc, end_sent, total) = {
                let t = &self.snapshots[&peer];
                (
                    t.transfer_id,
                    t.epoch,
                    t.chunk_count,
                    t.chunk_bytes,
                    t.next_chunk,
                    t.end_sent_tick.is_some(),
                    t.bytes.len(),
                )
            };
            let mut sent = 0u32;
            while nc < chunk_count && sent < self.snapshot_chunks_per_tick {
                let start = nc as usize * chunk_bytes as usize;
                let end = (start + chunk_bytes as usize).min(total);
                let data = self.snapshots[&peer].bytes[start..end].to_vec();
                let m = Msg::SnapshotChunk {
                    transfer_id,
                    index: nc,
                    data,
                };
                net.send(0, peer, Lane::Snapshot, wire::encode(epoch, &m), true);
                nc += 1;
                sent += 1;
            }
            self.snapshots.get_mut(&peer).unwrap().next_chunk = nc;
            if nc >= chunk_count && !end_sent {
                let hash = self.snapshots[&peer].hash;
                let m = Msg::SnapshotEnd { transfer_id, hash };
                net.send(0, peer, Lane::Control, wire::encode(epoch, &m), true);
                if let Some(t) = self.snapshots.get_mut(&peer) {
                    t.end_sent_tick = Some(now);
                }
                if let Some(r) = self
                    .snapshot_records
                    .iter_mut()
                    .rev()
                    .find(|r| r.peer == peer && r.transfer_id == transfer_id)
                {
                    r.end_sent_tick = Some(now);
                }
                done.push(peer);
            }
        }
        for p in done {
            self.snapshots.remove(&p);
        }
    }

    pub fn tick(&mut self, net: &mut Net, now: u64) {
        debug_assert_eq!(self.world.tick, now, "host tick drift");
        if self.reissue_ticks_left > 0 {
            self.reissue_pending(net);
            self.reissue_ticks_left -= 1;
        }
        self.process_intents(net, now);
        let cmds = self.pending_by_tick.remove(&now).unwrap_or_default();
        if let Some(first) = cmds.first() {
            debug_assert_eq!(first.seq, self.applied_seq + 1, "host seq continuity");
        }
        self.world.step(now, &cmds);
        if let Some(last) = cmds.last() {
            self.applied_seq = last.seq;
        }
        if !cmds.is_empty() {
            self.command_log.extend(cmds.iter().cloned());
            self.push_recent(&cmds);
        }
        self.push_ring(now + 1, &cmds);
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
            self.host_hashes.push((tick, wh));
            // 处理早到/迟到窗口内的客户端报告（I-NET-6：Cutover 中忽略）
            let due: Vec<(u32, HashReport)> = self
                .client_reports
                .range((0u32, tick)..=(u32::MAX, tick))
                .map(|((p, _), r)| (*p, r.clone()))
                .collect();
            for (p, r) in due {
                self.compare_report(p, &r, net);
            }
            self.client_reports.retain(|(_, t), _| *t + 2 >= tick);
            let rep = HashReport {
                epoch: self.epoch,
                tick,
                world_hash: wh,
                parts: Some(parts),
            };
            let payload = wire::encode(self.epoch, &Msg::HashReport(rep));
            let peers: Vec<u32> = self.sessions.keys().copied().collect();
            for p in peers {
                net.send(0, p, Lane::Control, payload.clone(), true);
            }
        }
        self.send_snapshot_chunks(net, now);
    }

    fn compare_report(&mut self, from: u32, rep: &HashReport, net: &mut Net) {
        let Some(sess) = self.sessions.get(&from) else {
            return;
        };
        if sess.state != SessionState::Synced || sess.mismatch_pending {
            return;
        }
        if rep.epoch != self.epoch || rep.tick <= sess.resume_tick {
            return;
        }
        let Some((wh, parts)) = self.hash_history.get(&rep.tick).copied() else {
            self.client_reports.insert((from, rep.tick), rep.clone());
            return;
        };
        let rp = rep.parts.unwrap_or(parts);
        if rep.world_hash != wh || rp != parts {
            let d = diff_parts(&parts, &rp);
            let mask = diff_mask(&parts, &rp);
            self.mismatches.push(DesyncEvent {
                tick: rep.tick,
                peer: from,
                detected_by: "host",
                reason: "HashMismatch",
                expected: wh,
                got: rep.world_hash,
                diff_parts: d.clone(),
                diff_mask: mask,
            });
            let json = self.build_wbd(rep.tick, from, "host", "HashMismatch", wh, rep.world_hash, &d);
            self.wbd_jsons.push(json);
            if let Some(s) = self.sessions.get_mut(&from) {
                s.mismatch_pending = true;
            }
            let m = Msg::HashMismatch {
                tick: rep.tick,
                expected: wh,
                got: rep.world_hash,
                diff_mask: mask,
            };
            net.send(0, from, Lane::Control, wire::encode(self.epoch, &m), true);
        }
    }

    fn build_wbd(
        &self,
        tick: u64,
        peer: u32,
        detected_by: &'static str,
        reason: &'static str,
        expected: Hash128,
        got: Hash128,
        diff: &[usize],
    ) -> String {
        let tail: Vec<Command> = self
            .command_log
            .iter()
            .rev()
            .take(CMD_TAIL_CAP)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let reports: Vec<(u64, Hash128)> = self
            .host_hashes
            .iter()
            .rev()
            .take(HASH_REPORT_TAIL_CAP)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let input = WbdInput {
            world_id: self.world.world_id,
            seed: self.world.seed,
            tick,
            peer,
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

    /// 开始一次 cut-over：`epoch += 1` → （可选 Welcome）→ 广播 `Invalidate` → `SnapshotBegin`；
    /// 之后每 tick 发 ≤ `snapshot_chunks_per_tick` 块，末块后发 `SnapshotEnd`。
    pub fn begin_cutover(&mut self, peer: u32, reason: u8, net: &mut Net, now: u64, welcome: bool) {
        self.epoch += 1;
        let new_epoch = self.epoch;
        let from_tick = self.world.tick;
        self.reissue_ticks_left = 3;
        if welcome {
            let m = Msg::Welcome {
                peer,
                epoch: new_epoch,
                tick: from_tick,
                delay: self.delay,
                hash_every: self.hash_every as u16,
                world_hash: self.world.world_hash(),
            };
            net.send(0, peer, Lane::Control, wire::encode(new_epoch, &m), true);
        }
        let inv = Msg::Invalidate {
            new_epoch,
            reason,
            from_tick,
        };
        let inv_payload = wire::encode(new_epoch, &inv);
        let peers: Vec<u32> = self.sessions.keys().copied().collect();
        for p in peers {
            net.send(0, p, Lane::Control, inv_payload.clone(), true);
        }
        let bytes = encode_snapshot(new_epoch, self.applied_seq, &self.world);
        let hash = hash_bytes(b"WBSVsum", &bytes);
        let chunk_bytes = self.snapshot_chunk_bytes.max(64);
        let total = bytes.len() as u64;
        let chunk_count = ((total + chunk_bytes as u64 - 1) / chunk_bytes as u64) as u32;
        let tid = self.next_transfer_id;
        self.next_transfer_id += 1;
        let begin = Msg::SnapshotBegin {
            transfer_id: tid,
            tick: from_tick,
            seq: self.applied_seq,
            total_bytes: total,
            hash,
            chunk_count,
            chunk_bytes,
        };
        net.send(0, peer, Lane::Control, wire::encode(new_epoch, &begin), true);
        self.snapshot_bytes_sent += total;
        self.snapshots.insert(
            peer,
            SnapshotTransfer {
                transfer_id: tid,
                to: peer,
                epoch: new_epoch,
                tick: from_tick,
                seq: self.applied_seq,
                bytes,
                hash,
                chunk_bytes,
                chunk_count,
                next_chunk: 0,
                started_tick: now,
                end_sent_tick: None,
            },
        );
        self.snapshot_records.push(SnapshotRecord {
            peer,
            transfer_id: tid,
            reason: invalidate_reason::name(reason),
            tick: from_tick,
            seq: self.applied_seq,
            bytes: total,
            chunks: chunk_count,
            started_tick: now,
            end_sent_tick: None,
            acked_tick: None,
            ack_latency_ticks: None,
        });
        if let Some(s) = self.sessions.get_mut(&peer) {
            s.state = SessionState::Cutover;
            s.mismatch_pending = false;
            s.resume_tick = from_tick;
        }
        self.client_reports.retain(|(p, _), _| *p != peer);
        self.resync_served += 1;
    }

    pub fn on_msg(&mut self, from: u32, frame_epoch: u64, msg: Msg, net: &mut Net, now: u64) {
        let _ = frame_epoch;
        match msg {
            Msg::Intent(env) => {
                self.intents.push(env);
            }
            Msg::HashReport(rep) => {
                self.hash_reports_in += 1;
                self.compare_report(from, &rep, net);
            }
            Msg::ResyncRequest { .. } => {
                if self.sessions.contains_key(&from) {
                    self.begin_cutover(from, invalidate_reason::RESYNC, net, now, false);
                }
            }
            Msg::Ack {
                transfer_id,
                tick,
                seq: _,
            } => {
                let mut found = false;
                for r in self.snapshot_records.iter_mut().rev() {
                    if r.peer == from && r.transfer_id == transfer_id {
                        if r.acked_tick.is_none() {
                            r.acked_tick = Some(now);
                            r.ack_latency_ticks = Some(now.saturating_sub(r.started_tick));
                        }
                        found = true;
                        break;
                    }
                }
                if self
                    .snapshots
                    .get(&from)
                    .map_or(false, |t| t.transfer_id == transfer_id)
                {
                    self.snapshots.remove(&from);
                    found = true;
                }
                if found {
                    if let Some(s) = self.sessions.get_mut(&from) {
                        s.state = SessionState::Synced;
                        s.resume_tick = tick;
                        s.mismatch_pending = false;
                    }
                }
            }
            Msg::Hello {
                peer: _,
                proto: _,
                content_hash: _,
                rule_hash: _,
                last_tick: _,
            } => {
                if !self.sessions.contains_key(&from) {
                    let join_order = self.peer_join_counter;
                    self.peer_join_counter += 1;
                    self.sessions.insert(
                        from,
                        PeerSession {
                            peer: from,
                            state: SessionState::Cutover,
                            resume_tick: self.world.tick,
                            mismatch_pending: false,
                            join_order,
                        },
                    );
                }
                self.begin_cutover(from, invalidate_reason::RECONNECT, net, now, true);
            }
            Msg::Bye { .. } => {
                self.sessions.remove(&from);
                self.snapshots.remove(&from);
            }
            _ => {}
        }
    }

    /// 粗略常驻内存估算（字节）。
    pub fn mem_estimate(&self) -> usize {
        let mut m = std::mem::size_of::<Host>();
        m += self.world.cells.capacity();
        m += self.world.units.capacity() * std::mem::size_of::<crate::world::Unit>();
        m += self.pending_by_tick.values().map(|v| v.capacity() * std::mem::size_of::<Command>() + 48).sum::<usize>();
        m += self.command_log.capacity() * std::mem::size_of::<Command>();
        m += self.sync_ring.capacity() * std::mem::size_of::<SyncRingEntry>();
        m += self.recent_commands.capacity() * std::mem::size_of::<Command>();
        m += self.hash_history.len() * (8 + 2 * 16 + 24);
        m += self.dedupe.len() * 48;
        m += self.snapshots.values().map(|s| s.bytes.len() + 128).sum::<usize>();
        m += self.wbd_jsons.iter().map(|s| s.len()).sum::<usize>();
        m
    }
}
