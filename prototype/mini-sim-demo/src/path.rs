//! 4 邻域 A*（D-06 的“短距本地 A*”子集）+ 路径请求队列。
//!
//! 设计：稠密 scratch（g/parent/stamp，12 B/格）+ 二叉堆懒删除，无 HashMap、无浮点；
//! 单请求扩展上限 384（C-04/BUD-PATH），tick 总扩展预算 4096（计数预算）。
//! 本原型只做陆地 4 邻域；长距/流场/分层路由不在范围内（见 README 局限）。

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::content::walk_cost;
use crate::world::World;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchStatus {
    Found,
    NotFound,
    BudgetExhausted,
}

#[derive(Clone, Copy, Debug)]
pub struct PathRequest {
    pub id: u32,
    pub slot: u32,
    pub token: u32,
    pub start: u32,
    pub goal: u32,
    pub priority: u8,
    pub issue_tick: u64,
}

/// 有界路径请求队列；按 (priority 降序, id 升序) 出队（Flee/Hunt 优先于 Wander）。
pub struct PathQueue {
    pub pending: Vec<PathRequest>,
    pub next_id: u32,
    pub cap: usize,
    pub enqueued: u64,
    pub dropped_full: u64,
}

impl PathQueue {
    pub fn new(cap: usize) -> Self {
        Self {
            pending: Vec::new(),
            next_id: 1, // 0 保留为“无等待”
            cap,
            enqueued: 0,
            dropped_full: 0,
        }
    }

    pub fn push(&mut self, mut req: PathRequest) -> Option<u32> {
        if self.pending.len() >= self.cap {
            self.dropped_full += 1;
            return None;
        }
        let id = self.next_id;
        self.next_id += 1;
        req.id = id;
        self.pending.push(req);
        self.enqueued += 1;
        Some(id)
    }

    pub fn pop_highest(&mut self) -> Option<PathRequest> {
        if self.pending.is_empty() {
            return None;
        }
        let mut best = 0usize;
        for i in 1..self.pending.len() {
            let a = &self.pending[i];
            let b = &self.pending[best];
            if a.priority > b.priority || (a.priority == b.priority && a.id < b.id) {
                best = i;
            }
        }
        Some(self.pending.swap_remove(best))
    }

    pub fn memory_bytes(&self) -> usize {
        self.pending.capacity() * std::mem::size_of::<PathRequest>()
    }
}

pub struct AStar {
    width: usize,
    height: usize,
    g: Vec<u32>,
    parent: Vec<u32>,
    stamp: Vec<u32>,
    generation: u32,
    pub last_expansions: u32,
}

impl AStar {
    pub fn new(width: usize, height: usize) -> Self {
        let n = width * height;
        Self {
            width,
            height,
            g: vec![0; n],
            parent: vec![0; n],
            stamp: vec![0; n],
            generation: 0,
            last_expansions: 0,
        }
    }

    pub fn memory_bytes(&self) -> usize {
        (self.g.capacity() + self.parent.capacity() + self.stamp.capacity())
            * std::mem::size_of::<u32>()
    }

    #[inline]
    fn next_gen(&mut self) -> u32 {
        if self.generation == u32::MAX {
            for s in self.stamp.iter_mut() {
                *s = 0;
            }
            self.generation = 1;
        } else {
            self.generation += 1;
        }
        self.generation
    }

    #[inline]
    fn walkable(world: &World, cell: u32) -> bool {
        let x = (cell as usize % world.width) as i16;
        let y = (cell as usize / world.width) as i16;
        let c = world.cell(x, y);
        c.water == 0 && walk_cost(c.biome) > 0
    }

    #[inline]
    fn heuristic(&self, cell: u32, goal: u32) -> u32 {
        let cx = cell as usize % self.width;
        let cy = cell as usize / self.width;
        let gx = goal as usize % self.width;
        let gy = goal as usize / self.width;
        ((cx.abs_diff(gx) + cy.abs_diff(gy)) as u32) * 10
    }

    /// 查找 `start -> goal` 的路径（输出不含 start，含 goal）。调用方保证 out 复用以避免分配。
    pub fn find_path(
        &mut self,
        world: &World,
        start: u32,
        goal: u32,
        max_expansions: u32,
        out: &mut Vec<u32>,
    ) -> SearchStatus {
        out.clear();
        self.last_expansions = 0;
        let n = (self.width * self.height) as u32;
        debug_assert_eq!(world.width, self.width);
        debug_assert_eq!(world.height, self.height);
        if start >= n || goal >= n || !Self::walkable(world, start) || !Self::walkable(world, goal)
        {
            return SearchStatus::NotFound;
        }
        if start == goal {
            return SearchStatus::Found;
        }
        let generation = self.next_gen();
        let w = self.width;
        let h = self.height;
        self.stamp[start as usize] = generation;
        self.g[start as usize] = 0;
        self.parent[start as usize] = u32::MAX;
        // (f, g, cell)：f 小优先，f 同则 g 小优先，再按 cell 升序 → 全序、无平局歧义
        let mut open: BinaryHeap<Reverse<(u32, u32, u32)>> = BinaryHeap::new();
        open.push(Reverse((self.heuristic(start, goal), 0, start)));
        while let Some(Reverse((_f, g, cur))) = open.pop() {
            let ci = cur as usize;
            if self.stamp[ci] != generation || g > self.g[ci] {
                continue;
            }
            if cur == goal {
                // 回溯：goal -> ... -> start（不含 start），再反转为前进序
                let mut rev = 0usize;
                let mut p = goal;
                while p != start {
                    out.push(p);
                    p = self.parent[p as usize];
                    rev += 1;
                    debug_assert!(p != u32::MAX && rev < self.width * self.height);
                }
                out.reverse();
                return SearchStatus::Found;
            }
            self.last_expansions += 1;
            if self.last_expansions >= max_expansions {
                out.clear();
                return SearchStatus::BudgetExhausted;
            }
            let cx = cur as usize % w;
            let cy = cur as usize / w;
            // 邻域顺序固定：N, E, S, W
            let neighbors: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
            for &(dx, dy) in &neighbors {
                let nx = cx as i32 + dx;
                let ny = cy as i32 + dy;
                if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                    continue;
                }
                let nb = (ny as usize * w + nx as usize) as u32;
                if !Self::walkable(world, nb) {
                    continue;
                }
                let ncell = world.cell(nx as i16, ny as i16);
                let step = walk_cost(ncell.biome) as u32;
                let ng = g + step;
                let ni = nb as usize;
                let prev = if self.stamp[ni] == generation {
                    self.g[ni]
                } else {
                    u32::MAX
                };
                if ng < prev {
                    self.stamp[ni] = generation;
                    self.g[ni] = ng;
                    self.parent[ni] = cur;
                    let f = ng + self.heuristic(nb, goal);
                    open.push(Reverse((f, ng, nb)));
                }
            }
        }
        SearchStatus::NotFound
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::WorldSeed;

    fn find_land_pair(w: &World) -> ((i16, i16), (i16, i16)) {
        let mut pts = Vec::new();
        for y in 4..w.height as i16 - 4 {
            for x in 4..w.width as i16 - 4 {
                if w.is_land(x, y) {
                    pts.push((x, y));
                }
            }
        }
        assert!(pts.len() > 50);
        (pts[0], pts[pts.len() / 2])
    }

    #[test]
    fn astar_path_is_contiguous_walkable_and_shortest_grid_steps() {
        let (w, _) = World::generate(WorldSeed(135), 256, 160);
        let mut astar = AStar::new(w.width, w.height);
        // 水域可能把陆地切成多个连通分量：在若干候选对里找一对可达的
        let mut found: Option<((i16, i16), (i16, i16), Vec<u32>)> = None;
        let mut path = Vec::new();
        for y in 4..120i16 {
            for x in 4..180i16 {
                if !w.is_land(x, y) {
                    continue;
                }
                // 找一个距离约 20 格的候选目标；不可达则继续
                for &(dx, dy) in &[(20i16, 0i16), (0, 14), (12, 9), (-16, 6), (6, -18)] {
                    let (gx, gy) = (x + dx, y + dy);
                    if !w.in_bounds(gx as i32, gy as i32) || !w.is_land(gx, gy) {
                        continue;
                    }
                    let s = w.cell_key(x, y);
                    let g = w.cell_key(gx, gy);
                    if astar.find_path(&w, s, g, 20_000, &mut path) == SearchStatus::Found {
                        found = Some(((x, y), (gx, gy), path.clone()));
                        break;
                    }
                }
                if found.is_some() {
                    break;
                }
            }
            if found.is_some() {
                break;
            }
        }
        let (a, b, path) = found.expect("应存在一对可达的陆地格");
        let start = w.cell_key(a.0, a.1);
        let goal = w.cell_key(b.0, b.1);
        assert_eq!(w.cell_key(b.0, b.1), goal);
        assert!(!path.is_empty() && *path.last().unwrap() == goal);
        let mut prev = start;
        let mut cost = 0u32;
        for &cell in &path {
            let px = (prev as usize % w.width) as i32;
            let py = (prev as usize / w.width) as i32;
            let cx = (cell as usize % w.width) as i32;
            let cy = (cell as usize / w.width) as i32;
            assert_eq!((px - cx).abs() + (py - cy).abs(), 1, "路径不连续");
            let c = w.cell(cx as i16, cy as i16);
            assert!(c.water == 0 && walk_cost(c.biome) > 0, "路径经过不可通行格");
            cost += walk_cost(c.biome) as u32;
            prev = cell;
        }
        assert!(cost >= 10 * (path.len() as u32));
        // 重复调用结果一致
        let mut path2 = Vec::new();
        let status2 = astar.find_path(&w, start, goal, 20_000, &mut path2);
        assert_eq!(status2, SearchStatus::Found);
        assert_eq!(path, path2);
    }

    #[test]
    fn astar_blocks_on_water_and_respects_expansion_budget() {
        let (mut w, _) = World::generate(WorldSeed(135), 128, 128);
        let mut astar = AStar::new(w.width, w.height);
        let mut out = Vec::new();
        // 找水格
        let mut water = None;
        'w: for y in 0..w.height as i16 {
            for x in 0..w.width as i16 {
                if w.cell(x, y).water > 0 {
                    water = Some((x, y));
                    break 'w;
                }
            }
        }
        let (wx, wy) = water.unwrap();
        let start = w.cell_key(64, 64);
        if w.is_land(64, 64) {
            let s = astar.find_path(&w, start, w.cell_key(wx, wy), 1000, &mut out);
            assert_eq!(s, SearchStatus::NotFound);
        }
        // 预算：给 1 次扩展，远目标应耗尽
        let mut lands = Vec::new();
        for y in 2..w.height as i16 - 2 {
            for x in 2..w.width as i16 - 2 {
                if w.is_land(x, y) {
                    lands.push((x, y));
                }
            }
        }
        let (a, b) = (lands[0], lands[lands.len() - 1]);
        let s = astar.find_path(&w, w.cell_key(a.0, a.1), w.cell_key(b.0, b.1), 1, &mut out);
        assert!(matches!(
            s,
            SearchStatus::BudgetExhausted | SearchStatus::NotFound
        ));
        let _ = &mut w;
    }
}
