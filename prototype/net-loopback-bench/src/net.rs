//! 确定性离散事件 loopback 网络（不 sleep；延迟/抖动/丢包全部由确定性混合函数派生）。
//!
//! - 链路参数按 (from, to) 方向配置：`latency_ticks`（0–5+）、`jitter_ticks`、`loss_ppm`。
//! - 可靠通道（原型简化）：每帧带 `msg_id`，接收端去重 + 回 `TransportAck`，发送端每
//!   `retransmit_ticks` 重传未确认帧（对应 23 §2.7 `Transport::send(Control, ..)` 的可靠有序语义；
//!   生产由 QUIC 流 / TCP 中继承担，原型用逐帧 ack 模拟）。
//! - 非可靠帧（ack）丢了由重传 + 重复检测兜底。

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet};

use crate::world::mix64;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Lane {
    Control = 0,
    Snapshot = 1,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LinkConfig {
    pub latency: u32,
    pub jitter: u32,
    pub loss_ppm: u32,
}

impl Default for LinkConfig {
    fn default() -> Self {
        LinkConfig {
            latency: 0,
            jitter: 0,
            loss_ppm: 0,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct NetStats {
    pub frames_sent: u64,
    pub bytes_sent: u64,
    pub frames_dropped: u64,
    pub bytes_dropped: u64,
    pub retransmits: u64,
    pub delivered: u64,
    pub duplicate_drops: u64,
    pub acks_sent: u64,
    pub ack_frames_sent: u64,
    pub data_frames_sent: u64,
    pub data_bytes_sent: u64,
    pub snapshot_frames_sent: u64,
    pub snapshot_bytes_sent: u64,
    pub tick_frames: u64,
    pub tick_bytes: u64,
    pub max_tick_frames: u64,
    pub max_tick_bytes: u64,
    pub ticks_observed: u64,
}

#[derive(Clone, Debug)]
struct Unacked {
    from: u32,
    to: u32,
    payload: Vec<u8>,
    last_send: u64,
    attempts: u32,
}

#[derive(Clone, Debug)]
struct Event {
    deliver_tick: u64,
    event_id: u64,
    from: u32,
    to: u32,
    wire: Vec<u8>,
}

impl PartialEq for Event {
    fn eq(&self, other: &Self) -> bool {
        (self.deliver_tick, self.event_id) == (other.deliver_tick, other.event_id)
    }
}
impl Eq for Event {}
impl PartialOrd for Event {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Event {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.deliver_tick, self.event_id).cmp(&(other.deliver_tick, other.event_id))
    }
}

pub struct Net {
    pub seed: u64,
    pub now: u64,
    pub default_link: LinkConfig,
    link_override: HashMap<(u32, u32), LinkConfig>,
    offline_peers: HashSet<u32>,
    queue: BinaryHeap<std::cmp::Reverse<Event>>,
    next_event_id: u64,
    link_counter: HashMap<(u32, u32), u64>,
    /// 传输层可靠通道开关（关掉用于对照/单测）。
    pub reliable_transport: bool,
    pub retransmit_ticks: u64,
    next_msg_id: u64,
    unacked: BTreeMap<u64, Unacked>,
    delivered: HashMap<(u32, u32), BTreeSet<u64>>,
    pub stats: NetStats,
    /// 已投递 payload 的日志（仅当 `log_deliveries` 为真时记录，用于确定性对拍）。
    pub log_deliveries: bool,
    pub delivery_log: Vec<(u64, u32, u32, Vec<u8>)>,
}

impl Net {
    pub fn new(seed: u64, default_link: LinkConfig, retransmit_ticks: u64) -> Self {
        Net {
            seed,
            now: 0,
            default_link,
            link_override: HashMap::new(),
            offline_peers: HashSet::new(),
            queue: BinaryHeap::new(),
            next_event_id: 1,
            link_counter: HashMap::new(),
            reliable_transport: true,
            retransmit_ticks: retransmit_ticks.max(1),
            next_msg_id: 1,
            unacked: BTreeMap::new(),
            delivered: HashMap::new(),
            stats: NetStats::default(),
            log_deliveries: false,
            delivery_log: Vec::new(),
        }
    }

    pub fn set_link(&mut self, from: u32, to: u32, cfg: LinkConfig) {
        self.link_override.insert((from, to), cfg);
    }

    pub fn link_cfg(&self, from: u32, to: u32) -> LinkConfig {
        self.link_override
            .get(&(from, to))
            .copied()
            .unwrap_or(self.default_link)
    }

    /// 断开/恢复某 peer 的全部链路；断开时丢弃在途事件与未确认帧（重连走新会话）。
    pub fn set_peer_online(&mut self, peer: u32, online: bool) {
        if online {
            self.offline_peers.remove(&peer);
        } else {
            self.offline_peers.insert(peer);
            self.drop_peer_traffic(peer);
        }
    }

    fn drop_peer_traffic(&mut self, peer: u32) {
        // 丢弃在途
        let old = std::mem::take(&mut self.queue);
        for rev in old.into_iter() {
            let e = rev.0;
            if e.from == peer || e.to == peer {
                continue;
            }
            self.queue.push(std::cmp::Reverse(e));
        }
        // 丢弃未确认
        let ids: Vec<u64> = self
            .unacked
            .iter()
            .filter(|(_, u)| u.from == peer || u.to == peer)
            .map(|(id, _)| *id)
            .collect();
        for id in ids {
            self.unacked.remove(&id);
        }
        // 清去重表（重连后会话重置）
        let keys: Vec<(u32, u32)> = self
            .delivered
            .keys()
            .copied()
            .filter(|(a, b)| *a == peer || *b == peer)
            .collect();
        for k in keys {
            self.delivered.remove(&k);
        }
    }

    pub fn is_online(&self, peer: u32) -> bool {
        !self.offline_peers.contains(&peer)
    }

    pub fn inflight_count(&self) -> usize {
        self.queue.len()
    }

    pub fn unacked_count(&self) -> usize {
        self.unacked.len()
    }

    /// 每 tick 开始由驱动调用：重置本 tick 计数器（上一 tick 的峰值归档）。
    pub fn begin_tick(&mut self, now: u64) {
        self.now = now;
        if self.stats.ticks_observed > 0 {
            self.stats.max_tick_frames = self.stats.max_tick_frames.max(self.stats.tick_frames);
            self.stats.max_tick_bytes = self.stats.max_tick_bytes.max(self.stats.tick_bytes);
        }
        self.stats.tick_frames = 0;
        self.stats.tick_bytes = 0;
        self.stats.ticks_observed += 1;
    }

    /// 发送一条消息；返回 msg_id。`reliable=true` 时由传输层负责重传与去重。
    pub fn send(
        &mut self,
        from: u32,
        to: u32,
        lane: Lane,
        payload: Vec<u8>,
        reliable: bool,
    ) -> u64 {
        let msg_id = self.next_msg_id;
        self.next_msg_id += 1;
        let rel = reliable
            && self.reliable_transport
            && !self.offline_peers.contains(&from)
            && !self.offline_peers.contains(&to);
        if rel {
            self.unacked.insert(
                msg_id,
                Unacked {
                    from,
                    to,
                    payload: payload.clone(),
                    last_send: self.now,
                    attempts: 0,
                },
            );
        }
        self.transmit_data(from, to, lane, msg_id, rel, &payload);
        msg_id
    }

    fn link_counter_next(&mut self, from: u32, to: u32) -> u64 {
        let c = self.link_counter.entry((from, to)).or_insert(0);
        *c += 1;
        *c
    }

    fn net_rand(&self, from: u32, to: u32, counter: u64, salt: u64) -> u64 {
        let k = self.seed
            ^ ((from as u64) << 32)
            ^ (to as u64)
            ^ counter.wrapping_mul(0x9e3779b97f4a7c15)
            ^ salt;
        mix64(k)
    }

    fn transmit_data(
        &mut self,
        from: u32,
        to: u32,
        lane: Lane,
        msg_id: u64,
        reliable: bool,
        payload: &[u8],
    ) {
        let mut wire = Vec::with_capacity(10 + payload.len());
        wire.push(0x01);
        wire.extend_from_slice(&msg_id.to_le_bytes());
        wire.push(reliable as u8);
        wire.extend_from_slice(payload);
        self.transmit_wire(from, to, lane, wire, false);
    }

    fn transmit_ack(&mut self, from: u32, to: u32, ack_msg_id: u64) {
        let mut wire = Vec::with_capacity(9);
        wire.push(0x00);
        wire.extend_from_slice(&ack_msg_id.to_le_bytes());
        self.transmit_wire(from, to, Lane::Control, wire, true);
    }

    fn transmit_wire(&mut self, from: u32, to: u32, lane: Lane, wire: Vec<u8>, is_ack: bool) {
        let cfg = self.link_cfg(from, to);
        let counter = self.link_counter_next(from, to);
        let nbytes = wire.len() as u64;
        let offline = self.offline_peers.contains(&from) || self.offline_peers.contains(&to);
        if offline {
            self.stats.frames_dropped += 1;
            self.stats.bytes_dropped += nbytes;
            return;
        }
        let jitter = if cfg.jitter > 0 {
            (self.net_rand(from, to, counter, 0x1111) % (cfg.jitter as u64 + 1)) as u32
        } else {
            0
        };
        let dropped = if cfg.loss_ppm > 0 {
            (self.net_rand(from, to, counter, 0x7777) % 1_000_000) < cfg.loss_ppm as u64
        } else {
            false
        };
        if dropped {
            self.stats.frames_dropped += 1;
            self.stats.bytes_dropped += nbytes;
            return;
        }
        let deliver_tick = self.now + cfg.latency as u64 + jitter as u64;
        self.stats.frames_sent += 1;
        self.stats.bytes_sent += nbytes;
        self.stats.tick_frames += 1;
        self.stats.tick_bytes += nbytes;
        if is_ack {
            self.stats.acks_sent += 1;
            self.stats.ack_frames_sent += 1;
        } else {
            self.stats.data_frames_sent += 1;
            self.stats.data_bytes_sent += nbytes;
            if lane == Lane::Snapshot {
                self.stats.snapshot_frames_sent += 1;
                self.stats.snapshot_bytes_sent += nbytes;
            }
        }
        let event_id = self.next_event_id;
        self.next_event_id += 1;
        self.queue.push(std::cmp::Reverse(Event {
            deliver_tick,
            event_id,
            from,
            to,
            wire,
        }));
    }

    /// 重传所有超时未确认帧。
    pub fn poll_reliability(&mut self, now: u64) {
        if !self.reliable_transport {
            return;
        }
        let due: Vec<u64> = self
            .unacked
            .iter()
            .filter(|(_, u)| now.saturating_sub(u.last_send) >= self.retransmit_ticks)
            .map(|(id, _)| *id)
            .collect();
        for id in due {
            let (from, to, payload, attempts) = {
                let u = self.unacked.get_mut(&id).unwrap();
                u.last_send = now;
                u.attempts += 1;
                (u.from, u.to, u.payload.clone(), u.attempts)
            };
            let _ = attempts;
            self.stats.retransmits += 1;
            self.transmit_data(from, to, Lane::Control, id, true, &payload);
        }
    }

    /// 投递所有 `deliver_tick <= now` 的事件，返回 `(from, to, payload)` 列表（按事件序）。
    pub fn deliver_due(&mut self, now: u64) -> Vec<(u32, u32, Vec<u8>)> {
        let mut out = Vec::new();
        loop {
            let due = match self.queue.peek() {
                Some(rev) if rev.0.deliver_tick <= now => true,
                _ => false,
            };
            if !due {
                break;
            }
            let ev = self.queue.pop().unwrap().0;
            if ev.wire.is_empty() {
                continue;
            }
            let tag = ev.wire[0];
            if tag == 0x00 {
                // transport ack
                if ev.wire.len() >= 9 {
                    let mut a = [0u8; 8];
                    a.copy_from_slice(&ev.wire[1..9]);
                    let ack_id = u64::from_le_bytes(a);
                    self.unacked.remove(&ack_id);
                }
                continue;
            }
            if ev.wire.len() < 10 {
                continue;
            }
            let mut a = [0u8; 8];
            a.copy_from_slice(&ev.wire[1..9]);
            let msg_id = u64::from_le_bytes(a);
            let reliable = ev.wire[9] != 0;
            let payload = ev.wire[10..].to_vec();
            if reliable {
                let set = self.delivered.entry((ev.from, ev.to)).or_default();
                if set.contains(&msg_id) {
                    self.stats.duplicate_drops += 1;
                    self.transmit_ack(ev.to, ev.from, msg_id);
                    continue;
                }
                set.insert(msg_id);
                if set.len() > 8192 {
                    let max_id = *set.iter().next_back().unwrap();
                    let cutoff = max_id.saturating_sub(4096);
                    *set = set.split_off(&(cutoff + 1));
                }
                self.transmit_ack(ev.to, ev.from, msg_id);
            }
            self.stats.delivered += 1;
            if self.log_deliveries {
                self.delivery_log
                    .push((now, ev.from, ev.to, payload.clone()));
            }
            out.push((ev.from, ev.to, payload));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payload(n: usize, tag: u8) -> Vec<u8> {
        vec![tag; n]
    }

    #[test]
    fn net_zero_loss_delivers_exactly_once_in_order() {
        let mut net = Net::new(
            1,
            LinkConfig {
                latency: 2,
                jitter: 0,
                loss_ppm: 0,
            },
            4,
        );
        for i in 0..10u8 {
            net.send(1, 0, Lane::Control, payload(20, i), true);
        }
        let mut got = Vec::new();
        for t in 0..10 {
            net.begin_tick(t);
            for (_, _, p) in net.deliver_due(t) {
                got.push(p[0]);
            }
        }
        assert_eq!(got, (0..10).collect::<Vec<u8>>());
        assert_eq!(net.stats.retransmits, 0);
        assert_eq!(net.stats.duplicate_drops, 0);
    }

    #[test]
    fn net_loss_triggers_retransmit_and_dedup() {
        let mut net = Net::new(
            7,
            LinkConfig {
                latency: 1,
                jitter: 0,
                loss_ppm: 400_000,
            },
            3,
        );
        for i in 0..30u8 {
            net.send(1, 0, Lane::Control, payload(16, i), true);
        }
        let mut got = Vec::new();
        for t in 0..200 {
            net.begin_tick(t);
            net.poll_reliability(t);
            for (_, _, p) in net.deliver_due(t) {
                got.push(p[0]);
            }
        }
        assert!(
            net.stats.retransmits > 0,
            "expected retransmits under 40% loss"
        );
        assert!(net.stats.frames_dropped > 0);
        let mut sorted = got.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(
            sorted,
            (0..30).collect::<Vec<u8>>(),
            "every payload delivered exactly once"
        );
        assert_eq!(got.len(), 30);
        assert_eq!(net.unacked_count(), 0);
    }

    #[test]
    fn net_jitter_is_deterministic_and_bounded() {
        let cfg = LinkConfig {
            latency: 1,
            jitter: 3,
            loss_ppm: 0,
        };
        let run = || {
            let mut net = Net::new(99, cfg, 5);
            let mut log = Vec::new();
            for t in 0..20 {
                net.begin_tick(t);
                if t < 10 {
                    net.send(1, 0, Lane::Control, payload(8, t as u8), true);
                }
                for (f, to, p) in net.deliver_due(t) {
                    log.push((t, f, to, p[0]));
                }
            }
            log
        };
        let a = run();
        let b = run();
        assert_eq!(a, b);
        // 全部在 [t+1, t+4] 到达（除重传外）
        for (t, _, _, tag) in &a {
            let sent = *tag as u64;
            assert!(
                *t >= sent + 1 && *t <= sent + 4,
                "delivery {} for sent {}",
                t,
                sent
            );
        }
    }

    #[test]
    fn net_offline_peer_drops_and_recovers() {
        let mut net = Net::new(
            3,
            LinkConfig {
                latency: 1,
                jitter: 0,
                loss_ppm: 0,
            },
            4,
        );
        net.set_peer_online(2, false);
        net.send(0, 2, Lane::Control, payload(10, 1), true);
        net.send(0, 1, Lane::Control, payload(10, 2), true);
        let mut got = Vec::new();
        for t in 0..5 {
            net.begin_tick(t);
            net.poll_reliability(t);
            for (_, to, p) in net.deliver_due(t) {
                got.push((to, p[0]));
            }
        }
        assert_eq!(got, vec![(1, 2)]);
        assert_eq!(net.unacked_count(), 0);
        net.set_peer_online(2, true);
        net.send(0, 2, Lane::Control, payload(10, 3), true);
        let mut got2 = Vec::new();
        for t in 5..10 {
            net.begin_tick(t);
            for (_, to, p) in net.deliver_due(t) {
                got2.push((to, p[0]));
            }
        }
        assert_eq!(got2, vec![(2, 3)]);
    }
}
