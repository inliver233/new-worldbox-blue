//! 反向流场：多源 Dijkstra（整数 10/14 地形代价，8 邻域、不穿角），`dist: Vec<u32>` + `next: Vec<u8>`，
//! 支持按固定节点数/墙钟分片推进（同模拟线程跨 tick 分帧，不另开线程）。对应蓝图 09 章 §5 / R-SA §4.5 / D-06。
//!
//! 方向编码：`next[i] = k` 表示从格 i 沿 `DIR8[k]` 走到松弛它的更近格（目标格 `next = 255`、`dist = 0`；
//! 不可达格 `dist = u32::MAX`、`next = 255`）。`FlowField::next_step` 返回前复核 `grid.step`（契约要求）。

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::astar::Node;
use crate::grid::{Cell, DIR8, Layer, PassGrid, Profile};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x0: u32,
    pub y0: u32,
    pub w: u32,
    pub h: u32,
}

impl Rect {
    pub fn full(w: u32, h: u32) -> Self {
        Rect { x0: 0, y0: 0, w, h }
    }
    #[inline(always)]
    pub fn contains(&self, x: u32, y: u32) -> bool {
        x >= self.x0 && x < self.x0 + self.w && y >= self.y0 && y < self.y0 + self.h
    }
    #[inline(always)]
    pub fn local(&self, x: u32, y: u32) -> usize {
        ((y - self.y0) as usize) * (self.w as usize) + ((x - self.x0) as usize)
    }
    #[inline(always)]
    pub fn cell(&self, local: usize) -> (u32, u32) {
        (
            self.x0 + (local as u32 % self.w),
            self.y0 + (local as u32 / self.w),
        )
    }
}

pub struct FlowField {
    pub region: Rect,
    pub dist: Vec<u32>,
    pub next: Vec<u8>,
    pub pops: u64,
    pub built_tick: u64,
}

impl FlowField {
    pub fn reachable(&self) -> usize {
        self.dist.iter().filter(|&&d| d != u32::MAX).count()
    }

    pub fn mem_bytes(&self) -> usize {
        self.dist.capacity() * 4 + self.next.capacity()
    }

    #[inline(always)]
    pub fn dist_at(&self, c: Cell) -> u32 {
        if !self.region.contains(c.x as u32, c.y as u32) {
            return u32::MAX;
        }
        self.dist[self.region.local(c.x as u32, c.y as u32)]
    }

    /// 下一步方向码（0..=7；255 = 目标/不可达），不复核。
    #[inline(always)]
    pub fn next_dir(&self, c: Cell) -> Option<u8> {
        if !self.region.contains(c.x as u32, c.y as u32) {
            return None;
        }
        let k = self.next[self.region.local(c.x as u32, c.y as u32)];
        if k == 255 { None } else { Some(k) }
    }

    /// 契约要求：返回下一步前复核 `grid.step(c, nb)`（失败 → 调用方记 `BlockedReason::Stale`）。
    #[inline]
    pub fn next_step(
        &self,
        grid: &impl PassGrid,
        c: Cell,
        layer: Layer,
        p: &Profile,
    ) -> Option<Cell> {
        let k = self.next_dir(c)?;
        let (dx, dy) = DIR8[k as usize];
        let nx = c.x as i32 + dx;
        let ny = c.y as i32 + dy;
        if nx < 0 || ny < 0 || nx >= grid.size().0 as i32 || ny >= grid.size().1 as i32 {
            return None;
        }
        let nb = Cell::on(nx as u16, ny as u16, layer);
        grid.step(c, nb, layer, p).map(|_| nb)
    }

    /// 回溯：沿 `next` 走到目标（每步经 `grid.step` 复核并累加代价）。`out` 含起点与目标。
    pub fn retrace(
        &self,
        grid: &impl PassGrid,
        from: Cell,
        layer: Layer,
        p: &Profile,
        out: &mut Vec<Cell>,
    ) -> Option<u32> {
        out.clear();
        if !self.region.contains(from.x as u32, from.y as u32) {
            return None;
        }
        let mut c = from;
        let mut total = 0u32;
        let max_steps = (self.region.w as usize) * (self.region.h as usize) + 1;
        for _ in 0..max_steps {
            out.push(c);
            let i = self.region.local(c.x as u32, c.y as u32);
            if self.next[i] == 255 {
                return if self.dist[i] == 0 { Some(total) } else { None };
            }
            let nb = self.next_step(grid, c, layer, p)?;
            total += grid.step(c, nb, layer, p)?;
            c = nb;
        }
        None
    }

    /// 原始指针回溯（不复核 `grid.step`，仅测 next 指针遍历成本）；成功返回 `dist[from]`。
    pub fn retrace_raw(&self, from: Cell, out: &mut Vec<Cell>) -> Option<u32> {
        if !self.region.contains(from.x as u32, from.y as u32) {
            return None;
        }
        out.clear();
        let mut c = from;
        let d0 = self.dist_at(from);
        let max_steps = (self.region.w as usize) * (self.region.h as usize) + 1;
        for _ in 0..max_steps {
            out.push(c);
            let i = self.region.local(c.x as u32, c.y as u32);
            let k = self.next[i];
            if k == 255 {
                return if self.dist[i] == 0 { Some(d0) } else { None };
            }
            let (dx, dy) = DIR8[k as usize];
            c = Cell {
                x: (c.x as i32 + dx) as u16,
                y: (c.y as i32 + dy) as u16,
                layer: c.layer,
            };
        }
        None
    }
}

/// 分片构建器（构建只写私有缓冲；完成后整场发布为只读 `FlowField`）。
pub struct FlowBuild {
    pub region: Rect,
    pub dist: Vec<u32>,
    pub next: Vec<u8>,
    heap: BinaryHeap<Reverse<Node>>,
    pub pops_done: u64,
    pub done: bool,
}

impl FlowBuild {
    pub fn new(
        grid: &impl PassGrid,
        goals: &[Cell],
        layer: Layer,
        p: &Profile,
        region: Rect,
    ) -> Self {
        let n = (region.w as usize) * (region.h as usize);
        let mut dist = vec![u32::MAX; n];
        let mut next = vec![255u8; n];
        let mut heap: BinaryHeap<Reverse<Node>> = BinaryHeap::with_capacity(1024);
        for &g in goals {
            let (x, y) = (g.x as u32, g.y as u32);
            if !region.contains(x, y) {
                continue;
            }
            let i = region.local(x, y);
            if dist[i] == 0 {
                continue; // 去重
            }
            if grid.stand(g, layer, p).is_none() {
                continue;
            }
            dist[i] = 0;
            next[i] = 255;
            heap.push(Reverse(Node {
                score: 0,
                cost: 0,
                cell: i as u32,
            }));
        }
        FlowBuild {
            region,
            dist,
            next,
            heap,
            pops_done: 0,
            done: false,
        }
    }

    /// 最多再结算 `max_pops` 个节点；返回是否完成（堆空）。
    pub fn advance(
        &mut self,
        grid: &impl PassGrid,
        layer: Layer,
        p: &Profile,
        max_pops: u32,
    ) -> bool {
        if self.done {
            return true;
        }
        let region = self.region;
        let rw = region.w as i32;
        let rh = region.h as i32;
        let mut pops = 0u32;
        while pops < max_pops {
            let Some(Reverse(node)) = self.heap.pop() else {
                self.done = true;
                return true;
            };
            let ci = node.cell as usize;
            if node.cost != self.dist[ci] {
                continue; // 懒删除
            }
            pops += 1;
            self.pops_done += 1;
            let (lx, ly) = ((ci as i32) % rw, (ci as i32) / rw);
            let cur = Cell::on(
                (region.x0 as i32 + lx) as u16,
                (region.y0 as i32 + ly) as u16,
                layer,
            );
            let cost = node.cost;
            for (k, &(dx, dy)) in DIR8.iter().enumerate() {
                // nb = cur - DIR8[k]（反向松弛：从 nb 沿 DIR8[k] 到 cur）
                let nlx = lx - dx;
                let nly = ly - dy;
                if nlx < 0 || nly < 0 || nlx >= rw || nly >= rh {
                    continue;
                }
                let nb = Cell::on(
                    (region.x0 as i32 + nlx) as u16,
                    (region.y0 as i32 + nly) as u16,
                    layer,
                );
                let Some(st) = grid.step(nb, cur, layer, p) else {
                    continue;
                };
                let nd = cost.saturating_add(st);
                let ni = (nly as usize) * (region.w as usize) + (nlx as usize);
                if nd < self.dist[ni] {
                    self.dist[ni] = nd;
                    self.next[ni] = k as u8;
                    self.heap.push(Reverse(Node {
                        score: nd,
                        cost: nd,
                        cell: ni as u32,
                    }));
                }
            }
        }
        false
    }

    pub fn finish(self, built_tick: u64) -> FlowField {
        FlowField {
            region: self.region,
            dist: self.dist,
            next: self.next,
            pops: self.pops_done,
            built_tick,
        }
    }
}

pub fn build_flow(
    grid: &impl PassGrid,
    goals: &[Cell],
    layer: Layer,
    profile_id: u8,
    region: Rect,
) -> FlowField {
    let p = grid.profile(profile_id);
    let mut b = FlowBuild::new(grid, goals, layer, &p, region);
    b.advance(grid, layer, &p, u32::MAX);
    b.finish(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::astar::{AStarJob, DenseAStar, Poll};
    use crate::grid::{RectGrid, components_4};
    use crate::rng::SplitMix64;

    fn retrace_checked(f: &FlowField, g: &RectGrid, from: Cell) -> Option<u32> {
        let p = g.profile(0);
        let mut out = Vec::new();
        let c = f.retrace(g, from, Layer::Ground, &p, &mut out)?;
        // 路径合法：每步 grid.step 可走，累计代价 == c == dist
        let mut acc = 0u32;
        for w in out.windows(2) {
            acc += g.step(w[0], w[1], Layer::Ground, &p)?;
        }
        assert_eq!(acc, c);
        assert_eq!(c, f.dist_at(from));
        Some(c)
    }

    #[test]
    fn flow_matches_components_and_astar() {
        let mut g = RectGrid::generate(96, 96, 21, 200);
        // 整行墙 → 上下两个连通域
        g.wall_row(48);
        let (comp, _, _) = components_4(&g);
        let p = g.profile(0);
        let region = Rect::full(g.w, g.h);
        // 找一个上半区目标
        let mut goal = Cell::new(10, 10);
        for y in 0..48 {
            for x in 0..96 {
                if g.is_passable(x, y) && comp[g.idx(x, y)] == comp[g.idx(10, 10)] {
                    goal = Cell::new(x as u16, y as u16);
                    break;
                }
            }
        }
        let f = build_flow(&g, &[goal], Layer::Ground, 0, region);
        let goal_comp = comp[g.idx(goal.x as u32, goal.y as u32)];
        let mut expect = 0usize;
        for i in 0..comp.len() {
            if comp[i] == goal_comp {
                expect += 1;
            }
        }
        assert_eq!(
            f.reachable(),
            expect,
            "reachable set must equal goal component"
        );
        // 下半区格不可达
        for y in 49..96 {
            for x in 0..96 {
                if g.is_passable(x, y) {
                    assert_eq!(f.dist_at(Cell::new(x as u16, y as u16)), u32::MAX);
                }
            }
        }
        // 与 A* 对拍 30 个可达格：代价一致
        let mut rng = SplitMix64::new(9);
        let mut dense = DenseAStar::new(g.w, g.h);
        let mut compared = 0;
        for _ in 0..400 {
            let x = rng.below(96);
            let y = rng.below(48);
            let c = Cell::new(x as u16, y as u16);
            let d = f.dist_at(c);
            if d == u32::MAX {
                continue;
            }
            assert_eq!(retrace_checked(&f, &g, c), Some(d));
            let mut job = AStarJob::new(c, goal, Layer::Ground, 0, 1_000_000);
            let mut res = Poll::Pending;
            while res == Poll::Pending {
                res = dense.poll(&mut job, &g, 1024, &|_| false);
            }
            match res {
                Poll::Found(_) => assert_eq!(dense.last_cost, d),
                _ => panic!("astar failed on reachable cell"),
            }
            compared += 1;
            if compared >= 30 {
                break;
            }
        }
        assert!(compared > 5);
        // 多源（两个不同连通域的目标）：可达集 = 两个分量并集
        let goal2 = {
            let mut c2 = None;
            'o: for y in 49..96 {
                for x in 0..96 {
                    if g.is_passable(x, y) && comp[g.idx(x, y)] != goal_comp {
                        c2 = Some(Cell::new(x as u16, y as u16));
                        break 'o;
                    }
                }
            }
            c2.expect("second component")
        };
        let f2 = build_flow(&g, &[goal, goal2], Layer::Ground, 0, region);
        assert!(f2.reachable() >= expect);
        assert_eq!(f2.dist_at(goal), 0);
        assert_eq!(f2.dist_at(goal2), 0);
        let _ = p;
    }

    #[test]
    fn flow_sliced_equals_unsliced() {
        let g = RectGrid::generate(128, 128, 33, 200);
        let p = g.profile(0);
        let region = Rect::full(g.w, g.h);
        // 找可站目标
        let mut goal = Cell::new(1, 1);
        'a: for y in 0..128 {
            for x in 0..128 {
                if g.is_passable(x, y) {
                    goal = Cell::new(x as u16, y as u16);
                    break 'a;
                }
            }
        }
        let full = build_flow(&g, &[goal], Layer::Ground, 0, region);
        for &slice in &[1u32, 17, 256, 4096] {
            let mut b = FlowBuild::new(&g, &[goal], Layer::Ground, &p, region);
            let mut slices = 0;
            while !b.advance(&g, Layer::Ground, &p, slice) {
                slices += 1;
                assert!(slices < 1_000_000);
            }
            let f = b.finish(0);
            assert_eq!(f.dist, full.dist, "dist mismatch slice={slice}");
            assert_eq!(f.next, full.next, "next mismatch slice={slice}");
            assert_eq!(f.pops, full.pops);
        }
    }

    #[test]
    fn flow_region_subrect() {
        let g = RectGrid::generate(128, 128, 44, 150);
        let region = Rect {
            x0: 32,
            y0: 32,
            w: 64,
            h: 64,
        };
        let goal = Cell::new(64, 64);
        let f = build_flow(&g, &[goal], Layer::Ground, 0, region);
        assert_eq!(f.dist.len(), 64 * 64);
        assert_eq!(f.dist_at(goal), 0);
        assert_eq!(f.dist_at(Cell::new(10, 10)), u32::MAX); // 区域外
    }
}
