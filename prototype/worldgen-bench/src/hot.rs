//! 16-byte hot-layer cell registry (R0 §1.2 C-01/H-01..H-12), bit fields and
//! `flow_dir` / `RiverClass` helpers (C-01/H-10A, R-WG §1.3.1).
#![forbid(unsafe_code)]

pub const BIOME_COUNT: usize = 26;

// flags (C-01/FLAG-00..07)
pub const FLAG_FRESH: u8 = 1 << 0;
pub const FLAG_BRACKISH: u8 = 1 << 1;
pub const FLAG_SNOW: u8 = 1 << 2;
pub const FLAG_BRIDGE: u8 = 1 << 3;
pub const FLAG_SPARE4: u8 = 1 << 4;
pub const FLAG_ROAD: u8 = 1 << 5;
pub const FLAG_LAKE_OUTLET: u8 = 1 << 6;
pub const FLAG_SPARE7: u8 = 1 << 7;

// state (C-01/STATE-01..03): fire 1:0, ice 3:2, stage 7:4
pub const STATE_FIRE_MASK: u8 = 0b0000_0011;
pub const STATE_ICE_SHIFT: u8 = 2;
pub const STATE_ICE_MASK: u8 = 0b0000_1100;
pub const STATE_STAGE_SHIFT: u8 = 4;
pub const STATE_STAGE_MASK: u8 = 0b1111_0000;

/// 16 B hot-layer cell view, byte-identical to `CONTRACTS-R0.md` §1.2.
/// The generator stores the same 12 fields as SoA columns (like `ChunkHot`);
/// this struct is the canonical layout view / serialization cell.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct TerrainBase {
    pub biome: u8,    // offset 0
    pub resource: u8, // offset 1
    pub elev: i16,    // offset 2..3
    pub water: u8,    // offset 4
    pub moist: u8,    // offset 5
    pub temp: i8,     // offset 6
    pub veg: u8,      // offset 7
    pub tree: u8,     // offset 8
    pub flags: u8,    // offset 9
    pub flow_dir: u8, // offset 10
    pub state: u8,    // offset 11
    pub owner: u32,   // offset 12..15
}

const _: () = assert!(core::mem::size_of::<TerrainBase>() == 16);
const _: () = assert!(core::mem::align_of::<TerrainBase>() == 4);
const _: () = assert!(core::mem::offset_of!(TerrainBase, biome) == 0);
const _: () = assert!(core::mem::offset_of!(TerrainBase, resource) == 1);
const _: () = assert!(core::mem::offset_of!(TerrainBase, elev) == 2);
const _: () = assert!(core::mem::offset_of!(TerrainBase, water) == 4);
const _: () = assert!(core::mem::offset_of!(TerrainBase, moist) == 5);
const _: () = assert!(core::mem::offset_of!(TerrainBase, temp) == 6);
const _: () = assert!(core::mem::offset_of!(TerrainBase, veg) == 7);
const _: () = assert!(core::mem::offset_of!(TerrainBase, tree) == 8);
const _: () = assert!(core::mem::offset_of!(TerrainBase, flags) == 9);
const _: () = assert!(core::mem::offset_of!(TerrainBase, flow_dir) == 10);
const _: () = assert!(core::mem::offset_of!(TerrainBase, state) == 11);
const _: () = assert!(core::mem::offset_of!(TerrainBase, owner) == 12);

// ---- state accessors (single source of truth for fire/ice/stage) ----

#[inline]
pub fn state_pack(fire: u8, ice: u8, stage: u8) -> u8 {
    ((stage & 0x0F) << STATE_STAGE_SHIFT) | ((ice & 0x03) << STATE_ICE_SHIFT) | (fire & 0x03)
}
#[inline]
pub fn state_fire(state: u8) -> u8 {
    state & STATE_FIRE_MASK
}
#[inline]
pub fn state_ice(state: u8) -> u8 {
    (state & STATE_ICE_MASK) >> STATE_ICE_SHIFT
}
#[inline]
pub fn state_stage(state: u8) -> u8 {
    (state & STATE_STAGE_MASK) >> STATE_STAGE_SHIFT
}

// ---- flow_dir encoding (C-01/H-10A) ----
// high 3 bits: downstream direction 0..=7 (D8 order E,SE,S,SW,W,NW,N,NE)
// low 5 bits: flow_level = min(31, ilog2(flux)); level == 0 => whole byte 0x00

pub const DIR8: [(i32, i32); 8] = [
    (1, 0),   // 0 E
    (1, 1),   // 1 SE
    (0, 1),   // 2 S
    (-1, 1),  // 3 SW
    (-1, 0),  // 4 W
    (-1, -1), // 5 NW
    (0, -1),  // 6 N
    (1, -1),  // 7 NE
];

#[inline]
pub fn encode_flow(dir: u8, level: u8) -> u8 {
    if level == 0 {
        0
    } else {
        ((dir & 7) << 5) | (level & 31)
    }
}
#[inline]
pub fn flow_level(fd: u8) -> u8 {
    fd & 0x1F
}
#[inline]
pub fn flow_dir_of(fd: u8) -> u8 {
    fd >> 5
}
/// `flux_est(flow_dir) = 1 << level` (only for classification; exact flux is generation-only).
#[inline]
pub fn flux_est(fd: u8) -> u32 {
    1u32 << (fd & 0x1F)
}

/// Direction index 0..7 from cell `from` to adjacent cell `to`.
#[inline]
pub fn dir8_between(from: u32, to: u32, w: u32) -> u8 {
    let fx = (from % w) as i32;
    let fy = (from / w) as i32;
    let tx = (to % w) as i32;
    let ty = (to / w) as i32;
    let dx = (tx - fx).clamp(-1, 1);
    let dy = (ty - fy).clamp(-1, 1);
    for (i, &(ex, ey)) in DIR8.iter().enumerate() {
        if ex == dx && ey == dy && !(dx == 0 && dy == 0) {
            return i as u8;
        }
    }
    0
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(u8)]
pub enum RiverClass {
    None = 0,
    Creek = 1,
    Trunk = 2,
    Great = 3,
    Mega = 4,
}

/// R0 C-01/H-10A canonical classification: `flux_est = 1 << level` compared with `gen_t`.
pub fn river_class(flow_dir: u8, gen_t: u32) -> RiverClass {
    let level = flow_dir & 0x1F;
    if level == 0 {
        return RiverClass::None;
    }
    let f = 1u64 << level;
    let t = gen_t as u64;
    if f < t {
        RiverClass::None
    } else if f < 3 * t {
        RiverClass::Creek
    } else if f < 9 * t {
        RiverClass::Trunk
    } else if f < 27 * t {
        RiverClass::Great
    } else {
        RiverClass::Mega
    }
}
