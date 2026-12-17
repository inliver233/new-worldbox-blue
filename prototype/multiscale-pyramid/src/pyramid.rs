//! 派生摘要金字塔 `SummaryPyramid`（MS-06/MS-08/MS-13 的最小实现）。
//!
//! 层级定义（对 256²/512²/1024²，每级 4×4 合并）：
//! - L0 = 格级（`world::Cell`，真值源，不复制）；
//! - L1 = 32×32 格块聚合（= Chunk 级，1 条/块）；
//! - L2 = 4×4 个 L1（128×128 格）；
//! - L3 = 16×16 个 L1（512×512 格，= Region/宏观补结单位）；
//! - ……直到 1 格覆盖全图（top）。
//!
//! 摘要字段分两类：
//! - **可加性**：`sum_pop/sum_food/sum_biomass/cell_count/max_pop` —— 上级 = 子级之和（误差恒 0）；
//! - **众数/派生**：`mode_biome/mode_owner`（下级按 `cell_count` 加权众数，平局取最小 id）。
//!
//! 派生层契约：只读派生、不写回事实层、不入档、不入 `world_hash`；可全量重建（幂等）
//! 或按 dirty 块懒重算（`rebuild_dirty` 带预算）。

use crate::rng::{Hasher64, ceil_div_u32};
use crate::world::{CHUNK, World};

pub const L1_CELL: u32 = 32;
pub const LEVEL_FACTOR: u32 = 4;
pub const NUM_BIOMES: usize = 8;
pub const NUM_OWNERS: usize = 16;

/// 单格摘要（40 B；含 `rev` 缓存失效版本键）。
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Summary {
    pub sum_pop: u64,
    pub sum_food: u64,
    pub sum_biomass: u64,
    pub cell_count: u32,
    pub max_pop: u32,
    pub rev: u32,
    pub mode_owner: u16,
    pub mode_biome: u8,
    pub _pad: u8,
}

impl Summary {
    /// 内容相等（忽略 `rev`）。
    pub fn content_eq(&self, o: &Summary) -> bool {
        self.sum_pop == o.sum_pop
            && self.sum_food == o.sum_food
            && self.sum_biomass == o.sum_biomass
            && self.cell_count == o.cell_count
            && self.max_pop == o.max_pop
            && self.mode_biome == o.mode_biome
            && self.mode_owner == o.mode_owner
    }
}

/// 一个金字塔层级（不含 L0 格级）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Level {
    /// 本层每格覆盖的格边长（32, 128, 512, 2048, …）。
    pub cell_size: u32,
    pub gw: u32,
    pub gh: u32,
    pub cells: Vec<Summary>,
}

impl Level {
    #[inline]
    pub fn idx(&self, gx: u32, gy: u32) -> usize {
        (gy as usize) * (self.gw as usize) + (gx as usize)
    }

    #[inline]
    pub fn get(&self, gx: u32, gy: u32) -> Summary {
        self.cells[self.idx(gx, gy)]
    }
}

/// 重建统计。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct RebuildStats {
    /// 重算的节点数（L1+）。
    pub nodes: u32,
    /// 内容发生变化（`rev` 递增）的节点数。
    pub changed: u32,
}

/// 派生摘要金字塔（可克隆用于“dirty 路径 vs 全量重建”对拍）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SummaryPyramid {
    pub world_w: u32,
    pub world_h: u32,
    /// `levels[0]` = L1（32×32 块）；`levels[i]` = L(i+1)。
    pub levels: Vec<Level>,
    /// 与 `levels` 同形的 dirty 标记（1 bit 语义，原型用 bool 便于读）。
    pub dirty: Vec<Vec<bool>>,
    pub dirty_count: usize,
}

impl SummaryPyramid {
    pub fn new(world_w: u32, world_h: u32) -> Self {
        assert!(world_w > 0 && world_h > 0);
        let mut levels = Vec::new();
        let mut s = L1_CELL;
        loop {
            let gw = ceil_div_u32(world_w, s);
            let gh = ceil_div_u32(world_h, s);
            levels.push(Level {
                cell_size: s,
                gw,
                gh,
                cells: vec![Summary::default(); (gw as usize) * (gh as usize)],
            });
            if gw == 1 && gh == 1 {
                break;
            }
            s = s.saturating_mul(LEVEL_FACTOR);
            assert!(levels.len() < 16, "pyramid level overflow");
        }
        let dirty = levels.iter().map(|l| vec![false; l.cells.len()]).collect();
        Self {
            world_w,
            world_h,
            levels,
            dirty,
            dirty_count: 0,
        }
    }

    /// 摘要层数（= top 层号，L1..=top）。
    pub fn top_level(&self) -> u8 {
        self.levels.len() as u8
    }

    /// 层号（1..=top）→ 层引用。
    pub fn level(&self, level_no: u8) -> &Level {
        &self.levels[(level_no - 1) as usize]
    }

    /// 层号（1..=top）的摘要格边长（格）。
    pub fn cell_size(&self, level_no: u8) -> u32 {
        self.level(level_no).cell_size
    }

    /// 取摘要（越界钳制到边界格）。
    pub fn summary_at(&self, level_no: u8, gx: u32, gy: u32) -> Summary {
        let l = self.level(level_no);
        let gx = gx.min(l.gw - 1);
        let gy = gy.min(l.gh - 1);
        l.get(gx, gy)
    }

    /// 顶层（1×1）摘要。
    pub fn top(&self) -> Summary {
        *self.levels.last().unwrap().cells.first().unwrap()
    }

    pub fn total_pop(&self) -> u64 {
        self.top().sum_pop
    }

    /// 由格级直接计算一个 L1 块（32×32 格）的摘要（不含 rev）。
    fn compute_l1(world: &World, gx: u32, gy: u32) -> Summary {
        let x0 = gx * L1_CELL;
        let y0 = gy * L1_CELL;
        let x1 = (x0 + L1_CELL).min(world.w);
        let y1 = (y0 + L1_CELL).min(world.h);
        let mut s = Summary::default();
        let mut bc = [0u32; NUM_BIOMES];
        let mut oc = [0u32; NUM_OWNERS];
        for y in y0..y1 {
            let row = (y as usize) * (world.w as usize);
            for x in x0..x1 {
                let c = world.cells[row + x as usize];
                s.sum_pop += c.pop as u64;
                s.sum_food += c.food as u64;
                s.sum_biomass += c.biomass as u64;
                s.cell_count += 1;
                if c.pop > s.max_pop {
                    s.max_pop = c.pop;
                }
                bc[(c.biome as usize) % NUM_BIOMES] += 1;
                oc[(c.owner as usize) % NUM_OWNERS] += 1;
            }
        }
        s.mode_biome = argmax_u32(&bc) as u8;
        s.mode_owner = argmax_u32(&oc) as u16;
        s
    }

    /// 由下一级（`prev`）计算一个父摘要（不含 rev）；4×4 子格加权众数。
    fn compute_parent(prev: &Level, gx: u32, gy: u32) -> Summary {
        let cx0 = gx * LEVEL_FACTOR;
        let cy0 = gy * LEVEL_FACTOR;
        let cx1 = (cx0 + LEVEL_FACTOR).min(prev.gw);
        let cy1 = (cy0 + LEVEL_FACTOR).min(prev.gh);
        let mut s = Summary::default();
        let mut bc = [0u32; NUM_BIOMES];
        let mut oc = [0u32; NUM_OWNERS];
        for cy in cy0..cy1 {
            let row = (cy as usize) * (prev.gw as usize);
            for cx in cx0..cx1 {
                let c = prev.cells[row + cx as usize];
                s.sum_pop += c.sum_pop;
                s.sum_food += c.sum_food;
                s.sum_biomass += c.sum_biomass;
                s.cell_count += c.cell_count;
                if c.max_pop > s.max_pop {
                    s.max_pop = c.max_pop;
                }
                bc[(c.mode_biome as usize) % NUM_BIOMES] += c.cell_count;
                oc[(c.mode_owner as usize) % NUM_OWNERS] += c.cell_count;
            }
        }
        s.mode_biome = argmax_u32(&bc) as u8;
        s.mode_owner = argmax_u32(&oc) as u16;
        s
    }

    /// 重算单个节点；内容变化时 `rev = old.rev + 1`（否则保持），返回是否变化。
    fn recompute_at(&mut self, world: &World, li: usize, idx: usize) -> bool {
        let (gx, gy) = {
            let l = &self.levels[li];
            ((idx as u32) % l.gw, (idx as u32) / l.gw)
        };
        let mut new = if li == 0 {
            Self::compute_l1(world, gx, gy)
        } else {
            let prev = &self.levels[li - 1];
            Self::compute_parent(prev, gx, gy)
        };
        let old = self.levels[li].cells[idx];
        if old.content_eq(&new) {
            false
        } else {
            new.rev = old.rev.wrapping_add(1);
            self.levels[li].cells[idx] = new;
            true
        }
    }

    /// 全量重建：自底向上重算所有节点（幂等；源不变时二次重建零变化、`rev` 不变）。
    pub fn rebuild_full(&mut self, world: &World) -> RebuildStats {
        assert_eq!(self.world_w, world.w);
        assert_eq!(self.world_h, world.h);
        for d in &mut self.dirty {
            for b in d.iter_mut() {
                *b = false;
            }
        }
        self.dirty_count = 0;
        let mut stats = RebuildStats::default();
        for li in 0..self.levels.len() {
            let n = self.levels[li].cells.len();
            for idx in 0..n {
                if self.recompute_at(world, li, idx) {
                    stats.changed += 1;
                }
                stats.nodes += 1;
            }
        }
        stats
    }

    fn mark_dirty_at(&mut self, li: usize, idx: usize) {
        if !self.dirty[li][idx] {
            self.dirty[li][idx] = true;
            self.dirty_count += 1;
        }
    }

    /// 标记一个 32×32 块（Chunk 坐标）为脏（L1 级）。
    pub fn mark_chunk_dirty(&mut self, cx: u32, cy: u32) {
        let l = &self.levels[0];
        assert!(cx < l.gw && cy < l.gh);
        let idx = (cy as usize) * (l.gw as usize) + (cx as usize);
        self.mark_dirty_at(0, idx);
    }

    /// 标记包含格 `(x, y)` 的块为脏。
    pub fn mark_cell_dirty(&mut self, x: u32, y: u32) {
        self.mark_chunk_dirty(x / CHUNK, y / CHUNK);
    }

    pub fn has_dirty(&self) -> bool {
        self.dirty_count > 0
    }

    /// 预算内懒重算：每次最多重算 `budget` 个节点；按层号升序、同层索引升序；
    /// 子节点内容变化则把父节点标脏（下一层/下一次调用处理）。返回本次重算节点数。
    pub fn rebuild_dirty(&mut self, world: &World, budget: usize) -> usize {
        assert_eq!(self.world_w, world.w);
        assert_eq!(self.world_h, world.h);
        let mut processed = 0usize;
        'outer: while processed < budget {
            let mut did = false;
            for li in 0..self.levels.len() {
                let n = self.levels[li].cells.len();
                for idx in 0..n {
                    if self.dirty[li][idx] {
                        self.dirty[li][idx] = false;
                        self.dirty_count -= 1;
                        let changed = self.recompute_at(world, li, idx);
                        processed += 1;
                        did = true;
                        if changed && li + 1 < self.levels.len() {
                            let gw = self.levels[li].gw;
                            let gx = (idx as u32) % gw;
                            let gy = (idx as u32) / gw;
                            let pgw = self.levels[li + 1].gw;
                            let pidx = ((gy / LEVEL_FACTOR) * pgw + (gx / LEVEL_FACTOR)) as usize;
                            self.mark_dirty_at(li + 1, pidx);
                        }
                        if processed >= budget {
                            break 'outer;
                        }
                    }
                }
            }
            if !did {
                break;
            }
        }
        processed
    }

    /// 便利：在预算内反复重算直到无脏项；返回 (调用次数, 总节点数)。
    pub fn flush_dirty(&mut self, world: &World, budget: usize) -> (usize, usize) {
        let mut calls = 0;
        let mut nodes = 0;
        while self.has_dirty() {
            let n = self.rebuild_dirty(world, budget);
            calls += 1;
            nodes += n;
            if n == 0 {
                break;
            }
        }
        (calls, nodes)
    }

    /// 对拍：可加性字段逐级守恒（L1 vs 格级真值；上级 vs 子级之和）。误差必须为 0。
    pub fn verify_conservation(&self, world: &World) -> Result<(), String> {
        if self.world_w != world.w || self.world_h != world.h {
            return Err("world size mismatch".into());
        }
        // L1 vs 格级真值
        let l1 = &self.levels[0];
        for gy in 0..l1.gh {
            for gx in 0..l1.gw {
                let s = l1.get(gx, gy);
                let t = world.truth_rect(
                    gx * L1_CELL,
                    gy * L1_CELL,
                    (gx + 1) * L1_CELL,
                    (gy + 1) * L1_CELL,
                );
                let max_pop = {
                    let mut m = 0u32;
                    for y in (gy * L1_CELL)..((gy + 1) * L1_CELL).min(world.h) {
                        for x in (gx * L1_CELL)..((gx + 1) * L1_CELL).min(world.w) {
                            let p = world.get(x, y).pop;
                            if p > m {
                                m = p;
                            }
                        }
                    }
                    m
                };
                if s.sum_pop != t.pop
                    || s.sum_food != t.food
                    || s.sum_biomass != t.biomass
                    || s.cell_count as u64 != t.cells
                    || s.max_pop != max_pop
                {
                    return Err(format!(
                        "L1 mismatch at ({gx},{gy}): summary pop/food/biomass/cells/max={}/{}/{}/{}/{} truth={}/{}/{}/{}/{}",
                        s.sum_pop,
                        s.sum_food,
                        s.sum_biomass,
                        s.cell_count,
                        s.max_pop,
                        t.pop,
                        t.food,
                        t.biomass,
                        t.cells,
                        max_pop
                    ));
                }
                if s.mode_biome as usize >= NUM_BIOMES || s.mode_owner as usize >= NUM_OWNERS {
                    return Err(format!("L1 mode out of range at ({gx},{gy})"));
                }
            }
        }
        // 上级 vs 子级
        for li in 1..self.levels.len() {
            let prev = &self.levels[li - 1];
            let cur = &self.levels[li];
            for gy in 0..cur.gh {
                for gx in 0..cur.gw {
                    let s = cur.get(gx, gy);
                    let mut sp = 0u64;
                    let mut sf = 0u64;
                    let mut sb = 0u64;
                    let mut sc = 0u64;
                    let mut mp = 0u32;
                    for cy in (gy * LEVEL_FACTOR)..((gy + 1) * LEVEL_FACTOR).min(prev.gh) {
                        for cx in (gx * LEVEL_FACTOR)..((gx + 1) * LEVEL_FACTOR).min(prev.gw) {
                            let c = prev.get(cx, cy);
                            sp += c.sum_pop;
                            sf += c.sum_food;
                            sb += c.sum_biomass;
                            sc += c.cell_count as u64;
                            if c.max_pop > mp {
                                mp = c.max_pop;
                            }
                        }
                    }
                    if s.sum_pop != sp
                        || s.sum_food != sf
                        || s.sum_biomass != sb
                        || s.cell_count as u64 != sc
                        || s.max_pop != mp
                    {
                        return Err(format!("L{} mismatch at ({gx},{gy})", li + 1));
                    }
                }
            }
        }
        Ok(())
    }

    /// 内容指纹（含 `rev`；用于对拍 dirty 路径与全量重建）。
    pub fn content_hash(&self) -> u64 {
        let mut h = Hasher64::new();
        h.write_u32(self.world_w);
        h.write_u32(self.world_h);
        for l in &self.levels {
            h.write_u32(l.cell_size);
            h.write_u32(l.gw);
            h.write_u32(l.gh);
            for s in &l.cells {
                h.write_u64(s.sum_pop);
                h.write_u64(s.sum_food);
                h.write_u64(s.sum_biomass);
                h.write_u32(s.cell_count);
                h.write_u32(s.max_pop);
                h.write_u32(s.rev);
                h.write_u8(s.mode_biome);
                h.write_u16(s.mode_owner);
            }
        }
        h.finish()
    }

    /// 摘要金字塔常驻字节数（`Summary` 数组 + dirty bool 数组）。
    pub fn memory_bytes(&self) -> usize {
        let cells: usize = self.levels.iter().map(|l| l.cells.len()).sum();
        let dirty: usize = self.dirty.iter().map(|d| d.len()).sum();
        cells * std::mem::size_of::<Summary>() + dirty
    }

    /// 全层级节点总数（不含 L0）。
    pub fn node_count(&self) -> usize {
        self.levels.iter().map(|l| l.cells.len()).sum()
    }
}

/// 平局取最小索引。
fn argmax_u32(counts: &[u32]) -> u32 {
    let mut best = 0u32;
    let mut best_i = 0u32;
    for (i, &c) in counts.iter().enumerate() {
        if c > best {
            best = c;
            best_i = i as u32;
        }
    }
    best_i
}
