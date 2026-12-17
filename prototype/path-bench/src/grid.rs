//! `PassGrid` 只读契约（对应蓝图 09 章 §3.2 / R0 `C-03/CRATE-04`）与原型夹具 `RectGrid`。
//!
//! `wb_path` 不依赖 `wb_world`，只通过 `PassGrid` 读取：可站/代价/遮挡/修订号。
//! 本原型用 `RectGrid`（Ground 层：地形代价 10–22 + 20% 障碍 + 穿角规则）验证 A*/流场/PathQueue，
//! 不模拟高程/水域/火/冰（这些由 `wb_world` 的 `PassGrid` 实现消化，见 README 契约映射表）。

use crate::rng::SplitMix64;

pub const C_STRAIGHT: u32 = 10;
pub const C_DIAG: u32 = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Cell {
    pub x: u16,
    pub y: u16,
    pub layer: u8,
}

impl Cell {
    #[inline(always)]
    pub const fn new(x: u16, y: u16) -> Self {
        Cell {
            x,
            y,
            layer: Layer::Ground as u8,
        }
    }
    #[inline(always)]
    pub const fn on(x: u16, y: u16, l: Layer) -> Self {
        Cell {
            x,
            y,
            layer: l as u8,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Layer {
    Ground = 0,
    Water = 1,
    Bed = 2,
    Air = 3,
    Cave = 4,
    Sky = 5,
}

pub const LAYERS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Walk,
    Swim,
    Sail,
    Fly,
    Burrow,
}

/// 与蓝图 09 §3.1 字段一一对应（数值为原型默认；生产由 `wb_data` 从 CreatureDef 加载）。
#[derive(Clone, Copy, Debug)]
pub struct Profile {
    pub id: u8,
    pub mode: Mode,
    pub climb_dm: u16,
    pub wade_dm: u8,
    pub swim_max_dm: u8,
    pub ice: bool,
    pub fire: bool,
    pub door: bool,
    pub dig: bool,
    pub clearance: u8,
    pub fly_min_alt: u16,
    pub sight: u8,
    pub hear: u8,
    pub night_sight: u8,
}

impl Profile {
    pub const fn walk() -> Self {
        Profile {
            id: 0,
            mode: Mode::Walk,
            climb_dm: 20,
            wade_dm: 8,
            swim_max_dm: 0,
            ice: false,
            fire: false,
            door: true,
            dig: false,
            clearance: 0,
            fly_min_alt: 0,
            sight: 12,
            hear: 4,
            night_sight: 128,
        }
    }
}

/// 固定邻居序（蓝图 09 §4.2「DIR8 常量序」）。
pub const DIR8: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

pub const DIR4: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

#[inline(always)]
pub fn octile(ax: u32, ay: u32, bx: u32, by: u32) -> u32 {
    let dx = ax.abs_diff(bx);
    let dy = ay.abs_diff(by);
    C_STRAIGHT * dx.max(dy) + (C_DIAG - C_STRAIGHT) * dx.min(dy)
}

/// 蓝图 09 §3.2 `PassGrid` 契约（只读；禁止 `&mut` 世界写回）。
pub trait PassGrid {
    fn size(&self) -> (u32, u32);
    fn profile(&self, id: u8) -> Profile;
    /// None = 该层不可站；Some(基础代价)，最小 10
    fn stand(&self, c: Cell, layer: Layer, p: &Profile) -> Option<u32>;
    /// 单步代价（含穿角检查）；None = 不可走
    fn step(&self, from: Cell, to: Cell, layer: Layer, p: &Profile) -> Option<u32>;
    /// 视线遮挡：格 c 是否挡住 from→to 的眼高连线（原型夹具：障碍格遮挡；本原型不基准它）
    fn occludes(&self, c: Cell, layer: Layer, from: Cell, to: Cell) -> bool;
    fn chunk_revision(&self, cx: u32, cy: u32) -> u64;
    fn revision(&self) -> u64;
}

/// 原型夹具：`RectGrid`（只实现 Ground/Walk）。
///
/// 代价表（对齐 09 §3.4 的最小口径）：道路 10、草甸 12、森林 14、荒漠 16、沼泽 22；
/// 20% 障碍（不可站）；`step` 含对角穿角检查（两条正交路径每一段都可走）。
#[derive(Clone)]
pub struct RectGrid {
    pub w: u32,
    pub h: u32,
    /// 每格 Ground 基础代价；0 = 不可站
    pub cost: Vec<u16>,
    pub chunk_rev: Vec<u64>,
    pub rev: u64,
    pub chunks_x: u32,
    pub chunks_y: u32,
}

impl RectGrid {
    pub fn generate(w: u32, h: u32, seed: u64, obstacle_permille: u32) -> Self {
        let mut rng = SplitMix64::new(seed);
        let n = (w as usize) * (h as usize);
        let mut cost = vec![0u16; n];
        for c in cost.iter_mut() {
            let r = rng.below(1000);
            if r < obstacle_permille {
                *c = 0;
                continue;
            }
            // 道路 4% / 草甸 46% / 森林 28% / 荒漠 12% / 沼泽 10%
            let t = rng.below(1000);
            *c = if t < 40 {
                10
            } else if t < 500 {
                12
            } else if t < 780 {
                14
            } else if t < 900 {
                16
            } else {
                22
            };
        }
        let chunks_x = w.div_ceil(32);
        let chunks_y = h.div_ceil(32);
        let mut chunk_rev = vec![0u64; (chunks_x * chunks_y) as usize];
        for (i, r) in chunk_rev.iter_mut().enumerate() {
            *r = 1 + (i as u64) * 7;
        }
        RectGrid {
            w,
            h,
            cost,
            chunk_rev,
            rev: 1,
            chunks_x,
            chunks_y,
        }
    }

    #[inline(always)]
    pub fn idx(&self, x: u32, y: u32) -> usize {
        (y as usize) * (self.w as usize) + (x as usize)
    }

    #[inline(always)]
    pub fn cell_idx(&self, c: Cell) -> usize {
        (c.y as usize) * (self.w as usize) + (c.x as usize)
    }

    #[inline(always)]
    pub fn is_passable(&self, x: u32, y: u32) -> bool {
        x < self.w && y < self.h && self.cost[self.idx(x, y)] != 0
    }

    /// 以 `(x, y)` 为中心，把 `half` 半径内改写为墙（0），`room` 半径内改写为可站草甸（12）。
    /// 用于构造「封闭小室 → 真 No」失败用例。
    pub fn carve_sealed_room(&mut self, cx: u32, cy: u32, room: u32, wall: u32) {
        let x0 = cx.saturating_sub(wall);
        let y0 = cy.saturating_sub(wall);
        let x1 = (cx + wall).min(self.w - 1);
        let y1 = (cy + wall).min(self.h - 1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = (x as i32 - cx as i32)
                    .abs()
                    .max((y as i32 - cy as i32).abs()) as u32;
                let i = self.idx(x, y);
                if d <= room {
                    self.cost[i] = 12;
                } else if d <= wall {
                    self.cost[i] = 0;
                }
            }
        }
    }

    /// 把 `row` 整行改为墙（0），用于构造多连通域。
    pub fn wall_row(&mut self, row: u32) {
        for x in 0..self.w {
            let i = self.idx(x, row);
            self.cost[i] = 0;
        }
    }
}

impl PassGrid for RectGrid {
    #[inline(always)]
    fn size(&self) -> (u32, u32) {
        (self.w, self.h)
    }

    #[inline(always)]
    fn profile(&self, _id: u8) -> Profile {
        Profile::walk()
    }

    #[inline(always)]
    fn stand(&self, c: Cell, layer: Layer, p: &Profile) -> Option<u32> {
        if layer != Layer::Ground || p.mode != Mode::Walk {
            return None;
        }
        let (x, y) = (c.x as u32, c.y as u32);
        if x >= self.w || y >= self.h {
            return None;
        }
        let k = self.cost[(y as usize) * (self.w as usize) + (x as usize)];
        if k == 0 { None } else { Some(k as u32) }
    }

    #[inline(always)]
    fn step(&self, from: Cell, to: Cell, layer: Layer, p: &Profile) -> Option<u32> {
        if from.layer != to.layer {
            return None;
        }
        let dx = (to.x as i32 - from.x as i32).unsigned_abs();
        let dy = (to.y as i32 - from.y as i32).unsigned_abs();
        if dx > 1 || dy > 1 || dx + dy == 0 {
            return None;
        }
        let a = self.stand(from, layer, p)?;
        let b = self.stand(to, layer, p)?;
        if dx == 1 && dy == 1 {
            // 穿角规则：两条正交路径每一段都可走（无高差时等价于两正交邻格可站）
            let u = Cell::on(from.x, to.y, Layer::Ground);
            let w = Cell::on(to.x, from.y, Layer::Ground);
            self.stand(u, layer, p)?;
            self.stand(w, layer, p)?;
            Some((a + b) / 2 * C_DIAG / 10)
        } else {
            Some((a + b) / 2)
        }
    }

    #[inline]
    fn occludes(&self, c: Cell, layer: Layer, _from: Cell, _to: Cell) -> bool {
        self.stand(c, layer, &Profile::walk()).is_none()
    }

    #[inline]
    fn chunk_revision(&self, cx: u32, cy: u32) -> u64 {
        if cx >= self.chunks_x || cy >= self.chunks_y {
            return 0;
        }
        self.chunk_rev[(cy * self.chunks_x + cx) as usize]
    }

    #[inline]
    fn revision(&self) -> u64 {
        self.rev
    }
}

/// 4 邻域连通分量（与「不穿角」8 邻域可达性等价），返回 (comp, 最大分量号, 最大分量格数)。
pub fn components_4(g: &RectGrid) -> (Vec<u32>, u32, usize) {
    let n = (g.w as usize) * (g.h as usize);
    let mut comp = vec![u32::MAX; n];
    let mut queue: Vec<u32> = Vec::with_capacity(n);
    let mut ncomp = 0u32;
    let mut best = (0u32, 0usize);
    for start in 0..n {
        if g.cost[start] == 0 || comp[start] != u32::MAX {
            continue;
        }
        comp[start] = ncomp;
        queue.clear();
        queue.push(start as u32);
        let mut head = 0usize;
        while head < queue.len() {
            let c = queue[head] as usize;
            head += 1;
            let x = (c as u32) % g.w;
            let y = (c as u32) / g.w;
            if x + 1 < g.w {
                let ni = c + 1;
                if g.cost[ni] != 0 && comp[ni] == u32::MAX {
                    comp[ni] = ncomp;
                    queue.push(ni as u32);
                }
            }
            if x > 0 {
                let ni = c - 1;
                if g.cost[ni] != 0 && comp[ni] == u32::MAX {
                    comp[ni] = ncomp;
                    queue.push(ni as u32);
                }
            }
            if y + 1 < g.h {
                let ni = c + g.w as usize;
                if g.cost[ni] != 0 && comp[ni] == u32::MAX {
                    comp[ni] = ncomp;
                    queue.push(ni as u32);
                }
            }
            if y > 0 {
                let ni = c - g.w as usize;
                if g.cost[ni] != 0 && comp[ni] == u32::MAX {
                    comp[ni] = ncomp;
                    queue.push(ni as u32);
                }
            }
        }
        if queue.len() > best.1 {
            best = (ncomp, queue.len());
        }
        ncomp += 1;
    }
    (comp, best.0, best.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passgrid_rules() {
        let mut g = RectGrid::generate(64, 64, 7, 0);
        let p = Profile::walk();
        // 全平地：水平步代价 = 平均基础代价，对角 = 平均*14/10
        let a = Cell::new(10, 10);
        let b = Cell::new(11, 10);
        let c = Cell::new(11, 11);
        let ca = g.stand(a, Layer::Ground, &p).unwrap();
        let cb = g.stand(b, Layer::Ground, &p).unwrap();
        let cc = g.stand(c, Layer::Ground, &p).unwrap();
        assert_eq!(g.step(a, b, Layer::Ground, &p), Some((ca + cb) / 2));
        assert_eq!(
            g.step(a, c, Layer::Ground, &p),
            Some((ca + cc) / 2 * C_DIAG / 10)
        );
        // 越界 / 非邻接 / 错误层
        assert_eq!(g.stand(Cell::new(64, 0), Layer::Ground, &p), None);
        assert_eq!(g.step(a, Cell::new(12, 10), Layer::Ground, &p), None);
        assert_eq!(g.step(a, a, Layer::Ground, &p), None);
        assert_eq!(g.stand(a, Layer::Water, &p), None);
        // 穿角规则：对角两侧任一被堵则不可走
        let b_i = g.cell_idx(b);
        g.cost[b_i] = 0;
        assert_eq!(g.step(a, c, Layer::Ground, &p), None);
        // 正交仍可走
        assert_eq!(
            g.step(a, Cell::new(10, 11), Layer::Ground, &p).is_some(),
            true
        );
        // 障碍不可站
        assert_eq!(g.stand(b, Layer::Ground, &p), None);
        // octile 可采纳：任意步代价 ≥ 对应 octile 增量
        let d = Cell::new(20, 24);
        let oct = octile(a.x as u32, a.y as u32, d.x as u32, d.y as u32);
        assert_eq!(oct, 10 * 14 + 4 * 10);
        // 修订号
        assert_eq!(g.revision(), 1);
        assert_eq!(g.chunk_revision(0, 0), 1);
    }

    #[test]
    fn sealed_room_is_unreachable() {
        let mut g = RectGrid::generate(64, 64, 11, 0);
        g.carve_sealed_room(32, 32, 4, 5);
        let (comp, _, _) = components_4(&g);
        let inside = comp[g.idx(32, 32)];
        let outside = comp[g.idx(2, 2)];
        assert_ne!(inside, outside);
    }
}
