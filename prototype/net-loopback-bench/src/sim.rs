//! 确定性离散事件驱动：脚本化意图、篡改/断线/重连/中途加入注入、时间控制（暂停/加速）、
//! 指纹与运行报告。

use std::collections::BTreeMap;

use crate::host::Host;
use crate::net::{LinkConfig, Net};
use crate::peer::{Peer, PeerState};
use crate::wbd::{DesyncEvent, TimeState};
use crate::wire::{self, Msg, WBN_VER};
use crate::world::{
    Command, Hash128, Hasher128, N_CELLS, PlayerOp, World, diff_parts, encode_snapshot, hash_bytes,
};

#[derive(Clone, Debug)]
pub struct SimConfig {
    pub seed: u64,
    pub peers: u32,
    /// D：`commit_tick = host.tick + D`（23 §7.4 默认 2）。
    pub delay: u8,
    /// H：每 H tick 一次 HashReport（23 §2.3 默认 50）。
    pub hash_every: u64,
    pub latency: u32,
    pub jitter: u32,
    pub loss_ppm: u32,
    pub retransmit_ticks: u64,
    pub snapshot_chunk_bytes: u32,
    pub snapshot_chunks_per_tick: u32,
    pub snapshot_buffer_max: usize,
    pub reliable_transport: bool,
}

impl Default for SimConfig {
    fn default() -> Self {
        SimConfig {
            seed: 3271,
            peers: 4,
            delay: 2,
            hash_every: 50,
            latency: 0,
            jitter: 0,
            loss_ppm: 0,
            retransmit_ticks: 6,
            snapshot_chunk_bytes: 512,
            snapshot_chunks_per_tick: 2,
            snapshot_buffer_max: 50_000,
            reliable_transport: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ScriptEvent {
    pub tick: u64,
    pub peer: u32,
    pub op: PlayerOp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TamperKind {
    Cell(usize),
    UnitEnergy(usize),
    UnitPos(usize),
}

#[derive(Clone, Copy, Debug)]
pub enum Injection {
    Tamper(u32, TamperKind),
    Disconnect(u32),
    Reconnect(u32),
    Join(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeAction {
    Pause(bool),
    Speed(u8),
}

/// 确定性脚本：每 `every` tick 每个客户端发一条意图（SetCell/Spawn/Nudge 轮换），房主每 100 tick 刷一个单位。
pub fn standard_script(peers: u32, ticks: u64, every: u64) -> Vec<ScriptEvent> {
    let mut v = Vec::new();
    let every = every.max(1);
    for t in (50..ticks).step_by(100) {
        v.push(ScriptEvent {
            tick: t,
            peer: 0,
            op: PlayerOp::Spawn {
                x: ((t * 3) % 32) as u16,
                y: ((t / 4) % 32) as u16,
                pop: 20,
                energy: 300,
            },
        });
    }
    for p in 1..peers {
        let start = 10 + (p as u64) * 3;
        let mut k = 0u64;
        let mut t = start;
        while t < ticks {
            let op = match k % 3 {
                0 => PlayerOp::SetCell {
                    x: ((t * 7 + p as u64) % 32) as u16,
                    y: ((t / 5 + p as u64) % 32) as u16,
                    value: 4,
                },
                1 => PlayerOp::Spawn {
                    x: ((t * 3) % 32) as u16,
                    y: ((t * 11) % 32) as u16,
                    pop: 10 + p,
                    energy: 200,
                },
                _ => PlayerOp::Nudge {
                    unit: 1 + ((t + p as u64) % 64) as u32,
                    dx: 1,
                    dy: -1,
                },
            };
            v.push(ScriptEvent {
                tick: t,
                peer: p,
                op,
            });
            k += 1;
            t += every;
        }
    }
    v.sort_by_key(|e| (e.tick, e.peer));
    v
}

#[derive(Clone, Debug, Default)]
pub struct SimReport {
    pub ticks: u64,
    pub frames: u64,
    pub paused_frames: u64,
    pub peers: u32,
    pub synced_peers: usize,
    pub final_host_hash: Hash128,
    pub final_host_tick: u64,
    pub final_peer_hashes: Vec<(u32, Hash128, u64, PeerState)>,
    pub all_equal: bool,
    pub fingerprint: Hash128,
    pub commands: u64,
    pub host_epoch: u64,
    pub host_mismatches: usize,
    pub peer_mismatches: usize,
    pub resyncs_served: u64,
    pub snapshot_transfers: usize,
    pub snapshot_bytes_total: u64,
    pub snapshot_chunks: u32,
    pub snapshot_ack_latency_ticks: Option<u64>,
    pub stale_dropped: u64,
    pub stale_intents: u64,
    pub seq_gaps: u64,
    pub late_commands: u64,
    pub rejects: usize,
    pub duplicates_seen: u64,
    pub host_rejects_sent: u64,
    pub intent_acks: u64,
    pub hash_reports_in: u64,
    pub wire_errors: u64,
    pub frames_sent: u64,
    pub bytes_sent: u64,
    pub data_frames_sent: u64,
    pub data_bytes_sent: u64,
    pub ack_frames_sent: u64,
    pub snapshot_frames_sent: u64,
    pub snapshot_bytes_sent: u64,
    pub frames_dropped: u64,
    pub bytes_dropped: u64,
    pub retransmits: u64,
    pub duplicate_drops: u64,
    pub avg_frames_per_tick: f64,
    pub avg_bytes_per_tick: f64,
    pub avg_data_frames_per_tick: f64,
    pub avg_data_bytes_per_tick: f64,
    pub max_frames_per_tick: u64,
    pub max_bytes_per_tick: u64,
    pub host_mem: usize,
    pub peer_mem_max: usize,
    pub peer_mem_avg: usize,
    pub host_hash_us_last: f64,
    pub host_parts_us_last: f64,
}

pub struct Sim {
    pub cfg: SimConfig,
    pub now: u64,
    pub host: Host,
    pub peers: BTreeMap<u32, Peer>,
    pub net: Net,
    pub script: Vec<ScriptEvent>,
    pub script_cursor: usize,
    pub fingerprint: Hasher128,
    pub track_fingerprint: bool,
    pub tick_log: Vec<(u64, Hash128, Hash128)>,
    pub events: Vec<(u64, String)>,
    pub frames: u64,
    pub ticks_run: u64,
    pub paused_frames: u64,
    pub wire_errors: u64,
    pub next_peer_id: u32,
    injections: BTreeMap<u64, Vec<Injection>>,
}

impl Sim {
    pub fn new(cfg: SimConfig) -> Self {
        let world0 = World::new(cfg.seed);
        let host = Host::new(
            0,
            world0,
            cfg.delay,
            cfg.hash_every,
            cfg.snapshot_chunk_bytes,
            cfg.snapshot_chunks_per_tick,
            cfg.snapshot_buffer_max,
        );
        let mut peers = BTreeMap::new();
        for id in 1..cfg.peers {
            peers.insert(id, Peer::new(id, cfg.seed, cfg.delay, cfg.hash_every));
        }
        let mut net = Net::new(
            cfg.seed ^ 0x4e45_5457_4f52_4b31,
            LinkConfig {
                latency: cfg.latency,
                jitter: cfg.jitter,
                loss_ppm: cfg.loss_ppm,
            },
            cfg.retransmit_ticks,
        );
        net.reliable_transport = cfg.reliable_transport;
        let mut sim = Sim {
            cfg: cfg.clone(),
            now: 0,
            host,
            peers,
            net,
            script: Vec::new(),
            script_cursor: 0,
            fingerprint: Hasher128::new(b"NETLOOPFP"),
            track_fingerprint: false,
            tick_log: Vec::new(),
            events: Vec::new(),
            frames: 0,
            ticks_run: 0,
            paused_frames: 0,
            wire_errors: 0,
            next_peer_id: cfg.peers,
            injections: BTreeMap::new(),
        };
        for id in 1..cfg.peers {
            sim.host.add_session(id);
        }
        sim
    }

    pub fn set_script(&mut self, script: Vec<ScriptEvent>) {
        self.script = script;
        self.script.sort_by_key(|e| (e.tick, e.peer));
        self.script_cursor = 0;
    }

    pub fn set_log_deliveries(&mut self, on: bool) {
        self.net.log_deliveries = on;
    }

    pub fn enable_fingerprint(&mut self) {
        self.track_fingerprint = true;
    }

    pub fn schedule(&mut self, tick: u64, inj: Injection) {
        self.injections.entry(tick).or_default().push(inj);
    }

    pub fn host_set_paused(&mut self, paused: bool) {
        self.host.time.paused = paused;
        self.host.broadcast_time(&mut self.net);
    }

    pub fn host_set_speed(&mut self, speed: u8) {
        self.host.time.speed = speed.clamp(1, 100);
        self.host.broadcast_time(&mut self.net);
    }

    fn apply_injections(&mut self, now: u64) {
        let Some(list) = self.injections.remove(&now) else {
            return;
        };
        for inj in list {
            match inj {
                Injection::Tamper(peer, kind) => {
                    if let Some(p) = self.peers.get_mut(&peer) {
                        match kind {
                            TamperKind::Cell(i) => {
                                // 取从 i 起第一个非食物格（0/3/4）改为原型哨兵值 5：不改变单位行为，
                                // 使 PartsHash 差异只落在 terrain 栏（真实失步可能多栏同时不同）。
                                let mut idx = i % N_CELLS;
                                for k in 0..N_CELLS {
                                    let j = (i + k) % N_CELLS;
                                    let v = p.world.cells[j];
                                    if v == 0 || v == 3 || v == 4 {
                                        idx = j;
                                        break;
                                    }
                                }
                                p.world.cells[idx] = 5;
                            }
                            TamperKind::UnitEnergy(i) => {
                                if !p.world.units.is_empty() {
                                    let idx = i % p.world.units.len();
                                    p.world.units[idx].energy =
                                        p.world.units[idx].energy.wrapping_add(37);
                                }
                            }
                            TamperKind::UnitPos(i) => {
                                if !p.world.units.is_empty() {
                                    let idx = i % p.world.units.len();
                                    p.world.units[idx].x =
                                        (p.world.units[idx].x + 1) % 32;
                                }
                            }
                        }
                        self.events.push((now, format!("tamper peer {} {:?}", peer, kind)));
                    }
                }
                Injection::Disconnect(peer) => self.disconnect_peer(peer),
                Injection::Reconnect(peer) => self.reconnect_peer(peer),
                Injection::Join(peer) => self.join_peer(peer),
            }
        }
    }

    pub fn disconnect_peer(&mut self, peer: u32) {
        self.net.set_peer_online(peer, false);
        self.host.drop_peer(peer);
        if let Some(p) = self.peers.get_mut(&peer) {
            p.state = PeerState::Disconnected;
        }
        self.events.push((self.now, format!("peer {} disconnected", peer)));
    }

    pub fn reconnect_peer(&mut self, peer: u32) {
        self.net.set_peer_online(peer, true);
        if let Some(p) = self.peers.get_mut(&peer) {
            p.reset_for_connect();
            p.send_hello(&mut self.net);
        }
        self.events
            .push((self.now, format!("peer {} reconnecting (Hello)", peer)));
    }

    pub fn join_peer(&mut self, peer: u32) {
        let mut p = Peer::new(peer, self.cfg.seed, self.cfg.delay, self.cfg.hash_every);
        p.reset_for_connect();
        p.send_hello(&mut self.net);
        self.peers.insert(peer, p);
        if peer >= self.next_peer_id {
            self.next_peer_id = peer + 1;
        }
        self.events
            .push((self.now, format!("peer {} joining (Hello)", peer)));
    }

    fn fire_script(&mut self, now: u64) {
        while self.script_cursor < self.script.len() && self.script[self.script_cursor].tick <= now
        {
            let ev = self.script[self.script_cursor].clone();
            self.script_cursor += 1;
            if ev.tick < now {
                continue;
            }
            if ev.peer == 0 {
                self.host.submit_local(ev.op);
            } else if let Some(p) = self.peers.get_mut(&ev.peer) {
                if p.state == PeerState::Synced {
                    p.send_intent(&mut self.net, ev.op);
                }
            }
        }
    }

    fn deliver(&mut self, now: u64) {
        let mut guard = 0;
        loop {
            guard += 1;
            if guard > 10_000 {
                break;
            }
            let msgs = self.net.deliver_due(now);
            if msgs.is_empty() {
                break;
            }
            for (from, to, payload) in msgs {
                match wire::decode(&payload) {
                    Ok((fe, msg)) => {
                        if to == 0 {
                            self.host.on_msg(from, fe, msg, &mut self.net, now);
                        } else if let Some(p) = self.peers.get_mut(&to) {
                            p.on_msg(from, fe, msg, &mut self.net, now);
                        }
                    }
                    Err(_) => {
                        self.wire_errors += 1;
                    }
                }
            }
        }
    }

    fn record_tick(&mut self, now: u64) {
        if !self.track_fingerprint {
            return;
        }
        let hh = self.host.world.world_hash();
        let mut ph = Hasher128::new(b"peers");
        for (id, p) in &self.peers {
            let h = p.world.world_hash();
            ph.write_u32(*id);
            ph.write(&h.0);
            ph.write_u8(p.state as u8);
        }
        let ph = ph.finish();
        let mut f = Hasher128::new(b"tick");
        f.write_u64(now);
        f.write(&hh.0);
        f.write(&ph.0);
        f.write_u64(self.net.stats.frames_sent);
        f.write_u64(self.net.stats.bytes_sent);
        f.write_u64(self.net.stats.retransmits);
        let ft = f.finish();
        self.fingerprint.write(&ft.0);
        if (now + 1) % self.cfg.hash_every == 0 {
            self.tick_log.push((now + 1, hh, ph));
        }
    }

    pub fn step_tick(&mut self) {
        let now = self.now;
        self.net.begin_tick(now);
        self.apply_injections(now);
        self.fire_script(now);
        self.deliver(now);
        let target = self.host.world.tick;
        let ids: Vec<u32> = self.peers.keys().copied().collect();
        for id in &ids {
            let need = matches!(self.peers.get(id), Some(p) if p.state == PeerState::Synced && p.world.tick < target);
            if need {
                let net = &mut self.net;
                if let Some(p) = self.peers.get_mut(id) {
                    p.catch_up_to(target, net);
                }
            }
        }
        self.host.tick(&mut self.net, now);
        for id in &ids {
            let net = &mut self.net;
            if let Some(p) = self.peers.get_mut(id) {
                if p.state == PeerState::Synced && p.world.tick == now {
                    p.tick_once(net, now);
                }
            }
        }
        self.net.poll_reliability(now);
        self.deliver(now);
        self.record_tick(now);
        self.now += 1;
        self.ticks_run += 1;
    }

    pub fn run(&mut self, ticks: u64) {
        self.run_frames(ticks, &[]);
    }

    pub fn run_until(&mut self, target_tick: u64) {
        while self.now < target_tick {
            self.step_tick();
        }
    }

    /// 帧驱动：每帧按 host 的 `TimeState` 推进 `speed` 个 tick（`paused` 时 0 个）；
    /// `schedule` 为 `(frame, TimeAction)`，用于时间控制不变性测试。
    pub fn run_frames(&mut self, frames: u64, schedule: &[(u64, TimeAction)]) {
        for f in 0..frames {
            for (ff, act) in schedule {
                if *ff == f {
                    match act {
                        TimeAction::Pause(p) => self.host_set_paused(*p),
                        TimeAction::Speed(s) => self.host_set_speed(*s),
                    }
                }
            }
            if self.host.time.paused {
                self.paused_frames += 1;
                self.frames += 1;
                continue;
            }
            let n = self.host.time.speed.max(1) as u64;
            for _ in 0..n {
                self.step_tick();
            }
            self.frames += 1;
        }
    }

    pub fn synced_peers(&self) -> Vec<u32> {
        self.peers
            .iter()
            .filter(|(_, p)| p.state == PeerState::Synced)
            .map(|(id, _)| *id)
            .collect()
    }

    /// 所有 Synced 端与 host 的世界哈希、tick 是否一致。
    pub fn all_synced_equal(&self) -> bool {
        let hh = self.host.world.world_hash();
        let ht = self.host.world.tick;
        self.peers
            .values()
            .filter(|p| p.state == PeerState::Synced)
            .all(|p| p.world.world_hash() == hh && p.world.tick == ht)
    }

    pub fn all_mismatches(&self) -> Vec<DesyncEvent> {
        let mut v = self.host.mismatches.clone();
        for p in self.peers.values() {
            v.extend(p.mismatches.iter().cloned());
        }
        v
    }

    pub fn all_wbd_jsons(&self) -> Vec<String> {
        let mut v = self.host.wbd_jsons.clone();
        for p in self.peers.values() {
            v.extend(p.wbd_jsons.iter().cloned());
        }
        v
    }

    pub fn report(&self) -> SimReport {
        let s = &self.net.stats;
        let ticks = s.ticks_observed.max(1) as f64;
        let mut r = SimReport {
            ticks: self.ticks_run,
            frames: self.frames,
            paused_frames: self.paused_frames,
            peers: self.cfg.peers,
            synced_peers: self.synced_peers().len(),
            final_host_hash: self.host.world.world_hash(),
            final_host_tick: self.host.world.tick,
            final_peer_hashes: self
                .peers
                .iter()
                .map(|(id, p)| (*id, p.world.world_hash(), p.world.tick, p.state))
                .collect(),
            all_equal: self.all_synced_equal(),
            fingerprint: self.fingerprint.finish(),
            commands: self.host.command_log.len() as u64,
            host_epoch: self.host.epoch,
            host_mismatches: self.host.mismatches.len(),
            peer_mismatches: self.peers.values().map(|p| p.mismatches.len()).sum(),
            resyncs_served: self.host.resync_served,
            snapshot_transfers: self.host.snapshot_records.len(),
            snapshot_bytes_total: self.host.snapshot_bytes_sent,
            snapshot_chunks: self.host.snapshot_records.iter().map(|x| x.chunks).sum(),
            snapshot_ack_latency_ticks: self
                .host
                .snapshot_records
                .iter()
                .filter_map(|x| x.ack_latency_ticks)
                .max(),
            stale_dropped: self.peers.values().map(|p| p.stale_dropped).sum(),
            stale_intents: self.host.stale_intents,
            seq_gaps: self.peers.values().map(|p| p.seq_gap_detected).sum(),
            late_commands: self.peers.values().map(|p| p.late_commands).sum(),
            rejects: self.peers.values().map(|p| p.rejects.len()).sum(),
            duplicates_seen: self.host.duplicates_seen,
            host_rejects_sent: self.host.rejects_sent,
            intent_acks: self.host.intent_acks_sent,
            hash_reports_in: self.host.hash_reports_in,
            wire_errors: self.wire_errors,
            frames_sent: s.frames_sent,
            bytes_sent: s.bytes_sent,
            data_frames_sent: s.data_frames_sent,
            data_bytes_sent: s.data_bytes_sent,
            ack_frames_sent: s.ack_frames_sent,
            snapshot_frames_sent: s.snapshot_frames_sent,
            snapshot_bytes_sent: s.snapshot_bytes_sent,
            frames_dropped: s.frames_dropped,
            bytes_dropped: s.bytes_dropped,
            retransmits: s.retransmits,
            duplicate_drops: s.duplicate_drops,
            avg_frames_per_tick: s.frames_sent as f64 / ticks,
            avg_bytes_per_tick: s.bytes_sent as f64 / ticks,
            avg_data_frames_per_tick: s.data_frames_sent as f64 / ticks,
            avg_data_bytes_per_tick: s.data_bytes_sent as f64 / ticks,
            max_frames_per_tick: s.max_tick_frames.max(s.tick_frames),
            max_bytes_per_tick: s.max_tick_bytes.max(s.tick_bytes),
            host_mem: self.host.mem_estimate(),
            peer_mem_max: self.peers.values().map(|p| p.mem_estimate()).max().unwrap_or(0),
            peer_mem_avg: if self.peers.is_empty() {
                0
            } else {
                self.peers.values().map(|p| p.mem_estimate()).sum::<usize>() / self.peers.len()
            },
            host_hash_us_last: self.host.last_world_hash_us,
            host_parts_us_last: self.host.last_parts_hash_us,
        };
        r.final_peer_hashes.sort_by_key(|x| x.0);
        r
    }

    /// 仅用于测试/调试：构造一份当前世界的快照字节（与主机 cut-over 同一编码）。
    pub fn snapshot_bytes(&self, epoch: u64, seq: u64) -> Vec<u8> {
        encode_snapshot(epoch, seq, &self.host.world)
    }

    pub fn snapshot_hash(bytes: &[u8]) -> Hash128 {
        hash_bytes(b"WBSVsum", bytes)
    }

    pub fn diff_parts_of(a: &Hash128, b: &Hash128) -> Vec<usize> {
        let _ = (a, b);
        Vec::new()
    }

    pub fn time_state(&self) -> TimeState {
        self.host.time
    }
}

/// 辅助：把命令日志压成可比较的字节串（确定性对拍）。
pub fn command_log_bytes(log: &[Command]) -> Vec<u8> {
    let mut out = Vec::with_capacity(log.len() * 40);
    for c in log {
        out.extend_from_slice(&c.seq.to_le_bytes());
        out.extend_from_slice(&c.commit_tick.to_le_bytes());
        out.push(c.issuer.tag());
        out.extend_from_slice(&c.issuer.peer().to_le_bytes());
        out.extend_from_slice(&c.client_seq.to_le_bytes());
        out.extend_from_slice(&c.kind.tag().to_le_bytes());
        match &c.kind {
            crate::world::CommandKind::SetCell { x, y, value } => {
                out.extend_from_slice(&x.to_le_bytes());
                out.extend_from_slice(&y.to_le_bytes());
                out.push(*value);
            }
            crate::world::CommandKind::Spawn { x, y, pop, energy } => {
                out.extend_from_slice(&x.to_le_bytes());
                out.extend_from_slice(&y.to_le_bytes());
                out.extend_from_slice(&pop.to_le_bytes());
                out.extend_from_slice(&energy.to_le_bytes());
            }
            crate::world::CommandKind::Nudge { unit, dx, dy } => {
                out.extend_from_slice(&unit.to_le_bytes());
                out.push(*dx as u8);
                out.push(*dy as u8);
            }
        }
    }
    out
}

/// 辅助：编码一条消息（测试/基准用）。
pub fn encode_msg(epoch: u64, msg: &Msg) -> Vec<u8> {
    wire::encode(epoch, msg)
}

pub fn hello_msg(peer: u32, seed: u64, last_tick: u64) -> Msg {
    Msg::Hello {
        peer,
        proto: WBN_VER,
        content_hash: seed.to_le_bytes(),
        rule_hash: 0x5255_4c45_0000_0001u64.to_le_bytes(),
        last_tick,
    }
}

pub fn part_diff(a: &[Hash128; crate::world::N_PARTS], b: &[Hash128; crate::world::N_PARTS]) -> Vec<usize> {
    diff_parts(a, b)
}
