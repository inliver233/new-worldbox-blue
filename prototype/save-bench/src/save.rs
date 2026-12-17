//! WBSV 分段存档容器（原型）+ `world_hash` + 地形 RLE + v0→v1 迁移。
//!
//! 容器布局按蓝图 12 章 §6.1 / R0 v0.2 `C-03/SAVE-00..22`：
//! ```text
//! 0   4   magic "WBSV"
//! 4   2   format_major (u16)
//! 6   2   format_minor (u16)
//! 8   4   flags (u32; bit2=含 meta JSON；其余保留 0)
//! 12  32  generator_fp
//! 44  4   meta_len (u32)
//! 48  2   section_count (u16)
//! 50  ... TOC 条目 ×N（id:u8, version:u16, flags:u32, offset:u64, raw_len:u64, section_hash:[u8;32] = 55 B）
//! ...     meta JSON 字节
//! ...     段体（按段号升序；offset 为文件绝对偏移）
//! 尾  32  file_hash = blake3(文件头+TOC+meta+全部段体)
//! 尾  8   file_len (u64，含 footer 自身)
//! ```
//!
//! 与蓝图 12 §6.1 的差异（原型简化，均记录在 README/INBOX）：
//! 1. 段 1 `header_toc` 的段体只放 `format_major/minor/flags/generator_fp/meta_len/meta`
//!    （TOC 本身在文件头，避免“段 1 哈希覆盖含自身哈希的 TOC”的循环）。
//! 2. 哈希用自写标量 BLAKE3（见 `blake3.rs`）；真实实现用 `blake3` crate（SIMD/多线程）。
//! 3. 无 zstd/lz4 容器级压缩；18A 地形在段内按 64×64 块、16 字节平面做 RLE（见 §6.3）。
//! 4. `world_hash` 对热层哈希**原始规范平面字节**（与蓝图“归一化 RLE 字节”覆盖语义相同，
//!    但省去每次哈希时的 RLE 编码；同语义必同字节）。
//! 5. 旧档迁移 `migrate_v0_to_v1` 用简化 v0 容器（同头/TOC，major=0，旧段号 0..19 无 20–22），
//!    真实 v0-draft12 为固定段序无 TOC（见 §7.4）—— 标 `[原型未迁移]`。

#![allow(dead_code)]

use std::collections::{BTreeMap, VecDeque};
use std::fmt;

use crate::blake3::{self, Hasher};
use crate::rng::Xoshiro256;
use crate::world::*;

pub const FORMAT_MAJOR: u16 = 1;
pub const FORMAT_MINOR: u16 = 0;
pub const TOC_ENTRY_BYTES: usize = 55;
pub const HEADER_FIXED_BYTES: usize = 50;
pub const FOOTER_BYTES: usize = 40;
pub const MAX_SECTION_RAW: u64 = 256 * 1024 * 1024;
pub const NUM_SECTIONS: u8 = 23;

pub const SEC_MAGIC: u8 = 0;
pub const SEC_HEADER: u8 = 1;
pub const SEC_WORLD_ID: u8 = 2;
pub const SEC_RULE_HASH: u8 = 3;
pub const SEC_DATA_HASH: u8 = 4;
pub const SEC_CLOCK: u8 = 5;
pub const SEC_HIGHWATER: u8 = 6;
pub const SEC_ROSTER: u8 = 7;
pub const SEC_KIN: u8 = 8;
pub const SEC_CUSTODY: u8 = 9;
pub const SEC_CHUNKS: u8 = 10;
pub const SEC_JOBS: u8 = 11;
pub const SEC_BELIEFS: u8 = 12;
pub const SEC_OUTBOX: u8 = 13;
pub const SEC_FACTS: u8 = 14;
pub const SEC_TRANSPORT: u8 = 15;
pub const SEC_WORLD_STATE: u8 = 16;
pub const SEC_MODS: u8 = 17;
pub const SEC_TERRAIN: u8 = 18;
pub const SEC_PATCHES: u8 = 19;
pub const SEC_MOD_DATA: u8 = 20;
pub const SEC_NARRATIVE: u8 = 21;
pub const SEC_EXTERNAL: u8 = 22;

pub fn section_name(id: u8) -> &'static str {
    match id {
        0 => "magic",
        1 => "header_toc",
        2 => "world_id",
        3 => "rule_hash",
        4 => "data_hash",
        5 => "clock_rng_root",
        6 => "id_highwater",
        7 => "roster",
        8 => "kin_edges",
        9 => "custody_reservations",
        10 => "chunks_state",
        11 => "jobs_ops",
        12 => "beliefs",
        13 => "outbox",
        14 => "facts",
        15 => "transport",
        16 => "world_state",
        17 => "mods",
        18 => "terrain",
        19 => "patches",
        20 => "mod_data",
        21 => "narrative_log",
        22 => "external_inputs",
        _ => "unknown",
    }
}

// ---------------------------------------------------------------------------
// 错误与加载选项
// ---------------------------------------------------------------------------
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InvalidKind {
    BadMagic,
    BadHeader,
    BadToc,
    MissingSection(u8),
    Truncated,
    BadRle,
    BadSection0,
    BadCount,
    DuplicateOrUnsortedId,
    OutOfRange,
    HighwaterViolation,
    FutureTick,
    WarmMismatch,
    RuleHashMismatch,
    ContentHashMismatch,
    WorldIdMismatch,
}

#[derive(Debug)]
pub enum LoadError {
    UnsupportedVersion(u16, u16),
    ChecksumMismatch { got: [u8; 32], want: [u8; 32] },
    DecodeLimit { section: &'static str, declared: u64, actual: u64 },
    Invalid(InvalidKind),
    LedgerMismatch(String),
    MigrationFailed(String),
    Io(std::io::Error),
}

impl PartialEq for LoadError {
    fn eq(&self, other: &Self) -> bool {
        use LoadError::*;
        match (self, other) {
            (UnsupportedVersion(a, b), UnsupportedVersion(c, d)) => a == c && b == d,
            (ChecksumMismatch { got: g1, want: w1 }, ChecksumMismatch { got: g2, want: w2 }) => g1 == g2 && w1 == w2,
            (DecodeLimit { section: s1, declared: d1, actual: a1 }, DecodeLimit { section: s2, declared: d2, actual: a2 }) => {
                s1 == s2 && d1 == d2 && a1 == a2
            }
            (Invalid(x), Invalid(y)) => x == y,
            (LedgerMismatch(x), LedgerMismatch(y)) => x == y,
            (MigrationFailed(x), MigrationFailed(y)) => x == y,
            (Io(x), Io(y)) => x.kind() == y.kind(),
            _ => false,
        }
    }
}

impl LoadError {
    /// 错误码（供测试/日志/取证；对应蓝图 12 §7.1 的 LoadError 8 种）。
    pub fn code(&self) -> &'static str {
        match self {
            LoadError::UnsupportedVersion(_, _) => "UnsupportedVersion",
            LoadError::ChecksumMismatch { .. } => "ChecksumMismatch",
            LoadError::DecodeLimit { .. } => "DecodeLimit",
            LoadError::Invalid(_) => "Invalid",
            LoadError::LedgerMismatch(_) => "LedgerMismatch",
            LoadError::MigrationFailed(_) => "MigrationFailed",
            LoadError::Io(_) => "Io",
        }
    }
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::UnsupportedVersion(a, b) => write!(f, "UnsupportedVersion({a}.{b})"),
            LoadError::ChecksumMismatch { got, want } => {
                write!(f, "ChecksumMismatch(got={}, want={})", &blake3::hex(got)[..16], &blake3::hex(want)[..16])
            }
            LoadError::DecodeLimit { section, declared, actual } => {
                write!(f, "DecodeLimit(section={section}, declared={declared}, actual={actual})")
            }
            LoadError::Invalid(k) => write!(f, "Invalid({k:?})"),
            LoadError::LedgerMismatch(s) => write!(f, "LedgerMismatch({s})"),
            LoadError::MigrationFailed(s) => write!(f, "MigrationFailed({s})"),
            LoadError::Io(e) => write!(f, "Io({e})"),
        }
    }
}

impl std::error::Error for LoadError {}

impl From<std::io::Error> for LoadError {
    fn from(e: std::io::Error) -> Self {
        LoadError::Io(e)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Assumption {
    MissingField { section: &'static str, field: &'static str },
    PresumedBiography(u64),
    DefaultedLaw(&'static str),
    DerivedFromPopulation(&'static str),
}

impl fmt::Display for Assumption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Assumption::MissingField { section, field } => write!(f, "MissingField({section}.{field})"),
            Assumption::PresumedBiography(id) => write!(f, "PresumedBiography({id})"),
            Assumption::DefaultedLaw(l) => write!(f, "DefaultedLaw({l})"),
            Assumption::DerivedFromPopulation(s) => write!(f, "DerivedFromPopulation({s})"),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct LoadOptions {
    pub expected_world_id: Option<[u8; 16]>,
    pub expect_rule_hash: Option<[u8; 32]>,
    pub expect_content_hash: Option<[u8; 32]>,
    /// 允许 rule/content 不符（蓝图 §7.5 的“仅提示/禁回放”档）；默认严格拒绝。
    pub allow_mismatch: bool,
}

pub struct Loaded {
    pub world: World,
    pub world_id: [u8; 16],
    pub assumed: Vec<Assumption>,
    pub from: (u16, u16),
}

// ---------------------------------------------------------------------------
// 读写游标
// ---------------------------------------------------------------------------
struct Wr {
    buf: Vec<u8>,
}

impl Wr {
    fn new() -> Self {
        Wr { buf: Vec::new() }
    }
    fn with_cap(n: usize) -> Self {
        Wr { buf: Vec::with_capacity(n) }
    }
    #[inline]
    fn u8(&mut self, v: u8) {
        self.buf.push(v);
    }
    #[inline]
    fn u16(&mut self, v: u16) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    #[inline]
    fn u32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    #[inline]
    fn u64(&mut self, v: u64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    #[inline]
    fn i16(&mut self, v: i16) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    #[inline]
    fn i32(&mut self, v: i32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    #[inline]
    fn bytes(&mut self, b: &[u8]) {
        self.buf.extend_from_slice(b);
    }
    fn into_vec(self) -> Vec<u8> {
        self.buf
    }
}

struct Rd<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Rd<'a> {
    fn new(data: &'a [u8]) -> Self {
        Rd { data, pos: 0 }
    }
    #[inline]
    fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }
    #[inline]
    fn take(&mut self, n: usize) -> Result<&'a [u8], LoadError> {
        if self.pos + n > self.data.len() {
            return Err(LoadError::Invalid(InvalidKind::Truncated));
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
    #[inline]
    fn u8(&mut self) -> Result<u8, LoadError> {
        Ok(self.take(1)?[0])
    }
    #[inline]
    fn u16(&mut self) -> Result<u16, LoadError> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }
    #[inline]
    fn u32(&mut self) -> Result<u32, LoadError> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    #[inline]
    fn u64(&mut self) -> Result<u64, LoadError> {
        let b = self.take(8)?;
        Ok(u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
    }
    #[inline]
    fn i16(&mut self) -> Result<i16, LoadError> {
        Ok(self.u16()? as i16)
    }
    #[inline]
    fn i32(&mut self) -> Result<i32, LoadError> {
        Ok(self.u32()? as i32)
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N], LoadError> {
        let b = self.take(N)?;
        let mut out = [0u8; N];
        out.copy_from_slice(b);
        Ok(out)
    }
    fn count(&mut self, elem_min: usize, section: &'static str) -> Result<usize, LoadError> {
        let c = self.u32()? as usize;
        let need = (c as u64).saturating_mul(elem_min as u64);
        if need > self.remaining() as u64 {
            return Err(LoadError::DecodeLimit { section, declared: c as u64, actual: self.remaining() as u64 });
        }
        Ok(c)
    }
    fn finish(&self, section: &'static str) -> Result<(), LoadError> {
        if self.pos != self.data.len() {
            return Err(LoadError::DecodeLimit {
                section,
                declared: self.data.len() as u64,
                actual: self.pos as u64,
            });
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// 记录编码（固定长度；同时被段编码与 world_hash 使用，保证“同语义同字节”）
// ---------------------------------------------------------------------------
pub fn encode_entities(entities: &[Entity]) -> Vec<u8> {
    let mut w = Wr::with_cap(4 + entities.len() * Entity::BYTES);
    w.u32(entities.len() as u32);
    for e in entities {
        w.u64(e.id);
        w.u16(e.x);
        w.u16(e.y);
        w.u16(e.kind);
        w.u16(e.flags);
        w.u16(e.hp);
        w.u16(e.hunger);
        w.u16(e.stamina);
        w.i16(e.morale);
        w.u16(e.age);
        w.u16(e.carry);
        w.u16(e.reserved);
        w.u16(e.pad);
        w.u64(e.target);
        w.u64(e.home);
        w.u64(e.job);
        w.u64(e.extra);
    }
    w.into_vec()
}

fn decode_entities(rd: &mut Rd, highwater: &[u64; NUM_ID_DOMAINS]) -> Result<Vec<Entity>, LoadError> {
    let n = rd.count(Entity::BYTES, "roster")?;
    let mut out = Vec::with_capacity(n);
    let mut prev = 0u64;
    for _ in 0..n {
        let id = rd.u64()?;
        if id == 0 || id <= prev {
            return Err(LoadError::Invalid(InvalidKind::DuplicateOrUnsortedId));
        }
        prev = id;
        let x = rd.u16()?;
        let y = rd.u16()?;
        let kind = rd.u16()?;
        let flags = rd.u16()?;
        let hp = rd.u16()?;
        let hunger = rd.u16()?;
        let stamina = rd.u16()?;
        let morale = rd.i16()?;
        let age = rd.u16()?;
        let carry = rd.u16()?;
        let reserved = rd.u16()?;
        let pad = rd.u16()?;
        let target = rd.u64()?;
        let home = rd.u64()?;
        let job = rd.u64()?;
        let extra = rd.u64()?;
        if id > highwater[DOM_PERSON] {
            return Err(LoadError::Invalid(InvalidKind::HighwaterViolation));
        }
        out.push(Entity { id, x, y, kind, flags, hp, hunger, stamina, morale, age, carry, reserved, pad, target, home, job, extra });
    }
    rd.finish("roster")?;
    Ok(out)
}

fn encode_kin(edges: &[KinEdge]) -> Vec<u8> {
    let mut w = Wr::with_cap(4 + edges.len() * 20);
    w.u32(edges.len() as u32);
    for e in edges {
        w.u64(e.a);
        w.u64(e.b);
        w.u16(e.kind);
        w.u16(e.flags);
    }
    w.into_vec()
}

fn decode_kin(rd: &mut Rd, highwater: &[u64; NUM_ID_DOMAINS]) -> Result<Vec<KinEdge>, LoadError> {
    let n = rd.count(20, "kin_edges")?;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let a = rd.u64()?;
        let b = rd.u64()?;
        let kind = rd.u16()?;
        let flags = rd.u16()?;
        if a == 0 || a >= b || b > highwater[DOM_PERSON] {
            return Err(LoadError::Invalid(InvalidKind::OutOfRange));
        }
        out.push(KinEdge { a, b, kind, flags });
    }
    rd.finish("kin_edges")?;
    Ok(out)
}

fn encode_items(items: &[Item], reservations: &[Reservation]) -> Vec<u8> {
    let mut w = Wr::with_cap(8 + items.len() * 30 + reservations.len() * 24);
    w.u32(items.len() as u32);
    for it in items {
        w.u64(it.id);
        w.u64(it.owner);
        w.u16(it.kind);
        w.u16(it.x);
        w.u16(it.y);
        w.u32(it.qty);
        w.u32(it.flags);
    }
    w.u32(reservations.len() as u32);
    for r in reservations {
        w.u64(r.item_id);
        w.u64(r.owner);
        w.u8(r.kind);
        w.u8(r.flags);
        w.u32(r.ttl);
        w.u16(r.pad);
    }
    w.into_vec()
}

fn decode_items(rd: &mut Rd, highwater: &[u64; NUM_ID_DOMAINS]) -> Result<(Vec<Item>, Vec<Reservation>), LoadError> {
    let n = rd.count(30, "custody_reservations")?;
    let mut items = Vec::with_capacity(n);
    let mut prev = 0u64;
    for _ in 0..n {
        let id = rd.u64()?;
        if id == 0 || id <= prev || id > highwater[DOM_ITEM] {
            return Err(LoadError::Invalid(InvalidKind::DuplicateOrUnsortedId));
        }
        prev = id;
        let owner = rd.u64()?;
        let kind = rd.u16()?;
        let x = rd.u16()?;
        let y = rd.u16()?;
        let qty = rd.u32()?;
        let flags = rd.u32()?;
        items.push(Item { id, owner, kind, x, y, qty, flags });
    }
    let nr = rd.count(24, "custody_reservations")?;
    let mut reservations = Vec::with_capacity(nr);
    for _ in 0..nr {
        let item_id = rd.u64()?;
        let owner = rd.u64()?;
        let kind = rd.u8()?;
        let flags = rd.u8()?;
        let ttl = rd.u32()?;
        let pad = rd.u16()?;
        reservations.push(Reservation { item_id, owner, kind, ttl, flags, pad });
    }
    rd.finish("custody_reservations")?;
    Ok((items, reservations))
}

fn encode_chunks_state(cs: &[ChunkState]) -> Vec<u8> {
    let mut w = Wr::with_cap(4 + cs.len() * 24);
    w.u32(cs.len() as u32);
    for c in cs {
        w.u8(c.mode);
        w.u8(c.active);
        w.u8(c.elem_active);
        w.u8(c.elem_backlog);
        w.u8(c.warm_alloc);
        w.u8(0);
        w.u8(0);
        w.u8(0);
        w.u64(c.last_tick);
        w.u32(c.revision);
        w.u32(0);
    }
    w.into_vec()
}

fn decode_chunks_state(rd: &mut Rd) -> Result<Vec<ChunkState>, LoadError> {
    let n = rd.count(24, "chunks_state")?;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let mode = rd.u8()?;
        let active = rd.u8()?;
        let elem_active = rd.u8()?;
        let elem_backlog = rd.u8()?;
        let warm_alloc = rd.u8()?;
        let _ = rd.take(3)?;
        let last_tick = rd.u64()?;
        let revision = rd.u32()?;
        let _ = rd.u32()?;
        out.push(ChunkState { mode, active, elem_active, elem_backlog, warm_alloc, last_tick, revision });
    }
    rd.finish("chunks_state")?;
    Ok(out)
}

fn encode_jobs(jobs: &[Job], ops: &VecDeque<Receipt>) -> Vec<u8> {
    let mut w = Wr::with_cap(8 + jobs.len() * 40 + ops.len() * 48);
    w.u32(jobs.len() as u32);
    for j in jobs {
        w.u64(j.id);
        w.u64(j.assignee);
        w.u64(j.target);
        w.u16(j.kind);
        w.u8(j.state);
        w.u8(j.phase);
        w.u16(j.x);
        w.u16(j.y);
        w.u32(j.progress);
        w.u16(j.priority);
        w.u16(j.flags);
    }
    w.u32(ops.len() as u32);
    for r in ops {
        w.u64(r.op);
        w.u64(r.tick);
        w.u64(r.from);
        w.u64(r.to);
        w.u32(r.lot);
        w.u16(r.kind);
        w.u8(r.accepted);
        w.u8(r.blocked);
        w.bytes(&[0u8; 8]);
    }
    w.into_vec()
}

fn decode_jobs(rd: &mut Rd, highwater: &[u64; NUM_ID_DOMAINS]) -> Result<(Vec<Job>, VecDeque<Receipt>), LoadError> {
    let n = rd.count(40, "jobs_ops")?;
    let mut jobs = Vec::with_capacity(n);
    let mut prev = 0u64;
    for _ in 0..n {
        let id = rd.u64()?;
        if id == 0 || id <= prev || id > highwater[DOM_JOB] {
            return Err(LoadError::Invalid(InvalidKind::DuplicateOrUnsortedId));
        }
        prev = id;
        let assignee = rd.u64()?;
        let target = rd.u64()?;
        let kind = rd.u16()?;
        let state = rd.u8()?;
        let phase = rd.u8()?;
        let x = rd.u16()?;
        let y = rd.u16()?;
        let progress = rd.u32()?;
        let priority = rd.u16()?;
        let flags = rd.u16()?;
        jobs.push(Job { id, assignee, target, kind, state, phase, x, y, progress, priority, flags });
    }
    let no = rd.count(48, "jobs_ops")?;
    let mut ops = VecDeque::with_capacity(no);
    for _ in 0..no {
        let op = rd.u64()?;
        let tick = rd.u64()?;
        let from = rd.u64()?;
        let to = rd.u64()?;
        let lot = rd.u32()?;
        let kind = rd.u16()?;
        let accepted = rd.u8()?;
        let blocked = rd.u8()?;
        let _ = rd.take(8)?;
        ops.push_back(Receipt { op, tick, from, to, kind, lot, accepted, blocked, pad: 0 });
    }
    rd.finish("jobs_ops")?;
    Ok((jobs, ops))
}

fn encode_beliefs(b: &[Belief]) -> Vec<u8> {
    let mut w = Wr::with_cap(4 + b.len() * 20);
    w.u32(b.len() as u32);
    for x in b {
        w.u64(x.holder);
        w.u64(x.fact);
        w.u16(x.confidence);
        w.u16(x.age);
    }
    w.into_vec()
}

fn decode_beliefs(rd: &mut Rd) -> Result<Vec<Belief>, LoadError> {
    let n = rd.count(20, "beliefs")?;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(Belief { holder: rd.u64()?, fact: rd.u64()?, confidence: rd.u16()?, age: rd.u16()? });
    }
    rd.finish("beliefs")?;
    Ok(out)
}

fn encode_outbox(o: &[OutboxMsg]) -> Vec<u8> {
    let mut w = Wr::with_cap(4 + o.len() * 36);
    w.u32(o.len() as u32);
    for m in o {
        w.u64(m.id);
        w.u64(m.deliver_at);
        w.u64(m.from);
        w.u64(m.to);
        w.u16(m.kind);
        w.u16(m.flags);
        w.u32(m.payload);
    }
    w.into_vec()
}

fn decode_outbox(rd: &mut Rd) -> Result<Vec<OutboxMsg>, LoadError> {
    let n = rd.count(36, "outbox")?;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(OutboxMsg {
            id: rd.u64()?,
            deliver_at: rd.u64()?,
            from: rd.u64()?,
            to: rd.u64()?,
            kind: rd.u16()?,
            flags: rd.u16()?,
            payload: rd.u32()?,
        });
    }
    rd.finish("outbox")?;
    Ok(out)
}

fn encode_facts(f: &VecDeque<Fact>) -> Vec<u8> {
    let mut w = Wr::with_cap(4 + f.len() * 36);
    w.u32(f.len() as u32);
    for x in f {
        w.u64(x.event_id);
        w.u64(x.tick);
        w.u16(x.kind);
        w.u16(x.flags);
        w.u32(x.a);
        w.u32(x.b);
        w.u32(x.c);
        w.u32(x.d);
    }
    w.into_vec()
}

fn decode_facts(rd: &mut Rd, highwater: &[u64; NUM_ID_DOMAINS]) -> Result<VecDeque<Fact>, LoadError> {
    let n = rd.count(36, "facts")?;
    let mut out = VecDeque::with_capacity(n);
    let mut prev = 0u64;
    for _ in 0..n {
        let event_id = rd.u64()?;
        if event_id == 0 || event_id <= prev || event_id > highwater[DOM_EVENT] {
            return Err(LoadError::Invalid(InvalidKind::DuplicateOrUnsortedId));
        }
        prev = event_id;
        let tick = rd.u64()?;
        let kind = rd.u16()?;
        let flags = rd.u16()?;
        let a = rd.u32()?;
        let b = rd.u32()?;
        let c = rd.u32()?;
        let d = rd.u32()?;
        out.push_back(Fact { event_id, tick, kind, flags, a, b, c, d });
    }
    rd.finish("facts")?;
    Ok(out)
}

fn encode_transport(t: &[Route]) -> Vec<u8> {
    let mut w = Wr::with_cap(4 + t.len() * 28);
    w.u32(t.len() as u32);
    for r in t {
        w.u64(r.id);
        w.u64(r.from);
        w.u64(r.to);
        w.u32(r.dist);
        w.u16(r.kind);
        w.u16(r.flags);
    }
    w.into_vec()
}

fn decode_transport(rd: &mut Rd) -> Result<Vec<Route>, LoadError> {
    let n = rd.count(28, "transport")?;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(Route { id: rd.u64()?, from: rd.u64()?, to: rd.u64()?, dist: rd.u32()?, kind: rd.u16()?, flags: rd.u16()? });
    }
    rd.finish("transport")?;
    Ok(out)
}

// ---- 段 16 子区 ----
fn encode_16a(w: &World) -> Vec<u8> {
    let mut o = Wr::with_cap(4 + w.realms.len() * 28);
    o.u32(w.realms.len() as u32);
    for r in &w.realms {
        o.u64(r.id);
        o.u16(r.capital_x);
        o.u16(r.capital_y);
        o.u16(r.name_id);
        o.u16(0);
        o.u32(r.pop);
        o.u32(r.treasury);
        o.u32(r.flags);
    }
    o.into_vec()
}

fn encode_16b(w: &World) -> Vec<u8> {
    let mut o = Wr::with_cap(8 + w.settlements.len() * 32 + w.markets.len() * 24);
    o.u32(w.settlements.len() as u32);
    for s in &w.settlements {
        o.u64(s.id);
        o.u64(s.owner);
        o.u16(s.x);
        o.u16(s.y);
        o.u32(s.pop);
        o.u32(s.food);
        o.u16(s.flags);
        o.u16(0);
    }
    o.u32(w.markets.len() as u32);
    for m in &w.markets {
        o.u64(m.settlement_id);
        o.u16(m.good);
        o.u16(0);
        o.u32(m.price);
        o.u32(m.stock);
        o.u32(m.demand);
    }
    o.into_vec()
}

fn encode_16c(w: &World) -> Vec<u8> {
    let mut o = Wr::with_cap(64 + w.weather_cells.len() * 8 + w.hazards.len() * 20 + w.scheduled_ops.len() * 24);
    o.u16(w.weather.season);
    o.u16(w.weather.day);
    o.i16(w.weather.wind_x);
    o.i16(w.weather.wind_y);
    o.i16(w.weather.temp_anom);
    o.u16(w.weather.flags);
    o.u32(w.weather_cells.len() as u32);
    for c in &w.weather_cells {
        o.u16(c.x);
        o.u16(c.y);
        o.u8(c.kind);
        o.u8(c.intensity);
        o.u16(c.ttl);
    }
    o.u32(w.hazards.len() as u32);
    for h in &w.hazards {
        o.u64(h.id);
        o.u16(h.x);
        o.u16(h.y);
        o.u16(h.radius);
        o.u16(h.ttl);
        o.u16(h.kind);
        o.u16(h.strength);
    }
    o.u32(w.scheduled_ops.len() as u32);
    for s in &w.scheduled_ops {
        o.u64(s.due_tick);
        o.u64(s.serial);
        o.u16(s.category);
        o.u16(0);
        o.u64(s.payload);
    }
    o.into_vec()
}

fn encode_16d(w: &World) -> Vec<u8> {
    let mut o = Wr::with_cap(4 + w.faiths.len() * 24);
    o.u32(w.faiths.len() as u32);
    for f in &w.faiths {
        o.u64(f.id);
        o.u16(f.deity);
        o.u16(0);
        o.u32(f.followers);
        o.i32(f.favor);
        o.u32(f.flags);
    }
    o.into_vec()
}

fn encode_16e(w: &World) -> Vec<u8> {
    let mut o = Wr::with_cap(36);
    o.u32(w.world_rules);
    for v in w.rng_stream.s {
        o.u64(v);
    }
    o.into_vec()
}

fn encode_world_state(w: &World) -> Vec<u8> {
    let subs: [(u16, Vec<u8>); 5] = [
        (1, encode_16a(w)),
        (2, encode_16b(w)),
        (3, encode_16c(w)),
        (4, encode_16d(w)),
        (5, encode_16e(w)),
    ];
    let mut o = Wr::with_cap(2 + subs.iter().map(|(_, p)| 6 + p.len()).sum::<usize>());
    o.u16(subs.len() as u16);
    for (id, payload) in &subs {
        o.u16(*id);
        o.u32(payload.len() as u32);
        o.bytes(payload);
    }
    o.into_vec()
}

fn decode_world_state(rd: &mut Rd, w: &mut World) -> Result<(), LoadError> {
    let n = rd.u16()? as usize;
    if n > 16 {
        return Err(LoadError::Invalid(InvalidKind::BadCount));
    }
    let mut map: BTreeMap<u16, &[u8]> = BTreeMap::new();
    for _ in 0..n {
        let id = rd.u16()?;
        let len = rd.u32()? as usize;
        if len > rd.remaining() {
            return Err(LoadError::DecodeLimit { section: "world_state", declared: len as u64, actual: rd.remaining() as u64 });
        }
        let payload = rd.take(len)?;
        map.insert(id, payload);
    }
    rd.finish("world_state")?;
    // 16A
    let p = map.get(&1).ok_or(LoadError::Invalid(InvalidKind::MissingSection(16)))?;
    let mut r = Rd::new(p);
    let nr = r.count(28, "world_state.16A")?;
    w.realms = Vec::with_capacity(nr);
    for _ in 0..nr {
        let id = r.u64()?;
        let capital_x = r.u16()?;
        let capital_y = r.u16()?;
        let name_id = r.u16()?;
        let _ = r.u16()?;
        let pop = r.u32()?;
        let treasury = r.u32()?;
        let flags = r.u32()?;
        w.realms.push(Realm { id, capital_x, capital_y, name_id, pop, treasury, flags });
    }
    r.finish("world_state.16A")?;
    // 16B
    let p = map.get(&2).ok_or(LoadError::Invalid(InvalidKind::MissingSection(16)))?;
    let mut r = Rd::new(p);
    let ns = r.count(32, "world_state.16B")?;
    w.settlements = Vec::with_capacity(ns);
    for _ in 0..ns {
        let id = r.u64()?;
        let owner = r.u64()?;
        let x = r.u16()?;
        let y = r.u16()?;
        let pop = r.u32()?;
        let food = r.u32()?;
        let flags = r.u16()?;
        let _ = r.u16()?;
        w.settlements.push(Settlement { id, owner, x, y, pop, food, flags, pad: 0 });
    }
    let nm = r.count(24, "world_state.16B")?;
    w.markets = Vec::with_capacity(nm);
    for _ in 0..nm {
        let settlement_id = r.u64()?;
        let good = r.u16()?;
        let _ = r.u16()?;
        let price = r.u32()?;
        let stock = r.u32()?;
        let demand = r.u32()?;
        w.markets.push(Market { settlement_id, good, price, stock, demand });
    }
    r.finish("world_state.16B")?;
    // 16C
    let p = map.get(&3).ok_or(LoadError::Invalid(InvalidKind::MissingSection(16)))?;
    let mut r = Rd::new(p);
    w.weather = WeatherState { season: r.u16()?, day: r.u16()?, wind_x: r.i16()?, wind_y: r.i16()?, temp_anom: r.i16()?, flags: r.u16()? };
    let nwc = r.count(8, "world_state.16C")?;
    w.weather_cells = Vec::with_capacity(nwc);
    for _ in 0..nwc {
        w.weather_cells.push(WeatherCell { x: r.u16()?, y: r.u16()?, kind: r.u8()?, intensity: r.u8()?, ttl: r.u16()? });
    }
    let nh = r.count(20, "world_state.16C")?;
    w.hazards = Vec::with_capacity(nh);
    for _ in 0..nh {
        w.hazards.push(Hazard { id: r.u64()?, x: r.u16()?, y: r.u16()?, radius: r.u16()?, ttl: r.u16()?, kind: r.u16()?, strength: r.u16()? });
    }
    let nso = r.count(24, "world_state.16C")?;
    w.scheduled_ops = Vec::with_capacity(nso);
    for _ in 0..nso {
        let due_tick = r.u64()?;
        let serial = r.u64()?;
        let category = r.u16()?;
        let _ = r.u16()?;
        let payload = r.u64()?;
        w.scheduled_ops.push(SchedOp { due_tick, serial, category, payload });
    }
    r.finish("world_state.16C")?;
    // 16D
    let p = map.get(&4).ok_or(LoadError::Invalid(InvalidKind::MissingSection(16)))?;
    let mut r = Rd::new(p);
    let nf = r.count(24, "world_state.16D")?;
    w.faiths = Vec::with_capacity(nf);
    for _ in 0..nf {
        let id = r.u64()?;
        let deity = r.u16()?;
        let _ = r.u16()?;
        let followers = r.u32()?;
        let favor = r.i32()?;
        let flags = r.u32()?;
        w.faiths.push(Faith { id, deity, followers, favor, flags });
    }
    r.finish("world_state.16D")?;
    // 16E
    let p = map.get(&5).ok_or(LoadError::Invalid(InvalidKind::MissingSection(16)))?;
    let mut r = Rd::new(p);
    w.world_rules = r.u32()?;
    let mut s = [0u64; 4];
    for v in s.iter_mut() {
        *v = r.u64()?;
    }
    w.rng_stream = Xoshiro256 { s };
    r.finish("world_state.16E")?;
    Ok(())
}

// ---- 段 18 子区 ----
pub fn rle_encode_plane(src: &[u8], out: &mut Vec<u8>) {
    let pos = out.len();
    out.extend_from_slice(&[0u8, 0u8]);
    let mut runs: u16 = 0;
    let mut i = 0usize;
    let n = src.len();
    while i < n {
        let v = src[i];
        let mut j = i + 1;
        while j < n && src[j] == v {
            j += 1;
        }
        let len = (j - i) as u16;
        out.push(v);
        out.extend_from_slice(&len.to_le_bytes());
        runs = runs.wrapping_add(1);
        i = j;
    }
    out[pos..pos + 2].copy_from_slice(&runs.to_le_bytes());
}

fn rle_decode_plane(rd: &mut Rd, dst: &mut [u8]) -> Result<(), LoadError> {
    let runs = rd.u16()? as usize;
    if runs == 0 {
        return Err(LoadError::Invalid(InvalidKind::BadRle));
    }
    // 每条 run 3 B；先做解码上界检查
    if runs.saturating_mul(3) > rd.remaining() {
        return Err(LoadError::DecodeLimit { section: "terrain.18A", declared: runs as u64, actual: rd.remaining() as u64 });
    }
    let mut pos = 0usize;
    for _ in 0..runs {
        let val = rd.u8()?;
        let len = rd.u16()? as usize;
        if len == 0 || pos + len > dst.len() {
            return Err(LoadError::Invalid(InvalidKind::BadRle));
        }
        dst[pos..pos + len].fill(val);
        pos += len;
    }
    if pos != dst.len() {
        return Err(LoadError::Invalid(InvalidKind::BadRle));
    }
    Ok(())
}

/// 18A：按 64×64 块、16 个字节平面做 RLE。
pub fn encode_18a(terrain: &Terrain) -> Vec<u8> {
    let mut out = Vec::with_capacity(terrain.data.len() / 3);
    out.extend_from_slice(&(CHUNK_SIDE as u16).to_le_bytes());
    out.extend_from_slice(&terrain.w.to_le_bytes());
    out.extend_from_slice(&terrain.h.to_le_bytes());
    out.extend_from_slice(&terrain.chunks_x.to_le_bytes());
    out.extend_from_slice(&terrain.chunks_y.to_le_bytes());
    out.push(0); // format 0 = plane RLE
    out.push(0); // reserved
    let n_chunks = terrain.chunk_count();
    for ci in 0..n_chunks {
        let base = ci * CHUNK_BYTES;
        for p in 0..16 {
            let plane = &terrain.data[base + p * CHUNK_CELLS..base + (p + 1) * CHUNK_CELLS];
            rle_encode_plane(plane, &mut out);
        }
    }
    out
}

pub fn decode_18a(payload: &[u8]) -> Result<Terrain, LoadError> {
    let mut rd = Rd::new(payload);
    let chunk_side = rd.u16()? as usize;
    let w = rd.u16()?;
    let h = rd.u16()?;
    let chunks_x = rd.u16()?;
    let chunks_y = rd.u16()?;
    let format = rd.u8()?;
    let _ = rd.u8()?;
    if chunk_side != CHUNK_SIDE || format != 0 {
        return Err(LoadError::Invalid(InvalidKind::BadRle));
    }
    let mut terrain = Terrain::new(w, h);
    if terrain.chunks_x != chunks_x || terrain.chunks_y != chunks_y {
        return Err(LoadError::Invalid(InvalidKind::OutOfRange));
    }
    let n_chunks = terrain.chunk_count();
    for ci in 0..n_chunks {
        let base = ci * CHUNK_BYTES;
        for p in 0..16 {
            let start = base + p * CHUNK_CELLS;
            rle_decode_plane(&mut rd, &mut terrain.data[start..start + CHUNK_CELLS])?;
        }
    }
    rd.finish("terrain.18A")?;
    Ok(terrain)
}

fn encode_18b(w: &World) -> Vec<u8> {
    let mut o = Wr::with_cap(4 + w.eco.len() * (4 + 2 * CHUNK_CELLS));
    o.u32(w.eco.len() as u32);
    for (idx, c) in &w.eco {
        o.u32(*idx);
        o.bytes(&c.grazed);
        o.bytes(&c.recover);
    }
    o.into_vec()
}

fn decode_18b(payload: &[u8], w: &World) -> Result<BTreeMap<u32, EcoChunk>, LoadError> {
    let mut rd = Rd::new(payload);
    let n = rd.count(4 + 2 * CHUNK_CELLS, "terrain.18B")?;
    let mut out = BTreeMap::new();
    for _ in 0..n {
        let idx = rd.u32()?;
        if idx as usize >= w.chunk_count() {
            return Err(LoadError::Invalid(InvalidKind::OutOfRange));
        }
        let grazed = rd.take(CHUNK_CELLS)?.to_vec();
        let recover = rd.take(CHUNK_CELLS)?.to_vec();
        out.insert(idx, EcoChunk { grazed, recover });
    }
    rd.finish("terrain.18B")?;
    Ok(out)
}

fn encode_18c(w: &World) -> Vec<u8> {
    let mut o = Wr::with_cap(4 + w.elem.len() * (4 + 4 * ELEM_CELLS));
    o.u32(w.elem.len() as u32);
    for (idx, c) in &w.elem {
        o.u32(*idx);
        o.bytes(&c.kind);
        o.bytes(&c.aux);
        for t in &c.temp {
            o.i16(*t);
        }
    }
    o.into_vec()
}

fn decode_18c(payload: &[u8], w: &World) -> Result<BTreeMap<u32, ElemChunk>, LoadError> {
    let mut rd = Rd::new(payload);
    let n = rd.count(4 + 4 * ELEM_CELLS, "terrain.18C")?;
    let cols = w.terrain.w as usize / ELEM_SIDE;
    let rows = w.terrain.h as usize / ELEM_SIDE;
    let max_idx = cols * rows;
    let mut out = BTreeMap::new();
    for _ in 0..n {
        let idx = rd.u32()?;
        if idx as usize >= max_idx {
            return Err(LoadError::Invalid(InvalidKind::OutOfRange));
        }
        let kind = rd.take(ELEM_CELLS)?.to_vec();
        let aux = rd.take(ELEM_CELLS)?.to_vec();
        let tb = rd.take(ELEM_CELLS * 2)?;
        let mut temp = Vec::with_capacity(ELEM_CELLS);
        for i in 0..ELEM_CELLS {
            temp.push(i16::from_le_bytes([tb[2 * i], tb[2 * i + 1]]));
        }
        out.insert(idx, ElemChunk { kind, aux, temp });
    }
    rd.finish("terrain.18C")?;
    Ok(out)
}

fn encode_18d(w: &World) -> Vec<u8> {
    let mut o = Wr::with_cap(12 + w.edit_log.len() * 32);
    o.u32(w.gen_version);
    o.u32(w.gen_t);
    o.u32(w.edit_log.len() as u32);
    for e in &w.edit_log {
        o.u64(e.tick);
        o.u64(e.old);
        o.u64(e.new);
        o.u16(e.x);
        o.u16(e.y);
        o.u8(e.kind);
        o.bytes(&[0u8; 3]);
    }
    o.into_vec()
}

fn decode_18d(payload: &[u8]) -> Result<(u32, u32, VecDeque<EditEntry>), LoadError> {
    let mut rd = Rd::new(payload);
    let gen_version = rd.u32()?;
    let gen_t = rd.u32()?;
    let n = rd.count(32, "terrain.18D")?;
    let mut out = VecDeque::with_capacity(n);
    for _ in 0..n {
        let tick = rd.u64()?;
        let old = rd.u64()?;
        let new = rd.u64()?;
        let x = rd.u16()?;
        let y = rd.u16()?;
        let kind = rd.u8()?;
        let _ = rd.take(3)?;
        out.push_back(EditEntry { tick, kind, x, y, old, new });
    }
    rd.finish("terrain.18D")?;
    Ok((gen_version, gen_t, out))
}

fn encode_section_18(w: &World) -> Vec<u8> {
    let subs: [(u16, Vec<u8>); 4] = [(1, encode_18a(&w.terrain)), (2, encode_18b(w)), (3, encode_18c(w)), (4, encode_18d(w))];
    let mut o = Wr::with_cap(2 + subs.iter().map(|(_, p)| 6 + p.len()).sum::<usize>());
    o.u16(subs.len() as u16);
    for (id, payload) in &subs {
        o.u16(*id);
        o.u32(payload.len() as u32);
        o.bytes(payload);
    }
    o.into_vec()
}

// ---- 其他段 ----
fn encode_s1(w: &World, meta: &[u8]) -> Vec<u8> {
    let mut o = Wr::with_cap(44 + meta.len());
    o.u16(FORMAT_MAJOR);
    o.u16(FORMAT_MINOR);
    o.u32(if meta.is_empty() { 0 } else { 1 << 2 });
    o.bytes(&w.generator_fp);
    o.u32(meta.len() as u32);
    o.bytes(meta);
    o.into_vec()
}

fn encode_s17(w: &World) -> Vec<u8> {
    let mut o = Wr::with_cap(4 + w.mods.len() * 48);
    o.u32(w.mods.len() as u32);
    for m in &w.mods {
        o.u64(m.mod_id);
        o.u32(m.version);
        o.bytes(&m.content_hash);
        o.u8(m.enabled);
        o.u16(m.topo);
        o.u8(0);
    }
    o.into_vec()
}

fn encode_s21(w: &World) -> Vec<u8> {
    let mut o = Wr::with_cap(4 + w.narrative.len() * 96);
    o.u32(w.narrative.len() as u32);
    for n in &w.narrative {
        o.u64(n.id);
        o.u64(n.tick);
        o.u16(n.task);
        o.u8(n.locale);
        o.u8(n.model);
        o.u8(n.source);
        o.u8(0);
        o.bytes(&n.prompt_hash);
        o.u16(n.cited_fact_ids.len() as u16);
        for f in &n.cited_fact_ids {
            o.u64(*f);
        }
        o.u32(n.text.len() as u32);
        o.bytes(n.text.as_bytes());
    }
    o.into_vec()
}

fn decode_s21(payload: &[u8]) -> Result<Vec<NarrativeRecord>, LoadError> {
    let mut rd = Rd::new(payload);
    let n = rd.count(4, "narrative_log")?;
    let mut out = Vec::with_capacity(n.min(1 << 20));
    for _ in 0..n {
        let id = rd.u64()?;
        let tick = rd.u64()?;
        let task = rd.u16()?;
        let locale = rd.u8()?;
        let model = rd.u8()?;
        let source = rd.u8()?;
        let _ = rd.u8()?;
        let prompt_hash = rd.array::<32>()?;
        let nc = rd.u16()? as usize;
        if nc > 1024 {
            return Err(LoadError::Invalid(InvalidKind::BadCount));
        }
        let mut cited = Vec::with_capacity(nc);
        for _ in 0..nc {
            cited.push(rd.u64()?);
        }
        let tl = rd.u32()? as usize;
        if tl > rd.remaining() {
            return Err(LoadError::DecodeLimit { section: "narrative_log", declared: tl as u64, actual: rd.remaining() as u64 });
        }
        let tb = rd.take(tl)?;
        let text = String::from_utf8(tb.to_vec()).map_err(|_| LoadError::Invalid(InvalidKind::BadCount))?;
        out.push(NarrativeRecord { id, tick, task, locale, model, source, prompt_hash, cited_fact_ids: cited, text });
    }
    rd.finish("narrative_log")?;
    Ok(out)
}

fn encode_s22(w: &World) -> Vec<u8> {
    let mut o = Wr::with_cap(4 + w.external_inputs.len() * 64);
    o.u32(w.external_inputs.len() as u32);
    for e in &w.external_inputs {
        o.u64(e.seq);
        o.u64(e.tick);
        o.u8(e.kind);
        o.bytes(&[0u8; 3]);
        o.bytes(&e.prompt_hash);
        o.u32(e.body.len() as u32);
        o.bytes(&e.body);
    }
    o.into_vec()
}

fn decode_s22(payload: &[u8]) -> Result<Vec<ExternalInput>, LoadError> {
    let mut rd = Rd::new(payload);
    let n = rd.count(4, "external_inputs")?;
    let mut out = Vec::with_capacity(n.min(1 << 16));
    for _ in 0..n {
        let seq = rd.u64()?;
        let tick = rd.u64()?;
        let kind = rd.u8()?;
        let _ = rd.take(3)?;
        let prompt_hash = rd.array::<32>()?;
        let bl = rd.u32()? as usize;
        if bl > rd.remaining() {
            return Err(LoadError::DecodeLimit { section: "external_inputs", declared: bl as u64, actual: rd.remaining() as u64 });
        }
        let body = rd.take(bl)?.to_vec();
        out.push(ExternalInput { seq, tick, kind, prompt_hash, body });
    }
    rd.finish("external_inputs")?;
    Ok(out)
}

fn encode_s20(_w: &World) -> Vec<u8> {
    let mut o = Wr::with_cap(4);
    o.u32(0);
    o.into_vec()
}

fn encode_s19(_w: &World) -> Vec<u8> {
    let mut o = Wr::with_cap(4);
    o.u32(0);
    o.into_vec()
}

/// 生成全部 23 个段（段号 0..=22）。
pub fn encode_sections(w: &World, meta: &[u8]) -> Vec<(u8, Vec<u8>)> {
    let mut s: Vec<(u8, Vec<u8>)> = Vec::with_capacity(23);
    let mut push = |id: u8, p: Vec<u8>| s.push((id, p));
    push(SEC_MAGIC, b"WBSV".to_vec());
    push(SEC_HEADER, encode_s1(w, meta));
    push(SEC_WORLD_ID, w.world_id.to_vec());
    push(SEC_RULE_HASH, w.rule_hash.to_vec());
    push(SEC_DATA_HASH, w.content_hash.to_vec());
    let mut clock = Wr::with_cap(32);
    clock.u64(w.tick);
    clock.u64(w.epoch);
    clock.u64(w.seq);
    clock.u64(w.world_seed);
    push(SEC_CLOCK, clock.into_vec());
    let mut hw = Wr::with_cap(104);
    for v in &w.highwater {
        hw.u64(*v);
    }
    push(SEC_HIGHWATER, hw.into_vec());
    push(SEC_ROSTER, encode_entities(&w.entities));
    push(SEC_KIN, encode_kin(&w.kin_edges));
    push(SEC_CUSTODY, encode_items(&w.items, &w.reservations));
    push(SEC_CHUNKS, encode_chunks_state(&w.chunk_states));
    push(SEC_JOBS, encode_jobs(&w.jobs, &w.ops));
    push(SEC_BELIEFS, encode_beliefs(&w.beliefs));
    push(SEC_OUTBOX, encode_outbox(&w.outbox));
    push(SEC_FACTS, encode_facts(&w.facts));
    push(SEC_TRANSPORT, encode_transport(&w.transport));
    push(SEC_WORLD_STATE, encode_world_state(w));
    push(SEC_MODS, encode_s17(w));
    push(SEC_TERRAIN, encode_section_18(w));
    push(SEC_PATCHES, encode_s19(w));
    push(SEC_MOD_DATA, encode_s20(w));
    push(SEC_NARRATIVE, encode_s21(w));
    push(SEC_EXTERNAL, encode_s22(w));
    s
}

// ---------------------------------------------------------------------------
// 容器读写
// ---------------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct TocEntry {
    pub id: u8,
    pub version: u16,
    pub flags: u32,
    pub offset: u64,
    pub raw_len: u64,
    pub section_hash: [u8; 32],
}

struct ParsedFile<'a> {
    major: u16,
    minor: u16,
    flags: u32,
    generator_fp: [u8; 32],
    meta: &'a [u8],
    toc: Vec<TocEntry>,
    /// 与 toc 同序的段体切片
    bodies: Vec<&'a [u8]>,
    file_len: usize,
}

fn build_container(major: u16, minor: u16, flags: u32, generator_fp: &[u8; 32], meta: &[u8], sections: &[(u8, Vec<u8>)]) -> Vec<u8> {
    let n = sections.len();
    let header_len = HEADER_FIXED_BYTES + TOC_ENTRY_BYTES * n;
    let body_start = header_len + meta.len();
    let mut toc: Vec<TocEntry> = Vec::with_capacity(n);
    let mut cur = body_start;
    for (id, payload) in sections {
        toc.push(TocEntry { id: *id, version: 1, flags: 0, offset: cur as u64, raw_len: payload.len() as u64, section_hash: blake3::hash(payload) });
        cur += payload.len();
    }
    let mut out = Vec::with_capacity(cur + FOOTER_BYTES);
    out.extend_from_slice(b"WBSV");
    out.extend_from_slice(&major.to_le_bytes());
    out.extend_from_slice(&minor.to_le_bytes());
    out.extend_from_slice(&flags.to_le_bytes());
    out.extend_from_slice(generator_fp);
    out.extend_from_slice(&(meta.len() as u32).to_le_bytes());
    out.extend_from_slice(&(n as u16).to_le_bytes());
    for e in &toc {
        out.push(e.id);
        out.extend_from_slice(&e.version.to_le_bytes());
        out.extend_from_slice(&e.flags.to_le_bytes());
        out.extend_from_slice(&e.offset.to_le_bytes());
        out.extend_from_slice(&e.raw_len.to_le_bytes());
        out.extend_from_slice(&e.section_hash);
    }
    out.extend_from_slice(meta);
    for (_, payload) in sections {
        out.extend_from_slice(payload);
    }
    let file_hash = blake3::hash(&out);
    out.extend_from_slice(&file_hash);
    let total = (out.len() + 8) as u64;
    out.extend_from_slice(&total.to_le_bytes());
    out
}

/// 写出 `.wbsv` 字节（原型：全量在内存组装）。
pub fn save_to_bytes(w: &World, meta: &[u8]) -> Vec<u8> {
    let sections = encode_sections(w, meta);
    let flags = if meta.is_empty() { 0 } else { 1 << 2 };
    build_container(FORMAT_MAJOR, FORMAT_MINOR, flags, &w.generator_fp, meta, &sections)
}

/// 仅校验容器（步 1–2：头/TOC/段哈希/文件尾），不解码。
pub fn verify_container(bytes: &[u8]) -> Result<(), LoadError> {
    parse_container(bytes).map(|_| ())
}

/// 按指定块边长（64 或 32）做平面 RLE（仅压缩实验用；32 对应蓝图 12 §6.3 的 32×32 块）。
/// 返回的字节数即 18A 体积估算（不含 12 B 头）。
pub fn rle_encode_terrain_custom(terrain: &Terrain, side: usize) -> Vec<u8> {
    assert!(CHUNK_SIDE % side == 0);
    let subs = CHUNK_SIDE / side;
    let mut out = Vec::with_capacity(terrain.data.len() / 3);
    let n_chunks = terrain.chunk_count();
    let plane_len = side * side;
    let mut buf = vec![0u8; plane_len];
    for ci in 0..n_chunks {
        let base = ci * CHUNK_BYTES;
        for sy in 0..subs {
            for sx in 0..subs {
                for p in 0..16 {
                    let plane_base = base + p * CHUNK_CELLS;
                    for ly in 0..side {
                        let src = plane_base + (sy * side + ly) * CHUNK_SIDE + sx * side;
                        buf[ly * side..(ly + 1) * side].copy_from_slice(&terrain.data[src..src + side]);
                    }
                    rle_encode_plane(&buf, &mut out);
                }
            }
        }
    }
    out
}

/// 行内字节 delta 过滤后再做平面 RLE（仅压缩实验用；不写入正式 18A 格式）。
pub fn rle_encode_terrain_delta_rows(terrain: &Terrain, side: usize) -> Vec<u8> {
    assert!(CHUNK_SIDE % side == 0);
    let subs = CHUNK_SIDE / side;
    let mut out = Vec::with_capacity(terrain.data.len() / 3);
    let n_chunks = terrain.chunk_count();
    let plane_len = side * side;
    let mut buf = vec![0u8; plane_len];
    for ci in 0..n_chunks {
        let base = ci * CHUNK_BYTES;
        for sy in 0..subs {
            for sx in 0..subs {
                for p in 0..16 {
                    let plane_base = base + p * CHUNK_CELLS;
                    for ly in 0..side {
                        let src = plane_base + (sy * side + ly) * CHUNK_SIDE + sx * side;
                        let mut prev = 0u8;
                        for lx in 0..side {
                            let v = terrain.data[src + lx];
                            buf[ly * side + lx] = v.wrapping_sub(prev);
                            prev = v;
                        }
                    }
                    rle_encode_plane(&buf, &mut out);
                }
            }
        }
    }
    out
}

/// 按段 1 的 meta_len 读 meta JSON（存档菜单只读头，不加载全图）。
pub fn peek_meta(bytes: &[u8]) -> Result<&[u8], LoadError> {
    let parsed = parse_container(bytes)?;
    Ok(parsed.meta)
}

/// 只读 TOC（段号/版本/偏移/长度/哈希）。
pub fn peek_toc(bytes: &[u8]) -> Result<Vec<TocEntry>, LoadError> {
    let parsed = parse_container(bytes)?;
    Ok(parsed.toc)
}

fn parse_container(bytes: &[u8]) -> Result<ParsedFile<'_>, LoadError> {
    if bytes.len() < HEADER_FIXED_BYTES + FOOTER_BYTES {
        return Err(LoadError::Invalid(InvalidKind::Truncated));
    }
    if &bytes[0..4] != b"WBSV" {
        return Err(LoadError::Invalid(InvalidKind::BadMagic));
    }
    let mut rd = Rd::new(bytes);
    let _ = rd.take(4)?;
    let major = rd.u16()?;
    let minor = rd.u16()?;
    let flags = rd.u32()?;
    let generator_fp = rd.array::<32>()?;
    let meta_len = rd.u32()? as usize;
    let section_count = rd.u16()? as usize;
    if major > FORMAT_MAJOR {
        return Err(LoadError::UnsupportedVersion(major, minor));
    }
    let header_len = HEADER_FIXED_BYTES + TOC_ENTRY_BYTES * section_count;
    let footer_start = bytes.len() - FOOTER_BYTES;
    if header_len > footer_start || meta_len > footer_start - header_len {
        return Err(LoadError::Invalid(InvalidKind::BadToc));
    }
    let mut toc = Vec::with_capacity(section_count);
    let mut prev_id: Option<u8> = None;
    for _ in 0..section_count {
        let id = rd.u8()?;
        let version = rd.u16()?;
        let eflags = rd.u32()?;
        let offset = rd.u64()?;
        let raw_len = rd.u64()?;
        let section_hash = rd.array::<32>()?;
        if let Some(pid) = prev_id {
            if id <= pid {
                return Err(LoadError::Invalid(InvalidKind::BadToc));
            }
        }
        prev_id = Some(id);
        if raw_len > MAX_SECTION_RAW {
            return Err(LoadError::DecodeLimit { section: section_name(id), declared: raw_len, actual: MAX_SECTION_RAW });
        }
        toc.push(TocEntry { id, version, flags: eflags, offset, raw_len, section_hash });
    }
    let meta = &bytes[header_len..header_len + meta_len];
    let body_start = header_len + meta_len;
    // 范围/重叠检查
    let mut prev_end = body_start as u64;
    for e in &toc {
        if e.offset < body_start as u64 {
            return Err(LoadError::Invalid(InvalidKind::BadToc));
        }
        let end = e.offset.checked_add(e.raw_len).ok_or(LoadError::Invalid(InvalidKind::BadToc))?;
        if end > footer_start as u64 {
            return Err(LoadError::Invalid(InvalidKind::BadToc));
        }
        if e.offset < prev_end {
            return Err(LoadError::Invalid(InvalidKind::BadToc));
        }
        prev_end = end;
    }
    // footer 校验
    let file_hash = &bytes[footer_start..footer_start + 32];
    let file_len = u64::from_le_bytes(bytes[footer_start + 32..footer_start + 40].try_into().unwrap());
    if file_len != bytes.len() as u64 {
        return Err(LoadError::Invalid(InvalidKind::Truncated));
    }
    let got_hash = blake3::hash(&bytes[..footer_start]);
    if got_hash != file_hash {
        let mut want = [0u8; 32];
        want.copy_from_slice(file_hash);
        return Err(LoadError::ChecksumMismatch { got: got_hash, want });
    }
    // 逐段校验
    let mut bodies = Vec::with_capacity(toc.len());
    for e in &toc {
        let b = &bytes[e.offset as usize..(e.offset + e.raw_len) as usize];
        let got = blake3::hash(b);
        if got != e.section_hash {
            return Err(LoadError::ChecksumMismatch { got, want: e.section_hash });
        }
        bodies.push(b);
    }
    Ok(ParsedFile { major, minor, flags, generator_fp, meta, toc, bodies, file_len: bytes.len() })
}

impl<'a> ParsedFile<'a> {
    fn section(&self, id: u8) -> Result<&'a [u8], LoadError> {
        for (i, e) in self.toc.iter().enumerate() {
            if e.id == id {
                return Ok(self.bodies[i]);
            }
        }
        Err(LoadError::Invalid(InvalidKind::MissingSection(id)))
    }
    fn section_map(&self) -> BTreeMap<u8, &'a [u8]> {
        let mut m = BTreeMap::new();
        for (i, e) in self.toc.iter().enumerate() {
            m.insert(e.id, self.bodies[i]);
        }
        m
    }
}

// ---------------------------------------------------------------------------
// 加载
// ---------------------------------------------------------------------------
pub fn load_bytes(bytes: &[u8], opts: &LoadOptions) -> Result<Loaded, LoadError> {
    let parsed = parse_container(bytes)?;
    if parsed.major == 0 {
        let (v1_bytes, assumed) = migrate_v0_to_v1(&parsed)?;
        let mut loaded = load_bytes(&v1_bytes, opts)?;
        let mut all = assumed;
        all.extend(loaded.assumed);
        loaded.assumed = all;
        loaded.from = (0, parsed.minor);
        return Ok(loaded);
    }
    if parsed.major != FORMAT_MAJOR {
        return Err(LoadError::UnsupportedVersion(parsed.major, parsed.minor));
    }
    decode_v1(&parsed, opts)
}

fn decode_v1(parsed: &ParsedFile<'_>, opts: &LoadOptions) -> Result<Loaded, LoadError> {
    // 段 0..=22 全部必须存在（v1）
    let map = parsed.section_map();
    for id in 0..NUM_SECTIONS {
        if !map.contains_key(&id) {
            return Err(LoadError::Invalid(InvalidKind::MissingSection(id)));
        }
    }
    if map[&SEC_MAGIC] != b"WBSV" {
        return Err(LoadError::Invalid(InvalidKind::BadSection0));
    }
    // 段 1 一致性
    {
        let mut r = Rd::new(map[&SEC_HEADER]);
        let major = r.u16()?;
        let minor = r.u16()?;
        let flags = r.u32()?;
        let gfp = r.array::<32>()?;
        let ml = r.u32()? as usize;
        if ml > r.remaining() {
            return Err(LoadError::Invalid(InvalidKind::BadHeader));
        }
        let meta = r.take(ml)?;
        r.finish("header_toc")?;
        if major != parsed.major || minor != parsed.minor || flags != parsed.flags || gfp != parsed.generator_fp || meta != parsed.meta {
            return Err(LoadError::Invalid(InvalidKind::BadHeader));
        }
    }
    let world_id: [u8; 16] = map[&SEC_WORLD_ID].try_into().map_err(|_| LoadError::Invalid(InvalidKind::BadCount))?;
    let rule_hash: [u8; 32] = map[&SEC_RULE_HASH].try_into().map_err(|_| LoadError::Invalid(InvalidKind::BadCount))?;
    let content_hash: [u8; 32] = map[&SEC_DATA_HASH].try_into().map_err(|_| LoadError::Invalid(InvalidKind::BadCount))?;
    let generator_fp = parsed.generator_fp;

    // 步 4：world_id / rule_hash / content_hash 门禁
    if let Some(exp) = opts.expected_world_id {
        if exp != world_id {
            return Err(LoadError::Invalid(InvalidKind::WorldIdMismatch));
        }
    }
    if !opts.allow_mismatch {
        if let Some(exp) = opts.expect_rule_hash {
            if exp != rule_hash {
                return Err(LoadError::Invalid(InvalidKind::RuleHashMismatch));
            }
        }
        if let Some(exp) = opts.expect_content_hash {
            if exp != content_hash {
                return Err(LoadError::Invalid(InvalidKind::ContentHashMismatch));
            }
        }
    }

    // 段 5
    let (tick, epoch, seq, world_seed) = {
        let mut r = Rd::new(map[&SEC_CLOCK]);
        let t = r.u64()?;
        let e = r.u64()?;
        let s = r.u64()?;
        let seed = r.u64()?;
        r.finish("clock_rng_root")?;
        (t, e, s, seed)
    };
    // 段 6
    let highwater = {
        let mut r = Rd::new(map[&SEC_HIGHWATER]);
        let mut hw = [0u64; NUM_ID_DOMAINS];
        for v in hw.iter_mut() {
            *v = r.u64()?;
        }
        r.finish("id_highwater")?;
        hw
    };
    let entities = {
        let mut r = Rd::new(map[&SEC_ROSTER]);
        decode_entities(&mut r, &highwater)?
    };
    let kin_edges = {
        let mut r = Rd::new(map[&SEC_KIN]);
        decode_kin(&mut r, &highwater)?
    };
    let (items, reservations) = {
        let mut r = Rd::new(map[&SEC_CUSTODY]);
        decode_items(&mut r, &highwater)?
    };
    let chunk_states = {
        let mut r = Rd::new(map[&SEC_CHUNKS]);
        decode_chunks_state(&mut r)?
    };
    let (jobs, ops) = {
        let mut r = Rd::new(map[&SEC_JOBS]);
        decode_jobs(&mut r, &highwater)?
    };
    let beliefs = {
        let mut r = Rd::new(map[&SEC_BELIEFS]);
        decode_beliefs(&mut r)?
    };
    let outbox = {
        let mut r = Rd::new(map[&SEC_OUTBOX]);
        decode_outbox(&mut r)?
    };
    let facts = {
        let mut r = Rd::new(map[&SEC_FACTS]);
        decode_facts(&mut r, &highwater)?
    };
    let transport = {
        let mut r = Rd::new(map[&SEC_TRANSPORT]);
        decode_transport(&mut r)?
    };

    // 段 18 子区
    let terrain_payload = map[&SEC_TERRAIN];
    let mut sub_map: BTreeMap<u16, &[u8]> = BTreeMap::new();
    {
        let mut r = Rd::new(terrain_payload);
        let n = r.u16()? as usize;
        if n > 16 {
            return Err(LoadError::Invalid(InvalidKind::BadCount));
        }
        for _ in 0..n {
            let sid = r.u16()?;
            let len = r.u32()? as usize;
            if len > r.remaining() {
                return Err(LoadError::DecodeLimit { section: "terrain", declared: len as u64, actual: r.remaining() as u64 });
            }
            let p = r.take(len)?;
            sub_map.insert(sid, p);
        }
        r.finish("terrain")?;
    }
    let terrain = decode_18a(sub_map.get(&1).ok_or(LoadError::Invalid(InvalidKind::MissingSection(18)))?)?;
    // 先搭一个临时 World 以复用 18B/18C 的边界检查
    let mut world = World {
        world_id,
        rule_hash,
        content_hash,
        generator_fp,
        tick,
        epoch,
        seq,
        world_seed,
        highwater,
        terrain,
        eco: BTreeMap::new(),
        elem: BTreeMap::new(),
        chunk_states,
        entities,
        kin_edges,
        items,
        reservations,
        jobs,
        ops,
        beliefs,
        outbox,
        facts,
        transport,
        realms: Vec::new(),
        settlements: Vec::new(),
        markets: Vec::new(),
        weather: WeatherState { season: 0, day: 0, wind_x: 0, wind_y: 0, temp_anom: 0, flags: 0 },
        weather_cells: Vec::new(),
        hazards: Vec::new(),
        scheduled_ops: Vec::new(),
        faiths: Vec::new(),
        world_rules: 0,
        rng_stream: Xoshiro256 { s: [0; 4] },
        edit_log: VecDeque::new(),
        gen_version: 0,
        gen_t: 0,
        mods: Vec::new(),
        narrative: Vec::new(),
        external_inputs: Vec::new(),
    };
    world.eco = decode_18b(sub_map.get(&2).ok_or(LoadError::Invalid(InvalidKind::MissingSection(18)))?, &world)?;
    world.elem = decode_18c(sub_map.get(&3).ok_or(LoadError::Invalid(InvalidKind::MissingSection(18)))?, &world)?;
    let (gv, gt, elog) = decode_18d(sub_map.get(&4).ok_or(LoadError::Invalid(InvalidKind::MissingSection(18)))?)?;
    world.gen_version = gv;
    world.gen_t = gt;
    world.edit_log = elog;

    // 段 16
    {
        let mut r = Rd::new(map[&SEC_WORLD_STATE]);
        decode_world_state(&mut r, &mut world)?;
    }
    // 段 17 mods
    {
        let mut r = Rd::new(map[&SEC_MODS]);
        let n = r.count(48, "mods")?;
        for _ in 0..n {
            let mod_id = r.u64()?;
            let version = r.u32()?;
            let content_hash = r.array::<32>()?;
            let enabled = r.u8()?;
            let topo = r.u16()?;
            let _ = r.u8()?;
            world.mods.push(ModPin { mod_id, version, content_hash, enabled, topo });
        }
        r.finish("mods")?;
    }
    // 段 19 / 20（原型为空表）
    for (id, name) in [(SEC_PATCHES, "patches"), (SEC_MOD_DATA, "mod_data")] {
        let mut r = Rd::new(map[&id]);
        let n = r.u32()?;
        if n != 0 {
            return Err(LoadError::DecodeLimit { section: name, declared: n as u64, actual: 0 });
        }
        r.finish(name)?;
    }
    // 段 21 / 22
    world.narrative = decode_s21(map[&SEC_NARRATIVE])?;
    world.external_inputs = decode_s22(map[&SEC_EXTERNAL])?;

    // 步 6：结构校验
    validate_world(&world)?;
    // 步 7：重建派生（原型无派生缓存；生产在此重建 shadow/dist/空间桶）
    // 步 8：核账
    check_ledgers(&world)?;
    Ok(Loaded { world, world_id, assumed: Vec::new(), from: (parsed.major, parsed.minor) })
}

fn validate_world(w: &World) -> Result<(), LoadError> {
    let wd = w.terrain.w as u32;
    let hd = w.terrain.h as u32;
    for e in &w.entities {
        if e.x as u32 >= wd || e.y as u32 >= hd {
            return Err(LoadError::Invalid(InvalidKind::OutOfRange));
        }
    }
    for it in &w.items {
        if it.x as u32 >= wd || it.y as u32 >= hd {
            return Err(LoadError::Invalid(InvalidKind::OutOfRange));
        }
    }
    for j in &w.jobs {
        if j.x as u32 >= wd || j.y as u32 >= hd {
            return Err(LoadError::Invalid(InvalidKind::OutOfRange));
        }
    }
    let n_chunks = w.chunk_count();
    if w.chunk_states.len() != n_chunks {
        return Err(LoadError::Invalid(InvalidKind::OutOfRange));
    }
    for (ci, cs) in w.chunk_states.iter().enumerate() {
        if cs.last_tick > w.tick {
            return Err(LoadError::Invalid(InvalidKind::FutureTick));
        }
        let warm = w.eco.contains_key(&(ci as u32));
        if (cs.warm_alloc != 0) != warm {
            return Err(LoadError::Invalid(InvalidKind::WarmMismatch));
        }
        let cx = ci % w.terrain.chunks_x as usize;
        let cy = ci / w.terrain.chunks_x as usize;
        let erow = wd as usize / ELEM_SIDE;
        let ex0 = cx * (CHUNK_SIDE / ELEM_SIDE);
        let ey0 = cy * (CHUNK_SIDE / ELEM_SIDE);
        let mut any_elem = false;
        for dy in 0..(CHUNK_SIDE / ELEM_SIDE) {
            for dx in 0..(CHUNK_SIDE / ELEM_SIDE) {
                if w.elem.contains_key(&(((ey0 + dy) * erow + (ex0 + dx)) as u32)) {
                    any_elem = true;
                }
            }
        }
        if (cs.elem_active != 0) != any_elem {
            return Err(LoadError::Invalid(InvalidKind::WarmMismatch));
        }
    }
    for f in &w.facts {
        if f.tick > w.tick {
            return Err(LoadError::Invalid(InvalidKind::FutureTick));
        }
    }
    for e in &w.edit_log {
        if e.tick > w.tick || e.x as u32 >= wd || e.y as u32 >= hd {
            return Err(LoadError::Invalid(InvalidKind::FutureTick));
        }
    }
    for m in &w.outbox {
        if m.deliver_at <= w.tick {
            return Err(LoadError::Invalid(InvalidKind::FutureTick));
        }
    }
    for m in &w.markets {
        if m.settlement_id == 0 || m.settlement_id > w.highwater[DOM_SETTLEMENT] {
            return Err(LoadError::Invalid(InvalidKind::OutOfRange));
        }
    }
    for s in &w.settlements {
        if s.x as u32 >= wd || s.y as u32 >= hd {
            return Err(LoadError::Invalid(InvalidKind::OutOfRange));
        }
    }
    Ok(())
}

fn check_ledgers(w: &World) -> Result<(), LoadError> {
    if w.entities.len() as u64 > w.highwater[DOM_PERSON] {
        return Err(LoadError::LedgerMismatch(format!("entities {} > highwater {}", w.entities.len(), w.highwater[DOM_PERSON])));
    }
    if w.facts.len() as u64 > w.highwater[DOM_EVENT] {
        return Err(LoadError::LedgerMismatch("facts > highwater[event]".into()));
    }
    if w.items.len() as u64 > w.highwater[DOM_ITEM] {
        return Err(LoadError::LedgerMismatch("items > highwater[item]".into()));
    }
    if w.jobs.len() as u64 > w.highwater[DOM_JOB] {
        return Err(LoadError::LedgerMismatch("jobs > highwater[job]".into()));
    }
    if w.settlements.len() as u64 > w.highwater[DOM_SETTLEMENT] {
        return Err(LoadError::LedgerMismatch("settlements > highwater[settlement]".into()));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// world_hash / PartsHash
// ---------------------------------------------------------------------------
fn enc_s5(w: &World) -> Vec<u8> {
    let mut o = Wr::with_cap(32);
    o.u64(w.tick);
    o.u64(w.epoch);
    o.u64(w.seq);
    o.u64(w.world_seed);
    o.into_vec()
}

fn enc_s6(w: &World) -> Vec<u8> {
    let mut o = Wr::with_cap(104);
    for v in &w.highwater {
        o.u64(*v);
    }
    o.into_vec()
}

fn hash_core(h: &mut Hasher, w: &World) {
    h.update(&enc_s5(w));
    h.update(&enc_s6(w));
    h.update(&w.world_id);
}

fn hash_hashed_sections(h: &mut Hasher, w: &World) {
    h.update(&w.terrain.data);
    h.update(&encode_18b(w));
    h.update(&encode_18c(w));
    h.update(&encode_18d(w));
    h.update(&encode_chunks_state(&w.chunk_states));
    h.update(&encode_entities(&w.entities));
    h.update(&encode_kin(&w.kin_edges));
    h.update(&encode_items(&w.items, &w.reservations));
    h.update(&encode_jobs(&w.jobs, &w.ops));
    h.update(&encode_beliefs(&w.beliefs));
    h.update(&encode_outbox(&w.outbox));
    h.update(&encode_facts(&w.facts));
    h.update(&encode_transport(&w.transport));
    h.update(&encode_world_state(w));
}

/// `world_hash`：覆盖权威状态（热层原始平面字节 + 暖层已分配 + 名册/物品/工单/ops/事实/
/// 世界状态/chunks_state/PRNG 流/编辑账本 + clock + highwater + world_id）；
/// 排除叙事日志、外部输入、Mod 清单、meta、派生缓存。
pub fn world_hash(w: &World, domain: &[u8]) -> [u8; 32] {
    let mut h = Hasher::new();
    h.update(b"WBH1");
    h.update(domain);
    hash_core(&mut h, w);
    hash_hashed_sections(&mut h, w);
    h.finalize()
}

pub const NUM_PARTS: usize = 8;
pub const PART_NAMES: [&str; NUM_PARTS] = ["terrain", "warm", "roster", "items_jobs", "world", "facts", "rng", "meta"];

/// `PartsHash`：8 个部件各 16 B（截断），供失步时先定位部件。
pub fn world_parts(w: &World) -> [[u8; 16]; NUM_PARTS] {
    let mut out = [[0u8; 16]; NUM_PARTS];
    let mk = |tag: u8| -> Hasher {
        let mut h = Hasher::new();
        h.update(b"WBP1");
        h.update(&[tag]);
        h
    };
    // 0 terrain
    let mut h = mk(0);
    h.update(&w.terrain.data);
    let d = h.finalize();
    out[0].copy_from_slice(&d[..16]);
    // 1 warm
    let mut h = mk(1);
    h.update(&encode_18b(w));
    h.update(&encode_18c(w));
    let d = h.finalize();
    out[1].copy_from_slice(&d[..16]);
    // 2 roster
    let mut h = mk(2);
    h.update(&encode_entities(&w.entities));
    h.update(&encode_kin(&w.kin_edges));
    let d = h.finalize();
    out[2].copy_from_slice(&d[..16]);
    // 3 items_jobs
    let mut h = mk(3);
    h.update(&encode_items(&w.items, &w.reservations));
    h.update(&encode_jobs(&w.jobs, &w.ops));
    let d = h.finalize();
    out[3].copy_from_slice(&d[..16]);
    // 4 world
    let mut h = mk(4);
    h.update(&encode_chunks_state(&w.chunk_states));
    h.update(&encode_beliefs(&w.beliefs));
    h.update(&encode_outbox(&w.outbox));
    h.update(&encode_transport(&w.transport));
    h.update(&encode_world_state(w));
    let d = h.finalize();
    out[4].copy_from_slice(&d[..16]);
    // 5 facts
    let mut h = mk(5);
    h.update(&encode_facts(&w.facts));
    h.update(&encode_18d(w));
    let d = h.finalize();
    out[5].copy_from_slice(&d[..16]);
    // 6 rng
    let mut h = mk(6);
    h.update(&enc_s5(w));
    for v in w.rng_stream.s {
        h.update_u64(v);
    }
    let d = h.finalize();
    out[6].copy_from_slice(&d[..16]);
    // 7 meta
    let mut h = mk(7);
    h.update(&enc_s6(w));
    h.update(&w.world_id);
    let d = h.finalize();
    out[7].copy_from_slice(&d[..16]);
    out
}

// ---------------------------------------------------------------------------
// v0-draft12（简化）→ v1 迁移
// ---------------------------------------------------------------------------
/// 构造一个简化 v0 旧档（major=0, minor=1；旧 19 段编号，无 20–22；无 ops 窗口；
/// 段 17=随机状态 world_seed+salt；段 19=旧全文 blake3 占位；段 16=仅 16A 政权）。
/// 仅用于迁移测试与演示，真实 v0-draft12 布局（固定段序无 TOC）标 `[原型未迁移]`。
pub fn encode_v0_legacy(w: &World, salt: u64) -> Vec<u8> {
    let meta: &[u8] = b"";
    let mut s: Vec<(u8, Vec<u8>)> = Vec::new();
    s.push((0, b"WBSV".to_vec()));
    // 段 1：旧版只含 major/minor/flags（12 B）
    let mut s1 = Wr::with_cap(12);
    s1.u16(0);
    s1.u16(1);
    s1.u32(0);
    s.push((1, s1.into_vec()));
    s.push((2, w.world_id.to_vec()));
    s.push((3, w.rule_hash.to_vec()));
    s.push((4, w.content_hash.to_vec()));
    // 旧 5：tick/epoch/seq（无 world_seed）
    let mut c = Wr::with_cap(24);
    c.u64(w.tick);
    c.u64(w.epoch);
    c.u64(w.seq);
    s.push((5, c.into_vec()));
    // 旧 6：8 个旧域高水位（person..realm）
    let mut hw = Wr::with_cap(64);
    for v in &w.highwater[..8] {
        hw.u64(*v);
    }
    s.push((6, hw.into_vec()));
    s.push((7, encode_entities(&w.entities)));
    s.push((8, encode_kin(&w.kin_edges)));
    // 旧 9：仅 items；旧 10：reservations
    let mut s9 = Wr::with_cap(4 + w.items.len() * 30);
    s9.u32(w.items.len() as u32);
    for it in &w.items {
        s9.u64(it.id);
        s9.u64(it.owner);
        s9.u16(it.kind);
        s9.u16(it.x);
        s9.u16(it.y);
        s9.u32(it.qty);
        s9.u32(it.flags);
    }
    s.push((9, s9.into_vec()));
    let mut s10 = Wr::with_cap(4 + w.reservations.len() * 24);
    s10.u32(w.reservations.len() as u32);
    for r in &w.reservations {
        s10.u64(r.item_id);
        s10.u64(r.owner);
        s10.u8(r.kind);
        s10.u8(r.flags);
        s10.u32(r.ttl);
        s10.u16(r.pad);
    }
    s.push((10, s10.into_vec()));
    // 旧 11：仅 jobs（无 ops 窗口）
    let mut j = Wr::with_cap(4 + w.jobs.len() * 40);
    j.u32(w.jobs.len() as u32);
    for jb in &w.jobs {
        j.u64(jb.id);
        j.u64(jb.assignee);
        j.u64(jb.target);
        j.u16(jb.kind);
        j.u8(jb.state);
        j.u8(jb.phase);
        j.u16(jb.x);
        j.u16(jb.y);
        j.u32(jb.progress);
        j.u16(jb.priority);
        j.u16(jb.flags);
    }
    s.push((11, j.into_vec()));
    s.push((12, encode_beliefs(&w.beliefs)));
    s.push((13, encode_outbox(&w.outbox)));
    s.push((14, encode_facts(&w.facts)));
    s.push((15, encode_transport(&w.transport)));
    // 旧 16：仅 16A 政权
    s.push((16, encode_16a(w)));
    // 旧 17：随机状态 world_seed + salt
    let mut rng17 = Wr::with_cap(16);
    rng17.u64(w.world_seed);
    rng17.u64(salt);
    s.push((17, rng17.into_vec()));
    // 旧 18：仅 18A 地形
    s.push((18, encode_18a(&w.terrain)));
    // 旧 19：旧全文 blake3 占位（16 B）
    let mut h19 = Wr::with_cap(16);
    h19.u64(w.tick);
    h19.u64(w.seq);
    s.push((19, h19.into_vec()));
    // 旧 20–22 不存在（v0 只有 0..19）
    build_container(0, 1, 0, &w.generator_fp, meta, &s)
}

fn migrate_v0_to_v1(parsed: &ParsedFile<'_>) -> Result<(Vec<u8>, Vec<Assumption>), LoadError> {
    let map = parsed.section_map();
    let mut assumed = Vec::new();
    let mut out: Vec<(u8, Vec<u8>)> = Vec::with_capacity(23);
    let need = |id: u8| -> Result<&[u8], LoadError> {
        map.get(&id).copied().ok_or(LoadError::MigrationFailed(format!("v0 missing section {id}")))
    };
    // 0..4
    out.push((0, need(0)?.to_vec()));
    // 新段 1：重建 v1 头（major=1, minor=0, flags, generator_fp, meta_len=0）
    {
        let mut o = Wr::with_cap(44);
        o.u16(FORMAT_MAJOR);
        o.u16(FORMAT_MINOR);
        o.u32(parsed.flags);
        o.bytes(&parsed.generator_fp);
        o.u32(0);
        out.push((1, o.into_vec()));
    }
    out.push((2, need(2)?.to_vec()));
    out.push((3, need(3)?.to_vec()));
    out.push((4, need(4)?.to_vec()));
    // 段 5：旧 5 (tick, epoch, seq) + 旧 17 (world_seed, salt)；丢 salt
    {
        let old5 = need(5)?;
        let old17 = need(17)?;
        if old5.len() != 24 || old17.len() != 16 {
            return Err(LoadError::MigrationFailed("v0 clock/rng_state size".into()));
        }
        let mut r = Rd::new(old5);
        let tick = r.u64()?;
        let epoch = r.u64()?;
        let seq = r.u64()?;
        let mut r17 = Rd::new(old17);
        let world_seed = r17.u64()?;
        let _salt = r17.u64()?;
        let mut o = Wr::with_cap(32);
        o.u64(tick);
        o.u64(epoch);
        o.u64(seq);
        o.u64(world_seed);
        out.push((5, o.into_vec()));
        assumed.push(Assumption::MissingField { section: "clock_rng_root", field: "salt" });
    }
    // 段 6：旧 8 域 → 13 域，补 5 个新域为 0
    {
        let old6 = need(6)?;
        if old6.len() != 64 {
            return Err(LoadError::MigrationFailed("v0 highwater size".into()));
        }
        let mut o = Wr::with_cap(104);
        o.bytes(old6);
        for _ in 8..NUM_ID_DOMAINS {
            o.u64(0);
        }
        out.push((6, o.into_vec()));
        assumed.push(Assumption::MissingField { section: "id_highwater", field: "motion,hazard,weather,narrative,mod_cmd_seq" });
    }
    // 7, 8 原样
    out.push((7, need(7)?.to_vec()));
    out.push((8, need(8)?.to_vec()));
    // 段 9：旧 9 (items) + 旧 10 (reservations) 合并
    {
        let old9 = need(9)?;
        let old10 = map.get(&10).copied().unwrap_or(&[]);
        // 旧 9 为 count+items；新 9 = 旧 9 字节 + 旧 10 的 reservations 部分
        let mut o = Vec::with_capacity(old9.len() + old10.len());
        o.extend_from_slice(old9);
        if old10.is_empty() {
            let mut z = Wr::with_cap(4);
            z.u32(0);
            o.extend_from_slice(&z.into_vec());
        } else {
            o.extend_from_slice(old10);
        }
        out.push((9, o));
        assumed.push(Assumption::MissingField { section: "custody_reservations", field: "reservations_legacy_seg10_merged" });
    }
    // 10 chunks_state：旧 v0 没有？按 §7.4 旧 10 是预留，chunks_state 为新增：构造全默认
    {
        // 旧 v0 无 chunks_state；由地形尺寸推默认（Active）
        let terrain_old = need(18)?;
        let mut r = Rd::new(terrain_old);
        let _cs = r.u16()?;
        let w = r.u16()?;
        let h = r.u16()?;
        let cx = r.u16()?;
        let cy = r.u16()?;
        let n = cx as usize * cy as usize;
        let mut o = Wr::with_cap(4 + n * 24);
        o.u32(n as u32);
        let _ = (w, h);
        for _ in 0..n {
            o.u8(0); // mode Active
            o.u8(1); // active
            o.u8(0);
            o.u8(0);
            o.u8(0);
            o.u8(0);
            o.u8(0);
            o.u8(0);
            o.u64(0);
            o.u32(1);
            o.u32(0);
        }
        out.push((10, o.into_vec()));
        assumed.push(Assumption::MissingField { section: "chunks_state", field: "all_chunks_default_active" });
    }
    // 11 jobs_ops：旧 11 jobs + 空 ops 窗口
    {
        let old11 = need(11)?;
        let mut o = Vec::with_capacity(old11.len() + 4);
        o.extend_from_slice(old11);
        let mut z = Wr::with_cap(4);
        z.u32(0);
        o.extend_from_slice(&z.into_vec());
        out.push((11, o));
        assumed.push(Assumption::MissingField { section: "jobs_ops", field: "ops_window" });
    }
    // 12..15 原样
    for id in 12..=15u8 {
        out.push((id, need(id)?.to_vec()));
    }
    // 16：旧 16 仅 16A → 新 16 五个子区（16B–16E 空/默认）
    {
        let old16 = need(16)?;
        let mut o = Wr::with_cap(64 + old16.len());
        o.u16(5);
        // 16A
        o.u16(1);
        o.u32(old16.len() as u32);
        o.bytes(old16);
        // 16B 空
        let mut b = Wr::with_cap(8);
        b.u32(0);
        b.u32(0);
        o.u16(2);
        o.u32(b.buf.len() as u32);
        o.bytes(&b.buf);
        // 16C 默认天气（season0 day0 wind 3,-2 anom0 flags0；无格/灾/定时）
        let mut c = Wr::with_cap(24);
        c.u16(0);
        c.u16(0);
        c.i16(3);
        c.i16(-2);
        c.i16(0);
        c.u16(0);
        c.u32(0);
        c.u32(0);
        c.u32(0);
        o.u16(3);
        o.u32(c.buf.len() as u32);
        o.bytes(&c.buf);
        // 16D 空
        let mut d = Wr::with_cap(4);
        d.u32(0);
        o.u16(4);
        o.u32(4);
        o.bytes(&d.buf);
        // 16E：world_rules=0 + rng_stream 由 world_seed 默认派生（同 synthetic 默认）
        let seed = {
            let mut r = Rd::new(need(5)?);
            let _ = r.u64()?;
            let _ = r.u64()?;
            let _ = r.u64()?;
            let mut r17 = Rd::new(need(17)?);
            r17.u64()?
        };
        let rs = Xoshiro256::from_seed(seed ^ 0xDEAD_BEEF);
        let mut e = Wr::with_cap(36);
        e.u32(0);
        for v in rs.s {
            e.u64(v);
        }
        o.u16(5);
        o.u32(e.buf.len() as u32);
        o.bytes(&e.buf);
        out.push((16, o.into_vec()));
        assumed.push(Assumption::MissingField { section: "world_state", field: "16B..16E" });
    }
    // 17 mods：旧 17 是随机状态，已并入段 5 → 新 17 空 mods
    {
        let mut o = Wr::with_cap(4);
        o.u32(0);
        out.push((17, o.into_vec()));
        assumed.push(Assumption::MissingField { section: "mods", field: "legacy_rng_state_moved_to_clock" });
    }
    // 18 terrain：旧 18 仅 18A → 新 18 四个子区（18B/18C 空，18D 默认 gen_version=1, gen_t=256, edit_log 空）
    {
        let old18 = need(18)?;
        let mut o = Wr::with_cap(64 + old18.len());
        o.u16(4);
        o.u16(1);
        o.u32(old18.len() as u32);
        o.bytes(old18);
        let mut z = Wr::with_cap(4);
        z.u32(0);
        o.u16(2);
        o.u32(4);
        o.bytes(&z.buf);
        o.u16(3);
        o.u32(4);
        o.bytes(&z.buf);
        let mut d = Wr::with_cap(12);
        d.u32(1); // gen_version
        d.u32(256); // gen_t
        d.u32(0); // edit_log
        o.u16(4);
        o.u32(d.buf.len() as u32);
        o.bytes(&d.buf);
        out.push((18, o.into_vec()));
        assumed.push(Assumption::MissingField { section: "terrain", field: "18B,18C,18D" });
    }
    // 19 patches：旧 19 是全文 blake3 → 迁到 footer（重新计算）；新 19 空
    {
        let mut o = Wr::with_cap(4);
        o.u32(0);
        out.push((19, o.into_vec()));
        assumed.push(Assumption::MissingField { section: "patches", field: "legacy_seg19_checksum_moved_to_footer" });
    }
    // 20..22：旧档没有，视为空并记 Assumption::MissingField
    for (id, name) in [(20u8, "mod_data"), (21u8, "narrative_log"), (22u8, "external_inputs")] {
        let mut o = Wr::with_cap(4);
        o.u32(0);
        out.push((id, o.into_vec()));
        assumed.push(Assumption::MissingField { section: name, field: "section_absent_in_v0" });
    }
    let bytes = build_container(FORMAT_MAJOR, FORMAT_MINOR, 0, &parsed.generator_fp, &[], &out);
    Ok((bytes, assumed))
}

// ---------------------------------------------------------------------------
// 单元测试
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    fn small_world() -> World {
        World::synthetic(256, 256, 2000, 4242)
    }

    #[test]
    fn roundtrip_world_hash_and_bytes() {
        let mut w = small_world();
        // 跑几步让状态非初始
        let cmds = vec![Command { seq: 1, tick: 0, kind: CmdKind::RaiseElev { x: 50, y: 50, radius: 6, delta: 120 } }];
        w.step(&cmds);
        let h_before = world_hash(&w, b"sim");
        let parts_before = world_parts(&w);
        let meta = br#"{"name":"proto","tick":1}"#;
        let bytes = save_to_bytes(&w, meta);
        let loaded = load_bytes(&bytes, &LoadOptions::default()).expect("load ok");
        assert_eq!(loaded.from, (FORMAT_MAJOR, FORMAT_MINOR));
        assert_eq!(world_hash(&loaded.world, b"sim"), h_before, "world_hash must roundtrip byte-identical");
        assert_eq!(world_parts(&loaded.world), parts_before);
        // 重编码字节一致（规范编码）
        let bytes2 = save_to_bytes(&loaded.world, meta);
        assert_eq!(bytes, bytes2, "re-encode must be byte-identical");
        assert_eq!(loaded.world.tick, 1);
        assert_eq!(loaded.world.narrative.len(), w.narrative.len());
    }

    #[test]
    fn tamper_detected_everywhere() {
        let w = small_world();
        let bytes = save_to_bytes(&w, b"");
        let n = bytes.len();
        // 1) 段体 1 bit 翻转 → ChecksumMismatch
        let mut b = bytes.clone();
        b[n - 100] ^= 1;
        let e = load_bytes(&b, &LoadOptions::default()).err().expect("must fail");
        assert_eq!(e.code(), "ChecksumMismatch", "{e}");
        // 2) magic 翻转 → Invalid(BadMagic)
        let mut b = bytes.clone();
        b[0] ^= 0x20;
        let e = load_bytes(&b, &LoadOptions::default()).err().unwrap();
        assert_eq!(e, LoadError::Invalid(InvalidKind::BadMagic));
        // 3) footer file_len 翻转 → Truncated / ChecksumMismatch
        let mut b = bytes.clone();
        b[n - 1] ^= 1;
        let e = load_bytes(&b, &LoadOptions::default()).err().unwrap();
        assert!(matches!(e, LoadError::Invalid(InvalidKind::Truncated) | LoadError::ChecksumMismatch { .. }), "{e}");
        // 4) footer file_hash 翻转 → ChecksumMismatch
        let mut b = bytes.clone();
        b[n - 40] ^= 1;
        let e = load_bytes(&b, &LoadOptions::default()).err().unwrap();
        assert_eq!(e.code(), "ChecksumMismatch");
        // 5) TOC offset 翻转 → BadToc 或 ChecksumMismatch（取决于翻转位）
        let mut b = bytes.clone();
        b[50 + 8 + 2 + 4 + 2] ^= 0x80; // 第 1 条 TOC 的 offset 高位
        let e = load_bytes(&b, &LoadOptions::default()).err().unwrap();
        assert!(matches!(e, LoadError::Invalid(InvalidKind::BadToc) | LoadError::ChecksumMismatch { .. }), "{e}");
        // 6) 截断 → Truncated / BadToc
        let e = load_bytes(&bytes[..bytes.len() - 10], &LoadOptions::default()).err().unwrap();
        assert!(matches!(e, LoadError::Invalid(InvalidKind::Truncated) | LoadError::Invalid(InvalidKind::BadToc)), "{e}");
    }

    #[test]
    fn corrupt_section_payload_reports_section_hash() {
        let w = small_world();
        let bytes = save_to_bytes(&w, b"");
        // 解析 TOC 找段 7 (roster) 的偏移
        let parsed = parse_container(&bytes).unwrap();
        let ent = parsed.toc.iter().find(|e| e.id == SEC_ROSTER).unwrap();
        let mut b = bytes.clone();
        b[ent.offset as usize + 10] ^= 0x04;
        let e = load_bytes(&b, &LoadOptions::default()).err().unwrap();
        assert_eq!(e.code(), "ChecksumMismatch");
    }

    #[test]
    fn version_rejected_and_mismatch_policy() {
        let w = small_world();
        let mut bytes = save_to_bytes(&w, b"");
        // 更高 major → UnsupportedVersion
        bytes[4..6].copy_from_slice(&(FORMAT_MAJOR + 1).to_le_bytes());
        // 改头后 file_hash 也不符，但版本检查先于 footer 校验（步 1）
        let e = load_bytes(&bytes, &LoadOptions::default()).err().unwrap();
        assert!(matches!(e, LoadError::UnsupportedVersion(2, 0)), "{e}");
        // rule/content 不符策略
        let bytes = save_to_bytes(&w, b"");
        let mut opts = LoadOptions::default();
        opts.expect_rule_hash = Some([9u8; 32]);
        let e = load_bytes(&bytes, &opts).err().unwrap();
        assert_eq!(e, LoadError::Invalid(InvalidKind::RuleHashMismatch));
        let mut opts = LoadOptions::default();
        opts.expect_content_hash = Some([7u8; 32]);
        let e = load_bytes(&bytes, &opts).err().unwrap();
        assert_eq!(e, LoadError::Invalid(InvalidKind::ContentHashMismatch));
        let mut opts = LoadOptions::default();
        opts.expect_rule_hash = Some([9u8; 32]);
        opts.allow_mismatch = true;
        assert!(load_bytes(&bytes, &opts).is_ok());
        let mut opts = LoadOptions::default();
        opts.expected_world_id = Some([1u8; 16]);
        let e = load_bytes(&bytes, &opts).err().unwrap();
        assert_eq!(e, LoadError::Invalid(InvalidKind::WorldIdMismatch));
    }

    #[test]
    fn hash_determinism_and_exclusions() {
        let a = small_world();
        let mut b = small_world();
        assert_eq!(world_hash(&a, b"sim"), world_hash(&b, b"sim"));
        assert_ne!(world_hash(&a, b"sim"), world_hash(&a, b"other-domain"));
        // 叙事日志/外部输入/Mod 清单/meta 不进 world_hash，但进 file_hash
        b.narrative[0].text.push_str(" (edited)");
        b.external_inputs[0].body.push(1);
        b.mods[0].version += 1;
        assert_eq!(world_hash(&a, b"sim"), world_hash(&b, b"sim"), "narrative/external/mods excluded from world_hash");
        let ba = save_to_bytes(&a, b"");
        let bb = save_to_bytes(&b, b"");
        assert_ne!(blake3::hash(&ba), blake3::hash(&bb), "file_hash covers narrative/external/mods");
        // 热层/名册/PRNG 流/tick 进 world_hash
        b.terrain.set(3, 3, P_BIOME, 9);
        assert_ne!(world_hash(&a, b"sim"), world_hash(&b, b"sim"));
        let mut c = small_world();
        c.entities[0].hp ^= 1;
        assert_ne!(world_hash(&a, b"sim"), world_hash(&c, b"sim"));
        let mut d = small_world();
        d.rng_stream.s[0] ^= 1;
        assert_ne!(world_hash(&a, b"sim"), world_hash(&d, b"sim"));
        let mut e = small_world();
        e.tick += 1;
        assert_ne!(world_hash(&a, b"sim"), world_hash(&e, b"sim"));
        // 同状态不同构造顺序（Vec 容量）不影响哈希
        let mut f = small_world();
        f.entities.shrink_to_fit();
        f.narrative.shrink_to_fit();
        assert_eq!(world_hash(&a, b"sim"), world_hash(&f, b"sim"));
    }

    #[test]
    fn minimal_and_empty_worlds() {
        for (w, h) in [(1u16, 1u16), (64, 64), (65, 33)] {
            let world = World::minimal(w, h);
            let bytes = save_to_bytes(&world, b"");
            let loaded = load_bytes(&bytes, &LoadOptions::default()).expect("minimal load");
            assert_eq!(loaded.world.terrain.w, w);
            assert_eq!(loaded.world.terrain.h, h);
            assert_eq!(world_hash(&world, b"sim"), world_hash(&loaded.world, b"sim"));
        }
        // 空段：0 实体 + 空地形（全零）也往返
        let mut z = World::minimal(64, 64);
        for b in z.terrain.data.iter_mut() {
            *b = 0;
        }
        let bytes = save_to_bytes(&z, b"");
        let loaded = load_bytes(&bytes, &LoadOptions::default()).unwrap();
        assert_eq!(world_hash(&z, b"sim"), world_hash(&loaded.world, b"sim"));
    }

    #[test]
    fn rle_roundtrip_and_ratio() {
        let w = World::synthetic(256, 256, 100, 7);
        let enc = encode_18a(&w.terrain);
        let t2 = decode_18a(&enc).unwrap();
        assert_eq!(w.terrain.data, t2.data);
        assert!(enc.len() < w.terrain.data.len(), "RLE should compress synthetic terrain");
        // 单平面 run 和必须 = 4096：构造一个坏平面 payload 验证 BadRle
        let mut p = Vec::new();
        p.extend_from_slice(&(CHUNK_SIDE as u16).to_le_bytes());
        p.extend_from_slice(&1u16.to_le_bytes());
        p.extend_from_slice(&1u16.to_le_bytes());
        p.extend_from_slice(&1u16.to_le_bytes());
        p.extend_from_slice(&1u16.to_le_bytes());
        p.push(0);
        p.push(0);
        // 第一平面：1 run len=100（!= 4096）
        p.extend_from_slice(&1u16.to_le_bytes());
        p.push(0);
        p.extend_from_slice(&100u16.to_le_bytes());
        let e = decode_18a(&p).err().unwrap();
        assert_eq!(e, LoadError::Invalid(InvalidKind::BadRle));
    }

    #[test]
    fn migration_v0_to_v1() {
        let w = World::minimal(64, 64);
        let v0 = encode_v0_legacy(&w, 99);
        let loaded = load_bytes(&v0, &LoadOptions::default()).expect("migrate v0 ok");
        assert_eq!(loaded.from, (0, 1));
        assert_eq!(world_hash(&loaded.world, b"sim"), world_hash(&w, b"sim"));
        assert!(loaded.assumed.iter().any(|a| matches!(a, Assumption::MissingField { section: "clock_rng_root", field: "salt" })));
        assert!(loaded.assumed.iter().any(|a| matches!(a, Assumption::MissingField { section: "narrative_log", .. })));
        assert!(loaded.assumed.iter().any(|a| matches!(a, Assumption::MissingField { section: "external_inputs", .. })));
        assert!(loaded.assumed.len() >= 8, "assumptions={:?}", loaded.assumed);
        // 迁移后再存为 v1 可正常读
        let v1 = save_to_bytes(&loaded.world, b"");
        let l2 = load_bytes(&v1, &LoadOptions::default()).unwrap();
        assert_eq!(world_hash(&l2.world, b"sim"), world_hash(&w, b"sim"));
    }

    #[test]
    fn decode_limit_on_forged_count() {
        // 构造一个合法容器但 roster 段声明超大 count：需绕过 section_hash，故直接调 decode_entities
        let mut r = Rd::new(&[0xFF, 0xFF, 0xFF, 0x7F, 0, 0, 0, 0]);
        let hw = [0u64; NUM_ID_DOMAINS];
        let e = decode_entities(&mut r, &hw).err().unwrap();
        assert!(matches!(e, LoadError::DecodeLimit { .. }), "{e}");
    }
}
