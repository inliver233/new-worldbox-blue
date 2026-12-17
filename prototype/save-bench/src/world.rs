//! 合成世界状态 + 确定性最小模拟（原型）。
//!
//! 目标不是玩法，而是给存档/哈希/回放原型一个**真实规模、真实布局**的状态：
//! - 热层地形：`TerrainBase` 16 B/格（12 字段，按 R0 v0.2 §1.2 的 12 字段/16 字节布局，
//!   拆成 16 个字节平面；每块 64×64 = 4096 格 = 64 KiB；1024² = 256 块 = 16 MiB）。
//!   注：蓝图 12 §6.3 写的是 32×32 块（1024 块）；本原型按任务书用 64×64 块，
//!   总字节数相同，RLE 效率对比见 `save::bench_rle_chunk_sides`。
//! - 暖层：`EcoDynamic`（64×64，稀疏）与 `ElemChunk`（32×32，稀疏），BTreeMap 升序。
//! - 实体名册：定长 64 B 记录（10k–100k 条），按稳定 ID 升序。
//! - 物品/工单/ops 窗口/亲属边/信念/outbox/事实/运输/政权/聚落/市场/天气/灾害/信仰/
//!   编辑账本/PRNG 流状态等小表。
//! - 叙事日志（段 21）与外部输入（段 22）：**不进 `world_hash`**，进 `file_hash`。
//!
//! 模拟一步（`World::step`）按蓝图 12 章 §2 的八阶段语义做了极简版：
//! 1 命令 → 2 环境（每 10 tick 天气格老化）→ 3–6 实体更新（移动/饥饿，按 ID 升序）→
//! 7 周期（市场 16 tick、聚落 40 tick、事实 100 tick）→ 8 推进 tick。

#![allow(dead_code)]

use std::collections::{BTreeMap, VecDeque};

use crate::rng::{SplitMix64, Xoshiro256, derive, fbm3, splitmix64, value_noise};

pub const CHUNK_SIDE: usize = 64;
pub const CHUNK_CELLS: usize = CHUNK_SIDE * CHUNK_SIDE;
pub const CHUNK_BYTES: usize = 16 * CHUNK_CELLS; // 64 KiB
pub const ELEM_SIDE: usize = 32;
pub const ELEM_CELLS: usize = ELEM_SIDE * ELEM_SIDE;

pub const NUM_ID_DOMAINS: usize = 13;
pub const DOM_PERSON: usize = 0;
pub const DOM_AGENT: usize = 1;
pub const DOM_ITEM: usize = 2;
pub const DOM_JOB: usize = 3;
pub const DOM_BUILD: usize = 4;
pub const DOM_EVENT: usize = 5;
pub const DOM_SETTLEMENT: usize = 6;
pub const DOM_REALM: usize = 7;
pub const DOM_MOTION: usize = 8;
pub const DOM_HAZARD: usize = 9;
pub const DOM_WEATHER: usize = 10;
pub const DOM_NARRATIVE: usize = 11;
pub const DOM_MOD_CMD_SEQ: usize = 12;

pub const FACT_CAP: usize = 4096;
pub const OPS_CAP: usize = 4096;
pub const EDIT_CAP: usize = 4096;
pub const NARRATIVE_CAP: usize = 4096;

// ---------------------------------------------------------------------------
// 热层地形（12 字段 / 16 字节，按 R0 v0.2 §1.2 的 TerrainBase 偏移）
// ---------------------------------------------------------------------------
pub const P_BIOME: usize = 0;
pub const P_RESOURCE: usize = 1;
pub const P_ELEV_LO: usize = 2;
pub const P_ELEV_HI: usize = 3;
pub const P_WATER: usize = 4;
pub const P_MOIST: usize = 5;
pub const P_TEMP: usize = 6;
pub const P_VEG: usize = 7;
pub const P_TREE: usize = 8;
pub const P_FLAGS: usize = 9;
pub const P_FLOW: usize = 10;
pub const P_STATE: usize = 11;
pub const P_OWNER0: usize = 12;

#[derive(Clone)]
pub struct Terrain {
    pub w: u16,
    pub h: u16,
    pub chunks_x: u16,
    pub chunks_y: u16,
    /// chunk-major：`[chunk_idx][plane 0..16][ly*64+lx]`；chunk 连续 64 KiB。
    pub data: Vec<u8>,
}

impl Terrain {
    pub fn new(w: u16, h: u16) -> Self {
        let chunks_x = (w as usize).div_ceil(CHUNK_SIDE) as u16;
        let chunks_y = (h as usize).div_ceil(CHUNK_SIDE) as u16;
        let total = chunks_x as usize * chunks_y as usize * CHUNK_BYTES;
        Terrain { w, h, chunks_x, chunks_y, data: vec![0u8; total] }
    }

    #[inline(always)]
    pub fn chunk_index(&self, x: u16, y: u16) -> usize {
        let cx = (x as usize) / CHUNK_SIDE;
        let cy = (y as usize) / CHUNK_SIDE;
        cy * self.chunks_x as usize + cx
    }

    #[inline(always)]
    pub fn chunk_base(&self, chunk_idx: usize) -> usize {
        chunk_idx * CHUNK_BYTES
    }

    #[inline(always)]
    pub fn plane_offset(&self, x: u16, y: u16, plane: usize) -> usize {
        let ci = self.chunk_index(x, y);
        let lx = (x as usize) % CHUNK_SIDE;
        let ly = (y as usize) % CHUNK_SIDE;
        ci * CHUNK_BYTES + plane * CHUNK_CELLS + ly * CHUNK_SIDE + lx
    }

    #[inline(always)]
    pub fn get(&self, x: u16, y: u16, plane: usize) -> u8 {
        self.data[self.plane_offset(x, y, plane)]
    }

    #[inline(always)]
    pub fn set(&mut self, x: u16, y: u16, plane: usize, v: u8) {
        let off = self.plane_offset(x, y, plane);
        self.data[off] = v;
    }

    #[inline(always)]
    pub fn elev(&self, x: u16, y: u16) -> i16 {
        let lo = self.get(x, y, P_ELEV_LO) as u16;
        let hi = self.get(x, y, P_ELEV_HI) as u16;
        (lo | (hi << 8)) as i16
    }

    #[inline(always)]
    pub fn set_elev(&mut self, x: u16, y: u16, v: i16) {
        let b = v.to_le_bytes();
        self.set(x, y, P_ELEV_LO, b[0]);
        self.set(x, y, P_ELEV_HI, b[1]);
    }

    #[inline(always)]
    pub fn owner(&self, x: u16, y: u16) -> u32 {
        let a = self.get(x, y, P_OWNER0) as u32;
        let b = self.get(x, y, P_OWNER0 + 1) as u32;
        let c = self.get(x, y, P_OWNER0 + 2) as u32;
        let d = self.get(x, y, P_OWNER0 + 3) as u32;
        a | (b << 8) | (c << 16) | (d << 24)
    }

    #[inline(always)]
    pub fn set_owner(&mut self, x: u16, y: u16, v: u32) {
        let b = v.to_le_bytes();
        for i in 0..4 {
            self.set(x, y, P_OWNER0 + i, b[i]);
        }
    }

    /// 通行判定（极简）：水深 ≤ 2 dm 可走。
    #[inline(always)]
    pub fn passable(&self, x: u16, y: u16) -> bool {
        self.get(x, y, P_WATER) <= 2
    }

    pub fn chunk_count(&self) -> usize {
        self.chunks_x as usize * self.chunks_y as usize
    }
}

// ---------------------------------------------------------------------------
// 暖层 / 实体 / 小表
// ---------------------------------------------------------------------------
#[derive(Clone)]
pub struct EcoChunk {
    pub grazed: Vec<u8>,  // 4096
    pub recover: Vec<u8>, // 4096
}

#[derive(Clone)]
pub struct ElemChunk {
    pub kind: Vec<u8>,    // 1024
    pub aux: Vec<u8>,     // 1024
    pub temp: Vec<i16>,   // 1024
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChunkState {
    pub mode: u8,        // 0 Loaded/Active, 1 Settled, 2 Periphery, 3 Background
    pub active: u8,
    pub elem_active: u8,
    pub elem_backlog: u8,
    pub warm_alloc: u8,
    pub last_tick: u64,
    pub revision: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entity {
    pub id: u64,
    pub x: u16,
    pub y: u16,
    pub kind: u16,
    pub flags: u16,
    pub hp: u16,
    pub hunger: u16,
    pub stamina: u16,
    pub morale: i16,
    pub age: u16,
    pub carry: u16,
    pub reserved: u16,
    pub pad: u16,
    pub target: u64,
    pub home: u64,
    pub job: u64,
    pub extra: u64,
}

impl Entity {
    pub const BYTES: usize = 64;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KinEdge {
    pub a: u64,
    pub b: u64,
    pub kind: u16,
    pub flags: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    pub id: u64,
    pub owner: u64,
    pub kind: u16,
    pub x: u16,
    pub y: u16,
    pub qty: u32,
    pub flags: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reservation {
    pub item_id: u64,
    pub owner: u64,
    pub kind: u8,
    pub ttl: u32,
    pub flags: u8,
    pub pad: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Job {
    pub id: u64,
    pub assignee: u64,
    pub target: u64,
    pub kind: u16,
    pub state: u8,
    pub phase: u8,
    pub x: u16,
    pub y: u16,
    pub progress: u32,
    pub priority: u16,
    pub flags: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub op: u64,
    pub tick: u64,
    pub from: u64,
    pub to: u64,
    pub kind: u16,
    pub lot: u32,
    pub accepted: u8,
    pub blocked: u8,
    pub pad: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Belief {
    pub holder: u64,
    pub fact: u64,
    pub confidence: u16,
    pub age: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutboxMsg {
    pub id: u64,
    pub deliver_at: u64,
    pub from: u64,
    pub to: u64,
    pub kind: u16,
    pub payload: u32,
    pub flags: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fact {
    pub event_id: u64,
    pub tick: u64,
    pub kind: u16,
    pub flags: u16,
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Route {
    pub id: u64,
    pub from: u64,
    pub to: u64,
    pub dist: u32,
    pub kind: u16,
    pub flags: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Realm {
    pub id: u64,
    pub capital_x: u16,
    pub capital_y: u16,
    pub name_id: u16,
    pub pop: u32,
    pub treasury: u32,
    pub flags: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settlement {
    pub id: u64,
    pub owner: u64,
    pub x: u16,
    pub y: u16,
    pub pop: u32,
    pub food: u32,
    pub flags: u16,
    pub pad: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Market {
    pub settlement_id: u64,
    pub good: u16,
    pub price: u32,
    pub stock: u32,
    pub demand: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeatherCell {
    pub x: u16,
    pub y: u16,
    pub kind: u8,
    pub intensity: u8,
    pub ttl: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hazard {
    pub id: u64,
    pub x: u16,
    pub y: u16,
    pub radius: u16,
    pub ttl: u16,
    pub kind: u16,
    pub strength: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SchedOp {
    pub due_tick: u64,
    pub serial: u64,
    pub category: u16,
    pub payload: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Faith {
    pub id: u64,
    pub deity: u16,
    pub followers: u32,
    pub favor: i32,
    pub flags: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditEntry {
    pub tick: u64,
    pub kind: u8,
    pub x: u16,
    pub y: u16,
    pub old: u64,
    pub new: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModPin {
    pub mod_id: u64,
    pub version: u32,
    pub content_hash: [u8; 32],
    pub enabled: u8,
    pub topo: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NarrativeRecord {
    pub id: u64,
    pub tick: u64,
    pub task: u16,
    pub locale: u8,
    pub model: u8,
    pub source: u8,
    pub prompt_hash: [u8; 32],
    pub cited_fact_ids: Vec<u64>,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalInput {
    pub seq: u64,
    pub tick: u64,
    pub kind: u8,
    pub prompt_hash: [u8; 32],
    pub body: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeatherState {
    pub season: u16,
    pub day: u16,
    pub wind_x: i16,
    pub wind_y: i16,
    pub temp_anom: i16,
    pub flags: u16,
}

// ---------------------------------------------------------------------------
// 命令（回放日志的最小命令集：5 种）
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CmdKind {
    RaiseElev { x: u16, y: u16, radius: u16, delta: i16 },
    WaterFlood { x: u16, y: u16, radius: u16, water: u8 },
    PaintBiome { x: u16, y: u16, radius: u16, biome: u8 },
    Spawn { x: u16, y: u16, kind: u16 },
    Kill { target: u64 },
}

impl CmdKind {
    pub fn code(&self) -> u16 {
        match self {
            CmdKind::RaiseElev { .. } => 0,
            CmdKind::WaterFlood { .. } => 1,
            CmdKind::PaintBiome { .. } => 2,
            CmdKind::Spawn { .. } => 3,
            CmdKind::Kill { .. } => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Command {
    pub seq: u64,
    pub tick: u64,
    pub kind: CmdKind,
}

// ---------------------------------------------------------------------------
// World
// ---------------------------------------------------------------------------
pub struct World {
    pub world_id: [u8; 16],
    pub rule_hash: [u8; 32],
    pub content_hash: [u8; 32],
    pub generator_fp: [u8; 32],
    pub tick: u64,
    pub epoch: u64,
    pub seq: u64,
    pub world_seed: u64,
    pub highwater: [u64; NUM_ID_DOMAINS],
    pub terrain: Terrain,
    pub eco: BTreeMap<u32, EcoChunk>,
    pub elem: BTreeMap<u32, ElemChunk>,
    pub chunk_states: Vec<ChunkState>,
    pub entities: Vec<Entity>,
    pub kin_edges: Vec<KinEdge>,
    pub items: Vec<Item>,
    pub reservations: Vec<Reservation>,
    pub jobs: Vec<Job>,
    pub ops: VecDeque<Receipt>,
    pub beliefs: Vec<Belief>,
    pub outbox: Vec<OutboxMsg>,
    pub facts: VecDeque<Fact>,
    pub transport: Vec<Route>,
    pub realms: Vec<Realm>,
    pub settlements: Vec<Settlement>,
    pub markets: Vec<Market>,
    pub weather: WeatherState,
    pub weather_cells: Vec<WeatherCell>,
    pub hazards: Vec<Hazard>,
    pub scheduled_ops: Vec<SchedOp>,
    pub faiths: Vec<Faith>,
    pub world_rules: u32,
    pub rng_stream: Xoshiro256,
    pub edit_log: VecDeque<EditEntry>,
    pub gen_version: u32,
    pub gen_t: u32,
    pub mods: Vec<ModPin>,
    pub narrative: Vec<NarrativeRecord>,
    pub external_inputs: Vec<ExternalInput>,
}

const DIRS: [(i32, i32); 8] = [(0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1)];

impl World {
    pub fn chunk_count(&self) -> usize {
        self.terrain.chunk_count()
    }

    pub fn eco_index_for_chunk(&self, chunk_idx: usize) -> u32 {
        // 64×64 块索引即 chunk_idx（行主序）
        chunk_idx as u32
    }

    pub fn elem_index_for_chunk(&self, chunk_idx: usize) -> u32 {
        // 32×32 块索引：ey * (w/32) + ex
        let cx = chunk_idx % self.terrain.chunks_x as usize;
        let cy = chunk_idx / self.terrain.chunks_x as usize;
        let ex = cx * (CHUNK_SIDE / ELEM_SIDE);
        let ey = cy * (CHUNK_SIDE / ELEM_SIDE);
        let row = self.terrain.w as usize / ELEM_SIDE;
        (ey * row + ex) as u32
    }

    // -----------------------------------------------------------------------
    // 合成世界
    // -----------------------------------------------------------------------
    pub fn synthetic(w: u16, h: u16, n_entities: usize, seed: u64) -> World {
        let terrain = gen_terrain(w, h, seed);
        let n_chunks = terrain.chunk_count();
        let mut rng = SplitMix64::new(seed ^ 0x5EED_1234);

        // 暖层：约 40% 的 64×64 块分配 EcoDynamic；约 6% 的 32×32 块分配 ElemChunk
        let mut eco = BTreeMap::new();
        for ci in 0..n_chunks {
            if splitmix64((ci as u64) ^ seed ^ 0xEC0) % 5 < 2 {
                let cx = (ci % terrain.chunks_x as usize) * CHUNK_SIDE;
                let cy = (ci / terrain.chunks_x as usize) * CHUNK_SIDE;
                let mut grazed = vec![0u8; CHUNK_CELLS];
                let mut recover = vec![0u8; CHUNK_CELLS];
                for ly in 0..CHUNK_SIDE {
                    for lx in 0..CHUNK_SIDE {
                        let x = (cx + lx) as u32;
                        let y = (cy + ly) as u32;
                        let g = value_noise(x, y, 8, seed ^ 0x6A2) as u8;
                        let r = value_noise(x, y, 16, seed ^ 0x7EC) as u8;
                        grazed[ly * CHUNK_SIDE + lx] = if g > 170 { g - 170 } else { 0 };
                        recover[ly * CHUNK_SIDE + lx] = if r > 150 { (r - 150) / 2 } else { 0 };
                    }
                }
                eco.insert(ci as u32, EcoChunk { grazed, recover });
            }
        }
        let elem_cols = (w as usize / ELEM_SIDE) as u32;
        let elem_rows = (h as usize / ELEM_SIDE) as u32;
        let mut elem = BTreeMap::new();
        for ey in 0..elem_rows {
            for ex in 0..elem_cols {
                let idx = ey * elem_cols + ex;
                if splitmix64((idx as u64) ^ seed ^ 0xE1E) % 16 == 0 {
                    let mut kind = vec![0u8; ELEM_CELLS];
                    let mut aux = vec![0u8; ELEM_CELLS];
                    let mut temp = vec![0i16; ELEM_CELLS];
                    for ly in 0..ELEM_SIDE {
                        for lx in 0..ELEM_SIDE {
                            let x = ex * ELEM_SIDE as u32 + lx as u32;
                            let y = ey * ELEM_SIDE as u32 + ly as u32;
                            let n = value_noise(x, y, 6, seed ^ 0xE1E1);
                            let o = ly * ELEM_SIDE + lx;
                            if n > 190 {
                                kind[o] = 1 + (n % 5) as u8; // 1..5 元素
                                aux[o] = (n & 0xF) as u8;
                            }
                            let base_temp = terrain.get(x as u16, y as u16, P_TEMP) as i16;
                            temp[o] = base_temp * 10 + (n as i16 % 30) - 15;
                        }
                    }
                    elem.insert(idx, ElemChunk { kind, aux, temp });
                }
            }
        }

        // chunks_state
        let mut chunk_states = Vec::with_capacity(n_chunks);
        for ci in 0..n_chunks {
            let hsh = splitmix64((ci as u64) ^ seed ^ 0xC45);
            let mode = (hsh % 4) as u8;
            let cx = ci % terrain.chunks_x as usize;
            let cy = ci / terrain.chunks_x as usize;
            let erow = terrain.w as usize / ELEM_SIDE;
            let ex0 = cx * (CHUNK_SIDE / ELEM_SIDE);
            let ey0 = cy * (CHUNK_SIDE / ELEM_SIDE);
            let mut any_elem = false;
            for dy in 0..(CHUNK_SIDE / ELEM_SIDE) {
                for dx in 0..(CHUNK_SIDE / ELEM_SIDE) {
                    if elem.contains_key(&(((ey0 + dy) * erow + (ex0 + dx)) as u32)) {
                        any_elem = true;
                    }
                }
            }
            chunk_states.push(ChunkState {
                mode,
                active: if mode == 0 { 1 } else { 0 },
                elem_active: if any_elem { 1 } else { 0 },
                elem_backlog: (hsh >> 8) as u8 & 3,
                warm_alloc: if eco.contains_key(&(ci as u32)) { 1 } else { 0 },
                last_tick: 0,
                revision: 1,
            });
        }

        // 实体
        let mut entities = Vec::with_capacity(n_entities);
        let mut rng_pos = SplitMix64::new(seed ^ 0xE471);
        for id in 1..=(n_entities as u64) {
            let x = rng_pos.range(w as u32) as u16;
            let y = rng_pos.range(h as u32) as u16;
            let r = rng_pos.next_u64();
            let home = 1 + (r % 64);
            entities.push(Entity {
                id,
                x,
                y,
                kind: (r >> 8) as u16 % 8 + 1,
                flags: ((r >> 16) & 0xF) as u16,
                hp: 50 + ((r >> 20) % 150) as u16,
                hunger: ((r >> 28) % 100) as u16,
                stamina: ((r >> 36) % 100) as u16,
                morale: (((r >> 44) % 200) as i16) - 100,
                age: ((r >> 52) % 500) as u16,
                carry: ((r >> 60) % 50) as u16,
                reserved: 0,
                pad: 0,
                target: 0,
                home,
                job: 0,
                extra: 0,
            });
        }

        // 亲属边
        let mut kin_edges = Vec::new();
        for _ in 0..(n_entities / 8).max(1) {
            let a = 1 + rng.range(n_entities.max(1) as u32) as u64;
            let b = 1 + rng.range(n_entities.max(1) as u32) as u64;
            if a == b {
                continue;
            }
            let (a, b) = if a < b { (a, b) } else { (b, a) };
            kin_edges.push(KinEdge { a, b, kind: (rng.next_u32() % 3) as u16, flags: 0 });
        }
        kin_edges.sort_by_key(|e| (e.a, e.b, e.kind));

        // 物品 + 预留
        let n_items = 2000usize;
        let mut items = Vec::with_capacity(n_items);
        for id in 1..=(n_items as u64) {
            let r = rng.next_u64();
            items.push(Item {
                id,
                owner: (r >> 32) % 100,
                kind: (r & 0xFF) as u16 % 40 + 1,
                x: ((r >> 8) % w as u64) as u16,
                y: ((r >> 16) % h as u64) as u16,
                qty: ((r >> 24) & 0xFFFF) as u32 + 1,
                flags: 0,
            });
        }
        let mut reservations = Vec::with_capacity(100);
        for i in 0..100u64 {
            reservations.push(Reservation {
                item_id: 1 + i * 13 % n_items as u64,
                owner: i + 1,
                kind: (i % 4) as u8,
                ttl: 100 + (i as u32 * 7) % 300,
                flags: 0,
                pad: 0,
            });
        }

        // 工单 + ops 窗口
        let n_jobs = 400usize;
        let mut jobs = Vec::with_capacity(n_jobs);
        for id in 1..=(n_jobs as u64) {
            let r = rng.next_u64();
            jobs.push(Job {
                id,
                assignee: if r & 1 == 0 { 0 } else { 1 + (r >> 8) % n_entities.max(1) as u64 },
                target: (r >> 16) % 1000,
                kind: (r & 0xFF) as u16 % 16,
                state: ((r >> 24) % 4) as u8,
                phase: ((r >> 32) % 4) as u8,
                x: ((r >> 40) % w as u64) as u16,
                y: ((r >> 48) % h as u64) as u16,
                progress: ((r >> 56) & 0xFF) as u32 * 4,
                priority: ((r >> 4) % 10) as u16,
                flags: 0,
            });
        }
        let mut ops = VecDeque::with_capacity(OPS_CAP);
        for i in 0..500u64 {
            let r = rng.next_u64();
            ops.push_back(Receipt {
                op: 1000 + i,
                tick: i / 4,
                from: r % 100,
                to: (r >> 16) % 100,
                kind: (r >> 32) as u16 % 8,
                lot: (r >> 40) as u32 & 0xFFFF,
                accepted: if r & 1 == 0 { 1 } else { 0 },
                blocked: 0,
                pad: 0,
            });
        }

        // 信念 / outbox / 运输
        let mut beliefs = Vec::with_capacity(1000);
        for i in 0..1000u64 {
            let r = rng.next_u64();
            beliefs.push(Belief {
                holder: 1 + i % n_entities.max(1) as u64,
                fact: 1 + (r % 2000),
                confidence: (r >> 16) as u16 & 0xFFF,
                age: ((r >> 32) % 400) as u16,
            });
        }
        beliefs.sort_by_key(|b| (b.holder, b.fact));

        let mut outbox = Vec::with_capacity(100);
        for i in 0..100u64 {
            let r = rng.next_u64();
            outbox.push(OutboxMsg {
                id: i + 1,
                deliver_at: 10 + (r % 200),
                from: 1 + (r >> 8) % 100,
                to: 1 + (r >> 16) % 100,
                kind: (r >> 24) as u16 % 12,
                payload: (r >> 32) as u32,
                flags: 0,
            });
        }
        outbox.sort_by_key(|m| (m.deliver_at, m.id));

        // 事实（初始 2000 条，tick=0）
        let mut facts = VecDeque::with_capacity(FACT_CAP);
        for i in 1..=2000u64 {
            let r = rng.next_u64();
            facts.push_back(Fact {
                event_id: i,
                tick: 0,
                kind: (r & 0xFF) as u16,
                flags: 0,
                a: (r >> 8) as u32,
                b: (r >> 32) as u32,
                c: (r >> 16) as u32,
                d: (r >> 48) as u32,
            });
        }

        let mut transport = Vec::with_capacity(64);
        for i in 0..64u64 {
            let r = rng.next_u64();
            transport.push(Route {
                id: i + 1,
                from: 1 + (r % 64),
                to: 1 + ((r >> 16) % 64),
                dist: (r >> 32) as u32 & 0xFFFF,
                kind: (r >> 48) as u16 % 4,
                flags: 0,
            });
        }
        transport.sort_by_key(|t| t.id);

        // 政权 / 聚落 / 市场
        let mut realms = Vec::with_capacity(8);
        for id in 1..=8u64 {
            let r = rng.next_u64();
            realms.push(Realm {
                id,
                capital_x: (r % w as u64) as u16,
                capital_y: ((r >> 16) % h as u64) as u16,
                name_id: id as u16,
                pop: 0,
                treasury: (r >> 32) as u32 & 0xFFFF,
                flags: 0,
            });
        }
        let mut settlements = Vec::with_capacity(64);
        for id in 1..=64u64 {
            let r = rng.next_u64();
            settlements.push(Settlement {
                id,
                owner: 1 + (r % 8),
                x: ((r >> 8) % w as u64) as u16,
                y: ((r >> 24) % h as u64) as u16,
                pop: 10 + ((r >> 40) % 200) as u32,
                food: ((r >> 48) % 1000) as u32,
                flags: 0,
                pad: 0,
            });
        }
        let mut markets = Vec::with_capacity(64 * 16);
        for s in &settlements {
            for good in 0..16u16 {
                let r = rng.next_u64();
                markets.push(Market {
                    settlement_id: s.id,
                    good,
                    price: 50 + (r % 200) as u32,
                    stock: (r >> 16) as u32 & 0xFFF,
                    demand: (r >> 32) as u32 & 0xFF,
                });
            }
        }

        // 天气 / 灾害 / 定时操作 / 信仰
        let weather = WeatherState { season: 0, day: 0, wind_x: 3, wind_y: -2, temp_anom: 0, flags: 0 };
        let mut weather_cells = Vec::with_capacity(32);
        for _i in 0..32u64 {
            let r = rng.next_u64();
            weather_cells.push(WeatherCell {
                x: (r % w as u64) as u16,
                y: ((r >> 16) % h as u64) as u16,
                kind: (r >> 32) as u8 % 8,
                intensity: ((r >> 40) & 0x7F) as u8,
                ttl: 100 + ((r >> 48) % 500) as u16,
            });
        }
        weather_cells.sort_by_key(|c| (c.y, c.x, c.kind));
        let hazards: Vec<Hazard> = Vec::new();
        let mut scheduled_ops = Vec::with_capacity(64);
        for i in 0..64u64 {
            let r = rng.next_u64();
            scheduled_ops.push(SchedOp {
                due_tick: 50 + (r % 2000),
                serial: i + 1,
                category: (r >> 16) as u16 % 8,
                payload: r >> 24,
            });
        }
        scheduled_ops.sort_by_key(|s| (s.due_tick, s.serial));
        let mut faiths = Vec::with_capacity(8);
        for id in 1..=8u64 {
            let r = rng.next_u64();
            faiths.push(Faith {
                id,
                deity: (r & 0xFF) as u16 % 12,
                followers: (r >> 16) as u32 & 0xFFFF,
                favor: ((r >> 32) as i32) % 1000,
                flags: 0,
            });
        }

        // 编辑账本（128 条，tick=0）
        let mut edit_log = VecDeque::with_capacity(EDIT_CAP);
        for i in 0..128u64 {
            let r = rng.next_u64();
            edit_log.push_back(EditEntry {
                tick: 0,
                kind: (i % 5) as u8,
                x: (r % w as u64) as u16,
                y: ((r >> 16) % h as u64) as u16,
                old: r >> 32,
                new: r >> 8,
            });
        }

        // Mod pin
        let mods = vec![ModPin {
            mod_id: 1,
            version: 1,
            content_hash: crate::blake3::hash(b"base-mod-v1"),
            enabled: 1,
            topo: 0,
        }];

        // 叙事日志（不进 world_hash）
        let mut narrative = Vec::with_capacity(64);
        for id in 1..=64u64 {
            let r = rng.next_u64();
            let tick = (r % 400) as u64;
            let text = format!(
                "Chronicle entry {id}: settlement {} prospered in year {} (prototype synthetic narrative).",
                r % 64,
                tick / 400
            );
            narrative.push(NarrativeRecord {
                id,
                tick,
                task: (r & 0xF) as u16,
                locale: 0,
                model: 1,
                source: 0,
                prompt_hash: crate::blake3::hash(text.as_bytes()),
                cited_fact_ids: vec![1 + r % 2000, 1 + (r >> 16) % 2000],
                text,
            });
        }
        let external_inputs = vec![
            ExternalInput { seq: 1, tick: 0, kind: 0, prompt_hash: crate::blake3::hash(b"llm-task-1"), body: b"{\"task\":\"chronicle\",\"v\":1}".to_vec() },
            ExternalInput { seq: 2, tick: 400, kind: 1, prompt_hash: crate::blake3::hash(b"manual-1"), body: b"manual override".to_vec() },
        ];

        let mut highwater = [0u64; NUM_ID_DOMAINS];
        highwater[DOM_PERSON] = n_entities as u64;
        highwater[DOM_AGENT] = n_entities as u64;
        highwater[DOM_ITEM] = n_items as u64;
        highwater[DOM_JOB] = n_jobs as u64;
        highwater[DOM_BUILD] = 0;
        highwater[DOM_EVENT] = 2000;
        highwater[DOM_SETTLEMENT] = 64;
        highwater[DOM_REALM] = 8;
        highwater[DOM_MOTION] = 0;
        highwater[DOM_HAZARD] = 0;
        highwater[DOM_WEATHER] = 32;
        highwater[DOM_NARRATIVE] = 64;
        highwater[DOM_MOD_CMD_SEQ] = 0;

        let rule_hash = crate::blake3::hash(b"save-bench-rule-v1");
        let content_hash = crate::blake3::hash(b"save-bench-content-v1");
        let mut generator_fp_h = crate::blake3::Hasher::new();
        generator_fp_h.update(b"gen-v1");
        generator_fp_h.update_u64(seed);
        generator_fp_h.update_u16(w);
        generator_fp_h.update_u16(h);
        let generator_fp = generator_fp_h.finalize();
        let mut wid_h = crate::blake3::Hasher::new();
        wid_h.update(b"world-id");
        wid_h.update_u64(seed);
        let wid = wid_h.finalize();
        let mut world_id = [0u8; 16];
        world_id.copy_from_slice(&wid[..16]);

        World {
            world_id,
            rule_hash,
            content_hash,
            generator_fp,
            tick: 0,
            epoch: 0,
            seq: 0,
            world_seed: seed,
            highwater,
            terrain,
            eco,
            elem,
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
            realms,
            settlements,
            markets,
            weather,
            weather_cells,
            hazards,
            scheduled_ops,
            faiths,
            world_rules: 0,
            rng_stream: Xoshiro256::from_seed(seed ^ 0xDEAD_BEEF),
            edit_log,
            gen_version: 1,
            gen_t: 256,
            mods,
            narrative,
            external_inputs,
        }
    }

    /// 极简世界（边界测试用）：1×1 / 小尺寸、0 实体。
    pub fn minimal(w: u16, h: u16) -> World {
        let mut wld = World::synthetic(w, h, 0, 1);
        wld.eco.clear();
        wld.elem.clear();
        wld.kin_edges.clear();
        wld.items.clear();
        wld.reservations.clear();
        wld.jobs.clear();
        wld.ops.clear();
        wld.beliefs.clear();
        wld.outbox.clear();
        wld.facts.clear();
        wld.transport.clear();
        wld.realms.clear();
        wld.settlements.clear();
        wld.markets.clear();
        wld.weather_cells.clear();
        wld.scheduled_ops.clear();
        wld.faiths.clear();
        wld.edit_log.clear();
        wld.narrative.clear();
        wld.external_inputs.clear();
        wld.highwater = [0u64; NUM_ID_DOMAINS];
        for ci in 0..wld.chunk_states.len() {
            wld.chunk_states[ci] = ChunkState { mode: 0, active: 1, elem_active: 0, elem_backlog: 0, warm_alloc: 0, last_tick: 0, revision: 1 };
        }
        wld
    }

    // -----------------------------------------------------------------------
    // 模拟一步
    // -----------------------------------------------------------------------
    pub fn step(&mut self, cmds: &[Command]) {
        let t = self.tick;

        // ---- 阶段 1：命令（按 seq 串行；seq 去重）----
        let mut sorted: Vec<Command> = cmds.to_vec();
        sorted.sort_by_key(|c| c.seq);
        for c in &sorted {
            if c.seq <= self.seq {
                continue;
            }
            self.apply_command(c);
            self.seq = c.seq;
        }

        // ---- 阶段 2：环境（每 10 tick 天气格老化）----
        if t % 10 == 0 {
            let mut i = 0;
            while i < self.weather_cells.len() {
                if self.weather_cells[i].ttl <= 1 {
                    self.weather_cells.remove(i);
                } else {
                    self.weather_cells[i].ttl -= 1;
                    i += 1;
                }
            }
            if t % 40 == 0 {
                let r = derive(self.world_seed, 0x3EA7, t, 0);
                let w = self.terrain.w as u64;
                let h = self.terrain.h as u64;
                self.highwater[DOM_WEATHER] += 1;
                let wid = self.highwater[DOM_WEATHER];
                if self.weather_cells.len() < 64 {
                    self.weather_cells.push(WeatherCell {
                        x: (r % w) as u16,
                        y: ((r >> 16) % h) as u16,
                        kind: (r >> 32) as u8 % 8,
                        intensity: ((r >> 40) & 0x7F) as u8,
                        ttl: 50 + ((r >> 48) % 200) as u16,
                    });
                    self.weather_cells.sort_by_key(|c| (c.y, c.x, c.kind));
                }
                let _ = wid;
                self.weather.day = self.weather.day.wrapping_add(1);
                if self.weather.day >= 40 {
                    self.weather.day = 0;
                    self.weather.season = (self.weather.season + 1) % 4;
                }
                self.weather.wind_x = (((r >> 8) % 11) as i16) - 5;
                self.weather.wind_y = (((r >> 12) % 11) as i16) - 5;
                self.weather.temp_anom = (((r >> 20) % 41) as i16) - 20;
            }
        }

        // ---- 阶段 3–6：实体更新（按 ID 升序；候选格通行性读热层）----
        let base = derive(self.world_seed, 0xE117, t, 0);
        let w = self.terrain.w;
        let h = self.terrain.h;
        let terrain = &self.terrain;
        for e in self.entities.iter_mut() {
            let r = splitmix64(base ^ e.id.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let dir = (r & 7) as usize;
            let (dx, dy) = DIRS[dir];
            let nx = (e.x as i32 + dx).clamp(0, w as i32 - 1) as u16;
            let ny = (e.y as i32 + dy).clamp(0, h as i32 - 1) as u16;
            if terrain.passable(nx, ny) {
                e.x = nx;
                e.y = ny;
            }
            let hd = ((r >> 8) & 3) as u16;
            e.hunger = e.hunger.saturating_add(hd).min(1000);
            if e.hunger > 900 {
                e.hp = e.hp.saturating_sub(1);
            }
            if ((r >> 16) & 0x3F) == 0 {
                e.age = e.age.saturating_add(1);
            }
            e.stamina = ((r >> 24) & 0xFF) as u16;
        }

        // 有状态 PRNG 子流：每 10 tick 推进一次
        if t % 10 == 0 {
            let _ = self.rng_stream.next_u64();
        }

        // ---- 阶段 7：周期 ----
        if t % 16 == 0 {
            for (i, m) in self.markets.iter_mut().enumerate() {
                let r = derive(self.world_seed, 0x4B17, t, i as u64);
                let delta = (r % 11) as i32 - 5;
                m.price = (m.price as i32 + delta).clamp(1, 1000) as u32;
                m.stock = m.stock.saturating_add(((r >> 16) & 7) as u32);
                m.demand = ((r >> 24) & 0xFF) as u32;
            }
        }
        if t % 40 == 0 {
            for (i, s) in self.settlements.iter_mut().enumerate() {
                let r = derive(self.world_seed, 0x5E77, t, i as u64);
                s.food = s.food.saturating_add(10 + (r & 15) as u32);
                if s.food > 2000 {
                    s.pop = s.pop.saturating_add(1);
                    s.food -= 200;
                }
            }
            for (i, j) in self.jobs.iter_mut().enumerate() {
                let r = derive(self.world_seed, 0x70B5, t, i as u64);
                if j.state == 0 {
                    j.progress = j.progress.saturating_add(1 + (r & 3) as u32);
                    if j.progress >= 100 {
                        j.state = 1;
                    }
                } else if j.state == 1 && (r & 7) == 0 {
                    j.state = 0;
                    j.phase = (j.phase + 1) % 4;
                }
            }
        }
        if t % 100 == 0 {
            let r = derive(self.world_seed, 0xFAC7, t, 0);
            self.highwater[DOM_EVENT] += 1;
            let eid = self.highwater[DOM_EVENT];
            self.facts.push_back(Fact {
                event_id: eid,
                tick: t,
                kind: 100 + (r & 7) as u16,
                flags: 0,
                a: (r >> 8) as u32,
                b: (r >> 32) as u32,
                c: (r >> 16) as u32,
                d: (r >> 48) as u32,
            });
            while self.facts.len() > FACT_CAP {
                self.facts.pop_front();
            }
        }

        // ---- 阶段 8：推进 tick；清理到期 outbox（保证 outbox.deliver_at > tick 不变量）----
        self.tick = t + 1;
        while let Some(m) = self.outbox.first() {
            if m.deliver_at <= self.tick {
                self.outbox.remove(0);
            } else {
                break;
            }
        }
    }

    fn apply_command(&mut self, c: &Command) {
        let t = self.tick;
        let w = self.terrain.w;
        let h = self.terrain.h;
        match c.kind {
            CmdKind::RaiseElev { x, y, radius, delta } => {
                let r = radius as i32;
                let x0 = (x as i32 - r).max(0);
                let x1 = (x as i32 + r).min(w as i32 - 1);
                let y0 = (y as i32 - r).max(0);
                let y1 = (y as i32 + r).min(h as i32 - 1);
                for yy in y0..=y1 {
                    for xx in x0..=x1 {
                        let dx = xx - x as i32;
                        let dy = yy - y as i32;
                        if dx * dx + dy * dy <= r * r {
                            let old = self.terrain.elev(xx as u16, yy as u16) as i64;
                            let nv = (old + delta as i64).clamp(i16::MIN as i64, i16::MAX as i64) as i16;
                            self.terrain.set_elev(xx as u16, yy as u16, nv);
                            let ci = self.terrain.chunk_index(xx as u16, yy as u16);
                            self.chunk_states[ci].revision = self.chunk_states[ci].revision.wrapping_add(1);
                            self.chunk_states[ci].last_tick = t;
                            if (self.edit_log.len() < EDIT_CAP) || ((xx as i32 + yy as i32) & 63 == 0) {
                                self.push_edit(EditEntry { tick: t, kind: 0, x: xx as u16, y: yy as u16, old: old as u64, new: nv as u64 });
                            }
                        }
                    }
                }
            }
            CmdKind::WaterFlood { x, y, radius, water } => {
                let r = radius as i32;
                let x0 = (x as i32 - r).max(0);
                let x1 = (x as i32 + r).min(w as i32 - 1);
                let y0 = (y as i32 - r).max(0);
                let y1 = (y as i32 + r).min(h as i32 - 1);
                for yy in y0..=y1 {
                    for xx in x0..=x1 {
                        let dx = xx - x as i32;
                        let dy = yy - y as i32;
                        if dx * dx + dy * dy <= r * r {
                            let old = self.terrain.get(xx as u16, yy as u16, P_WATER);
                            let nv = old.max(water);
                            self.terrain.set(xx as u16, yy as u16, P_WATER, nv);
                            let ci = self.terrain.chunk_index(xx as u16, yy as u16);
                            self.chunk_states[ci].revision = self.chunk_states[ci].revision.wrapping_add(1);
                            self.chunk_states[ci].last_tick = t;
                            if (self.edit_log.len() < EDIT_CAP) || ((xx as i32 + yy as i32) & 63 == 0) {
                                self.push_edit(EditEntry { tick: t, kind: 1, x: xx as u16, y: yy as u16, old: old as u64, new: nv as u64 });
                            }
                        }
                    }
                }
            }
            CmdKind::PaintBiome { x, y, radius, biome } => {
                let r = radius as i32;
                let x0 = (x as i32 - r).max(0);
                let x1 = (x as i32 + r).min(w as i32 - 1);
                let y0 = (y as i32 - r).max(0);
                let y1 = (y as i32 + r).min(h as i32 - 1);
                for yy in y0..=y1 {
                    for xx in x0..=x1 {
                        let dx = xx - x as i32;
                        let dy = yy - y as i32;
                        if dx * dx + dy * dy <= r * r {
                            let old = self.terrain.get(xx as u16, yy as u16, P_BIOME);
                            self.terrain.set(xx as u16, yy as u16, P_BIOME, biome);
                            let ci = self.terrain.chunk_index(xx as u16, yy as u16);
                            self.chunk_states[ci].revision = self.chunk_states[ci].revision.wrapping_add(1);
                            self.chunk_states[ci].last_tick = t;
                            if (self.edit_log.len() < EDIT_CAP) || ((xx as i32 + yy as i32) & 63 == 0) {
                                self.push_edit(EditEntry { tick: t, kind: 2, x: xx as u16, y: yy as u16, old: old as u64, new: biome as u64 });
                            }
                        }
                    }
                }
            }
            CmdKind::Spawn { x, y, kind } => {
                self.highwater[DOM_PERSON] += 1;
                let id = self.highwater[DOM_PERSON];
                self.highwater[DOM_AGENT] += 1;
                let r = derive(self.world_seed, 0x5BA6, t, id);
                let e = Entity {
                    id,
                    x: x.min(w - 1),
                    y: y.min(h - 1),
                    kind,
                    flags: 0,
                    hp: 100,
                    hunger: 20,
                    stamina: 80,
                    morale: 0,
                    age: (r & 0xFF) as u16,
                    carry: 0,
                    reserved: 0,
                    pad: 0,
                    target: 0,
                    home: 1 + (r >> 8) % 64,
                    job: 0,
                    extra: r >> 16,
                };
                // 保持按 ID 升序（新 ID 单调递增，直接 push 即可；防御性检查）
                debug_assert!(self.entities.last().map(|x| x.id < id).unwrap_or(true));
                self.entities.push(e);
            }
            CmdKind::Kill { target } => {
                if let Ok(idx) = self.entities.binary_search_by_key(&target, |e| e.id) {
                    self.entities.remove(idx);
                }
            }
        }
        // 事实 + 回执（ops 窗口）
        self.highwater[DOM_EVENT] += 1;
        let eid = self.highwater[DOM_EVENT];
        let ck = c.kind.code();
        let (a, b) = match c.kind {
            CmdKind::RaiseElev { x, y, radius, delta } => ((x as u32) << 16 | y as u32, (radius as u32) << 16 | (delta as u16) as u32),
            CmdKind::WaterFlood { x, y, radius, water } => ((x as u32) << 16 | y as u32, (radius as u32) << 16 | water as u32),
            CmdKind::PaintBiome { x, y, radius, biome } => ((x as u32) << 16 | y as u32, (radius as u32) << 16 | biome as u32),
            CmdKind::Spawn { x, y, kind } => ((x as u32) << 16 | y as u32, kind as u32),
            CmdKind::Kill { target } => ((target & 0xFFFF_FFFF) as u32, (target >> 32) as u32),
        };
        self.facts.push_back(Fact { event_id: eid, tick: t, kind: 200 + ck, flags: 0, a, b, c: (c.seq & 0xFFFF_FFFF) as u32, d: (c.seq >> 32) as u32 });
        while self.facts.len() > FACT_CAP {
            self.facts.pop_front();
        }
        self.ops.push_back(Receipt { op: eid, tick: t, from: 0, to: 0, kind: ck, lot: (c.seq & 0xFFFF) as u32, accepted: 1, blocked: 0, pad: 0 });
        while self.ops.len() > OPS_CAP {
            self.ops.pop_front();
        }
    }

    fn push_edit(&mut self, e: EditEntry) {
        if self.edit_log.len() >= EDIT_CAP {
            self.edit_log.pop_front();
        }
        self.edit_log.push_back(e);
    }

    /// 只读快照计数（用于结果/校验打印）。
    pub fn summary_counts(&self) -> String {
        format!(
            "{}x{} chunks={} entities={} items={} jobs={} facts={} eco={} elem={} narrative={}",
            self.terrain.w,
            self.terrain.h,
            self.chunk_count(),
            self.entities.len(),
            self.items.len(),
            self.jobs.len(),
            self.facts.len(),
            self.eco.len(),
            self.elem.len(),
            self.narrative.len()
        )
    }
}

// ---------------------------------------------------------------------------
// 合成地形
// ---------------------------------------------------------------------------
fn gen_terrain(w: u16, h: u16, seed: u64) -> Terrain {
    let mut t = Terrain::new(w, h);
    let cs = CHUNK_SIDE;
    let wu = w as u32;
    let hu = h as u32;
    for cy in 0..t.chunks_y as usize {
        for cx in 0..t.chunks_x as usize {
            let ci = cy * t.chunks_x as usize + cx;
            let base = ci * CHUNK_BYTES;
            for ly in 0..cs {
                let y = (cy * cs + ly) as u32;
                if y >= hu {
                    continue;
                }
                for lx in 0..cs {
                    let x = (cx * cs + lx) as u32;
                    if x >= wu {
                        continue;
                    }
                    let o = ly * cs + lx;
                    let hsh = splitmix64(((x as u64) << 32 | y as u64) ^ seed ^ 0x7E44);
                    // 高程（分米）：大陆 + 丘陵 + 细节
                    let cont = fbm3(x, y, 128, seed ^ 0xE1E7) as i32; // 0..255
                    let hills = value_noise(x, y, 16, seed ^ 0x4111) as i32 - 128;
                    let elev = (cont - 110) * 24 + hills / 2;
                    let elev = elev.clamp(-8000, 8000) as i16;
                    let eb = elev.to_le_bytes();
                    t.data[base + P_ELEV_LO * CHUNK_CELLS + o] = eb[0];
                    t.data[base + P_ELEV_HI * CHUNK_CELLS + o] = eb[1];

                    let moist = fbm3(x, y, 96, seed ^ 0x3015) as u8;
                    t.data[base + P_MOIST * CHUNK_CELLS + o] = moist;

                    let tn = fbm3(x, y, 256, seed ^ 0x7E4B) as i32;
                    let temp = (tn * 70 / 255 - 35) - elev as i32 / 150;
                    let temp = temp.clamp(-60, 45) as i8;
                    t.data[base + P_TEMP * CHUNK_CELLS + o] = temp as u8;

                    let water: u8 = if elev < 0 { (((-elev) / 6) + 1).min(255) as u8 } else { 0 };
                    t.data[base + P_WATER * CHUNK_CELLS + o] = water;

                    let land = water == 0;
                    let biome: u8 = if !land {
                        if elev < -900 {
                            0
                        } else if elev < -100 {
                            1
                        } else {
                            2
                        }
                    } else if elev > 2400 && temp < -5 {
                        11
                    } else if elev > 2100 {
                        10
                    } else if temp < -10 {
                        3
                    } else if temp < -2 {
                        4
                    } else if temp > 28 && moist < 80 {
                        5
                    } else if moist > 170 {
                        6
                    } else if moist > 120 {
                        7
                    } else if moist > 70 {
                        8
                    } else {
                        9
                    };
                    t.data[base + P_BIOME * CHUNK_CELLS + o] = biome;

                    let veg: u8 = if land {
                        let tp = (temp as i32 + 40).max(0) as u32;
                        ((moist as u32 * tp) / 80).min(255) as u8
                    } else {
                        0
                    };
                    t.data[base + P_VEG * CHUNK_CELLS + o] = veg;

                    let tree: u8 = if land && veg > 90 && value_noise(x, y, 8, seed ^ 0x7A2E) > 120 {
                        ((value_noise(x, y, 4, seed ^ 0x7A2F) % 40) + 1) as u8
                    } else {
                        0
                    };
                    t.data[base + P_TREE * CHUNK_CELLS + o] = tree;

                    let resource: u8 = if land && value_noise(x, y, 48, seed ^ 0x2E5) > 236 {
                        let kind = 1 + (hsh % 9) as u8;
                        let ab = 1 + ((hsh >> 8) % 15) as u8;
                        (kind << 4) | ab
                    } else {
                        0
                    };
                    t.data[base + P_RESOURCE * CHUNK_CELLS + o] = resource;

                    let mut flags = 0u8;
                    if !land && elev > -400 {
                        flags |= 1; // FRESH
                    }
                    if land && temp < -8 {
                        flags |= 2; // SNOW
                    }
                    if !land && (hsh % 997) == 0 {
                        flags |= 8; // BRIDGE
                    }
                    if land && (hsh % 53) == 0 {
                        flags |= 32; // ROAD
                    }
                    t.data[base + P_FLAGS * CHUNK_CELLS + o] = flags;

                    let flow: u8 = if !land && elev > -600 {
                        let level = 1 + (hsh % 12) as u8;
                        let dir = ((hsh >> 8) % 8) as u8;
                        (dir << 5) | level
                    } else {
                        0
                    };
                    t.data[base + P_FLOW * CHUNK_CELLS + o] = flow;

                    let mut state = 0u8;
                    let ice = if !land && temp < -18 {
                        2u8
                    } else if !land && temp < -10 {
                        1u8
                    } else {
                        0u8
                    };
                    let stage = if land { ((value_noise(x, y, 64, seed ^ 0x57A6) >> 5) & 0xF) as u8 } else { 0 };
                    state |= ice << 2;
                    state |= stage << 4;
                    t.data[base + P_STATE * CHUNK_CELLS + o] = state;

                    let owner: u32 = if land {
                        let rn = value_noise(x, y, 192, seed ^ 0x0E4) as u32;
                        if rn > 140 { (rn - 140) % 8 + 1 } else { 0 }
                    } else {
                        0
                    };
                    let ob = owner.to_le_bytes();
                    t.data[base + P_OWNER0 * CHUNK_CELLS + o] = ob[0];
                    t.data[base + (P_OWNER0 + 1) * CHUNK_CELLS + o] = ob[1];
                    t.data[base + (P_OWNER0 + 2) * CHUNK_CELLS + o] = ob[2];
                    t.data[base + (P_OWNER0 + 3) * CHUNK_CELLS + o] = ob[3];
                }
            }
        }
    }
    t
}

/// 随机地形（最坏情况 RLE 对照）：每格 16 字节全随机。
pub fn random_terrain(w: u16, h: u16, seed: u64) -> Terrain {
    let mut t = Terrain::new(w, h);
    let mut rng = SplitMix64::new(seed);
    for chunk in t.data.chunks_mut(8) {
        let v = rng.next_u64().to_le_bytes();
        chunk.copy_from_slice(&v);
    }
    t
}
