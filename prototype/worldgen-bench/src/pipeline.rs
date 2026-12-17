//! 17-step world generation pipeline — core types, orchestration, rehydro.
//! Steps live in `steps_terrain.rs` (0–8), `steps_climate.rs` (9–12),
//! `steps_final.rs` (13–16 + prewarm).
#![forbid(unsafe_code)]

use crate::climate::ClimateGrid;
use crate::hash::Hasher128;
use crate::hot::*;
use crate::rng::{StageSeeds, SplitMix64, GEN_VERSION};
use std::time::Instant;

// ---- parameters (worldgen.ron defaults, R-WG §5.1) ----
pub const TALUS_DM: i16 = 26;
pub const THERMAL_ITERS: u32 = 8;
pub const RIVER_T_DIV: u32 = 300;
pub const POND_MIN_DROP_DM: i16 = 5;
pub const FALLS_DROP_DM: i16 = 20;
pub const DEEP_SEA_DM: u8 = 40;
pub const REEF_MAX_WATER_DM: u8 = 12;
pub const REEF_MIN_TEMP_C: i8 = 22;
pub const BEACH_MAX_ELEV_DM: i16 = 8;
pub const BEACH_MIN_TEMP_C: i8 = 4;
pub const ORE_RIDGE_TH: f64 = 0.80;
pub const ORE_MIN_ELEV_DM: i16 = 300;
pub const TRANSITION_JITTER_T: f64 = 3.0;
pub const TRANSITION_JITTER_M: f64 = 30.0;
pub const TRANSITION_BORROW_PERMILLE: u64 = 300;
pub const MOIST_BASE: f64 = 110.0;
pub const N_M_AMP: f64 = 90.0;
pub const COAST_BONUS: f64 = 60.0;
pub const RIVER_BONUS: f64 = 50.0;
pub const COAST_DIST_SCALE: f64 = 24.0;
pub const RIVER_DIST_SCALE: f64 = 6.0;
pub const GLOBAL_PEAK_MIN_DM: i16 = 1000;
pub const PREWARM_PASSES: u32 = 2;
pub const SITE_TOP_K: usize = 16;

pub const STEP_COUNT: usize = 17;
pub const STEP_NAMES: [&str; STEP_COUNT] = [
    "0 validate+seeds",
    "1 mask (MASK)",
    "2 detail (DETAIL)",
    "3 erosion (EROSION)",
    "4 hydro_erosion (opt, off)",
    "5 flood (FLOOD)",
    "6 flux (FLUX)",
    "7 rivers (RIVERS)",
    "8 coast+dist (COAST)",
    "9 climate (CLIMATE)",
    "10 moist+grid (MOIST)",
    "11 biome (BIOME)",
    "12 transition (TRANSITION)",
    "13 resource+soil (RESOURCE)",
    "14 fresh (FRESH)",
    "15 write+stats+hash",
    "16 sites+regions (opt)",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Style {
    Continent = 0,
    Watershed = 1,
    Archipelago = 2,
    Atoll = 3,
}

impl Style {
    pub fn from_name(s: &str) -> Option<Style> {
        match s {
            "continent" => Some(Style::Continent),
            "watershed" => Some(Style::Watershed),
            "archipelago" => Some(Style::Archipelago),
            "atoll" => Some(Style::Atoll),
            _ => None,
        }
    }
    pub fn from_id(id: u8) -> Style {
        match id {
            0 => Style::Continent,
            1 => Style::Watershed,
            2 => Style::Archipelago,
            _ => Style::Atoll,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            Style::Continent => "continent",
            Style::Watershed => "watershed",
            Style::Archipelago => "archipelago",
            Style::Atoll => "atoll",
        }
    }
    pub fn id(&self) -> u8 {
        *self as u8
    }
    pub fn land_permille(&self) -> u16 {
        match self {
            Style::Continent => 520,
            Style::Watershed => 580,
            Style::Archipelago => 300,
            Style::Atoll => 150,
        }
    }
    pub fn target_peak_dm(&self) -> f64 {
        match self {
            Style::Continent => 1300.0,
            Style::Watershed => 1350.0,
            Style::Archipelago => 1150.0,
            Style::Atoll => 550.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct GenParams {
    pub size: u32,
    pub seed: u64,
    pub style: Style,
    pub sea_level_dm: i16,
    pub wind_dir: u8,
    pub threads: usize,
    pub enable_hydro_erosion: bool,
    pub enable_sites: bool,
    pub enable_prewarm: bool,
}

impl Default for GenParams {
    fn default() -> Self {
        Self {
            size: 1024,
            seed: 3271,
            style: Style::Watershed,
            sea_level_dm: 0,
            wind_dir: 0,
            threads: 1,
            enable_hydro_erosion: false,
            enable_sites: true,
            enable_prewarm: true,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct WorldHeader {
    pub gen_version: u32,
    pub seed: u64,
    pub size: u32,
    pub style: u8,
    pub sea_level_dm: i16,
    pub land_permille: u16,
    pub wind_dir: u8,
    pub data_hash: u64,
    pub content_hash: [u8; 16],
    pub reject_attempt: u32,
}

#[derive(Clone, Debug)]
pub struct GenStats {
    pub land_cells: u32,
    pub land_surface_cells: u32,
    pub sea_cells: u32,
    pub fresh_cells: u32,
    pub brackish_cells: u32,
    pub lake_cells: u32,
    pub pond_cells: u32,
    pub river_cells: u32,
    pub falls_cells: u32,
    pub lake_outlet_cells: u32,
    pub biome_cells: [u32; BIOME_COUNT],
    pub tree_cells: u32,
    pub ore_cells: u32,
    pub fish_cells: u32,
    pub max_elev: i16,
    pub min_elev: i16,
    pub land_permille: u32,
    pub reject_attempt: u32,
    pub violations_before_repair: u32,
    pub repairs: u32,
    pub prewarm_mean_delta_milli: u32,
    pub hot_bytes: usize,
    pub temp_peak_bytes: usize,
    pub climate_bytes: usize,
    pub river_cells_class_none: u32,
    pub viol_breakdown: [u32; 10],
    pub mask_t: f64,
    pub mask_k: f64,
    pub mask_peak_dm: i16,
}

impl Default for GenStats {
    fn default() -> Self {
        Self {
            land_cells: 0,
            land_surface_cells: 0,
            sea_cells: 0,
            fresh_cells: 0,
            brackish_cells: 0,
            lake_cells: 0,
            pond_cells: 0,
            river_cells: 0,
            falls_cells: 0,
            lake_outlet_cells: 0,
            biome_cells: [0; BIOME_COUNT],
            tree_cells: 0,
            ore_cells: 0,
            fish_cells: 0,
            max_elev: i16::MIN,
            min_elev: i16::MAX,
            land_permille: 0,
            reject_attempt: 0,
            violations_before_repair: 0,
            repairs: 0,
            prewarm_mean_delta_milli: 0,
            hot_bytes: 0,
            temp_peak_bytes: 0,
            climate_bytes: 0,
            river_cells_class_none: 0,
            viol_breakdown: [0; 10],
            mask_t: 0.0,
            mask_k: 1.0,
            mask_peak_dm: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct GenTiming {
    pub step_ms: [f64; STEP_COUNT],
    pub prewarm_ms: f64,
    pub validate_ms: f64,
    pub total_ms: f64,
}

impl Default for GenTiming {
    fn default() -> Self {
        Self {
            step_ms: [0.0; STEP_COUNT],
            prewarm_ms: 0.0,
            validate_ms: 0.0,
            total_ms: 0.0,
        }
    }
}

impl GenTiming {
    /// Sum of the 17 step rows only (excludes prewarm/validate).
    pub fn steps_total_ms(&self) -> f64 {
        self.step_ms.iter().sum()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Region {
    pub id: u32,
    pub block_x: u32,
    pub block_y: u32,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SiteCandidate {
    pub cell: u32,
    pub x: u32,
    pub y: u32,
    pub score: u32,
    pub biome: u8,
    pub region: u32,
}

#[derive(Clone, Debug)]
pub struct WorldMap {
    pub w: u32,
    pub h: u32,
    // 12 hot columns, SoA, 16 B/cell (R0 §1.2; same fields as TerrainBase)
    pub biome: Vec<u8>,
    pub resource: Vec<u8>,
    pub elev: Vec<i16>,
    pub water: Vec<u8>,
    pub moist: Vec<u8>,
    pub temp: Vec<i8>,
    pub veg: Vec<u8>,
    pub tree: Vec<u8>,
    pub flags: Vec<u8>,
    pub flow_dir: Vec<u8>,
    pub state: Vec<u8>,
    pub owner: Vec<u32>,
    // derived / cold caches (not saved, not in content_hash)
    pub rock: Vec<i16>,
    pub shadow: Vec<i8>,
    pub soil: Vec<u8>,
    pub climate: ClimateGrid,
    pub gen_t: u32,
    pub header: WorldHeader,
    pub stats: GenStats,
    pub timing: GenTiming,
    pub world_hash: [u8; 16],
    pub regions: Vec<Region>,
    pub sites: Vec<SiteCandidate>,
}

impl Default for WorldMap {
    fn default() -> Self {
        Self {
            w: 0,
            h: 0,
            biome: Vec::new(),
            resource: Vec::new(),
            elev: Vec::new(),
            water: Vec::new(),
            moist: Vec::new(),
            temp: Vec::new(),
            veg: Vec::new(),
            tree: Vec::new(),
            flags: Vec::new(),
            flow_dir: Vec::new(),
            state: Vec::new(),
            owner: Vec::new(),
            rock: Vec::new(),
            shadow: Vec::new(),
            soil: Vec::new(),
            climate: ClimateGrid::default(),
            gen_t: 0,
            header: WorldHeader::default(),
            stats: GenStats::default(),
            timing: GenTiming::default(),
            world_hash: [0u8; 16],
            regions: Vec::new(),
            sites: Vec::new(),
        }
    }
}

impl WorldMap {
    #[inline]
    pub fn n(&self) -> usize {
        (self.w as usize) * (self.h as usize)
    }
    /// Canonical 16 B cell view at flat index `i`.
    pub fn cell(&self, i: usize) -> TerrainBase {
        TerrainBase {
            biome: self.biome[i],
            resource: self.resource[i],
            elev: self.elev[i],
            water: self.water[i],
            moist: self.moist[i],
            temp: self.temp[i],
            veg: self.veg[i],
            tree: self.tree[i],
            flags: self.flags[i],
            flow_dir: self.flow_dir[i],
            state: self.state[i],
            owner: self.owner[i],
        }
    }
    /// Serialize the hot layer as contiguous 16 B cells (row-major).
    pub fn to_cells(&self) -> Vec<TerrainBase> {
        let n = self.n();
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            v.push(self.cell(i));
        }
        v
    }
    /// Byte length of the hot layer = 16 * n.
    pub fn hot_bytes(&self) -> usize {
        self.n() * 16
    }
}

/// Logical buffer accounting (deterministic, allocator-independent).
#[derive(Clone, Copy, Debug, Default)]
pub struct Mem {
    pub cur: usize,
    pub peak: usize,
}

impl Mem {
    #[inline]
    pub fn alloc(&mut self, bytes: usize) {
        self.cur += bytes;
        if self.cur > self.peak {
            self.peak = self.cur;
        }
    }
    #[inline]
    pub fn free(&mut self, bytes: usize) {
        self.cur = self.cur.saturating_sub(bytes);
    }
}

/// Row-parallel helper using only `std::thread::scope` (chunked rows, disjoint writes).
pub fn par_rows<T: Send, F: Fn(usize, &mut [T]) + Sync>(
    buf: &mut [T],
    row_len: usize,
    threads: usize,
    f: F,
) {
    let rows = buf.len() / row_len;
    if threads <= 1 || rows < 2 {
        for (r, row) in buf.chunks_mut(row_len).enumerate() {
            f(r, row);
        }
        return;
    }
    let chunks = threads.min(rows);
    let rows_per = rows.div_ceil(chunks);
    let fref = &f;
    std::thread::scope(|s| {
        for (ci, chunk) in buf.chunks_mut(rows_per * row_len).enumerate() {
            let r0 = ci * rows_per;
            s.spawn(move || {
                for (k, row) in chunk.chunks_mut(row_len).enumerate() {
                    fref(r0 + k, row);
                }
            });
        }
    });
}

#[inline]
pub fn ms_since(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

// ---- style plan (mounds / belts), deterministic from MASK sub-seed ----

pub struct Mound {
    pub cx: f64,
    pub cy: f64,
    pub hw: f64,
    pub hh: f64,
    pub h: f64,
    pub ring: bool,
    pub r: f64,
    pub rw: f64,
    /// ring only: cardinal channel direction (0=E, 1=W, 2=S, 3=N) to the lagoon
    pub gap: u8,
}

pub struct Belt {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub hw: f64,
    pub h: f64,
}

pub struct StylePlan {
    pub mounds: Vec<Mound>,
    pub belts: Vec<Belt>,
    pub warp: f64,
    pub target_peak: f64,
}

fn urange(r: &mut SplitMix64, a: f64, b: f64) -> f64 {
    a + (b - a) * ((r.next_u64() >> 11) as f64 / ((1u64 << 53) as f64))
}

fn rand_belt(r: &mut SplitMix64) -> Belt {
    Belt {
        x0: urange(r, 0.08, 0.45),
        y0: urange(r, 0.10, 0.90),
        x1: urange(r, 0.55, 0.92),
        y1: urange(r, 0.10, 0.90),
        hw: urange(r, 0.07, 0.13),
        h: urange(r, 500.0, 900.0),
    }
}

pub fn plan_style(style: Style, seed: u64) -> StylePlan {
    let mut r = SplitMix64::new(seed ^ 0x5354_594C_45);
    let mut mounds: Vec<Mound> = Vec::new();
    let mut belts: Vec<Belt> = Vec::new();
    let mut warp = 1.0f64;
    match style {
        Style::Continent => {
            let hw = urange(&mut r, 0.30, 0.36);
            let hh = hw * urange(&mut r, 0.85, 1.15);
            let h = urange(&mut r, 1600.0, 2400.0);
            let cx = 0.5 + urange(&mut r, -0.08, 0.08);
            let cy = 0.5 + urange(&mut r, -0.08, 0.08);
            mounds.push(Mound { cx, cy, hw, hh, h, ring: false, r: 0.0, rw: 0.0, gap: 0 });
            let k = 2 + (r.next_u64() % 2) as usize;
            for _ in 0..k {
                let hw2 = urange(&mut r, 0.10, 0.18);
                let hh2 = hw2 * urange(&mut r, 0.85, 1.15);
                mounds.push(Mound {
                    cx: urange(&mut r, 0.15, 0.85),
                    cy: urange(&mut r, 0.15, 0.85),
                    hw: hw2,
                    hh: hh2,
                    h: urange(&mut r, 1600.0, 2400.0),
                    ring: false,
                    r: 0.0,
                    rw: 0.0,
                    gap: 0,
                });
            }
            let bc = 1 + (r.next_u64() % 2) as usize;
            for _ in 0..bc {
                belts.push(rand_belt(&mut r));
            }
        }
        Style::Watershed => {
            warp = 1.4;
            let hw = urange(&mut r, 0.28, 0.32);
            let hh = hw * urange(&mut r, 0.85, 1.15);
            let h = urange(&mut r, 1400.0, 2000.0);
            let cx = 0.5 + urange(&mut r, -0.06, 0.06);
            let cy = 0.5 + urange(&mut r, -0.06, 0.06);
            mounds.push(Mound { cx, cy, hw, hh, h, ring: false, r: 0.0, rw: 0.0, gap: 0 });
            let k = 3 + (r.next_u64() % 3) as usize;
            for _ in 0..k {
                let hw2 = urange(&mut r, 0.06, 0.15);
                let hh2 = hw2 * urange(&mut r, 0.85, 1.15);
                mounds.push(Mound {
                    cx: urange(&mut r, 0.15, 0.85),
                    cy: urange(&mut r, 0.15, 0.85),
                    hw: hw2,
                    hh: hh2,
                    h: urange(&mut r, 1400.0, 2000.0),
                    ring: false,
                    r: 0.0,
                    rw: 0.0,
                    gap: 0,
                });
            }
            belts.push(rand_belt(&mut r));
        }
        Style::Archipelago => {
            let k = 6 + (r.next_u64() % 5) as usize;
            for _ in 0..k {
                let hw2 = urange(&mut r, 0.05, 0.14);
                let hh2 = hw2 * urange(&mut r, 0.85, 1.15);
                mounds.push(Mound {
                    cx: urange(&mut r, 0.12, 0.88),
                    cy: urange(&mut r, 0.12, 0.88),
                    hw: hw2,
                    hh: hh2,
                    h: urange(&mut r, 900.0, 1500.0),
                    ring: false,
                    r: 0.0,
                    rw: 0.0,
                    gap: 0,
                });
            }
            if r.next_u64() % 2 == 0 {
                belts.push(rand_belt(&mut r));
            }
        }
        Style::Atoll => {
            mounds.push(Mound {
                cx: 0.5 + urange(&mut r, -0.03, 0.03),
                cy: 0.5 + urange(&mut r, -0.03, 0.03),
                hw: 0.0,
                hh: 0.0,
                // NOTE (prototype finding): draft ring h=300..600 + rw=0.03..0.05
                // gives ring area ~6.5% < 150‰ land target, so the quantile
                // correction lifts the lagoon floor; and a closed ring turns the
                // whole lagoon into one giant freshwater lake (priority-flood
                // spill > 0). Fix: wider ring (area ~25%) + lower crest so fbm
                // opens channels -> interior stays sea, islets along the ring.
                h: urange(&mut r, 80.0, 140.0),
                ring: true,
                r: urange(&mut r, 0.22, 0.30),
                rw: urange(&mut r, 0.06, 0.09),
                gap: (r.next_u64() % 4) as u8,
            });
        }
    }
    StylePlan { mounds, belts, warp, target_peak: style.target_peak_dm() }
}

/// Point-to-segment distance (uses `sqrt`, whitelist-allowed).
pub fn dist_seg(px: f64, py: f64, b: &Belt) -> f64 {
    let vx = b.x1 - b.x0;
    let vy = b.y1 - b.y0;
    let wx = px - b.x0;
    let wy = py - b.y0;
    let vv = vx * vx + vy * vy;
    let t = if vv > 0.0 { ((wx * vx + wy * vy) / vv).clamp(0.0, 1.0) } else { 0.0 };
    let dx = wx - vx * t;
    let dy = wy - vy * t;
    (dx * dx + dy * dy).sqrt()
}

/// Bilinear sample of the L×L low-res mask at fractional grid coords.
pub fn bilinear_i16(g: &[i16], l: u32, fx: f64, fy: f64) -> i16 {
    let maxf = (l - 1) as f64;
    let fx = fx.clamp(0.0, maxf);
    let fy = fy.clamp(0.0, maxf);
    let x0 = fx.floor() as u32;
    let y0 = fy.floor() as u32;
    let x1 = (x0 + 1).min(l - 1);
    let y1 = (y0 + 1).min(l - 1);
    let tx = fx - x0 as f64;
    let ty = fy - y0 as f64;
    let g00 = g[(y0 * l + x0) as usize] as f64;
    let g10 = g[(y0 * l + x1) as usize] as f64;
    let g01 = g[(y1 * l + x0) as usize] as f64;
    let g11 = g[(y1 * l + x1) as usize] as f64;
    let r0 = g00 * (1.0 - tx) + g10 * tx;
    let r1 = g01 * (1.0 - tx) + g11 * tx;
    (r0 * (1.0 - ty) + r1 * ty).round() as i16
}

/// Follow `flow_dir` at most 2 steps; true if a sea cell (spill <= 0) is reached.
#[inline]
pub fn near_sea_2(i: usize, flow_dir: &[u8], spill: &[i16], w: u32, h: u32) -> bool {
    let mut cur = i as u32;
    for _ in 0..2 {
        let fd = flow_dir[cur as usize];
        let lvl = fd & 0x1F;
        if lvl == 0 {
            return spill[cur as usize] <= 0;
        }
        let (dx, dy) = DIR8[(fd >> 5) as usize];
        let x = (cur % w) as i32 + dx;
        let y = (cur / w) as i32 + dy;
        if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
            return true;
        }
        cur = (y as u32) * w + x as u32;
        if spill[cur as usize] <= 0 {
            return true;
        }
    }
    false
}

pub fn params_data_hash(p: &GenParams) -> u64 {
    let mut h = Hasher128::new();
    h.write_bytes(b"WBGENPARAMS1");
    h.write_u32(p.size);
    h.write_u32(p.style.id() as u32);
    h.write_u32(p.sea_level_dm as u32);
    h.write_u32(p.wind_dir as u32);
    h.write_u32(TALUS_DM as u32);
    h.write_u32(THERMAL_ITERS);
    h.write_u32(RIVER_T_DIV);
    h.write_u32(GEN_VERSION);
    let out = h.finish();
    u64::from_le_bytes([out[0], out[1], out[2], out[3], out[4], out[5], out[6], out[7]])
}

/// Hash the 12 hot columns in the fixed byte-plane order of draft 03 §4.14.
pub fn hash_columns(h: &mut Hasher128, wm: &WorldMap) {
    h.write_u8_slice(&wm.biome);
    h.write_u8_slice(&wm.resource);
    h.write_u8_slice(&wm.water);
    h.write_u8_slice(&wm.moist);
    h.write_i8_slice(&wm.temp);
    h.write_u8_slice(&wm.veg);
    h.write_u8_slice(&wm.tree);
    h.write_u8_slice(&wm.flags);
    h.write_u8_slice(&wm.flow_dir);
    h.write_u8_slice(&wm.state);
    h.write_i16_slice(&wm.elev);
    h.write_u32_slice(&wm.owner);
}

pub(crate) struct Gen {
    pub(crate) p: GenParams,
    pub(crate) seeds: StageSeeds,
    pub(crate) w: u32,
    pub(crate) h: u32,
    pub(crate) n: usize,
    pub(crate) wm: WorldMap,
    pub(crate) timing: GenTiming,
    pub(crate) mem: Mem,
    pub(crate) elev_lo: Vec<i16>,
    pub(crate) out: Vec<u32>,
    pub(crate) order: Vec<u32>,
    pub(crate) flux: Vec<u32>,
    pub(crate) spill: Vec<i16>,
    pub(crate) rank: Vec<u32>,
    pub(crate) tag: Vec<u8>,
    pub(crate) dist_coast: Vec<u8>,
    pub(crate) dist_river: Vec<u8>,
}

impl Gen {
    fn new(p: GenParams) -> Self {
        let w = p.size;
        let h = p.size;
        let n = (w as usize) * (h as usize);
        let mut wm = WorldMap::default();
        wm.w = w;
        wm.h = h;
        wm.biome = vec![0u8; n];
        wm.resource = vec![0u8; n];
        wm.elev = vec![0i16; n];
        wm.water = vec![0u8; n];
        wm.moist = vec![0u8; n];
        wm.temp = vec![0i8; n];
        wm.veg = vec![0u8; n];
        wm.tree = vec![0u8; n];
        wm.flags = vec![0u8; n];
        wm.flow_dir = vec![0u8; n];
        wm.state = vec![0u8; n];
        wm.owner = vec![0u32; n];
        wm.rock = vec![0i16; n];
        wm.shadow = vec![0i8; n];
        wm.soil = vec![0u8; n];
        wm.header.seed = p.seed;
        wm.header.size = w;
        wm.header.style = p.style.id();
        wm.header.sea_level_dm = p.sea_level_dm;
        wm.header.land_permille = p.style.land_permille();
        wm.header.wind_dir = p.wind_dir;
        wm.header.gen_version = GEN_VERSION;
        let seeds = StageSeeds::derive(p.seed);
        Self {
            p,
            seeds,
            w,
            h,
            n,
            wm,
            timing: GenTiming::default(),
            mem: Mem::default(),
            elev_lo: Vec::new(),
            out: Vec::new(),
            order: Vec::new(),
            flux: Vec::new(),
            spill: Vec::new(),
            rank: Vec::new(),
            tag: Vec::new(),
            dist_coast: Vec::new(),
            dist_river: Vec::new(),
        }
    }

    fn new_with_world(p: GenParams, wm: WorldMap) -> Self {
        let w = wm.w;
        let h = wm.h;
        let n = (w as usize) * (h as usize);
        let seeds = StageSeeds::derive(wm.header.seed);
        Self {
            p,
            seeds,
            w,
            h,
            n,
            wm,
            timing: GenTiming::default(),
            mem: Mem::default(),
            elev_lo: Vec::new(),
            out: Vec::new(),
            order: Vec::new(),
            flux: Vec::new(),
            spill: Vec::new(),
            rank: Vec::new(),
            tag: Vec::new(),
            dist_coast: Vec::new(),
            dist_river: Vec::new(),
        }
    }

    fn run(mut self) -> WorldMap {
        let t_all = Instant::now();
        let t = Instant::now();
        self.step0_validate();
        self.timing.step_ms[0] = ms_since(t);
        let t = Instant::now();
        self.step1_mask();
        self.timing.step_ms[1] = ms_since(t);
        let t = Instant::now();
        self.step2_detail();
        self.timing.step_ms[2] = ms_since(t);
        let t = Instant::now();
        self.step3_erosion();
        self.timing.step_ms[3] = ms_since(t);
        let t = Instant::now();
        self.step4_hydro_erosion();
        self.timing.step_ms[4] = ms_since(t);
        let t = Instant::now();
        self.step5_flood();
        self.timing.step_ms[5] = ms_since(t);
        let t = Instant::now();
        self.step6_flux();
        self.timing.step_ms[6] = ms_since(t);
        let t = Instant::now();
        self.step7_rivers();
        self.timing.step_ms[7] = ms_since(t);
        let t = Instant::now();
        self.step8_coast();
        self.timing.step_ms[8] = ms_since(t);
        let t = Instant::now();
        self.step9_climate();
        self.timing.step_ms[9] = ms_since(t);
        let t = Instant::now();
        self.step10_moist();
        self.timing.step_ms[10] = ms_since(t);
        let t = Instant::now();
        self.step11_biome();
        self.timing.step_ms[11] = ms_since(t);
        let t = Instant::now();
        self.step12_transition();
        self.timing.step_ms[12] = ms_since(t);
        let t = Instant::now();
        self.step13_resource();
        self.timing.step_ms[13] = ms_since(t);
        let t = Instant::now();
        self.step14_fresh();
        self.timing.step_ms[14] = ms_since(t);

        // (13) prewarm — simplified vegetation relax
        if self.p.enable_prewarm {
            let t = Instant::now();
            self.prewarm();
            self.timing.prewarm_ms = ms_since(t);
        }
        // (12) validate + repair invariants
        {
            let t = Instant::now();
            let rep = crate::validate::check_and_repair(&mut self.wm);
            self.wm.stats.violations_before_repair = rep.total_violations;
            self.wm.stats.repairs = rep.repairs;
            for (k, c) in rep.checks.iter().enumerate().take(10) {
                self.wm.stats.viol_breakdown[k] = c.violations;
            }
            self.timing.validate_ms = ms_since(t);
        }
        // (14/15) stats + content_hash / world_hash
        let t = Instant::now();
        self.step15_write_stats_hash();
        self.timing.step_ms[15] = ms_since(t);
        // (16) sites + regions / naming
        if self.p.enable_sites {
            let t = Instant::now();
            self.step16_sites();
            self.timing.step_ms[16] = ms_since(t);
        }
        self.timing.total_ms = ms_since(t_all);
        // release generation temporaries
        self.spill = Vec::new();
        self.rank = Vec::new();
        self.tag = Vec::new();
        self.dist_coast = Vec::new();
        self.dist_river = Vec::new();
        self.wm.timing = self.timing.clone();
        self.wm
    }

    /// Simplified full-map rehydro: re-run steps 5,6,7,14,11,12 from `rock`.
    fn run_rehydro(&mut self) {
        self.step5_flood();
        self.step6_flux();
        self.step7_rivers();
        self.step8_coast();
        self.step14_fresh();
        self.step11_biome();
        self.step12_transition();
        self.step15_write_stats_hash();
        self.spill = Vec::new();
        self.rank = Vec::new();
        self.tag = Vec::new();
        self.dist_coast = Vec::new();
        self.dist_river = Vec::new();
    }
}

/// Run the full 17-step pipeline. Each call allocates fresh buffers.
pub fn run_pipeline(p: &GenParams) -> WorldMap {
    Gen::new(p.clone()).run()
}


/// Valley cross-section dam: cells perpendicular to the river flow at `c`
/// whose bed is below `rock[c] + raise` (walk both sides until the valley wall).
pub fn valley_dam_cells(wm: &WorldMap, c: usize, raise: i16) -> Vec<usize> {
    let w = wm.w as usize;
    let h = wm.h as usize;
    let (dx, dy) = DIR8[(wm.flow_dir[c] >> 5) as usize];
    let (px, py) = (-dy, dx);
    let x = (c % w) as i32;
    let y = (c / w) as i32;
    let crest = wm.rock[c] + raise;
    let mut out = vec![c];
    for s in [-1i32, 1] {
        for k in 1..=64i32 {
            let nx = x + px * s * k;
            let ny = y + py * s * k;
            if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                break;
            }
            let ni = ny as usize * w + nx as usize;
            if wm.rock[ni] >= crest {
                break;
            }
            out.push(ni);
        }
    }
    out
}

/// Full-map rehydro (simplified): recompute hydro + fresh flags + biome from `wm.rock`.
/// Returns wall-clock ms. Does not recompute temp/moist (unchanged by edits in this prototype).
pub fn rehydro_full(wm: &mut WorldMap, threads: usize) -> f64 {
    let t = Instant::now();
    let p = GenParams {
        size: wm.w,
        seed: wm.header.seed,
        style: Style::from_id(wm.header.style),
        sea_level_dm: wm.header.sea_level_dm,
        wind_dir: wm.header.wind_dir,
        threads,
        enable_hydro_erosion: false,
        enable_sites: false,
        enable_prewarm: false,
    };
    let owned = std::mem::take(wm);
    let mut g = Gen::new_with_world(p, owned);
    g.run_rehydro();
    *wm = g.wm;
    ms_since(t)
}
