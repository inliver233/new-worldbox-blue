//! If-世界分支（P1 门控核心）：全量复制 A / 稀疏增量 B / COW 块 B-cow，分支演化、恢复与 diff。
//!
//! - 分支身份：`world_seed` 不变（受控反事实）、`tick` 从分叉点连续、新 `world_id`（由
//!   `branch_id` 确定性派生）、`branch_id` 命名空间、`epoch=0`、`seq=0`；不进原主线。
//! - 增量存储：
//!   * A 全量：分支 = 完整快照 blob（meta + blob）。
//!   * B 稀疏：分支 = base 关键帧引用 + meta + `SparseDelta`（改动格 (idx,16B)、实体 upsert/delete、
//!     新事件、命令、状态尾 tail）；分叉瞬间 delta 为空。
//!   * B-cow：分支 = base 关键帧引用 + meta + 64×64 块级 COW 索引（bitmap）+ 首写复制块（每块 64 KiB raw）。
//! - 恢复：A = load_snapshot(blob)；B 冷 = load_snapshot(base) + apply delta；B 暖 = clone(base) + apply delta；
//!   B-cow = load_snapshot(base) + 覆盖 owned 块。

#![allow(dead_code)]

use std::time::Instant;

use crate::snapshot::{load_snapshot, save_snapshot, CHUNK, LoadError};
use crate::timeline::{ScriptKind, generate_commands, ms};
use crate::world::*;

pub const BRANCH_KIND_WHATIF: u8 = 1;
pub const SEED_POLICY_SAME: u8 = 0;

// ---------------------------------------------------------------------------
// BranchMeta
// ---------------------------------------------------------------------------
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BranchMeta {
    pub branch_id: u64,
    pub name: String,
    pub parent_world_id: [u8; 16],
    pub parent_tick: u64,
    pub parent_world_hash: [u8; 32],
    pub parent_state_hash: [u8; 32],
    pub world_id: [u8; 16],
    pub fork_tick: u64,
    pub seed_policy: u8,
    pub kind: u8,
}

const META_MAGIC: &[u8; 10] = b"WTM-BMETA1";

impl BranchMeta {
    pub fn encode(&self) -> Vec<u8> {
        let mut o = Vec::with_capacity(160);
        o.extend_from_slice(META_MAGIC);
        o.extend_from_slice(&self.branch_id.to_le_bytes());
        o.extend_from_slice(&(self.name.len() as u16).to_le_bytes());
        o.extend_from_slice(self.name.as_bytes());
        o.extend_from_slice(&self.parent_world_id);
        o.extend_from_slice(&self.parent_tick.to_le_bytes());
        o.extend_from_slice(&self.parent_world_hash);
        o.extend_from_slice(&self.parent_state_hash);
        o.extend_from_slice(&self.world_id);
        o.extend_from_slice(&self.fork_tick.to_le_bytes());
        o.push(self.seed_policy);
        o.push(self.kind);
        o
    }
    pub fn decode(b: &[u8]) -> Result<BranchMeta, String> {
        if b.len() < 12 || &b[0..10] != META_MAGIC {
            return Err("bad meta magic".into());
        }
        let mut p = 10usize;
        let rd = |p: &mut usize, n: usize| -> Result<&[u8], String> {
            if *p + n > b.len() {
                return Err("meta truncated".into());
            }
            let s = &b[*p..*p + n];
            *p += n;
            Ok(s)
        };
        let branch_id = u64::from_le_bytes(rd(&mut p, 8)?.try_into().unwrap());
        let name_len = u16::from_le_bytes(rd(&mut p, 2)?.try_into().unwrap()) as usize;
        let name = String::from_utf8_lossy(rd(&mut p, name_len)?).into_owned();
        let parent_world_id: [u8; 16] = rd(&mut p, 16)?.try_into().unwrap();
        let parent_tick = u64::from_le_bytes(rd(&mut p, 8)?.try_into().unwrap());
        let parent_world_hash: [u8; 32] = rd(&mut p, 32)?.try_into().unwrap();
        let parent_state_hash: [u8; 32] = rd(&mut p, 32)?.try_into().unwrap();
        let world_id: [u8; 16] = rd(&mut p, 16)?.try_into().unwrap();
        let fork_tick = u64::from_le_bytes(rd(&mut p, 8)?.try_into().unwrap());
        let seed_policy = rd(&mut p, 1)?[0];
        let kind = rd(&mut p, 1)?[0];
        Ok(BranchMeta {
            branch_id,
            name,
            parent_world_id,
            parent_tick,
            parent_world_hash,
            parent_state_hash,
            world_id,
            fork_tick,
            seed_policy,
            kind,
        })
    }
}

// ---------------------------------------------------------------------------
// BranchTail：分支恢复所需的时钟/身份/指标/累加器
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BranchTail {
    pub tick: u64,
    pub seq: u64,
    pub epoch: u32,
    pub branch_id: u64,
    pub world_id: [u8; 16],
    pub rng_state: u64,
    pub next_entity_id: u32,
    pub next_event_id: u32,
    pub metrics: Metrics,
    pub terrain_acc: [u64; 2],
    pub entity_acc: [u64; 2],
}

pub const TAIL_BYTES: usize = 8 + 8 + 4 + 8 + 16 + 8 + 4 + 4 + 36 + 16 + 16;

fn tail_of(w: &World) -> BranchTail {
    BranchTail {
        tick: w.tick,
        seq: w.seq,
        epoch: w.epoch,
        branch_id: w.branch_id,
        world_id: w.world_id,
        rng_state: w.rng_state,
        next_entity_id: w.next_entity_id,
        next_event_id: w.next_event_id,
        metrics: w.metrics,
        terrain_acc: w.terrain_acc,
        entity_acc: w.entity_acc,
    }
}

fn tail_encode(t: &BranchTail) -> [u8; TAIL_BYTES] {
    let mut b = [0u8; TAIL_BYTES];
    let mut p = 0usize;
    let mut w = |bytes: &[u8]| {
        b[p..p + bytes.len()].copy_from_slice(bytes);
        p += bytes.len();
    };
    w(&t.tick.to_le_bytes());
    w(&t.seq.to_le_bytes());
    w(&t.epoch.to_le_bytes());
    w(&t.branch_id.to_le_bytes());
    w(&t.world_id);
    w(&t.rng_state.to_le_bytes());
    w(&t.next_entity_id.to_le_bytes());
    w(&t.next_event_id.to_le_bytes());
    w(&t.metrics.population.to_le_bytes());
    w(&t.metrics.settlements.to_le_bytes());
    w(&t.metrics.realms.to_le_bytes());
    w(&t.metrics.food.to_le_bytes());
    w(&t.metrics.water_cells.to_le_bytes());
    w(&t.metrics.elev_sum.to_le_bytes());
    w(&t.metrics.events_count.to_le_bytes());
    w(&t.terrain_acc[0].to_le_bytes());
    w(&t.terrain_acc[1].to_le_bytes());
    w(&t.entity_acc[0].to_le_bytes());
    w(&t.entity_acc[1].to_le_bytes());
    debug_assert_eq!(p, TAIL_BYTES);
    b
}

fn tail_decode(b: &[u8]) -> Result<BranchTail, String> {
    if b.len() < TAIL_BYTES {
        return Err("tail truncated".into());
    }
    let mut p = 0usize;
    let mut r = |n: usize| -> &[u8] {
        let s = &b[p..p + n];
        p += n;
        s
    };
    let tick = u64::from_le_bytes(r(8).try_into().unwrap());
    let seq = u64::from_le_bytes(r(8).try_into().unwrap());
    let epoch = u32::from_le_bytes(r(4).try_into().unwrap());
    let branch_id = u64::from_le_bytes(r(8).try_into().unwrap());
    let world_id: [u8; 16] = r(16).try_into().unwrap();
    let rng_state = u64::from_le_bytes(r(8).try_into().unwrap());
    let next_entity_id = u32::from_le_bytes(r(4).try_into().unwrap());
    let next_event_id = u32::from_le_bytes(r(4).try_into().unwrap());
    let metrics = Metrics {
        population: u32::from_le_bytes(r(4).try_into().unwrap()),
        settlements: u32::from_le_bytes(r(4).try_into().unwrap()),
        realms: u32::from_le_bytes(r(4).try_into().unwrap()),
        food: u64::from_le_bytes(r(8).try_into().unwrap()),
        water_cells: u32::from_le_bytes(r(4).try_into().unwrap()),
        elev_sum: u64::from_le_bytes(r(8).try_into().unwrap()),
        events_count: u32::from_le_bytes(r(4).try_into().unwrap()),
    };
    let terrain_acc = [u64::from_le_bytes(r(8).try_into().unwrap()), u64::from_le_bytes(r(8).try_into().unwrap())];
    let entity_acc = [u64::from_le_bytes(r(8).try_into().unwrap()), u64::from_le_bytes(r(8).try_into().unwrap())];
    Ok(BranchTail {
        tick,
        seq,
        epoch,
        branch_id,
        world_id,
        rng_state,
        next_entity_id,
        next_event_id,
        metrics,
        terrain_acc,
        entity_acc,
    })
}

fn apply_tail(w: &mut World, t: &BranchTail) {
    w.tick = t.tick;
    w.seq = t.seq;
    w.epoch = t.epoch;
    w.branch_id = t.branch_id;
    w.world_id = t.world_id;
    w.rng_state = t.rng_state;
    w.next_entity_id = t.next_entity_id;
    w.next_event_id = t.next_event_id;
    w.metrics = t.metrics;
    w.terrain_acc = t.terrain_acc;
    w.entity_acc = t.entity_acc;
}

// ---------------------------------------------------------------------------
// 分支身份
// ---------------------------------------------------------------------------
/// 由 base（位于分叉 tick 的世界）派生分支：同 seed、同 tick、新 world_id/branch_id、epoch=0、seq=0。
pub fn branch_world_from_base(
    base: &World,
    branch_id: u64,
    name: &str,
    parent_world_hash: Option<[u8; 32]>,
) -> (World, BranchMeta) {
    let parent_world_id = base.world_id;
    let parent_tick = base.tick;
    let parent_state_hash = base.state_hash();
    let parent_world_hash = parent_world_hash.unwrap_or_else(|| base.world_hash());
    let mut w = base.clone();
    w.make_branch_identity(branch_id);
    let meta = BranchMeta {
        branch_id,
        name: name.to_string(),
        parent_world_id,
        parent_tick,
        parent_world_hash,
        parent_state_hash,
        world_id: w.world_id,
        fork_tick: parent_tick,
        seed_policy: SEED_POLICY_SAME,
        kind: BRANCH_KIND_WHATIF,
    };
    (w, meta)
}

// ---------------------------------------------------------------------------
// 分支演化
// ---------------------------------------------------------------------------
pub struct BranchRun {
    /// (tick, state_hash) 含分叉 tick 与之后每一步
    pub state_hashes: Vec<(u64, [u8; 32])>,
    pub events: Vec<Event>,
    pub commands: Vec<(u64, Command)>,
    pub step_ms: f64,
}

/// 从 `world.tick` 演化到 `end_tick`（含），脚本命令按 tick 派生。
pub fn evolve_world(world: &mut World, end_tick: u64, script: ScriptKind) -> BranchRun {
    let t0 = Instant::now();
    let start_tick = world.tick;
    let mut state_hashes = Vec::with_capacity((end_tick - start_tick + 1) as usize);
    state_hashes.push((start_tick, world.state_hash()));
    let mut commands = Vec::new();
    let mut events = Vec::new();
    let mut prev_events = world.events.len();
    for t in start_tick..end_tick {
        let cmds = generate_commands(world.world_seed, t, world, script);
        for c in &cmds {
            commands.push((t, *c));
        }
        world.step(&cmds);
        state_hashes.push((world.tick, world.state_hash()));
        for ev in &world.events[prev_events..] {
            events.push(*ev);
        }
        prev_events = world.events.len();
    }
    let step_ms = ms(t0.elapsed());
    BranchRun { state_hashes, events, commands, step_ms }
}

/// 两条分支/主线的首个分歧 tick（按 state_hash 序列；含分叉 tick 本身）。
pub fn first_divergence_tick(a: &[(u64, [u8; 32])], b: &[(u64, [u8; 32])]) -> Option<u64> {
    for (x, y) in a.iter().zip(b.iter()) {
        if x.0 != y.0 {
            return Some(x.0.min(y.0));
        }
        if x.1 != y.1 {
            return Some(x.0);
        }
    }
    if a.len() != b.len() {
        return Some(a.iter().chain(b.iter()).map(|x| x.0).max().unwrap_or(0));
    }
    None
}

// ---------------------------------------------------------------------------
// 方式 A：全量快照复制
// ---------------------------------------------------------------------------
pub struct FullBranch {
    pub meta: BranchMeta,
    pub meta_bytes: Vec<u8>,
    pub blob: Vec<u8>,
    pub world_hash: [u8; 32],
    pub state_hash: [u8; 32],
}

impl FullBranch {
    pub fn extra_bytes(&self) -> usize {
        self.meta_bytes.len() + self.blob.len()
    }
    pub fn restore(&self) -> Result<World, LoadError> {
        load_snapshot(&self.blob)
    }
}

pub struct CreateFullResult {
    pub branch: FullBranch,
    pub create_ms: f64,
    pub encode_ms: f64,
    pub world_hash_ms: f64,
}

/// 方式 A：创建分支 = 克隆 base 改身份 → 完整快照（编码+校验+world_hash）+ meta。
pub fn create_full_branch(
    base: &World,
    branch_id: u64,
    name: &str,
    parent_world_hash: Option<[u8; 32]>,
) -> CreateFullResult {
    let t0 = Instant::now();
    let (w, meta) = branch_world_from_base(base, branch_id, name, parent_world_hash);
    let meta_bytes = meta.encode();
    let t_enc = Instant::now();
    let blob = save_snapshot(&w);
    let encode_ms = ms(t_enc.elapsed());
    let t_wh = Instant::now();
    let wh = w.world_hash();
    let world_hash_ms = ms(t_wh.elapsed());
    let sh = w.state_hash();
    let create_ms = ms(t0.elapsed());
    CreateFullResult {
        branch: FullBranch { meta, meta_bytes, blob, world_hash: wh, state_hash: sh },
        create_ms,
        encode_ms,
        world_hash_ms,
    }
}

// ---------------------------------------------------------------------------
// 方式 B：稀疏增量（base 关键帧引用 + 改动格/实体/事件/命令/尾）
// ---------------------------------------------------------------------------
#[derive(Clone, Default)]
pub struct SparseDelta {
    pub cells: Vec<(u32, [u8; 16])>,
    pub entities_upsert: Vec<(u32, Entity)>,
    pub entities_deleted: Vec<u32>,
    pub events_added: Vec<Event>,
    pub commands: Vec<(u64, Command)>,
}

/// 实体/事件/命令差异（不含地形格；COW 方式复用此部分）。
pub fn compute_entity_event_delta(base: &World, branch: &World, base_event_len: usize, commands: Vec<(u64, Command)>) -> SparseDelta {
    let mut upsert: Vec<(u32, Entity)> = Vec::new();
    let mut deleted: Vec<u32> = Vec::new();
    let mut i = 0usize;
    let mut j = 0usize;
    while i < base.entities.len() && j < branch.entities.len() {
        let be = base.entities[i];
        let br = branch.entities[j];
        if be.id == br.id {
            if be != br {
                upsert.push((br.id, br));
            }
            i += 1;
            j += 1;
        } else if be.id < br.id {
            deleted.push(be.id);
            i += 1;
        } else {
            upsert.push((br.id, br));
            j += 1;
        }
    }
    while i < base.entities.len() {
        deleted.push(base.entities[i].id);
        i += 1;
    }
    while j < branch.entities.len() {
        upsert.push((branch.entities[j].id, branch.entities[j]));
        j += 1;
    }
    let events_added = if base_event_len <= branch.events.len() {
        branch.events[base_event_len..].to_vec()
    } else {
        Vec::new()
    };
    SparseDelta { cells: Vec::new(), entities_upsert: upsert, entities_deleted: deleted, events_added, commands }
}

/// 计算分支相对 base 的稀疏差异（地形逐格、实体归并、事件追加、命令）。
pub fn compute_sparse_delta(base: &World, branch: &World, base_event_len: usize, commands: Vec<(u64, Command)>) -> SparseDelta {
    let mut d = compute_entity_event_delta(base, branch, base_event_len, commands);
    let n = base.w as usize * base.h as usize;
    let mut cells: Vec<(u32, [u8; 16])> = Vec::new();
    for idx in 0..n {
        let mut diff = false;
        for p in 0..PLANES {
            if base.terrain[p * n + idx] != branch.terrain[p * n + idx] {
                diff = true;
                break;
            }
        }
        if diff {
            cells.push((idx as u32, branch.cell_idx(idx)));
        }
    }
    d.cells = cells;
    d
}

fn put_varint(o: &mut Vec<u8>, mut v: u64) {
    loop {
        let mut b = (v & 0x7F) as u8;
        v >>= 7;
        if v != 0 {
            b |= 0x80;
        }
        o.push(b);
        if v == 0 {
            break;
        }
    }
}

struct ByteReader<'a> {
    b: &'a [u8],
    p: usize,
}
impl<'a> ByteReader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.p + n > self.b.len() {
            return Err("delta truncated".into());
        }
        let s = &self.b[self.p..self.p + n];
        self.p += n;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn varint(&mut self) -> Result<u64, String> {
        let mut v = 0u64;
        let mut shift = 0u32;
        loop {
            let b = self.u8()?;
            v |= ((b & 0x7F) as u64) << shift;
            if b & 0x80 == 0 {
                break;
            }
            shift += 7;
            if shift > 63 {
                return Err("varint overflow".into());
            }
        }
        Ok(v)
    }
}

pub fn encode_sparse_delta(tail: &BranchTail, d: &SparseDelta) -> Vec<u8> {
    let mut o = Vec::with_capacity(TAIL_BYTES + d.cells.len() * 20 + d.entities_upsert.len() * 36 + d.events_added.len() * 32 + 64);
    o.extend_from_slice(&tail_encode(tail));
    o.extend_from_slice(&(d.cells.len() as u32).to_le_bytes());
    let mut prev = 0u32;
    for (idx, cell) in &d.cells {
        put_varint(&mut o, (*idx - prev) as u64);
        prev = *idx;
        o.extend_from_slice(cell);
    }
    o.extend_from_slice(&(d.entities_upsert.len() as u32).to_le_bytes());
    for (id, e) in &d.entities_upsert {
        o.extend_from_slice(&id.to_le_bytes());
        o.extend_from_slice(&e.encode());
    }
    o.extend_from_slice(&(d.entities_deleted.len() as u32).to_le_bytes());
    for id in &d.entities_deleted {
        o.extend_from_slice(&id.to_le_bytes());
    }
    o.extend_from_slice(&(d.events_added.len() as u32).to_le_bytes());
    for ev in &d.events_added {
        o.extend_from_slice(&ev.encode());
    }
    o.extend_from_slice(&(d.commands.len() as u32).to_le_bytes());
    for (tick, c) in &d.commands {
        o.extend_from_slice(&tick.to_le_bytes());
        o.extend_from_slice(&c.encode());
    }
    o
}

pub fn decode_sparse_delta(bytes: &[u8]) -> Result<(BranchTail, SparseDelta), String> {
    if bytes.len() < TAIL_BYTES {
        return Err("delta too short".into());
    }
    let tail = tail_decode(&bytes[..TAIL_BYTES])?;
    let mut r = ByteReader { b: bytes, p: TAIL_BYTES };
    let n_cells = r.u32()? as usize;
    let mut cells = Vec::with_capacity(n_cells);
    let mut prev = 0u32;
    for _ in 0..n_cells {
        let d = r.varint()? as u32;
        let idx = prev.checked_add(d).ok_or("idx overflow")?;
        prev = idx;
        let cell: [u8; 16] = r.take(16)?.try_into().unwrap();
        cells.push((idx, cell));
    }
    let n_up = r.u32()? as usize;
    let mut entities_upsert = Vec::with_capacity(n_up);
    for _ in 0..n_up {
        let id = r.u32()?;
        let e = Entity::decode(r.take(ENTITY_BYTES)?);
        entities_upsert.push((id, e));
    }
    let n_del = r.u32()? as usize;
    let mut entities_deleted = Vec::with_capacity(n_del);
    for _ in 0..n_del {
        entities_deleted.push(r.u32()?);
    }
    let n_ev = r.u32()? as usize;
    let mut events_added = Vec::with_capacity(n_ev);
    for _ in 0..n_ev {
        events_added.push(Event::decode(r.take(EVENT_BYTES)?));
    }
    let n_cmd = r.u32()? as usize;
    let mut commands = Vec::with_capacity(n_cmd);
    for _ in 0..n_cmd {
        let tick = r.u64()?;
        let c = Command::decode(r.take(CMD_BYTES)?);
        commands.push((tick, c));
    }
    if r.p != bytes.len() {
        return Err("delta trailing bytes".into());
    }
    Ok((tail, SparseDelta { cells, entities_upsert, entities_deleted, events_added, commands }))
}

/// 把稀疏 delta 应用到 base 快照上（恢复分支世界）。
pub fn apply_sparse_delta(base: &mut World, tail: &BranchTail, d: &SparseDelta) -> Result<(), String> {
    for (idx, cell) in &d.cells {
        if *idx as usize >= base.w as usize * base.h as usize {
            return Err("delta cell out of range".into());
        }
        base.write_cell_idx(*idx as usize, cell);
    }
    for (id, e) in &d.entities_upsert {
        match base.entities.binary_search_by_key(id, |x| x.id) {
            Ok(i) => base.entities[i] = *e,
            Err(i) => base.entities.insert(i, *e),
        }
    }
    for id in &d.entities_deleted {
        if let Ok(i) = base.entities.binary_search_by_key(id, |x| x.id) {
            base.entities.remove(i);
        }
    }
    base.events.extend_from_slice(&d.events_added);
    apply_tail(base, tail);
    Ok(())
}

#[derive(Clone)]
pub struct SparseBranch {
    pub meta: BranchMeta,
    pub meta_bytes: Vec<u8>,
    pub base_kf_tick: u64,
    pub base_kf_world_hash: [u8; 32],
    /// 存活分支世界（内存物化，用于继续演化）
    pub world: World,
    /// 相对 base 关键帧的差异（创建时为空；演化后由 `refresh_sparse_delta` 更新）
    pub delta: SparseDelta,
    pub delta_bytes: Vec<u8>,
    pub base_event_len: usize,
}

impl SparseBranch {
    pub fn extra_bytes(&self) -> usize {
        self.meta_bytes.len() + self.delta_bytes.len()
    }
    pub fn refresh_delta(&mut self, base: &World, commands: Vec<(u64, Command)>) {
        let tail = tail_of(&self.world);
        self.delta = compute_sparse_delta(base, &self.world, self.base_event_len, commands);
        self.delta_bytes = encode_sparse_delta(&tail, &self.delta);
    }
}

pub struct CreateSparseResult {
    pub branch: SparseBranch,
    /// 仅持久化表示的创建耗时（meta + 空 delta 编码；不含内存 clone）
    pub create_ms: f64,
    /// 内存物化（clone base 改身份）耗时
    pub materialize_ms: f64,
    pub extra_bytes: usize,
}

/// 方式 B 创建：分支初始只存 base 关键帧引用 + meta + 空 delta。
pub fn create_sparse_branch(
    base: &World,
    base_kf_world_hash: [u8; 32],
    branch_id: u64,
    name: &str,
    parent_world_hash: Option<[u8; 32]>,
) -> CreateSparseResult {
    let t0 = Instant::now();
    let meta_parent = parent_world_hash.unwrap_or(base_kf_world_hash);
    let (w, meta) = branch_world_from_base(base, branch_id, name, Some(meta_parent));
    let materialize_ms = ms(t0.elapsed());
    let t1 = Instant::now();
    let meta_bytes = meta.encode();
    let base_event_len = base.events.len();
    let tail = tail_of(&w);
    let empty = SparseDelta::default();
    let delta_bytes = encode_sparse_delta(&tail, &empty);
    let create_ms = ms(t1.elapsed());
    let branch = SparseBranch {
        meta,
        meta_bytes,
        base_kf_tick: base.tick,
        base_kf_world_hash,
        world: w,
        delta: empty,
        delta_bytes,
        base_event_len,
    };
    let extra_bytes = branch.extra_bytes();
    CreateSparseResult { branch, create_ms, materialize_ms, extra_bytes }
}

/// 方式 B 冷恢复：load base 快照 + apply delta。
pub fn restore_sparse_cold(base_blob: &[u8], meta_bytes: &[u8], delta_bytes: &[u8]) -> Result<(World, BranchMeta), String> {
    let meta = BranchMeta::decode(meta_bytes)?;
    let (tail, delta) = decode_sparse_delta(delta_bytes)?;
    let mut w = load_snapshot(base_blob).map_err(|e| format!("base load: {:?}", e))?;
    apply_sparse_delta(&mut w, &tail, &delta)?;
    if w.world_id != meta.world_id || w.branch_id != meta.branch_id {
        return Err("restored identity mismatch".into());
    }
    Ok((w, meta))
}

/// 方式 B 暖恢复：clone 内存中的 base + apply delta。
pub fn restore_sparse_warm(base: &World, meta_bytes: &[u8], delta_bytes: &[u8]) -> Result<World, String> {
    let _meta = BranchMeta::decode(meta_bytes)?;
    let (tail, delta) = decode_sparse_delta(delta_bytes)?;
    let mut w = base.clone();
    apply_sparse_delta(&mut w, &tail, &delta)?;
    Ok(w)
}

// ---------------------------------------------------------------------------
// 方式 B-cow：64×64 块级 copy-on-write
// ---------------------------------------------------------------------------
/// 每平面 64×64 块 = 4096 B。
pub const CHUNK_BYTES: usize = CHUNK * CHUNK;
/// 整块（16 平面 × 4096 B）= 65536 B = 64 KiB；COW 复制的最小单位。
pub const CHUNK_RAW_BYTES: usize = PLANES * CHUNK_BYTES;

#[derive(Clone)]
pub struct CowBranch {
    pub meta: BranchMeta,
    pub meta_bytes: Vec<u8>,
    pub base_kf_tick: u64,
    pub base_kf_world_hash: [u8; 32],
    pub world: World,
    /// 每块 1 bit（1 = 分支拥有独立副本）
    pub dirty_bitmap: Vec<u8>,
    /// 首写复制块：`(chunk_idx, 16 平面 × 4096 B = 64 KiB = CHUNK_RAW_BYTES)`
    pub owned_chunks: Vec<(u32, Vec<u8>)>,
    pub tail: BranchTail,
    pub base_event_len: usize,
    /// 实体/事件/命令差异（COW 仅覆盖地形，实体/事件仍需稀疏差量）
    pub edelta: SparseDelta,
    pub edelta_bytes: Vec<u8>,
}

impl CowBranch {
    pub fn extra_bytes(&self) -> usize {
        self.meta_bytes.len() + self.dirty_bitmap.len() + self.owned_chunks.len() * CHUNK_RAW_BYTES + TAIL_BYTES + self.edelta_bytes.len()
    }
    pub fn owned_chunk_count(&self) -> usize {
        self.owned_chunks.len()
    }
}

fn gather_chunk(w: &World, chunk_idx: usize) -> Vec<u8> {
    let n = w.w as usize * w.h as usize;
    let cx_n = w.w as usize / CHUNK;
    let cx = chunk_idx % cx_n;
    let cy = chunk_idx / cx_n;
    let mut block = vec![0u8; PLANES * CHUNK_BYTES];
    for p in 0..PLANES {
        let base = p * n;
        for ly in 0..CHUNK {
            let row = base + (cy * CHUNK + ly) * w.w as usize + cx * CHUNK;
            block[p * CHUNK_BYTES + ly * CHUNK..p * CHUNK_BYTES + (ly + 1) * CHUNK]
                .copy_from_slice(&w.terrain[row..row + CHUNK]);
        }
    }
    block
}

fn scatter_chunk(w: &mut World, chunk_idx: usize, block: &[u8]) {
    let n = w.w as usize * w.h as usize;
    let cx_n = w.w as usize / CHUNK;
    let cx = chunk_idx % cx_n;
    let cy = chunk_idx / cx_n;
    for p in 0..PLANES {
        let base = p * n;
        for ly in 0..CHUNK {
            let row = base + (cy * CHUNK + ly) * w.w as usize + cx * CHUNK;
            w.terrain[row..row + CHUNK].copy_from_slice(&block[p * CHUNK_BYTES + ly * CHUNK..p * CHUNK_BYTES + (ly + 1) * CHUNK]);
        }
    }
}

/// 计算 COW 块差异：任何字节不同的块整块（64 KiB raw）复制。
pub fn compute_cow_delta(base: &World, branch: &World) -> (Vec<u8>, Vec<(u32, Vec<u8>)>) {
    let n_chunks = (base.w as usize / CHUNK) * (base.h as usize / CHUNK);
    let n = base.w as usize * base.h as usize;
    let cx_n = base.w as usize / CHUNK;
    let mut bitmap = vec![0u8; (n_chunks + 7) / 8];
    let mut owned: Vec<(u32, Vec<u8>)> = Vec::new();
    let mut block = vec![0u8; PLANES * CHUNK_BYTES];
    for c in 0..n_chunks {
        let cx = c % cx_n;
        let cy = c / cx_n;
        let mut diff = false;
        'outer: for p in 0..PLANES {
            let base_p = p * n;
            for ly in 0..CHUNK {
                let row = base_p + (cy * CHUNK + ly) * base.w as usize + cx * CHUNK;
                if base.terrain[row..row + CHUNK] != branch.terrain[row..row + CHUNK] {
                    diff = true;
                    break 'outer;
                }
            }
        }
        if diff {
            bitmap[c / 8] |= 1 << (c % 8);
            for p in 0..PLANES {
                let base_p = p * n;
                for ly in 0..CHUNK {
                    let row = base_p + (cy * CHUNK + ly) * base.w as usize + cx * CHUNK;
                    block[p * CHUNK_BYTES + ly * CHUNK..p * CHUNK_BYTES + (ly + 1) * CHUNK]
                        .copy_from_slice(&branch.terrain[row..row + CHUNK]);
                }
            }
            owned.push((c as u32, block.clone()));
        }
    }
    (bitmap, owned)
}

pub struct CreateCowResult {
    pub branch: CowBranch,
    pub create_ms: f64,
    pub materialize_ms: f64,
    pub extra_bytes: usize,
}

/// 方式 B-cow 创建：分支初始只存 base 引用 + 全零 bitmap + 空 owned。
pub fn create_cow_branch(
    base: &World,
    base_kf_world_hash: [u8; 32],
    branch_id: u64,
    name: &str,
    parent_world_hash: Option<[u8; 32]>,
) -> CreateCowResult {
    let t0 = Instant::now();
    let (w, meta) = branch_world_from_base(base, branch_id, name, parent_world_hash.or(Some(base_kf_world_hash)));
    let materialize_ms = ms(t0.elapsed());
    let t1 = Instant::now();
    let meta_bytes = meta.encode();
    let n_chunks = (base.w as usize / CHUNK) * (base.h as usize / CHUNK);
    let dirty_bitmap = vec![0u8; (n_chunks + 7) / 8];
    let tail = tail_of(&w);
    let create_ms = ms(t1.elapsed());
    let branch = CowBranch {
        meta,
        meta_bytes,
        base_kf_tick: base.tick,
        base_kf_world_hash,
        world: w,
        dirty_bitmap,
        owned_chunks: Vec::new(),
        tail,
        base_event_len: base.events.len(),
        edelta: SparseDelta::default(),
        edelta_bytes: Vec::new(),
    };
    let extra_bytes = branch.extra_bytes();
    CreateCowResult { branch, create_ms, materialize_ms, extra_bytes }
}

impl CowBranch {
    pub fn refresh_delta(&mut self, base: &World, commands: Vec<(u64, Command)>) {
        let (bm, owned) = compute_cow_delta(base, &self.world);
        self.dirty_bitmap = bm;
        self.owned_chunks = owned;
        self.tail = tail_of(&self.world);
        self.edelta = compute_entity_event_delta(base, &self.world, self.base_event_len, commands);
        self.edelta_bytes = encode_sparse_delta(&self.tail, &self.edelta);
    }
}

/// COW 恢复：load base 快照 + 覆盖 owned 块 + 应用实体/事件/尾差量。
pub fn restore_cow_cold(
    base_blob: &[u8],
    meta_bytes: &[u8],
    bitmap: &[u8],
    owned: &[(u32, Vec<u8>)],
    tail: &BranchTail,
    edelta_bytes: &[u8],
) -> Result<World, String> {
    let meta = BranchMeta::decode(meta_bytes)?;
    let mut w = load_snapshot(base_blob).map_err(|e| format!("base load: {:?}", e))?;
    for (c, block) in owned {
        scatter_chunk(&mut w, *c as usize, block);
    }
    let _ = bitmap;
    if !edelta_bytes.is_empty() {
        let (tail2, edelta) = decode_sparse_delta(edelta_bytes)?;
        apply_sparse_delta(&mut w, &tail2, &edelta)?;
    } else {
        apply_tail(&mut w, tail);
    }
    if w.world_id != meta.world_id || w.branch_id != meta.branch_id {
        return Err("restored identity mismatch".into());
    }
    Ok(w)
}

// ---------------------------------------------------------------------------
// 分支对比 diff
// ---------------------------------------------------------------------------
#[derive(Clone, Debug, Default)]
pub struct BranchDiff {
    pub tick: u64,
    pub fork_tick: u64,
    pub pop_a: u32,
    pub pop_b: u32,
    pub pop_delta: i64,
    pub settlements_a: u32,
    pub settlements_b: u32,
    pub realms_a: u32,
    pub realms_b: u32,
    pub food_a: u64,
    pub food_b: u64,
    pub food_delta: i64,
    pub water_cells_a: u32,
    pub water_cells_b: u32,
    pub water_delta: i64,
    pub elev_sum_a: u64,
    pub elev_sum_b: u64,
    pub elev_delta: i64,
    pub terrain_diff_cells: u32,
    pub terrain_diff_elev_cells: u32,
    pub terrain_diff_biome_cells: u32,
    pub terrain_diff_water_cells: u32,
    pub terrain_diff_veg_cells: u32,
    pub first_diff_cell: Option<u32>,
    pub entity_only_a_alive: u32,
    pub entity_only_b_alive: u32,
    pub entity_changed: u32,
    pub events_a: u32,
    pub events_b: u32,
    pub events_common: u32,
    pub events_only_a: u32,
    pub events_only_b: u32,
    pub first_diff_event: Option<u64>,
    pub first_diff_event_kind: Option<u16>,
}

impl BranchDiff {
    pub fn summary(&self) -> String {
        format!(
            "tick={} fork={} pop {}=>{} ({:+}) terrain_diff={} cells (elev={} biome={} water={} veg={}) events {}/{} common={} onlyA={} onlyB={} first_diff_cell={:?} first_diff_event={:?}",
            self.tick, self.fork_tick, self.pop_a, self.pop_b, self.pop_delta, self.terrain_diff_cells,
            self.terrain_diff_elev_cells, self.terrain_diff_biome_cells, self.terrain_diff_water_cells, self.terrain_diff_veg_cells,
            self.events_a, self.events_b, self.events_common, self.events_only_a, self.events_only_b,
            self.first_diff_cell, self.first_diff_event
        )
    }
}

fn event_key(ev: &Event) -> (u64, u16, u16, u16, u32, u32) {
    (ev.tick, ev.kind, ev.x, ev.y, ev.param, ev.actor)
}

/// 对比两个位于同一 tick 的世界（分叉后各自演化），输出最小差异摘要。
pub fn diff_worlds(a: &World, b: &World, fork_tick: u64) -> BranchDiff {
    let mut d = BranchDiff {
        tick: a.tick,
        fork_tick,
        pop_a: a.metrics.population,
        pop_b: b.metrics.population,
        pop_delta: a.metrics.population as i64 - b.metrics.population as i64,
        settlements_a: a.metrics.settlements,
        settlements_b: b.metrics.settlements,
        realms_a: a.metrics.realms,
        realms_b: b.metrics.realms,
        food_a: a.metrics.food,
        food_b: b.metrics.food,
        food_delta: a.metrics.food as i64 - b.metrics.food as i64,
        water_cells_a: a.metrics.water_cells,
        water_cells_b: b.metrics.water_cells,
        water_delta: a.metrics.water_cells as i64 - b.metrics.water_cells as i64,
        elev_sum_a: a.metrics.elev_sum,
        elev_sum_b: b.metrics.elev_sum,
        elev_delta: a.metrics.elev_sum as i64 - b.metrics.elev_sum as i64,
        ..Default::default()
    };
    let n = a.w as usize * a.h as usize;
    for idx in 0..n {
        let mut diff = false;
        for p in 0..PLANES {
            if a.terrain[p * n + idx] != b.terrain[p * n + idx] {
                diff = true;
                break;
            }
        }
        if diff {
            d.terrain_diff_cells += 1;
            if d.first_diff_cell.is_none() {
                d.first_diff_cell = Some(idx as u32);
            }
            if a.terrain[P_ELEV_LO * n + idx] != b.terrain[P_ELEV_LO * n + idx]
                || a.terrain[P_ELEV_HI * n + idx] != b.terrain[P_ELEV_HI * n + idx]
            {
                d.terrain_diff_elev_cells += 1;
            }
            if a.terrain[P_BIOME * n + idx] != b.terrain[P_BIOME * n + idx] {
                d.terrain_diff_biome_cells += 1;
            }
            if a.terrain[P_WATER * n + idx] != b.terrain[P_WATER * n + idx] {
                d.terrain_diff_water_cells += 1;
            }
            if a.terrain[P_VEG * n + idx] != b.terrain[P_VEG * n + idx] {
                d.terrain_diff_veg_cells += 1;
            }
        }
    }
    // 存活实体差异（按 id 归并）
    let mut ia = a.entities.iter().filter(|e| e.alive()).peekable();
    let mut ib = b.entities.iter().filter(|e| e.alive()).peekable();
    loop {
        match (ia.peek(), ib.peek()) {
            (Some(ea), Some(eb)) => {
                if ea.id == eb.id {
                    if ea != eb {
                        d.entity_changed += 1;
                    }
                    ia.next();
                    ib.next();
                } else if ea.id < eb.id {
                    d.entity_only_a_alive += 1;
                    ia.next();
                } else {
                    d.entity_only_b_alive += 1;
                    ib.next();
                }
            }
            (Some(_), None) => {
                d.entity_only_a_alive += 1;
                ia.next();
            }
            (None, Some(_)) => {
                d.entity_only_b_alive += 1;
                ib.next();
            }
            (None, None) => break,
        }
    }
    // 分叉后事件差异（按内容键顺序比较）
    let ea: Vec<&Event> = a.events.iter().filter(|e| e.tick >= fork_tick).collect();
    let eb: Vec<&Event> = b.events.iter().filter(|e| e.tick >= fork_tick).collect();
    d.events_a = ea.len() as u32;
    d.events_b = eb.len() as u32;
    let m = ea.len().min(eb.len());
    let mut i = 0usize;
    while i < m {
        if event_key(ea[i]) == event_key(eb[i]) {
            d.events_common += 1;
        } else {
            if d.first_diff_event.is_none() {
                d.first_diff_event = Some(ea[i].tick.min(eb[i].tick));
                d.first_diff_event_kind = Some(if ea[i].tick <= eb[i].tick { ea[i].kind } else { eb[i].kind });
            }
            break;
        }
        i += 1;
    }
    if d.first_diff_event.is_none() && ea.len() != eb.len() {
        let tick = if ea.len() > eb.len() { ea[m].tick } else { eb[m].tick };
        let kind = if ea.len() > eb.len() { ea[m].kind } else { eb[m].kind };
        d.first_diff_event = Some(tick);
        d.first_diff_event_kind = Some(kind);
    }
    d.events_only_a = d.events_a.saturating_sub(d.events_common);
    d.events_only_b = d.events_b.saturating_sub(d.events_common);
    d
}

pub struct DiffRunResult {
    pub diff: BranchDiff,
    pub restore_a_ms: f64,
    pub restore_b_ms: f64,
    pub diff_ms: f64,
    pub total_ms: f64,
}

/// 从各自持久化表示恢复两条分支到 tick 并 diff（测总耗时）。
pub fn diff_branches_at_tick(
    a_blob: &[u8],
    b_blob: &[u8],
    fork_tick: u64,
) -> Result<DiffRunResult, LoadError> {
    let t0 = Instant::now();
    let ta = Instant::now();
    let a = load_snapshot(a_blob)?;
    let restore_a_ms = ms(ta.elapsed());
    let tb = Instant::now();
    let b = load_snapshot(b_blob)?;
    let restore_b_ms = ms(tb.elapsed());
    let td = Instant::now();
    let diff = diff_worlds(&a, &b, fork_tick);
    let diff_ms = ms(td.elapsed());
    Ok(DiffRunResult { diff, restore_a_ms, restore_b_ms, diff_ms, total_ms: ms(t0.elapsed()) })
}
