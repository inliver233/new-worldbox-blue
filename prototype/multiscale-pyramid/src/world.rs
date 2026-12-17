//! 基础世界（模拟侧摘要源 / 事实层真值）。
//!
//! 每格 16 B 热层字段（对齐 `ext-research-multiscale-world-zoom.md` §6.3 的 16 B/格）：
//! `terrain: u8, biome: u8, owner: u16, pop: u32, food: u32, biomass: u32` = 16 B。
//! 由确定性 PRNG 行主序生成，无浮点累加；提供任意矩形真值聚合 `truth_rect`。

use crate::rng::{Hasher64, Rng, hash2};

pub const CHUNK: u32 = 32;
pub const CHUNK_CELLS: usize = (CHUNK * CHUNK) as usize;

pub const TAG_OWNER: u32 = 0x4F57_4E52; // "OWNR"

/// 格级字段（16 B）。`owner` 约定 0..=15（0 = 无主），`biome` 0..=7。
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Cell {
    pub terrain: u8,
    pub biome: u8,
    pub owner: u16,
    pub pop: u32,
    pub food: u32,
    pub biomass: u32,
}

/// 真值聚合结果（可加性字段）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Totals {
    pub pop: u64,
    pub food: u64,
    pub biomass: u64,
    pub cells: u64,
}

impl Totals {
    pub fn add(&mut self, o: &Totals) {
        self.pop += o.pop;
        self.food += o.food;
        self.biomass += o.biomass;
        self.cells += o.cells;
    }
}

/// 世界（行主序 `y * w + x`）。默认档 256²/512²/1024²（1/4/16 MiB）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    pub w: u32,
    pub h: u32,
    pub seed: u64,
    pub cells: Vec<Cell>,
}

impl World {
    /// 确定性生成：每格固定 6 次 `next_u32`（与分支无关），无浮点。
    pub fn generate(w: u32, h: u32, seed: u64) -> Self {
        assert!(w > 0 && h > 0);
        let mut rng = Rng::new(seed ^ 0xD1B5_4A32_D192_ED03);
        let mut cells = Vec::with_capacity((w as usize) * (h as usize));
        for y in 0..h {
            for x in 0..w {
                let r1 = rng.next_u32();
                let r2 = rng.next_u32();
                let r3 = rng.next_u32();
                let r4 = rng.next_u32();
                let r5 = rng.next_u32();
                let r6 = rng.next_u32();
                let biome = (r1 % 8) as u8;
                let terrain = (biome.wrapping_add((r2 % 3) as u8)) & 3;
                let pop = if r3 % 100 < 30 { r4 % 40 } else { 0 };
                let food = r5 % 200;
                let biomass = r6 % 100;
                // 归属按 64×64 区域聚簇（无主 0 约占 1/5；有聚落处必有主）。
                let owner = if pop > 0 || r2.is_multiple_of(8) {
                    (hash2(seed, TAG_OWNER, (x / 64) as i32, (y / 64) as i32, 0) % 16) as u16
                } else {
                    0
                };
                cells.push(Cell {
                    terrain,
                    biome,
                    owner,
                    pop,
                    food,
                    biomass,
                });
            }
        }
        Self { w, h, seed, cells }
    }

    /// 全零世界（用于补结/重建目标）。
    pub fn zeros(w: u32, h: u32, seed: u64) -> Self {
        Self {
            w,
            h,
            seed,
            cells: vec![Cell::default(); (w as usize) * (h as usize)],
        }
    }

    #[inline]
    pub fn idx(&self, x: u32, y: u32) -> usize {
        (y as usize) * (self.w as usize) + (x as usize)
    }

    #[inline]
    pub fn get(&self, x: u32, y: u32) -> Cell {
        self.cells[self.idx(x, y)]
    }

    #[inline]
    pub fn get_mut(&mut self, x: u32, y: u32) -> &mut Cell {
        let i = self.idx(x, y);
        &mut self.cells[i]
    }

    #[inline]
    pub fn set(&mut self, x: u32, y: u32, c: Cell) {
        let i = self.idx(x, y);
        self.cells[i] = c;
    }

    /// 真值聚合：对任意矩形 `[x0, x1) × [y0, y1)` 求和（越界裁剪）。
    pub fn truth_rect(&self, x0: u32, y0: u32, x1: u32, y1: u32) -> Totals {
        let x0 = x0.min(self.w);
        let x1 = x1.min(self.w);
        let y0 = y0.min(self.h);
        let y1 = y1.min(self.h);
        let mut t = Totals::default();
        if x0 >= x1 || y0 >= y1 {
            return t;
        }
        for y in y0..y1 {
            let row = (y as usize) * (self.w as usize);
            for x in x0..x1 {
                let c = self.cells[row + x as usize];
                t.pop += c.pop as u64;
                t.food += c.food as u64;
                t.biomass += c.biomass as u64;
                t.cells += 1;
            }
        }
        t
    }

    /// 全图真值聚合。
    pub fn truth_total(&self) -> Totals {
        self.truth_rect(0, 0, self.w, self.h)
    }

    /// 字节级确定性指纹（FNV-1a over 格字段，行主序）。
    pub fn hash(&self) -> u64 {
        let mut h = Hasher64::new();
        h.write_u32(self.w);
        h.write_u32(self.h);
        h.write_u64(self.seed);
        for c in &self.cells {
            h.write_u8(c.terrain);
            h.write_u8(c.biome);
            h.write_u16(c.owner);
            h.write_u32(c.pop);
            h.write_u32(c.food);
            h.write_u32(c.biomass);
        }
        h.finish()
    }
}
