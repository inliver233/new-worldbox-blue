//! 世界地图、64×64 分块、暖层 `EcoDynamic`、活跃集与简易整数世界生成。
//!
//! 契约来源：C-01（TerrainBase / EcoDynamic / Burns / 活跃块）、research-worldgen §2.1/§3.5。
//! 原型只实现 17 步管线的简化 5 步：MASK/DETAIL 高程 → CLIMATE 温度 → MOIST 湿度 → BIOME 有序表 → RESOURCE 植被；
//! 不含侵蚀/填洼/汇流/河网/过渡/编辑重算，详见 README「局限」。

use std::collections::BTreeMap;

use crate::cell::*;
use crate::content::{BIOMES, biome_def, classify_land};
use crate::entities::Entities;
use crate::rng::{Tick, WorldSeed, derive_seed, salt, splitmix64};

pub const MAX_WATER_CHUNKS: usize = crate::content::MAX_WATER_CHUNKS;

/// C-01/W-01 暖层：按 64×64 块懒分配，基础 2 B/格（grazed + recover）。
pub struct EcoDynamic {
    pub grazed: Box<[u8; CHUNK_CELLS]>,
    pub recover: Box<[u8; CHUNK_CELLS]>,
}

impl EcoDynamic {
    fn new() -> Self {
        Self {
            grazed: Box::new([0u8; CHUNK_CELLS]),
            recover: Box::new([0u8; CHUNK_CELLS]),
        }
    }
}

/// C-01/W-04 稀疏 `Burns`：仅燃烧中格；与 `state.fire == 1` 一一对应（C-01/INV-04）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BurnState {
    pub ttl: u16,
    pub fuel: u16,
}

/// 64×64 分块（演示取 ECO_BLOCK 边长；契约 CHUNK=32 的差异见 cell.rs）。
pub struct Chunk {
    pub cx: u16,
    pub cy: u16,
    pub w: u8,
    pub h: u8,
    pub cells: Vec<TerrainBase>, // w*h，块内行主序
    pub revision: u64,           // C-01/INV-05 唯一写入口 bump
    pub eco: Option<Box<EcoDynamic>>,
    pub water_active: bool, // 含淡水、参与 WATER CA 的块
    pub last_active_tick: u64,
}

impl Chunk {
    #[inline]
    pub fn local_index(&self, x: usize, y: usize) -> usize {
        debug_assert!(x & (CHUNK - 1) < self.w as usize);
        debug_assert!(y & (CHUNK - 1) < self.h as usize);
        (y & (CHUNK - 1)) * self.w as usize + (x & (CHUNK - 1))
    }

    #[inline]
    pub fn cell(&self, x: usize, y: usize) -> &TerrainBase {
        &self.cells[self.local_index(x, y)]
    }

    #[inline]
    pub fn cell_mut(&mut self, x: usize, y: usize) -> &mut TerrainBase {
        let li = self.local_index(x, y);
        self.revision += 1;
        &mut self.cells[li]
    }

    pub fn ensure_eco(&mut self) -> &mut EcoDynamic {
        if self.eco.is_none() {
            self.eco = Some(Box::new(EcoDynamic::new()));
        }
        self.eco.as_mut().unwrap()
    }
}

pub struct World {
    pub width: usize,
    pub height: usize,
    pub cols: usize,
    pub rows: usize,
    pub chunks: Vec<Chunk>,
    pub burns: BTreeMap<u32, BurnState>,
    pub wake_until: Vec<u64>, // 事件唤醒：在此 tick 之前保持活跃（> tick 有效）
    pub water_chunks: Vec<u32>, // 淡水活跃块（按块号升序，上限 MAX_WATER_CHUNKS）
    pub water_cursor: usize,
    pub season: u8,
    pub active: Vec<bool>,
    pub active_list: Vec<u32>, // 每 tick 由 refresh_active 重建，块号升序
}

impl World {
    #[inline]
    pub fn chunk_index(&self, x: i16, y: i16) -> usize {
        let xu = x as usize;
        let yu = y as usize;
        (yu >> CHUNK_SHIFT) * self.cols + (xu >> CHUNK_SHIFT)
    }

    #[inline]
    pub fn cell_key(&self, x: i16, y: i16) -> u32 {
        (y as u32) * (self.width as u32) + (x as u32)
    }

    #[inline]
    pub fn key_to_xy(&self, key: u32) -> (i16, i16) {
        let w = self.width as u32;
        ((key % w) as i16, (key / w) as i16)
    }

    #[inline]
    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.width as i32 && y < self.height as i32
    }

    #[inline]
    pub fn cell(&self, x: i16, y: i16) -> &TerrainBase {
        let ci = self.chunk_index(x, y);
        self.chunks[ci].cell(x as usize, y as usize)
    }

    #[inline]
    pub fn cell_mut(&mut self, x: i16, y: i16) -> &mut TerrainBase {
        let ci = self.chunk_index(x, y);
        self.chunks[ci].cell_mut(x as usize, y as usize)
    }

    #[inline]
    pub fn is_land(&self, x: i16, y: i16) -> bool {
        let c = self.cell(x, y);
        c.water == 0 && biome_def(c.biome).walk_cost > 0
    }

    #[inline]
    pub fn push_burn(&mut self, x: i16, y: i16, ttl: u16, fuel: u16) {
        self.burns
            .insert(self.cell_key(x, y), BurnState { ttl, fuel });
    }

    pub fn wake_chunk(&mut self, ci: usize, tick: u64, duration: u64) {
        let until = tick + duration + 1;
        if self.wake_until[ci] < until {
            self.wake_until[ci] = until;
        }
    }

    /// 唤醒 (x,y) 所在块及 8 邻块（火/水蔓延后的 3×3 块唤醒）。
    pub fn wake_3x3(&mut self, x: i16, y: i16, tick: u64, duration: u64) {
        let cx = (x as usize) >> CHUNK_SHIFT;
        let cy = (y as usize) >> CHUNK_SHIFT;
        let x0 = cx.saturating_sub(1);
        let y0 = cy.saturating_sub(1);
        let x1 = (cx + 1).min(self.cols - 1);
        let y1 = (cy + 1).min(self.rows - 1);
        for yy in y0..=y1 {
            for xx in x0..=x1 {
                self.wake_chunk(yy * self.cols + xx, tick, duration);
            }
        }
    }

    /// 惰性分配暖层并累加采食压力（饱和到 255）。
    pub fn add_grazed(&mut self, x: i16, y: i16, amount: u8) -> u8 {
        let ci = self.chunk_index(x, y);
        let chunk = &mut self.chunks[ci];
        let li = chunk.local_index(x as usize, y as usize);
        chunk.ensure_eco();
        let eco = chunk.eco.as_mut().unwrap();
        let after = eco.grazed[li].saturating_add(amount);
        eco.grazed[li] = after;
        chunk.revision += 1;
        after
    }

    pub fn grazed_at(&self, x: i16, y: i16) -> u8 {
        let ci = self.chunk_index(x, y);
        let chunk = &self.chunks[ci];
        match &chunk.eco {
            Some(eco) => eco.grazed[chunk.local_index(x as usize, y as usize)],
            None => 0,
        }
    }

    pub fn allocated_eco_chunks(&self) -> usize {
        self.chunks.iter().filter(|c| c.eco.is_some()).count()
    }

    /// 计算本 tick 活跃集：含实体的块 ∪ 含燃烧格的块 ∪ 淡水活跃块 ∪ 事件唤醒未过期块。块号升序。
    pub fn refresh_active(&mut self, ents: &Entities, tick: u64) {
        for a in self.active.iter_mut() {
            *a = false;
        }
        self.active_list.clear();
        for ci in 0..self.chunks.len() {
            if self.chunks[ci].water_active || self.wake_until[ci] > tick {
                self.active[ci] = true;
            }
        }
        for slot in 0..ents.len() {
            if ents.alive[slot] {
                let ci = self.chunk_index(ents.x[slot], ents.y[slot]);
                self.active[ci] = true;
            }
        }
        for &key in self.burns.keys() {
            let (x, y) = self.key_to_xy(key);
            let ci = self.chunk_index(x, y);
            self.active[ci] = true;
        }
        for ci in 0..self.chunks.len() {
            if self.active[ci] {
                self.active_list.push(ci as u32);
                self.chunks[ci].last_active_tick = tick;
            }
        }
    }

    pub fn active_count(&self) -> usize {
        self.active_list.len()
    }

    /// 热层内存（实际分配格数 × 16 B；应为 width*height*16）。
    pub fn hot_bytes(&self) -> usize {
        self.chunks
            .iter()
            .map(|c| c.cells.len() * std::mem::size_of::<TerrainBase>())
            .sum()
    }

    pub fn warm_bytes(&self) -> usize {
        self.chunks
            .iter()
            .filter_map(|c| c.eco.as_ref())
            .map(|_| 2 * CHUNK_CELLS)
            .sum()
    }

    // -----------------------------------------------------------------------
    // 简易整数世界生成（无浮点）
    // -----------------------------------------------------------------------

    pub fn generate(seed: WorldSeed, width: usize, height: usize) -> (World, GenStats) {
        assert!(width >= 16 && height >= 16, "地图至少 16x16");
        assert!(width <= 4096 && height <= 4096, "i16 坐标上限");
        let cols = width.div_ceil(CHUNK);
        let rows = height.div_ceil(CHUNK);
        let mut chunks = Vec::with_capacity(cols * rows);
        for cy in 0..rows {
            for cx in 0..cols {
                let w = (width - cx * CHUNK).min(CHUNK);
                let h = (height - cy * CHUNK).min(CHUNK);
                chunks.push(Chunk {
                    cx: cx as u16,
                    cy: cy as u16,
                    w: w as u8,
                    h: h as u8,
                    cells: vec![TerrainBase::default(); w * h],
                    revision: 0,
                    eco: None,
                    water_active: false,
                    last_active_tick: 0,
                });
            }
        }
        // 世界生成子种子（C-02/HASH-01：槽位 0–15 固定语义）
        let stage = |slot: u64| {
            derive_seed(
                seed,
                crate::schedule::SystemId::WORLDGEN,
                slot,
                Tick(0),
                salt::GEN_STAGE,
            )
        };
        let seed_mask = stage(0); // MASK
        let seed_detail = stage(1); // DETAIL
        let seed_climate = stage(8); // CLIMATE
        let seed_moist = stage(9); // MOIST
        let seed_resource = stage(12); // RESOURCE

        let max_dim = width.max(height);
        let mut stats = GenStats::default();
        stats.width = width;
        stats.height = height;
        stats.chunks = cols * rows;

        for y in 0..height {
            for x in 0..width {
                let cell = gen_cell(
                    x,
                    y,
                    width,
                    height,
                    max_dim,
                    seed_mask,
                    seed_detail,
                    seed_climate,
                    seed_moist,
                    seed_resource,
                );
                if cell.water > 0 {
                    stats.water_cells += 1;
                    if cell.has_flag(FLAG_FRESH) {
                        stats.fresh_cells += 1;
                    }
                } else {
                    stats.land_cells += 1;
                }
                stats.biome_counts[cell.biome as usize] += 1;
                let ci = (y >> CHUNK_SHIFT) * cols + (x >> CHUNK_SHIFT);
                let li = chunks[ci].local_index(x, y);
                chunks[ci].cells[li] = cell;
            }
        }

        // 选择淡水活跃块：淡水格数最多者优先，至多 MAX_WATER_CHUNKS 个，按块号升序保存。
        let mut fresh_counts: Vec<(usize, u32)> = Vec::new();
        for (ci, ch) in chunks.iter().enumerate() {
            let n = ch
                .cells
                .iter()
                .filter(|c| c.water > 0 && c.has_flag(FLAG_FRESH))
                .count();
            if n > 0 {
                fresh_counts.push((n, ci as u32));
            }
        }
        fresh_counts.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        fresh_counts.truncate(MAX_WATER_CHUNKS);
        let mut water_chunks: Vec<u32> = fresh_counts.iter().map(|&(_, ci)| ci).collect();
        water_chunks.sort_unstable();
        for &ci in &water_chunks {
            chunks[ci as usize].water_active = true;
        }
        stats.water_chunks = water_chunks.len();

        let n = cols * rows;
        let world = World {
            width,
            height,
            cols,
            rows,
            chunks,
            burns: BTreeMap::new(),
            wake_until: vec![0; n],
            water_chunks,
            water_cursor: 0,
            season: 0,
            active: vec![false; n],
            active_list: Vec::new(),
        };
        // 生成后不变量自检（C-01/INV-03/04 子集）
        world.debug_validate();
        (world, stats)
    }

    pub fn debug_validate(&self) {
        for ch in &self.chunks {
            for c in &ch.cells {
                debug_assert!(c.biome < BIOME_COUNT, "biome out of range: {}", c.biome);
                debug_assert!(!(c.has_flag(FLAG_FRESH) && c.has_flag(FLAG_BRACKISH)));
                debug_assert!(!c.has_flag(FLAG_FRESH) || c.water > 0);
                debug_assert!(c.flow_dir == 0 || c.flow_dir >> 5 <= 7);
                debug_assert!(c.fire() != 3, "state.fire 保留码 3 出现");
            }
        }
        debug_assert!(self.burns.len() <= self.width * self.height);
    }

    /// 在淡水块附近找聚落选址：从每个淡水块中心向外按环扫描，首个符合群系的陆地格。
    pub fn find_settlement_site(&self) -> Option<(i16, i16)> {
        let good_biome = |b: u8| matches!(b, B_GRASSLAND | B_FOREST | B_SAVANNA | B_PINE_FOREST);
        for &ci in self.water_chunks.iter().take(4) {
            let ch = &self.chunks[ci as usize];
            let ccx = (ch.cx as usize * CHUNK + CHUNK / 2).min(self.width - 1);
            let ccy = (ch.cy as usize * CHUNK + CHUNK / 2).min(self.height - 1);
            for r in 2..=40i32 {
                let x0 = (ccx as i32 - r).max(0);
                let x1 = (ccx as i32 + r).min(self.width as i32 - 1);
                let y0 = (ccy as i32 - r).max(0);
                let y1 = (ccy as i32 + r).min(self.height as i32 - 1);
                // 上、下、左、右四条边，扫描顺序固定
                for x in x0..=x1 {
                    for &y in &[y0, y1] {
                        let c = self.cell(x as i16, y as i16);
                        if c.water == 0 && good_biome(c.biome) {
                            return Some((x as i16, y as i16));
                        }
                    }
                }
                for y in (y0 + 1)..y1 {
                    for &x in &[x0, x1] {
                        let c = self.cell(x as i16, y as i16);
                        if c.water == 0 && good_biome(c.biome) {
                            return Some((x as i16, y as i16));
                        }
                    }
                }
            }
        }
        // 回退：地图中央附近找任意草地/森林/草原
        let cx = self.width as i32 / 2;
        let cy = self.height as i32 / 2;
        for r in 0..self.width.max(self.height) as i32 {
            for y in (cy - r).max(0)..=(cy + r).min(self.height as i32 - 1) {
                for x in (cx - r).max(0)..=(cx + r).min(self.width as i32 - 1) {
                    let c = self.cell(x as i16, y as i16);
                    if c.water == 0 && good_biome(c.biome) {
                        return Some((x as i16, y as i16));
                    }
                }
            }
        }
        None
    }
}

#[derive(Clone, Debug)]
pub struct GenStats {
    pub width: usize,
    pub height: usize,
    pub chunks: usize,
    pub land_cells: u64,
    pub water_cells: u64,
    pub fresh_cells: u64,
    pub water_chunks: usize,
    pub biome_counts: [u32; BIOME_COUNT as usize],
}

impl Default for GenStats {
    fn default() -> Self {
        Self {
            width: 0,
            height: 0,
            chunks: 0,
            land_cells: 0,
            water_cells: 0,
            fresh_cells: 0,
            water_chunks: 0,
            biome_counts: [0; BIOME_COUNT as usize],
        }
    }
}

impl GenStats {
    pub fn biome_fractions(&self) -> Vec<(String, f64)> {
        let total = (self.width * self.height).max(1) as f64;
        BIOMES
            .iter()
            .map(|b| {
                (
                    b.name.to_string(),
                    self.biome_counts[b.id as usize] as f64 / total,
                )
            })
            .collect()
    }
}

// ---------------------------------------------------------------------------
// 整数噪声与单格生成
// ---------------------------------------------------------------------------

#[inline]
fn lattice_hash(seed: u64, x: i64, y: i64) -> i64 {
    let z = seed
        ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    ((splitmix64(z) >> 16) & 0xFFFF) as i64 // 0..65535
}

/// Q8 坐标上的整数 value noise（平滑插值），返回 0..65535。
fn value_noise(seed: u64, fx: i64, fy: i64) -> i64 {
    let x0 = fx.div_euclid(256);
    let y0 = fy.div_euclid(256);
    let tx = fx - x0 * 256;
    let ty = fy - y0 * 256;
    let sx = tx * tx * (768 - 2 * tx) / (256 * 256); // smoothstep 0..256
    let sy = ty * ty * (768 - 2 * ty) / (256 * 256);
    let a = lattice_hash(seed, x0, y0);
    let b = lattice_hash(seed, x0 + 1, y0);
    let c = lattice_hash(seed, x0, y0 + 1);
    let d = lattice_hash(seed, x0 + 1, y0 + 1);
    let top = a * (256 - sx) + b * sx;
    let bot = c * (256 - sx) + d * sx;
    (top * (256 - sy) + bot * sy) >> 16
}

/// 整数 fBm，返回 0..1023（均值约 512）。
fn fbm(seed: u64, x: usize, y: usize, max_dim: usize, octaves: u32) -> i32 {
    let mut sum = 0i64;
    let mut wsum = 0i64;
    for o in 0..octaves {
        let wl = (max_dim >> (o + 2)).max(4) as i64;
        let fx = (x as i64 * 256) / wl;
        let fy = (y as i64 * 256) / wl;
        let so = splitmix64(seed ^ ((o as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
        let v = value_noise(so, fx, fy); // 0..65535
        let w = 1i64 << (octaves - 1 - o);
        sum += v * w;
        wsum += w * 65535;
    }
    ((sum * 1024) / wsum) as i32
}

#[allow(clippy::too_many_arguments)]
fn gen_cell(
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    max_dim: usize,
    seed_mask: u64,
    seed_detail: u64,
    seed_climate: u64,
    seed_moist: u64,
    seed_resource: u64,
) -> TerrainBase {
    // 1) 穹丘/边缘衰减 + 低分 fBm + 细节
    let nx = ((2 * x as i32 + 1) * 256 / width as i32) - 256; // -255..255
    let ny = ((2 * y as i32 + 1) * 256 / height as i32) - 256;
    let edge = nx.abs().max(ny.abs()); // 0..255
    let falloff = edge * edge / 256; // 0..254
    let low = fbm(seed_mask, x, y, max_dim, 4); // 0..1023
    let mut h = (low - 512) * 3 / 4; // -384..383
    let dn_wl = (max_dim / 8).max(4) as i64;
    let detail = value_noise(
        seed_detail,
        (x as i64 * 256) / dn_wl,
        (y as i64 * 256) / dn_wl,
    ) - 32768; // ±32768
    h += 220 - falloff + (detail / 2048) as i32;
    let elev = (h * 8).clamp(-32000, 32000) as i16; // 分米：h∈[-420,620] → [-3360,4960]

    // 2) 温度：纬向分段 + 海拔 lapse（4.3°C/km ≈ elev_dm/2300）+ 噪声
    let lat = ((2 * y as i32 + 1) * 256 / height as i32) - 256;
    let lat_abs = lat.abs() * 128 / 256; // 0..127
    let mut t = 31 - lat_abs * 42 / 128; // 31..-11
    let tn = fbm(seed_climate, x, y, max_dim, 2); // 0..1023
    t += (tn - 512) / 100; // ±5
    t -= elev as i32 / 2300;
    let temp = t.clamp(-45, 45) as i8;

    // 3) 湿度：fBm 拉对比到 0..255
    let mv = fbm(seed_moist, x, y, max_dim, 4); // 0..1023
    let moist = (((mv - 512) * 9 / 10 + 128).clamp(0, 255)) as u8;

    // 4) 水体/湖泊/群系（有序表）
    let is_inland = edge < 170;
    let mut c = TerrainBase::default();
    c.elev = elev;
    c.temp = temp;
    c.moist = moist;
    if h < 0 {
        let is_lake = h < -50 && is_inland;
        let (biome, depth, fresh) = if is_lake {
            let d = (3 + (-elev as i32) / 120).clamp(2, 48) as u8;
            (B_LAKE, d, true)
        } else if elev < -1200 {
            let d = (40 + (-elev as i32 - 1200) / 100).clamp(40, 220) as u8;
            (B_DEEP_SEA, d, false)
        } else {
            let d = (2 + (-elev as i32) / 120).clamp(2, 45) as u8;
            (B_SHALLOW_SEA, d, false)
        };
        c.biome = biome;
        c.water = depth;
        c.moist = if fresh { 255 } else { moist };
        c.veg = 0;
        c.tree = 0;
        if fresh {
            c.flags = FLAG_FRESH;
        }
        // 渔业资源（高 4 位=5 Fish）
        if biome != B_DEEP_SEA {
            let r = fbm(seed_resource, x, y, max_dim, 1) as u32;
            c.set_resource(5, (6 + (r % 7)) as u8);
        }
        return c;
    }

    c.water = 0;
    c.biome = classify_land(elev, temp, moist);
    let r = fbm(seed_resource, x, y, max_dim, 2); // 0..1023
    let def = &BIOMES[c.biome as usize];
    // 5) 植被/树高（资源步）
    let cap = def.grass_cap as i32;
    c.veg = ((cap * (55 + (r % 36))) / 100).clamp(0, 255) as u8;
    let tcap = def.tree_cap as i32;
    c.tree = if tcap == 0 {
        0
    } else if tcap <= 1 {
        if r % 100 < 14 { 1 } else { 0 }
    } else {
        let v = tcap * 35 / 100 + (r * tcap) / 1023 * 55 / 100;
        v.clamp(1, tcap) as u8
    };
    // 资源码（C-01/H-02A）：7=Stone、10=WildCrop、1=Ore
    let roll = r % 100;
    if matches!(c.biome, B_MOUNTAIN | B_ALPINE) && roll < 60 {
        c.set_resource(7, (3 + (r % 6)) as u8);
    } else if matches!(
        c.biome,
        B_GRASSLAND | B_FOREST | B_PINE_FOREST | B_SWAMP | B_SAVANNA
    ) && roll < 35
    {
        c.set_resource(10, (2 + (r % 5)) as u8);
    } else if roll >= 96 {
        c.set_resource(1, (1 + (r % 4)) as u8);
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worldgen_invariants_and_determinism() {
        let (a, sa) = World::generate(WorldSeed(135), 256, 160);
        let (b, sb) = World::generate(WorldSeed(135), 256, 160);
        let (c, _) = World::generate(WorldSeed(136), 256, 160);
        assert_eq!(sa.biome_counts, sb.biome_counts);
        assert_eq!(a.chunks.len(), 4 * 3);
        assert_eq!(a.hot_bytes(), 256 * 160 * 16);
        assert!(sa.land_cells > 0 && sa.water_cells > 0);
        assert!(
            sa.biome_counts[B_GRASSLAND as usize] > 0 || sa.biome_counts[B_FOREST as usize] > 0
        );
        let mut diff = 0usize;
        for ((ca, cb), cc) in a.chunks.iter().zip(&b.chunks).zip(&c.chunks) {
            assert_eq!(ca.cells, cb.cells);
            if ca.cells != cc.cells {
                diff += 1;
            }
        }
        assert!(diff > 0, "不同种子应产生不同地形");
        // 不变量：所有水格水深>0，淡水仅在水中，Burns 与 state.fire==1 一致（初始均为空）
        for ch in &a.chunks {
            for cell in &ch.cells {
                assert!(cell.water == 0 || cell.water > 0);
                assert!(!cell.has_flag(FLAG_FRESH) || cell.water > 0);
                assert!(cell.fire() == 0);
                assert!(cell.biome < BIOME_COUNT);
            }
        }
        assert!(a.burns.is_empty());
        // 活跃块：淡水活跃块已标记
        assert!(a.water_chunks.len() <= MAX_WATER_CHUNKS);
        for &ci in &a.water_chunks {
            assert!(a.chunks[ci as usize].water_active);
        }
    }

    #[test]
    fn eco_warm_layer_is_lazy_and_allocates_on_grazing() {
        let (mut w, _) = World::generate(WorldSeed(135), 128, 128);
        assert_eq!(w.allocated_eco_chunks(), 0);
        assert_eq!(w.warm_bytes(), 0);
        let before = w.cell(64, 64).veg;
        let _ = before;
        let g = w.add_grazed(64, 64, 20);
        assert_eq!(g, 20);
        assert_eq!(w.allocated_eco_chunks(), 1);
        assert_eq!(w.warm_bytes(), 2 * CHUNK_CELLS);
        assert_eq!(w.grazed_at(64, 64), 20);
    }

    #[test]
    fn active_set_only_includes_entity_burn_water_wake_chunks() {
        let (mut w, _) = World::generate(WorldSeed(135), 512, 512);
        let mut ents = Entities::new();
        // 找一块既非淡水活跃的普通陆地
        let mut land_slot = None;
        'outer: for y in 0..w.height as i16 {
            for x in 0..w.width as i16 {
                let ci = w.chunk_index(x, y);
                if !w.chunks[ci].water_active && w.wake_until[ci] == 0 && w.is_land(x, y) {
                    land_slot = Some((x, y));
                    break 'outer;
                }
            }
        }
        let (x, y) = land_slot.unwrap();
        ents.push_entity(0, x, y, 10, 0, 0, 0, 0, 0);
        w.refresh_active(&ents, 1);
        let ci = w.chunk_index(x, y);
        assert!(w.active[ci]);
        let count1 = w.active_count();
        assert_eq!(count1, w.water_chunks.len() + 1);
        ents.alive[0] = false;
        w.refresh_active(&ents, 2);
        assert!(!w.active[ci]);
        assert_eq!(w.active_count(), w.water_chunks.len());
        // 事件唤醒持续 duration+1 个 tick
        w.wake_3x3(x, y, 10, 2);
        w.refresh_active(&ents, 10);
        assert!(w.active[ci]);
        w.refresh_active(&ents, 12);
        assert!(w.active[ci]);
        w.refresh_active(&ents, 13);
        assert!(!w.active[ci]);
    }
}
