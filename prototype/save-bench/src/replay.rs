//! NWRP v1 回放原型：录制（初始快照 + 每 tick 命令 + 周期 StateHash + End）与校验。
//!
//! 记录格式（蓝图 12 §10.2 的最小实现）：
//! ```text
//! Header: magic "NWRP" | ver u16=1 | flags u16 | build_hash[32] | content_hash[32] |
//!         rule_hash[32] | generator_fp[32] | tick_hz u16 | dt_ms u16 | ticks_per_year u16 |
//!         seed u64 | start_tick u64 | world_id[16] | snap_len u32 | snap[WBSV] | header_hash[32]
//! Records: len u32 + payload { tick u64, seq u64, kind u8, body }
//!   kind=1 Cmd       : body = cmd_kind u8 + 8 B 参数
//!   kind=2 StateHash : body = world_hash[32] + parts(8×16 B)
//!   kind=3 Speed     : u8（仅观众节奏，不改变状态）
//!   kind=4 Pause     : u8
//!   kind=5 End       : end_tick u64 + final_hash[32]
//! ```
//! 本原型不实现 Keyframe / ExternalInput 记录（段 22 已随快照入档）；
//! 标 `[原型未迁移]`。命令生成脚本只在录制时读取世界（选合法目标/坐标），
//! 回放只读日志中的命令，因此“录制脚本不同”不影响回放确定性。

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::time::Instant;

use crate::blake3::{self, Hasher};
use crate::save::{self, LoadError, LoadOptions, NUM_PARTS, PART_NAMES};
use crate::world::*;

pub const NWRP_MAGIC: &[u8; 4] = b"NWRP";
pub const NWRP_VERSION: u16 = 1;

pub const REC_CMD: u8 = 1;
pub const REC_STATE_HASH: u8 = 2;
pub const REC_SPEED: u8 = 3;
pub const REC_PAUSE: u8 = 4;
pub const REC_END: u8 = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordKind {
    Cmd(Command),
    StateHash { hash: [u8; 32], parts: [[u8; 16]; NUM_PARTS] },
    Speed(u8),
    Pause(u8),
    End { end_tick: u64, final_hash: [u8; 32] },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub tick: u64,
    pub seq: u64,
    pub kind: RecordKind,
}

#[derive(Clone, Debug)]
pub struct ReplayFile {
    pub build_hash: [u8; 32],
    pub content_hash: [u8; 32],
    pub rule_hash: [u8; 32],
    pub generator_fp: [u8; 32],
    pub tick_hz: u16,
    pub dt_ms: u16,
    pub ticks_per_year: u16,
    pub seed: u64,
    pub start_tick: u64,
    pub world_id: [u8; 16],
    pub initial_snapshot: Vec<u8>,
    pub records: Vec<Record>,
}

pub fn build_hash() -> [u8; 32] {
    blake3::hash(b"save-bench-prototype-build-v1")
}

#[derive(Clone, Debug, Default)]
pub struct RecordStats {
    pub ticks: u64,
    pub commands: u64,
    pub hash_checks: u64,
    pub total_ms: f64,
    pub step_ms: f64,
    pub hash_ms: f64,
    pub snapshot_ms: f64,
}

#[derive(Clone, Debug, Default)]
pub struct VerifyOutcome {
    pub ticks: u64,
    pub commands: u64,
    pub hash_checks: u64,
    pub total_ms: f64,
    pub step_ms: f64,
    pub hash_ms: f64,
    pub final_hash: [u8; 32],
}

#[derive(Clone, Debug)]
pub struct Diverge {
    pub tick: u64,
    pub part: &'static str,
    pub got: [u8; 32],
    pub want: [u8; 32],
}

impl std::fmt::Display for Diverge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Diverge(tick={}, part={}, got={}, want={})",
            self.tick,
            self.part,
            &blake3::hex(&self.got)[..16],
            &blake3::hex(&self.want)[..16]
        )
    }
}

#[derive(Debug)]
pub enum VerifyError {
    Load(LoadError),
    BadReplay(String),
    Diverge(Diverge),
    Truncated,
}

impl std::fmt::Display for VerifyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VerifyError::Load(e) => write!(f, "Load({e})"),
            VerifyError::BadReplay(s) => write!(f, "BadReplay({s})"),
            VerifyError::Diverge(d) => write!(f, "{d}"),
            VerifyError::Truncated => write!(f, "Truncated"),
        }
    }
}

// ---------------------------------------------------------------------------
// 命令编码（固定 9 B：kind + 8 B 参数）
// ---------------------------------------------------------------------------
pub fn encode_cmd(c: &Command) -> [u8; 9] {
    let mut b = [0u8; 9];
    match c.kind {
        CmdKind::RaiseElev { x, y, radius, delta } => {
            b[0] = 0;
            b[1..3].copy_from_slice(&x.to_le_bytes());
            b[3..5].copy_from_slice(&y.to_le_bytes());
            b[5..7].copy_from_slice(&radius.to_le_bytes());
            b[7..9].copy_from_slice(&delta.to_le_bytes());
        }
        CmdKind::WaterFlood { x, y, radius, water } => {
            b[0] = 1;
            b[1..3].copy_from_slice(&x.to_le_bytes());
            b[3..5].copy_from_slice(&y.to_le_bytes());
            b[5..7].copy_from_slice(&radius.to_le_bytes());
            b[7] = water;
        }
        CmdKind::PaintBiome { x, y, radius, biome } => {
            b[0] = 2;
            b[1..3].copy_from_slice(&x.to_le_bytes());
            b[3..5].copy_from_slice(&y.to_le_bytes());
            b[5..7].copy_from_slice(&radius.to_le_bytes());
            b[7] = biome;
        }
        CmdKind::Spawn { x, y, kind } => {
            b[0] = 3;
            b[1..3].copy_from_slice(&x.to_le_bytes());
            b[3..5].copy_from_slice(&y.to_le_bytes());
            b[5..7].copy_from_slice(&kind.to_le_bytes());
        }
        CmdKind::Kill { target } => {
            b[0] = 4;
            b[1..9].copy_from_slice(&target.to_le_bytes());
        }
    }
    b
}

pub fn decode_cmd(b: &[u8]) -> Result<CmdKind, VerifyError> {
    if b.len() < 9 {
        return Err(VerifyError::BadReplay("cmd body length".into()));
    }
    let u16le = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
    Ok(match b[0] {
        0 => CmdKind::RaiseElev { x: u16le(1), y: u16le(3), radius: u16le(5), delta: i16::from_le_bytes([b[7], b[8]]) },
        1 => CmdKind::WaterFlood { x: u16le(1), y: u16le(3), radius: u16le(5), water: b[7] },
        2 => CmdKind::PaintBiome { x: u16le(1), y: u16le(3), radius: u16le(5), biome: b[7] },
        3 => CmdKind::Spawn { x: u16le(1), y: u16le(3), kind: u16le(5) },
        4 => CmdKind::Kill { target: u64::from_le_bytes(b[1..9].try_into().unwrap()) },
        _ => return Err(VerifyError::BadReplay("cmd kind".into())),
    })
}

// ---------------------------------------------------------------------------
// NWRP 序列化
// ---------------------------------------------------------------------------
impl ReplayFile {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(256 + self.initial_snapshot.len() + self.records.len() * 48);
        out.extend_from_slice(NWRP_MAGIC);
        out.extend_from_slice(&NWRP_VERSION.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&self.build_hash);
        out.extend_from_slice(&self.content_hash);
        out.extend_from_slice(&self.rule_hash);
        out.extend_from_slice(&self.generator_fp);
        out.extend_from_slice(&self.tick_hz.to_le_bytes());
        out.extend_from_slice(&self.dt_ms.to_le_bytes());
        out.extend_from_slice(&self.ticks_per_year.to_le_bytes());
        out.extend_from_slice(&self.seed.to_le_bytes());
        out.extend_from_slice(&self.start_tick.to_le_bytes());
        out.extend_from_slice(&self.world_id);
        out.extend_from_slice(&(self.initial_snapshot.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.initial_snapshot);
        let header_hash = blake3::hash(&out);
        out.extend_from_slice(&header_hash);
        for r in &self.records {
            let mut payload = Vec::with_capacity(24);
            payload.extend_from_slice(&r.tick.to_le_bytes());
            payload.extend_from_slice(&r.seq.to_le_bytes());
            match &r.kind {
                RecordKind::Cmd(c) => {
                    payload.push(REC_CMD);
                    payload.extend_from_slice(&encode_cmd(c));
                }
                RecordKind::StateHash { hash, parts } => {
                    payload.push(REC_STATE_HASH);
                    payload.extend_from_slice(hash);
                    for p in parts {
                        payload.extend_from_slice(p);
                    }
                }
                RecordKind::Speed(s) => {
                    payload.push(REC_SPEED);
                    payload.push(*s);
                }
                RecordKind::Pause(s) => {
                    payload.push(REC_PAUSE);
                    payload.push(*s);
                }
                RecordKind::End { end_tick, final_hash } => {
                    payload.push(REC_END);
                    payload.extend_from_slice(&end_tick.to_le_bytes());
                    payload.extend_from_slice(final_hash);
                }
            }
            out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
            out.extend_from_slice(&payload);
        }
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<ReplayFile, VerifyError> {
        if bytes.len() < 4 + 2 + 2 + 32 * 4 + 6 + 8 + 8 + 16 + 4 + 32 {
            return Err(VerifyError::BadReplay("truncated header".into()));
        }
        if &bytes[0..4] != NWRP_MAGIC {
            return Err(VerifyError::BadReplay("bad magic".into()));
        }
        let ver = u16::from_le_bytes([bytes[4], bytes[5]]);
        if ver != NWRP_VERSION {
            return Err(VerifyError::BadReplay(format!("unsupported version {ver}")));
        }
        let mut p = 8usize;
        let take = |p: &mut usize, n: usize| -> Result<&[u8], VerifyError> {
            if *p + n > bytes.len() {
                return Err(VerifyError::BadReplay("truncated".into()));
            }
            let s = &bytes[*p..*p + n];
            *p += n;
            Ok(s)
        };
        let build_hash: [u8; 32] = take(&mut p, 32)?.try_into().unwrap();
        let content_hash: [u8; 32] = take(&mut p, 32)?.try_into().unwrap();
        let rule_hash: [u8; 32] = take(&mut p, 32)?.try_into().unwrap();
        let generator_fp: [u8; 32] = take(&mut p, 32)?.try_into().unwrap();
        let tick_hz = u16::from_le_bytes(take(&mut p, 2)?.try_into().unwrap());
        let dt_ms = u16::from_le_bytes(take(&mut p, 2)?.try_into().unwrap());
        let ticks_per_year = u16::from_le_bytes(take(&mut p, 2)?.try_into().unwrap());
        let seed = u64::from_le_bytes(take(&mut p, 8)?.try_into().unwrap());
        let start_tick = u64::from_le_bytes(take(&mut p, 8)?.try_into().unwrap());
        let world_id: [u8; 16] = take(&mut p, 16)?.try_into().unwrap();
        let snap_len = u32::from_le_bytes(take(&mut p, 4)?.try_into().unwrap()) as usize;
        let snap = take(&mut p, snap_len)?.to_vec();
        let header_hash: [u8; 32] = take(&mut p, 32)?.try_into().unwrap();
        let got = blake3::hash(&bytes[..p - 32]);
        if got != header_hash {
            return Err(VerifyError::BadReplay("header_hash mismatch".into()));
        }
        let mut records = Vec::new();
        while p < bytes.len() {
            if p + 4 > bytes.len() {
                return Err(VerifyError::BadReplay("truncated record len".into()));
            }
            let len = u32::from_le_bytes(bytes[p..p + 4].try_into().unwrap()) as usize;
            p += 4;
            if p + len > bytes.len() {
                return Err(VerifyError::BadReplay("truncated record".into()));
            }
            let payload = &bytes[p..p + len];
            p += len;
            if payload.len() < 17 {
                return Err(VerifyError::BadReplay("short record".into()));
            }
            let tick = u64::from_le_bytes(payload[0..8].try_into().unwrap());
            let seq = u64::from_le_bytes(payload[8..16].try_into().unwrap());
            let kind = payload[16];
            let body = &payload[17..];
            let kind = match kind {
                REC_CMD => {
                    if body.len() != 9 {
                        return Err(VerifyError::BadReplay("cmd record len".into()));
                    }
                    RecordKind::Cmd(Command { seq, tick, kind: decode_cmd(body)? })
                }
                REC_STATE_HASH => {
                    if body.len() != 32 + NUM_PARTS * 16 {
                        return Err(VerifyError::BadReplay("statehash record len".into()));
                    }
                    let hash: [u8; 32] = body[..32].try_into().unwrap();
                    let mut parts = [[0u8; 16]; NUM_PARTS];
                    for i in 0..NUM_PARTS {
                        parts[i].copy_from_slice(&body[32 + i * 16..32 + (i + 1) * 16]);
                    }
                    RecordKind::StateHash { hash, parts }
                }
                REC_SPEED => RecordKind::Speed(*body.first().ok_or_else(|| VerifyError::BadReplay("speed len".into()))?),
                REC_PAUSE => RecordKind::Pause(*body.first().ok_or_else(|| VerifyError::BadReplay("pause len".into()))?),
                REC_END => {
                    if body.len() != 40 {
                        return Err(VerifyError::BadReplay("end record len".into()));
                    }
                    let end_tick = u64::from_le_bytes(body[0..8].try_into().unwrap());
                    let final_hash: [u8; 32] = body[8..40].try_into().unwrap();
                    RecordKind::End { end_tick, final_hash }
                }
                _ => return Err(VerifyError::BadReplay(format!("unknown record kind {kind}"))),
            };
            records.push(Record { tick, seq, kind });
        }
        Ok(ReplayFile {
            build_hash,
            content_hash,
            rule_hash,
            generator_fp,
            tick_hz,
            dt_ms,
            ticks_per_year,
            seed,
            start_tick,
            world_id,
            initial_snapshot: snap,
            records,
        })
    }
}

// ---------------------------------------------------------------------------
// 命令生成（仅录制期使用；独立 RNG，不读世界 RNG）
// ---------------------------------------------------------------------------
fn gen_commands(sim: &World, rng: &mut crate::rng::SplitMix64, tick: u64, next_seq: &mut u64) -> Vec<Command> {
    let mut out = Vec::new();
    if tick % 16 != 0 {
        return out;
    }
    let n = 1 + rng.range(2) as usize; // 1..=2 条
    let w = sim.terrain.w as u32;
    let h = sim.terrain.h as u32;
    for _ in 0..n {
        let r = rng.next_u64();
        let x = (r % w as u64) as u16;
        let y = ((r >> 16) % h as u64) as u16;
        let pick = (r >> 32) % 100;
        let kind = if pick < 25 {
            let radius = 3 + ((r >> 40) % 10) as u16;
            let delta = (((r >> 48) % 601) as i32 - 300) as i16;
            CmdKind::RaiseElev { x, y, radius, delta }
        } else if pick < 45 {
            let radius = 2 + ((r >> 40) % 7) as u16;
            let water = 5 + ((r >> 48) % 36) as u8;
            CmdKind::WaterFlood { x, y, radius, water }
        } else if pick < 62 {
            let radius = 2 + ((r >> 40) % 7) as u16;
            let biome = 1 + ((r >> 48) % 25) as u8;
            CmdKind::PaintBiome { x, y, radius, biome }
        } else if pick < 82 || sim.entities.is_empty() {
            let kind = 1 + ((r >> 40) % 8) as u16;
            CmdKind::Spawn { x, y, kind }
        } else {
            let idx = ((r >> 40) as usize) % sim.entities.len();
            CmdKind::Kill { target: sim.entities[idx].id }
        };
        let seq = *next_seq;
        *next_seq += 1;
        out.push(Command { seq, tick, kind });
    }
    out
}

// ---------------------------------------------------------------------------
// 录制
// ---------------------------------------------------------------------------
pub fn record_run(sim: &mut World, ticks: u64, cmd_seed: u64, hash_every: u64, domain: &[u8]) -> (ReplayFile, RecordStats) {
    let t_all = Instant::now();
    let t0 = Instant::now();
    let snapshot = save::save_to_bytes(sim, b"");
    let snapshot_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let mut records: Vec<Record> = Vec::with_capacity((ticks / 16) as usize * 3 + (ticks / hash_every.max(1)) as usize + 2);
    let mut cmd_rng = crate::rng::SplitMix64::new(cmd_seed);
    let mut next_seq = sim.seq + 1;
    let mut commands = 0u64;
    let mut hash_checks = 0u64;
    let mut step_ns = 0u128;
    let mut hash_ns = 0u128;
    let hash_every = hash_every.max(1);
    for t in 0..ticks {
        let cmds = gen_commands(sim, &mut cmd_rng, t, &mut next_seq);
        for c in &cmds {
            records.push(Record { tick: c.tick, seq: c.seq, kind: RecordKind::Cmd(*c) });
            commands += 1;
        }
        let s0 = Instant::now();
        sim.step(&cmds);
        step_ns += s0.elapsed().as_nanos();
        if (t + 1) % hash_every == 0 {
            let h0 = Instant::now();
            let hash = save::world_hash(sim, domain);
            let parts = save::world_parts(sim);
            hash_ns += h0.elapsed().as_nanos();
            records.push(Record { tick: t + 1, seq: 0, kind: RecordKind::StateHash { hash, parts } });
            hash_checks += 1;
        }
    }
    let final_hash = save::world_hash(sim, domain);
    records.push(Record { tick: sim.tick, seq: 0, kind: RecordKind::End { end_tick: sim.tick, final_hash } });
    let file = ReplayFile {
        build_hash: build_hash(),
        content_hash: sim.content_hash,
        rule_hash: sim.rule_hash,
        generator_fp: sim.generator_fp,
        tick_hz: 10,
        dt_ms: 100,
        ticks_per_year: 400,
        seed: sim.world_seed,
        start_tick: 0,
        world_id: sim.world_id,
        initial_snapshot: snapshot,
        records,
    };
    let stats = RecordStats {
        ticks,
        commands,
        hash_checks,
        total_ms: t_all.elapsed().as_secs_f64() * 1000.0,
        step_ms: step_ns as f64 / 1e6,
        hash_ms: hash_ns as f64 / 1e6,
        snapshot_ms,
    };
    (file, stats)
}

// ---------------------------------------------------------------------------
// 校验 / 回放
// ---------------------------------------------------------------------------
pub fn verify_replay(r: &ReplayFile) -> Result<VerifyOutcome, VerifyError> {
    let t_all = Instant::now();
    // 头部指纹门禁（蓝图 §7.5 / §10.2 拒绝策略）
    if r.build_hash != build_hash() {
        return Err(VerifyError::BadReplay("build_hash mismatch".into()));
    }
    let opts = LoadOptions {
        expected_world_id: Some(r.world_id),
        expect_rule_hash: Some(r.rule_hash),
        expect_content_hash: Some(r.content_hash),
        allow_mismatch: false,
    };
    let loaded = save::load_bytes(&r.initial_snapshot, &opts).map_err(VerifyError::Load)?;
    let mut sim = loaded.world;
    if sim.tick != r.start_tick {
        return Err(VerifyError::BadReplay(format!("snapshot tick {} != start_tick {}", sim.tick, r.start_tick)));
    }
    if sim.world_seed != r.seed {
        return Err(VerifyError::BadReplay("snapshot seed != header seed".into()));
    }
    let mut pending: BTreeMap<u64, Vec<Command>> = BTreeMap::new();
    let mut step_ns = 0u128;
    let mut hash_ns = 0u128;
    let mut hash_checks = 0u64;
    let mut commands = 0u64;
    let mut saw_end = false;
    let mut final_hash = [0u8; 32];

    let advance_to = |sim: &mut World, target: u64, pending: &mut BTreeMap<u64, Vec<Command>>, step_ns: &mut u128| {
        while sim.tick < target {
            let cmds = pending.remove(&sim.tick).unwrap_or_default();
            let t0 = Instant::now();
            sim.step(&cmds);
            *step_ns += t0.elapsed().as_nanos();
        }
    };

    for rec in &r.records {
        match &rec.kind {
            RecordKind::Cmd(c) => {
                if rec.tick < sim.tick {
                    return Err(VerifyError::BadReplay(format!("late command tick {} < sim.tick {}", rec.tick, sim.tick)));
                }
                pending.entry(rec.tick).or_default().push(*c);
                commands += 1;
            }
            RecordKind::StateHash { hash, parts } => {
                if rec.tick < sim.tick {
                    return Err(VerifyError::BadReplay("statehash tick backwards".into()));
                }
                advance_to(&mut sim, rec.tick, &mut pending, &mut step_ns);
                let h0 = Instant::now();
                let got = save::world_hash(&sim, b"sim");
                let got_parts = if got != *hash { Some(save::world_parts(&sim)) } else { None };
                hash_ns += h0.elapsed().as_nanos();
                hash_checks += 1;
                if got != *hash {
                    let gp = got_parts.unwrap();
                    let mut part_name = "unknown";
                    for i in 0..NUM_PARTS {
                        if gp[i] != parts[i] {
                            part_name = PART_NAMES[i];
                            break;
                        }
                    }
                    return Err(VerifyError::Diverge(Diverge { tick: rec.tick, part: part_name, got, want: *hash }));
                }
            }
            RecordKind::End { end_tick, final_hash: want } => {
                advance_to(&mut sim, *end_tick, &mut pending, &mut step_ns);
                let h0 = Instant::now();
                let got = save::world_hash(&sim, b"sim");
                hash_ns += h0.elapsed().as_nanos();
                hash_checks += 1;
                if got != *want {
                    let gp = save::world_parts(&sim);
                    let mut part_name = "unknown";
                    for i in 0..NUM_PARTS {
                        if gp[i] != save::world_parts(&sim)[i] {
                            part_name = PART_NAMES[i];
                        }
                    }
                    return Err(VerifyError::Diverge(Diverge { tick: *end_tick, part: part_name, got, want: *want }));
                }
                final_hash = got;
                saw_end = true;
            }
            RecordKind::Speed(_) | RecordKind::Pause(_) => { /* 仅观众节奏，不改变状态 */ }
        }
    }
    if !saw_end {
        return Err(VerifyError::Truncated);
    }
    Ok(VerifyOutcome {
        ticks: sim.tick - r.start_tick,
        commands,
        hash_checks,
        total_ms: t_all.elapsed().as_secs_f64() * 1000.0,
        step_ms: step_ns as f64 / 1e6,
        hash_ms: hash_ns as f64 / 1e6,
        final_hash,
    })
}

/// 找到第一条命令记录并翻转其参数（测试/演示失步检测用）。
pub fn tamper_first_command(r: &mut ReplayFile) -> Option<u64> {
    for rec in r.records.iter_mut() {
        if let RecordKind::Cmd(c) = &mut rec.kind {
            match &mut c.kind {
                CmdKind::RaiseElev { delta, .. } => *delta = delta.wrapping_add(1),
                CmdKind::WaterFlood { water, .. } => *water = water.wrapping_add(1),
                CmdKind::PaintBiome { biome, .. } => *biome = biome.wrapping_add(1),
                CmdKind::Spawn { kind, .. } => *kind = kind.wrapping_add(1),
                CmdKind::Kill { target } => *target = target.wrapping_add(1),
            }
            return Some(rec.tick);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny() -> World {
        World::synthetic(256, 256, 600, 77)
    }

    #[test]
    fn replay_roundtrip_and_verify() {
        let mut sim = tiny();
        let (file, st) = record_run(&mut sim, 300, 9001, 50, b"sim");
        assert!(st.commands > 10, "commands={}", st.commands);
        assert_eq!(st.hash_checks, 6);
        let bytes = file.to_bytes();
        let parsed = ReplayFile::from_bytes(&bytes).expect("parse nwrp");
        assert_eq!(parsed.records.len(), file.records.len());
        let out = verify_replay(&parsed).expect("verify ok");
        assert_eq!(out.ticks, 300);
        assert_eq!(out.final_hash, save::world_hash(&sim, b"sim"));
        assert_eq!(out.hash_checks, 7); // 6 个周期 + End
        // 确定性：同种子同命令脚本再录一次 → 最终哈希相同
        let mut sim2 = tiny();
        let (file2, _) = record_run(&mut sim2, 300, 9001, 50, b"sim");
        assert_eq!(save::world_hash(&sim2, b"sim"), out.final_hash);
        assert_eq!(file2.records.len(), file.records.len());
    }

    #[test]
    fn replay_tamper_command_reports_first_checkpoint() {
        let mut sim = tiny();
        let (file, _) = record_run(&mut sim, 300, 4242, 50, b"sim");
        let mut bad = file.clone();
        let cmd_tick = tamper_first_command(&mut bad).expect("has cmd");
        assert!(cmd_tick < 50);
        let e = verify_replay(&bad).expect_err("must diverge");
        match e {
            VerifyError::Diverge(d) => {
                assert_eq!(d.tick, 50, "first checkpoint after tampered command tick {cmd_tick}");
                assert_ne!(d.got, d.want);
                assert!(PART_NAMES.contains(&d.part), "part={}", d.part);
            }
            other => panic!("expected diverge, got {other}"),
        }
    }

    #[test]
    fn replay_tamper_snapshot_and_truncation() {
        let mut sim = tiny();
        let (file, _) = record_run(&mut sim, 120, 555, 40, b"sim");
        // 篡改初始快照里的一个地形字节后重新存快照（世界 ID/指纹不变）
        let mut w2 = save::load_bytes(&file.initial_snapshot, &LoadOptions::default()).unwrap().world;
        w2.terrain.set(5, 5, P_BIOME, 7);
        let mut bad = file.clone();
        bad.initial_snapshot = save::save_to_bytes(&w2, b"");
        let e = verify_replay(&bad).expect_err("must diverge");
        match e {
            VerifyError::Diverge(d) => assert_eq!(d.tick, 40),
            other => panic!("expected diverge, got {other}"),
        }
        // 去掉 End 记录 → Truncated
        let mut trunc = file.clone();
        trunc.records.pop();
        assert!(matches!(verify_replay(&trunc), Err(VerifyError::Truncated)));
        // 头部哈希损坏 → BadReplay
        let mut bytes = file.to_bytes();
        let idx = 4 + 2 + 2 + 32; // content_hash 首字节
        bytes[idx] ^= 1;
        assert!(matches!(ReplayFile::from_bytes(&bytes), Err(VerifyError::BadReplay(_))));
        // 内容指纹不符 → 拒绝
        let mut wrong = file.clone();
        wrong.content_hash[0] ^= 1;
        assert!(matches!(verify_replay(&wrong), Err(VerifyError::Load(_))));
        // 截断末尾
        let bytes = file.to_bytes();
        assert!(ReplayFile::from_bytes(&bytes[..bytes.len() - 5]).is_err());
    }

    #[test]
    fn replay_speed_pause_records_ignored() {
        let mut sim = tiny();
        let (mut file, _) = record_run(&mut sim, 80, 1, 40, b"sim");
        // 插入 Speed/Pause 记录（仅观众节奏）
        let mut recs = Vec::new();
        for (i, r) in file.records.into_iter().enumerate() {
            if i == 0 {
                recs.push(Record { tick: 0, seq: 0, kind: RecordKind::Speed(10) });
                recs.push(Record { tick: 0, seq: 0, kind: RecordKind::Pause(1) });
                recs.push(Record { tick: 0, seq: 0, kind: RecordKind::Pause(0) });
            }
            recs.push(r);
        }
        file.records = recs;
        let bytes = file.to_bytes();
        let parsed = ReplayFile::from_bytes(&bytes).unwrap();
        assert!(verify_replay(&parsed).is_ok());
    }
}
