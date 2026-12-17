//! WBN1 手写二进制线格式（23 §2.6 原型子集）：
//! `WBN1 | ver:u16 | kind:u16 | flags:u16 | epoch:u64 | len:u32 | payload[len] | sum:u64`
//! 小端 + 显式 tag + 长度前缀 + 8 B 自写哈希截断（原型；生产为 blake3 截断，不选 JSON/bincode）。

use crate::world::{
    Command, CommandKind, Hash128, IntentEnvelope, Issuer, N_PARTS, PART_NAMES, PartsHash, PlayerOp,
};

pub const WBN_MAGIC: [u8; 4] = *b"WBN1";
pub const WBN_VER: u16 = 1;
pub const WBN_HEADER_LEN: usize = 22; // magic 4 + ver 2 + kind 2 + flags 2 + epoch 8 + len 4
pub const WBN_SUM_LEN: usize = 8;
pub const MAX_NET_MSG_BYTES: usize = 256 * 1024;
pub const FLAG_HAS_SUM: u16 = 0x0001;

pub mod kind {
    pub const INTENT: u16 = 1;
    pub const INTENT_ACK: u16 = 2;
    pub const REJECT_INTENT: u16 = 3;
    pub const COMMAND_BATCH: u16 = 4;
    pub const HASH_REPORT: u16 = 5;
    pub const HASH_MISMATCH: u16 = 6;
    pub const RESYNC_REQUEST: u16 = 7;
    pub const SNAPSHOT_BEGIN: u16 = 8;
    pub const SNAPSHOT_CHUNK: u16 = 9;
    pub const SNAPSHOT_END: u16 = 10;
    pub const ACK: u16 = 11;
    pub const TIME_CTRL: u16 = 12;
    pub const INVALIDATE: u16 = 13;
    pub const HELLO: u16 = 14;
    pub const WELCOME: u16 = 15;
    pub const BYE: u16 = 16;
}

/// RejectReason 封闭枚举（23 §2.2 原型子集）。
pub mod reject {
    pub const STALE_EPOCH: u16 = 1;
    pub const DUPLICATE: u16 = 2;
    pub const DENIED: u16 = 3;
    pub const RATE_LIMITED: u16 = 4;
    pub const TOO_LARGE: u16 = 5;
    pub const INVALID_PAYLOAD: u16 = 6;
    pub const STALE_COMMIT: u16 = 7;
    pub const NOT_SEQUENCER: u16 = 8;
    pub const UNKNOWN_PEER: u16 = 9;
    pub const WORLD_FULL: u16 = 10;

    pub fn name(r: u16) -> &'static str {
        match r {
            STALE_EPOCH => "StaleEpoch",
            DUPLICATE => "Duplicate",
            DENIED => "Denied",
            RATE_LIMITED => "RateLimited",
            TOO_LARGE => "TooLarge",
            INVALID_PAYLOAD => "InvalidPayload",
            STALE_COMMIT => "StaleCommit",
            NOT_SEQUENCER => "NotSequencer",
            UNKNOWN_PEER => "UnknownPeer",
            WORLD_FULL => "WorldFull",
            _ => "Unknown",
        }
    }
}

pub mod invalidate_reason {
    pub const RESYNC: u8 = 0;
    pub const HANDOVER: u8 = 1;
    pub const RECONNECT: u8 = 2;
    pub fn name(r: u8) -> &'static str {
        match r {
            RESYNC => "Resync",
            HANDOVER => "Handover",
            RECONNECT => "Reconnect",
            _ => "Unknown",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BatchHeader {
    pub world_id: u64,
    pub epoch: u64,
    pub seq: u64,
    pub prev_seq: u64,
    pub commit_tick: u64,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HashReport {
    pub epoch: u64,
    pub tick: u64,
    pub world_hash: Hash128,
    pub parts: Option<PartsHash>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Msg {
    Intent(IntentEnvelope),
    IntentAck {
        client_seq: u64,
        seq: u64,
        commit_tick: u64,
        accepted: bool,
    },
    RejectIntent {
        client_seq: u64,
        reason: u16,
    },
    CommandBatch {
        head: BatchHeader,
        cmds: Vec<Command>,
    },
    HashReport(HashReport),
    HashMismatch {
        tick: u64,
        expected: Hash128,
        got: Hash128,
        diff_mask: u32,
    },
    ResyncRequest {
        last_good_tick: u64,
    },
    SnapshotBegin {
        transfer_id: u32,
        tick: u64,
        seq: u64,
        total_bytes: u64,
        hash: Hash128,
        chunk_count: u32,
        chunk_bytes: u32,
    },
    SnapshotChunk {
        transfer_id: u32,
        index: u32,
        data: Vec<u8>,
    },
    SnapshotEnd {
        transfer_id: u32,
        hash: Hash128,
    },
    Ack {
        transfer_id: u32,
        tick: u64,
        seq: u64,
    },
    TimeCtrl {
        paused: bool,
        speed: u8,
        host_tick: u64,
    },
    Invalidate {
        new_epoch: u64,
        reason: u8,
        from_tick: u64,
    },
    Hello {
        peer: u32,
        proto: u16,
        content_hash: [u8; 8],
        rule_hash: [u8; 8],
        last_tick: u64,
    },
    Welcome {
        peer: u32,
        epoch: u64,
        tick: u64,
        delay: u8,
        hash_every: u16,
        world_hash: Hash128,
    },
    Bye {
        reason: u16,
    },
}

impl Msg {
    pub fn kind(&self) -> u16 {
        match self {
            Msg::Intent(_) => kind::INTENT,
            Msg::IntentAck { .. } => kind::INTENT_ACK,
            Msg::RejectIntent { .. } => kind::REJECT_INTENT,
            Msg::CommandBatch { .. } => kind::COMMAND_BATCH,
            Msg::HashReport(_) => kind::HASH_REPORT,
            Msg::HashMismatch { .. } => kind::HASH_MISMATCH,
            Msg::ResyncRequest { .. } => kind::RESYNC_REQUEST,
            Msg::SnapshotBegin { .. } => kind::SNAPSHOT_BEGIN,
            Msg::SnapshotChunk { .. } => kind::SNAPSHOT_CHUNK,
            Msg::SnapshotEnd { .. } => kind::SNAPSHOT_END,
            Msg::Ack { .. } => kind::ACK,
            Msg::TimeCtrl { .. } => kind::TIME_CTRL,
            Msg::Invalidate { .. } => kind::INVALIDATE,
            Msg::Hello { .. } => kind::HELLO,
            Msg::Welcome { .. } => kind::WELCOME,
            Msg::Bye { .. } => kind::BYE,
        }
    }
}

struct Wr {
    b: Vec<u8>,
}

impl Wr {
    fn new(cap: usize) -> Self {
        Wr {
            b: Vec::with_capacity(cap),
        }
    }
    fn u8(&mut self, v: u8) {
        self.b.push(v);
    }
    fn u16(&mut self, v: u16) {
        self.b.extend_from_slice(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.b.extend_from_slice(&v.to_le_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.b.extend_from_slice(&v.to_le_bytes());
    }
    fn bytes(&mut self, s: &[u8]) {
        self.b.extend_from_slice(s);
    }
    fn hash(&mut self, h: &Hash128) {
        self.b.extend_from_slice(&h.0);
    }
}

struct Rd<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> Rd<'a> {
    fn new(b: &'a [u8]) -> Self {
        Rd { b, p: 0 }
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.p + n > self.b.len() {
            return Err(format!("wire truncated at {} need {}", self.p, n));
        }
        let s = &self.b[self.p..self.p + n];
        self.p += n;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, String> {
        let s = self.take(2)?;
        Ok(u16::from_le_bytes([s[0], s[1]]))
    }
    fn u32(&mut self) -> Result<u32, String> {
        let s = self.take(4)?;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn u64(&mut self) -> Result<u64, String> {
        let s = self.take(8)?;
        let mut a = [0u8; 8];
        a.copy_from_slice(s);
        Ok(u64::from_le_bytes(a))
    }
    fn hash(&mut self) -> Result<Hash128, String> {
        let s = self.take(16)?;
        let mut a = [0u8; 16];
        a.copy_from_slice(s);
        Ok(Hash128(a))
    }
    fn done(&self) -> Result<(), String> {
        if self.p != self.b.len() {
            return Err(format!("wire trailing bytes {} != {}", self.p, self.b.len()));
        }
        Ok(())
    }
}

fn encode_op(w: &mut Wr, op: &PlayerOp) {
    w.u16(op.tag());
    match op {
        PlayerOp::SetCell { x, y, value } => {
            w.u16(*x);
            w.u16(*y);
            w.u8(*value);
        }
        PlayerOp::Spawn {
            x,
            y,
            pop,
            energy,
        } => {
            w.u16(*x);
            w.u16(*y);
            w.u32(*pop);
            w.u32(*energy);
        }
        PlayerOp::Nudge { unit, dx, dy } => {
            w.u32(*unit);
            w.u8(*dx as u8);
            w.u8(*dy as u8);
        }
        PlayerOp::Ping { cell } => {
            w.u16(*cell);
        }
        PlayerOp::SetPaused(p) => {
            w.u8(*p as u8);
        }
        PlayerOp::SetSpeed(s) => {
            w.u8(*s);
        }
    }
}

fn decode_op(r: &mut Rd) -> Result<PlayerOp, String> {
    let tag = r.u16()?;
    Ok(match tag {
        1 => PlayerOp::SetCell {
            x: r.u16()?,
            y: r.u16()?,
            value: r.u8()?,
        },
        2 => PlayerOp::Spawn {
            x: r.u16()?,
            y: r.u16()?,
            pop: r.u32()?,
            energy: r.u32()?,
        },
        3 => PlayerOp::Nudge {
            unit: r.u32()?,
            dx: r.u8()? as i8,
            dy: r.u8()? as i8,
        },
        4 => PlayerOp::Ping { cell: r.u16()? },
        5 => PlayerOp::SetPaused(r.u8()? != 0),
        6 => PlayerOp::SetSpeed(r.u8()?),
        _ => return Err(format!("unknown PlayerOp tag {}", tag)),
    })
}

fn encode_cmd(w: &mut Wr, c: &Command) {
    w.u64(c.seq);
    w.u64(c.commit_tick);
    w.u8(c.issuer.tag());
    w.u32(c.issuer.peer());
    w.u64(c.client_seq);
    w.u16(c.kind.tag());
    match &c.kind {
        CommandKind::SetCell { x, y, value } => {
            w.u16(*x);
            w.u16(*y);
            w.u8(*value);
        }
        CommandKind::Spawn {
            x,
            y,
            pop,
            energy,
        } => {
            w.u16(*x);
            w.u16(*y);
            w.u32(*pop);
            w.u32(*energy);
        }
        CommandKind::Nudge { unit, dx, dy } => {
            w.u32(*unit);
            w.u8(*dx as u8);
            w.u8(*dy as u8);
        }
    }
}

fn decode_cmd(r: &mut Rd) -> Result<Command, String> {
    let seq = r.u64()?;
    let commit_tick = r.u64()?;
    let itag = r.u8()?;
    let peer = r.u32()?;
    let issuer = Issuer::from_tag(itag, peer).ok_or_else(|| format!("bad issuer tag {}", itag))?;
    let client_seq = r.u64()?;
    let ktag = r.u16()?;
    let kind = match ktag {
        1 => CommandKind::SetCell {
            x: r.u16()?,
            y: r.u16()?,
            value: r.u8()?,
        },
        2 => CommandKind::Spawn {
            x: r.u16()?,
            y: r.u16()?,
            pop: r.u32()?,
            energy: r.u32()?,
        },
        3 => CommandKind::Nudge {
            unit: r.u32()?,
            dx: r.u8()? as i8,
            dy: r.u8()? as i8,
        },
        _ => return Err(format!("unknown CommandKind tag {}", ktag)),
    };
    Ok(Command {
        seq,
        commit_tick,
        issuer,
        client_seq,
        kind,
    })
}

fn encode_payload(msg: &Msg) -> Vec<u8> {
    let mut w = Wr::new(128);
    match msg {
        Msg::Intent(env) => {
            w.u32(env.client);
            w.u64(env.client_seq);
            w.u64(env.sent_tick);
            w.u64(env.epoch);
            encode_op(&mut w, &env.op);
        }
        Msg::IntentAck {
            client_seq,
            seq,
            commit_tick,
            accepted,
        } => {
            w.u64(*client_seq);
            w.u64(*seq);
            w.u64(*commit_tick);
            w.u8(*accepted as u8);
        }
        Msg::RejectIntent { client_seq, reason } => {
            w.u64(*client_seq);
            w.u16(*reason);
        }
        Msg::CommandBatch { head, cmds } => {
            w.u64(head.world_id);
            w.u64(head.epoch);
            w.u64(head.seq);
            w.u64(head.prev_seq);
            w.u64(head.commit_tick);
            w.u32(cmds.len() as u32);
            for c in cmds {
                encode_cmd(&mut w, c);
            }
        }
        Msg::HashReport(r) => {
            w.u64(r.epoch);
            w.u64(r.tick);
            w.hash(&r.world_hash);
            match &r.parts {
                None => w.u8(0),
                Some(p) => {
                    w.u8(1);
                    for h in p {
                        w.hash(h);
                    }
                }
            }
        }
        Msg::HashMismatch {
            tick,
            expected,
            got,
            diff_mask,
        } => {
            w.u64(*tick);
            w.hash(expected);
            w.hash(got);
            w.u32(*diff_mask);
        }
        Msg::ResyncRequest { last_good_tick } => {
            w.u64(*last_good_tick);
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
            w.u32(*transfer_id);
            w.u64(*tick);
            w.u64(*seq);
            w.u64(*total_bytes);
            w.hash(hash);
            w.u32(*chunk_count);
            w.u32(*chunk_bytes);
        }
        Msg::SnapshotChunk {
            transfer_id,
            index,
            data,
        } => {
            w.u32(*transfer_id);
            w.u32(*index);
            w.u32(data.len() as u32);
            w.bytes(data);
        }
        Msg::SnapshotEnd { transfer_id, hash } => {
            w.u32(*transfer_id);
            w.hash(hash);
        }
        Msg::Ack {
            transfer_id,
            tick,
            seq,
        } => {
            w.u32(*transfer_id);
            w.u64(*tick);
            w.u64(*seq);
        }
        Msg::TimeCtrl {
            paused,
            speed,
            host_tick,
        } => {
            w.u8(*paused as u8);
            w.u8(*speed);
            w.u64(*host_tick);
        }
        Msg::Invalidate {
            new_epoch,
            reason,
            from_tick,
        } => {
            w.u64(*new_epoch);
            w.u8(*reason);
            w.u64(*from_tick);
        }
        Msg::Hello {
            peer,
            proto,
            content_hash,
            rule_hash,
            last_tick,
        } => {
            w.u32(*peer);
            w.u16(*proto);
            w.bytes(content_hash);
            w.bytes(rule_hash);
            w.u64(*last_tick);
        }
        Msg::Welcome {
            peer,
            epoch,
            tick,
            delay,
            hash_every,
            world_hash,
        } => {
            w.u32(*peer);
            w.u64(*epoch);
            w.u64(*tick);
            w.u8(*delay);
            w.u16(*hash_every);
            w.hash(world_hash);
        }
        Msg::Bye { reason } => {
            w.u16(*reason);
        }
    }
    w.b
}

fn decode_payload(k: u16, r: &mut Rd) -> Result<Msg, String> {
    Ok(match k {
        kind::INTENT => Msg::Intent(IntentEnvelope {
            client: r.u32()?,
            client_seq: r.u64()?,
            sent_tick: r.u64()?,
            epoch: r.u64()?,
            op: decode_op(r)?,
        }),
        kind::INTENT_ACK => Msg::IntentAck {
            client_seq: r.u64()?,
            seq: r.u64()?,
            commit_tick: r.u64()?,
            accepted: r.u8()? != 0,
        },
        kind::REJECT_INTENT => Msg::RejectIntent {
            client_seq: r.u64()?,
            reason: r.u16()?,
        },
        kind::COMMAND_BATCH => {
            let head = BatchHeader {
                world_id: r.u64()?,
                epoch: r.u64()?,
                seq: r.u64()?,
                prev_seq: r.u64()?,
                commit_tick: r.u64()?,
            };
            let n = r.u32()? as usize;
            if n > 4096 {
                return Err("batch too many cmds".into());
            }
            let mut cmds = Vec::with_capacity(n);
            for _ in 0..n {
                cmds.push(decode_cmd(r)?);
            }
            Msg::CommandBatch { head, cmds }
        }
        kind::HASH_REPORT => {
            let epoch = r.u64()?;
            let tick = r.u64()?;
            let world_hash = r.hash()?;
            let has_parts = r.u8()?;
            let parts = if has_parts != 0 {
                let mut p = [Hash128::default(); N_PARTS];
                for i in 0..N_PARTS {
                    p[i] = r.hash()?;
                }
                Some(p)
            } else {
                None
            };
            Msg::HashReport(HashReport {
                epoch,
                tick,
                world_hash,
                parts,
            })
        }
        kind::HASH_MISMATCH => Msg::HashMismatch {
            tick: r.u64()?,
            expected: r.hash()?,
            got: r.hash()?,
            diff_mask: r.u32()?,
        },
        kind::RESYNC_REQUEST => Msg::ResyncRequest {
            last_good_tick: r.u64()?,
        },
        kind::SNAPSHOT_BEGIN => Msg::SnapshotBegin {
            transfer_id: r.u32()?,
            tick: r.u64()?,
            seq: r.u64()?,
            total_bytes: r.u64()?,
            hash: r.hash()?,
            chunk_count: r.u32()?,
            chunk_bytes: r.u32()?,
        },
        kind::SNAPSHOT_CHUNK => {
            let transfer_id = r.u32()?;
            let index = r.u32()?;
            let len = r.u32()? as usize;
            if len > MAX_NET_MSG_BYTES {
                return Err("chunk too large".into());
            }
            let data = r.take(len)?.to_vec();
            Msg::SnapshotChunk {
                transfer_id,
                index,
                data,
            }
        }
        kind::SNAPSHOT_END => Msg::SnapshotEnd {
            transfer_id: r.u32()?,
            hash: r.hash()?,
        },
        kind::ACK => Msg::Ack {
            transfer_id: r.u32()?,
            tick: r.u64()?,
            seq: r.u64()?,
        },
        kind::TIME_CTRL => Msg::TimeCtrl {
            paused: r.u8()? != 0,
            speed: r.u8()?,
            host_tick: r.u64()?,
        },
        kind::INVALIDATE => Msg::Invalidate {
            new_epoch: r.u64()?,
            reason: r.u8()?,
            from_tick: r.u64()?,
        },
        kind::HELLO => {
            let peer = r.u32()?;
            let proto = r.u16()?;
            let mut ch = [0u8; 8];
            ch.copy_from_slice(r.take(8)?);
            let mut rh = [0u8; 8];
            rh.copy_from_slice(r.take(8)?);
            let last_tick = r.u64()?;
            Msg::Hello {
                peer,
                proto,
                content_hash: ch,
                rule_hash: rh,
                last_tick,
            }
        }
        kind::WELCOME => Msg::Welcome {
            peer: r.u32()?,
            epoch: r.u64()?,
            tick: r.u64()?,
            delay: r.u8()?,
            hash_every: r.u16()?,
            world_hash: r.hash()?,
        },
        kind::BYE => Msg::Bye { reason: r.u16()? },
        _ => return Err(format!("unknown msg kind {}", k)),
    })
}

/// 编码为完整 WBN1 帧。`epoch` 写入帧头（会话门控字段）。
pub fn encode(epoch: u64, msg: &Msg) -> Vec<u8> {
    let payload = encode_payload(msg);
    let mut out = Vec::with_capacity(WBN_HEADER_LEN + payload.len() + WBN_SUM_LEN);
    out.extend_from_slice(&WBN_MAGIC);
    out.extend_from_slice(&WBN_VER.to_le_bytes());
    out.extend_from_slice(&msg.kind().to_le_bytes());
    out.extend_from_slice(&FLAG_HAS_SUM.to_le_bytes());
    out.extend_from_slice(&epoch.to_le_bytes());
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(&payload);
    let sum = crate::world::hash_bytes(b"WBN1sum", &out);
    out.extend_from_slice(&sum.0[..WBN_SUM_LEN]);
    out
}

/// 解码 WBN1 帧，返回 `(帧头 epoch, Msg)`。
pub fn decode(frame: &[u8]) -> Result<(u64, Msg), String> {
    if frame.len() < WBN_HEADER_LEN + WBN_SUM_LEN {
        return Err("frame too short".into());
    }
    if frame[..4] != WBN_MAGIC {
        return Err("bad magic".into());
    }
    let ver = u16::from_le_bytes([frame[4], frame[5]]);
    if ver != WBN_VER {
        return Err(format!("unsupported wire version {}", ver));
    }
    let k = u16::from_le_bytes([frame[6], frame[7]]);
    let flags = u16::from_le_bytes([frame[8], frame[9]]);
    let mut ep = [0u8; 8];
    ep.copy_from_slice(&frame[10..18]);
    let epoch = u64::from_le_bytes(ep);
    let len = u32::from_le_bytes([frame[18], frame[19], frame[20], frame[21]]) as usize;
    let has_sum = flags & FLAG_HAS_SUM != 0;
    let need = WBN_HEADER_LEN + len + if has_sum { WBN_SUM_LEN } else { 0 };
    if frame.len() != need {
        return Err(format!("frame len {} != expected {}", frame.len(), need));
    }
    if len > MAX_NET_MSG_BYTES {
        return Err(format!("payload too large {}", len));
    }
    if has_sum {
        let sum = crate::world::hash_bytes(b"WBN1sum", &frame[..WBN_HEADER_LEN + len]);
        if frame[WBN_HEADER_LEN + len..] != sum.0[..WBN_SUM_LEN] {
            return Err("frame checksum mismatch".into());
        }
    }
    let payload = &frame[WBN_HEADER_LEN..WBN_HEADER_LEN + len];
    let mut r = Rd::new(payload);
    let msg = decode_payload(k, &mut r)?;
    r.done()?;
    Ok((epoch, msg))
}

/// 供 `.wbd` 摘要与调试：消息名。
pub fn msg_kind_name(k: u16) -> &'static str {
    match k {
        kind::INTENT => "Intent",
        kind::INTENT_ACK => "IntentAck",
        kind::REJECT_INTENT => "RejectIntent",
        kind::COMMAND_BATCH => "CommandBatch",
        kind::HASH_REPORT => "HashReport",
        kind::HASH_MISMATCH => "HashMismatch",
        kind::RESYNC_REQUEST => "ResyncRequest",
        kind::SNAPSHOT_BEGIN => "SnapshotBegin",
        kind::SNAPSHOT_CHUNK => "SnapshotChunk",
        kind::SNAPSHOT_END => "SnapshotEnd",
        kind::ACK => "Ack",
        kind::TIME_CTRL => "TimeCtrl",
        kind::INVALIDATE => "Invalidate",
        kind::HELLO => "Hello",
        kind::WELCOME => "Welcome",
        kind::BYE => "Bye",
        _ => "Unknown",
    }
}

pub fn part_names(mask: u32) -> Vec<&'static str> {
    let mut v = Vec::new();
    for i in 0..N_PARTS {
        if mask & (1 << i) != 0 {
            v.push(PART_NAMES[i]);
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{PART_ROSTER, PART_TERRAIN};

    fn sample_msgs() -> Vec<Msg> {
        let parts: PartsHash = [
            Hash128([1u8; 16]),
            Hash128([2u8; 16]),
            Hash128([3u8; 16]),
            Hash128([4u8; 16]),
        ];
        let cmd = Command {
            seq: 42,
            commit_tick: 100,
            issuer: Issuer::Player(2),
            client_seq: 7,
            kind: CommandKind::Spawn {
                x: 3,
                y: 4,
                pop: 5,
                energy: 6,
            },
        };
        let cmd2 = Command {
            seq: 43,
            commit_tick: 100,
            issuer: Issuer::Host,
            client_seq: 1,
            kind: CommandKind::Nudge {
                unit: 9,
                dx: -1,
                dy: 1,
            },
        };
        vec![
            Msg::Intent(IntentEnvelope {
                client: 1,
                client_seq: 9,
                sent_tick: 50,
                epoch: 3,
                op: PlayerOp::SetCell {
                    x: 1,
                    y: 2,
                    value: 4,
                },
            }),
            Msg::Intent(IntentEnvelope {
                client: 0,
                client_seq: 1,
                sent_tick: 1,
                epoch: 3,
                op: PlayerOp::SetSpeed(10),
            }),
            Msg::IntentAck {
                client_seq: 9,
                seq: 42,
                commit_tick: 52,
                accepted: true,
            },
            Msg::RejectIntent {
                client_seq: 10,
                reason: reject::NOT_SEQUENCER,
            },
            Msg::CommandBatch {
                head: BatchHeader {
                    world_id: 77,
                    epoch: 3,
                    seq: 43,
                    prev_seq: 41,
                    commit_tick: 100,
                },
                cmds: vec![cmd, cmd2],
            },
            Msg::HashReport(HashReport {
                epoch: 3,
                tick: 400,
                world_hash: Hash128([9u8; 16]),
                parts: Some(parts),
            }),
            Msg::HashReport(HashReport {
                epoch: 3,
                tick: 800,
                world_hash: Hash128([8u8; 16]),
                parts: None,
            }),
            Msg::HashMismatch {
                tick: 400,
                expected: Hash128([9u8; 16]),
                got: Hash128([7u8; 16]),
                diff_mask: (1 << PART_ROSTER) | (1 << PART_TERRAIN),
            },
            Msg::ResyncRequest {
                last_good_tick: 350,
            },
            Msg::SnapshotBegin {
                transfer_id: 5,
                tick: 1000,
                seq: 900,
                total_bytes: 2048,
                hash: Hash128([5u8; 16]),
                chunk_count: 4,
                chunk_bytes: 512,
            },
            Msg::SnapshotChunk {
                transfer_id: 5,
                index: 2,
                data: vec![1, 2, 3, 4, 5],
            },
            Msg::SnapshotEnd {
                transfer_id: 5,
                hash: Hash128([5u8; 16]),
            },
            Msg::Ack {
                transfer_id: 5,
                tick: 1000,
                seq: 900,
            },
            Msg::TimeCtrl {
                paused: true,
                speed: 10,
                host_tick: 1234,
            },
            Msg::Invalidate {
                new_epoch: 4,
                reason: invalidate_reason::RESYNC,
                from_tick: 1234,
            },
            Msg::Hello {
                peer: 2,
                proto: 1,
                content_hash: [7u8; 8],
                rule_hash: [8u8; 8],
                last_tick: 10,
            },
            Msg::Welcome {
                peer: 2,
                epoch: 4,
                tick: 1234,
                delay: 2,
                hash_every: 50,
                world_hash: Hash128([6u8; 16]),
            },
            Msg::Bye { reason: reject::WORLD_FULL },
        ]
    }

    #[test]
    fn wire_roundtrip_all_messages() {
        for m in sample_msgs() {
            let bytes = encode(7, &m);
            let (ep, back) = decode(&bytes).unwrap_or_else(|e| panic!("decode {:?}: {}", m, e));
            assert_eq!(ep, 7);
            assert_eq!(back, m, "roundtrip mismatch for {:?}", m);
            assert_eq!(back.kind(), m.kind());
        }
    }

    #[test]
    fn wire_rejects_corruption_and_bad_frames() {
        let m = Msg::Intent(IntentEnvelope {
            client: 1,
            client_seq: 1,
            sent_tick: 0,
            epoch: 1,
            op: PlayerOp::Ping { cell: 3 },
        });
        let bytes = encode(1, &m);
        let mut bad = bytes.clone();
        bad[30] ^= 0xff;
        assert!(decode(&bad).is_err(), "checksum must catch corruption");
        let mut badmagic = bytes.clone();
        badmagic[0] = b'X';
        assert!(decode(&badmagic).is_err());
        let mut badver = bytes.clone();
        badver[4] = 99;
        assert!(decode(&badver).is_err());
        assert!(decode(&bytes[..bytes.len() - 1]).is_err());
        // 未知 kind 被拒绝
        let mut unk = bytes.clone();
        unk[6] = 250;
        // 重新计算 checksum 才能测试未知 kind 分支
        let n = unk.len();
        let sum = crate::world::hash_bytes(b"WBN1sum", &unk[..n - WBN_SUM_LEN]);
        unk[n - WBN_SUM_LEN..].copy_from_slice(&sum.0[..WBN_SUM_LEN]);
        assert!(decode(&unk).unwrap_err().contains("unknown msg kind"));
    }

    #[test]
    fn wire_header_layout_is_stable() {
        let m = Msg::Bye { reason: 1 };
        let b = encode(0x1122_3344_5566_7788, &m);
        assert_eq!(&b[..4], b"WBN1");
        assert_eq!(u16::from_le_bytes([b[4], b[5]]), WBN_VER);
        assert_eq!(u16::from_le_bytes([b[6], b[7]]), kind::BYE);
        assert_eq!(u64::from_le_bytes(b[10..18].try_into().unwrap()), 0x1122_3344_5566_7788);
        let payload_len = u32::from_le_bytes(b[18..22].try_into().unwrap()) as usize;
        assert_eq!(b.len(), WBN_HEADER_LEN + payload_len + WBN_SUM_LEN);
    }
}
