//! 快照编解码（WTS1）：头 + 平面 RLE 地形 + 实体 + 事件 + 尾部 BLAKE3 校验。
//!
//! 格式（全部小端）：
//! ```text
//! magic "WTS1" | ver u16=1 | flags u16=1(RLE) | w u16 | h u16
//! tick u64 | epoch u32 | seq u64 | world_seed u64 | world_id[16] | branch_id u64
//! rng_state u64 | next_entity_id u32 | next_event_id u32
//! metrics: pop u32, settlements u32, realms u32, food u64, water_cells u32, elev_sum u64, events_count u32
//! terrain_acc[2] u64 | entity_acc[2] u64
//! terrain_len u32 + terrain bytes
//!   —— 按 64×64 块 × 16 平面：mode u8（0=raw 4096 B；1=RLE: run_count u16 + run_count×(val u8, len u16)）
//! entity_count u32 + entity_count×32 B
//! event_count u32 + event_count×32 B
//! checksum [32] = blake3(此前全部字节)
//! ```

#![allow(dead_code)]

use crate::blake3;
use crate::world::*;

pub const SNAP_MAGIC: &[u8; 4] = b"WTS1";
pub const SNAP_VERSION: u16 = 1;
pub const CHUNK: usize = 64;
pub const CHUNK_CELLS: usize = CHUNK * CHUNK;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadError {
    BadMagic,
    UnsupportedVersion(u16),
    Truncated,
    BadChecksum,
    BadRle,
    BadCount,
    TrailingBytes,
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

fn put_u16(o: &mut Vec<u8>, v: u16) {
    o.extend_from_slice(&v.to_le_bytes());
}
fn put_u32(o: &mut Vec<u8>, v: u32) {
    o.extend_from_slice(&v.to_le_bytes());
}
fn put_u64(o: &mut Vec<u8>, v: u64) {
    o.extend_from_slice(&v.to_le_bytes());
}

struct Reader<'a> {
    b: &'a [u8],
    pos: usize,
}
impl<'a> Reader<'a> {
    fn new(b: &'a [u8]) -> Self {
        Reader { b, pos: 0 }
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], LoadError> {
        if self.pos + n > self.b.len() {
            return Err(LoadError::Truncated);
        }
        let s = &self.b[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, LoadError> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, LoadError> {
        let s = self.take(2)?;
        Ok(u16::from_le_bytes([s[0], s[1]]))
    }
    fn u32(&mut self) -> Result<u32, LoadError> {
        let s = self.take(4)?;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn u64(&mut self) -> Result<u64, LoadError> {
        let s = self.take(8)?;
        Ok(u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
    }
    fn array16(&mut self) -> Result<[u8; 16], LoadError> {
        let s = self.take(16)?;
        let mut a = [0u8; 16];
        a.copy_from_slice(s);
        Ok(a)
    }
}

/// 地形 RLE 编码（64×64 块 × 16 平面；RLE 不更小则存 raw）。
pub fn encode_terrain(terrain: &[u8], w: usize, h: usize) -> Vec<u8> {
    let n = w * h;
    let cx_n = w / CHUNK;
    let cy_n = h / CHUNK;
    let mut out = Vec::with_capacity(terrain.len() / 2);
    let mut block = [0u8; CHUNK_CELLS];
    let mut rle: Vec<u8> = Vec::with_capacity(CHUNK_CELLS);
    for cy in 0..cy_n {
        for cx in 0..cx_n {
            for p in 0..PLANES {
                let base = p * n;
                for ly in 0..CHUNK {
                    let row = base + (cy * CHUNK + ly) * w + cx * CHUNK;
                    block[ly * CHUNK..(ly + 1) * CHUNK].copy_from_slice(&terrain[row..row + CHUNK]);
                }
                rle.clear();
                let mut i = 0usize;
                while i < CHUNK_CELLS {
                    let v = block[i];
                    let mut len = 1usize;
                    while i + len < CHUNK_CELLS && block[i + len] == v && len < 65535 {
                        len += 1;
                    }
                    rle.push(v);
                    rle.extend_from_slice(&(len as u16).to_le_bytes());
                    i += len;
                }
                if rle.len() + 2 < CHUNK_CELLS {
                    out.push(1u8);
                    out.extend_from_slice(&((rle.len() / 3) as u16).to_le_bytes());
                    out.extend_from_slice(&rle);
                } else {
                    out.push(0u8);
                    out.extend_from_slice(&block);
                }
            }
        }
    }
    out
}

pub fn decode_terrain(bytes: &[u8], w: usize, h: usize) -> Result<Vec<u8>, LoadError> {
    let n = w * h;
    let cx_n = w / CHUNK;
    let cy_n = h / CHUNK;
    let mut terrain = vec![0u8; PLANES * n];
    let mut pos = 0usize;
    let mut block = [0u8; CHUNK_CELLS];
    for cy in 0..cy_n {
        for cx in 0..cx_n {
            for p in 0..PLANES {
                if pos >= bytes.len() {
                    return Err(LoadError::Truncated);
                }
                let mode = bytes[pos];
                pos += 1;
                if mode == 0 {
                    if pos + CHUNK_CELLS > bytes.len() {
                        return Err(LoadError::Truncated);
                    }
                    block.copy_from_slice(&bytes[pos..pos + CHUNK_CELLS]);
                    pos += CHUNK_CELLS;
                } else if mode == 1 {
                    if pos + 2 > bytes.len() {
                        return Err(LoadError::Truncated);
                    }
                    let runs = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]) as usize;
                    pos += 2;
                    if pos + runs * 3 > bytes.len() {
                        return Err(LoadError::Truncated);
                    }
                    let mut k = 0usize;
                    for _ in 0..runs {
                        let v = bytes[pos];
                        let len = u16::from_le_bytes([bytes[pos + 1], bytes[pos + 2]]) as usize;
                        pos += 3;
                        if k + len > CHUNK_CELLS {
                            return Err(LoadError::BadRle);
                        }
                        block[k..k + len].fill(v);
                        k += len;
                    }
                    if k != CHUNK_CELLS {
                        return Err(LoadError::BadRle);
                    }
                } else {
                    return Err(LoadError::BadRle);
                }
                let base = p * n;
                for ly in 0..CHUNK {
                    let row = base + (cy * CHUNK + ly) * w + cx * CHUNK;
                    terrain[row..row + CHUNK].copy_from_slice(&block[ly * CHUNK..(ly + 1) * CHUNK]);
                }
            }
        }
    }
    if pos != bytes.len() {
        return Err(LoadError::TrailingBytes);
    }
    Ok(terrain)
}

/// `save_snapshot`：World → 字节 blob（RLE 地形 + 头 + 尾部 BLAKE3 校验）。
pub fn save_snapshot(world: &World) -> Vec<u8> {
    let terrain_enc = encode_terrain(&world.terrain, world.w as usize, world.h as usize);
    let mut out = Vec::with_capacity(terrain_enc.len() + world.entities.len() * ENTITY_BYTES + world.events.len() * EVENT_BYTES + 256);
    out.extend_from_slice(SNAP_MAGIC);
    put_u16(&mut out, SNAP_VERSION);
    put_u16(&mut out, 1); // flags: RLE
    put_u16(&mut out, world.w);
    put_u16(&mut out, world.h);
    put_u64(&mut out, world.tick);
    put_u32(&mut out, world.epoch);
    put_u64(&mut out, world.seq);
    put_u64(&mut out, world.world_seed);
    out.extend_from_slice(&world.world_id);
    put_u64(&mut out, world.branch_id);
    put_u64(&mut out, world.rng_state);
    put_u32(&mut out, world.next_entity_id);
    put_u32(&mut out, world.next_event_id);
    put_u32(&mut out, world.metrics.population);
    put_u32(&mut out, world.metrics.settlements);
    put_u32(&mut out, world.metrics.realms);
    put_u64(&mut out, world.metrics.food);
    put_u32(&mut out, world.metrics.water_cells);
    put_u64(&mut out, world.metrics.elev_sum);
    put_u32(&mut out, world.metrics.events_count);
    put_u64(&mut out, world.terrain_acc[0]);
    put_u64(&mut out, world.terrain_acc[1]);
    put_u64(&mut out, world.entity_acc[0]);
    put_u64(&mut out, world.entity_acc[1]);
    put_u32(&mut out, terrain_enc.len() as u32);
    out.extend_from_slice(&terrain_enc);
    put_u32(&mut out, world.entities.len() as u32);
    let mut eb = [0u8; ENTITY_BYTES];
    for e in &world.entities {
        eb = e.encode();
        out.extend_from_slice(&eb);
    }
    put_u32(&mut out, world.events.len() as u32);
    let mut vb = [0u8; EVENT_BYTES];
    for ev in &world.events {
        vb = ev.encode();
        out.extend_from_slice(&vb);
    }
    let sum = blake3::hash(&out);
    out.extend_from_slice(&sum);
    out
}

/// `load_snapshot`：校验 magic/版本/尾部 BLAKE3 后还原 World。
pub fn load_snapshot(bytes: &[u8]) -> Result<World, LoadError> {
    if bytes.len() < 4 + 32 {
        return Err(LoadError::Truncated);
    }
    if &bytes[0..4] != SNAP_MAGIC {
        return Err(LoadError::BadMagic);
    }
    let body_len = bytes.len() - 32;
    let expect = blake3::hash(&bytes[..body_len]);
    if expect != bytes[body_len..] {
        return Err(LoadError::BadChecksum);
    }
    let mut r = Reader::new(&bytes[..body_len]);
    let _magic = r.take(4)?;
    let ver = r.u16()?;
    if ver != SNAP_VERSION {
        return Err(LoadError::UnsupportedVersion(ver));
    }
    let _flags = r.u16()?;
    let w = r.u16()?;
    let h = r.u16()?;
    if w == 0 || h == 0 || w % 64 != 0 || h % 64 != 0 {
        return Err(LoadError::BadCount);
    }
    let tick = r.u64()?;
    let epoch = r.u32()?;
    let seq = r.u64()?;
    let world_seed = r.u64()?;
    let world_id = r.array16()?;
    let branch_id = r.u64()?;
    let rng_state = r.u64()?;
    let next_entity_id = r.u32()?;
    let next_event_id = r.u32()?;
    let metrics = Metrics {
        population: r.u32()?,
        settlements: r.u32()?,
        realms: r.u32()?,
        food: r.u64()?,
        water_cells: r.u32()?,
        elev_sum: r.u64()?,
        events_count: r.u32()?,
    };
    let terrain_acc = [r.u64()?, r.u64()?];
    let entity_acc = [r.u64()?, r.u64()?];
    let terrain_len = r.u32()? as usize;
    let terrain_bytes = r.take(terrain_len)?;
    let terrain = decode_terrain(terrain_bytes, w as usize, h as usize)?;
    let entity_count = r.u32()? as usize;
    if entity_count > 5_000_000 {
        return Err(LoadError::BadCount);
    }
    let ent_bytes = r.take(entity_count * ENTITY_BYTES)?;
    let mut entities = Vec::with_capacity(entity_count);
    for i in 0..entity_count {
        entities.push(Entity::decode(&ent_bytes[i * ENTITY_BYTES..(i + 1) * ENTITY_BYTES]));
    }
    let event_count = r.u32()? as usize;
    if event_count > 5_000_000 {
        return Err(LoadError::BadCount);
    }
    let ev_bytes = r.take(event_count * EVENT_BYTES)?;
    let mut events = Vec::with_capacity(event_count);
    for i in 0..event_count {
        events.push(Event::decode(&ev_bytes[i * EVENT_BYTES..(i + 1) * EVENT_BYTES]));
    }
    if r.pos != r.b.len() {
        return Err(LoadError::TrailingBytes);
    }
    Ok(World {
        w,
        h,
        terrain,
        entities,
        events,
        tick,
        epoch,
        seq,
        world_seed,
        world_id,
        branch_id,
        rng_state,
        next_entity_id,
        next_event_id,
        metrics,
        terrain_acc,
        entity_acc,
    })
}
