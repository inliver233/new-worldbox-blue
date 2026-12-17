//! 局部 A*：整数代价 10/14、octile 启发、`Node { score, cost, cell }` 全序、
//! `epoch/stamp` 懒删除、`poll(slice)` 分帧、三态 `Found/No/Unknown/Cancelled`、预算 384（可续扩 2048）。
//! 对应蓝图 09 章 §4 / R-SA §4.2。
//!
//! 两种状态后端（同一算法、同一邻居序、同一 tie-break，测试保证结果逐字段一致）：
//! - `DenseAStar`：蓝图伪代码的单一 scratch（`g/parent/stamp: Vec<u32>` × w×h）——只支持「一次一个 job」；
//! - `SparseJob`：每 job 自有稀疏表（开放寻址 `cell → (g, parent)` + 自有堆）——支持 `PathQueue`
//!   同时挂起多个 job 并按 64 扩展/片交错 `poll`。蓝图单个 `AStar` scratch 无法交错多个在途 job
//!   （g/parent/stamp/heap 会被下一个 job 覆盖），本原型用稀疏后端解决并实测其每扩展成本。
//!
//! 与蓝图伪代码的差异：`Unknown` 时把刚弹出的节点压回开表并保留 `state=Open`，调度器可把
//! `budget` 提到 2048 后直接续跑（蓝图 `state=Done` + 弹出节点丢失会导致续扩丢节点）。

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

use crate::grid::{Cell, DIR4, DIR8, Layer, PassGrid, octile};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum NeighborMode {
    Eight,
    Four,
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Node {
    pub score: u32,
    pub cost: u32,
    pub cell: u32,
}

impl Ord for Node {
    #[inline]
    fn cmp(&self, o: &Self) -> Ordering {
        // Reverse 包裹后在最大堆中：score 小优先 → 同分 cost 大（更深）优先 → cell 升序
        self.score
            .cmp(&o.score)
            .then(o.cost.cmp(&self.cost))
            .then(self.cell.cmp(&o.cell))
    }
}

impl PartialOrd for Node {
    #[inline]
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Poll {
    Pending,
    Found(Vec<Cell>),
    No,
    Unknown,
    Cancelled,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JobState {
    New,
    Open,
    Done,
}

#[derive(Clone, Copy, Debug)]
pub struct AStarJob {
    pub from: Cell,
    pub to: Cell,
    pub layer: Layer,
    pub profile: u8,
    /// 默认 384；可续扩至 2048
    pub budget: u32,
    pub expanded: u32,
    pub state: JobState,
    pub epoch: u32,
    pub mode: NeighborMode,
}

impl AStarJob {
    pub fn new(from: Cell, to: Cell, layer: Layer, profile: u8, budget: u32) -> Self {
        AStarJob {
            from,
            to,
            layer,
            profile,
            budget,
            expanded: 0,
            state: JobState::New,
            epoch: 0,
            mode: NeighborMode::Eight,
        }
    }

    pub fn with_mode(mut self, mode: NeighborMode) -> Self {
        self.mode = mode;
        self
    }
}

#[inline(always)]
pub fn idx_of(c: Cell, w: u32) -> usize {
    (c.y as usize) * (w as usize) + (c.x as usize)
}

#[inline(always)]
pub fn cell_from(i: usize, w: u32, layer: Layer) -> Cell {
    Cell {
        x: (i as u32 % w) as u16,
        y: (i as u32 / w) as u16,
        layer: layer as u8,
    }
}

#[inline(always)]
fn dirs(mode: NeighborMode) -> &'static [(i32, i32)] {
    match mode {
        NeighborMode::Eight => &DIR8,
        NeighborMode::Four => &DIR4,
    }
}

// ---------------------------------------------------------------------------
// DenseAStar：单 job 密集 scratch（蓝图形态）
// ---------------------------------------------------------------------------

pub struct DenseAStar {
    w: u32,
    h: u32,
    g: Vec<u32>,
    parent: Vec<u32>,
    stamp: Vec<u32>,
    epoch: u32,
    heap: BinaryHeap<Reverse<Node>>,
    pub last_cost: u32,
    pub pushes: u64,
}

impl DenseAStar {
    pub fn new(w: u32, h: u32) -> Self {
        let n = (w as usize) * (h as usize);
        DenseAStar {
            w,
            h,
            g: vec![0; n],
            parent: vec![0; n],
            stamp: vec![0; n],
            epoch: 0,
            heap: BinaryHeap::with_capacity(8192),
            last_cost: 0,
            pushes: 0,
        }
    }

    pub fn scratch_bytes(&self) -> usize {
        (self.g.capacity() + self.parent.capacity() + self.stamp.capacity()) * 4
    }

    fn retrace(&self, job: &AStarJob) -> Vec<Cell> {
        let s = idx_of(job.from, self.w);
        let mut cur = idx_of(job.to, self.w);
        let mut path = Vec::with_capacity(64);
        loop {
            path.push(cell_from(cur, self.w, job.layer));
            if cur == s {
                break;
            }
            let p = self.parent[cur] as usize;
            if p == cur {
                break;
            }
            cur = p;
        }
        path.reverse();
        path
    }

    /// 每次只展开 ≤ slice 个节点；返回 Pending 表示本片用完、可继续 poll。
    pub fn poll(
        &mut self,
        job: &mut AStarJob,
        grid: &impl PassGrid,
        slice: u32,
        cancel: &impl Fn(Cell) -> bool,
    ) -> Poll {
        let w = self.w;
        let (gw, gh) = grid.size();
        debug_assert_eq!((gw, gh), (self.w, self.h));
        let p = grid.profile(job.profile);
        if job.state == JobState::New {
            if grid.stand(job.from, job.layer, &p).is_none()
                || grid.stand(job.to, job.layer, &p).is_none()
            {
                job.state = JobState::Done;
                return Poll::No;
            }
            if job.from == job.to {
                job.state = JobState::Done;
                self.last_cost = 0;
                return Poll::Found(vec![job.from]);
            }
            if let Some(st) = grid.step(job.from, job.to, job.layer, &p) {
                job.state = JobState::Done;
                self.last_cost = st;
                return Poll::Found(vec![job.from, job.to]);
            }
            self.epoch = self.epoch.wrapping_add(1);
            if self.epoch == 0 {
                self.stamp.fill(0);
                self.epoch = 1;
            }
            job.epoch = self.epoch;
            job.expanded = 0;
            job.state = JobState::Open;
            self.heap.clear();
            let s = idx_of(job.from, w);
            self.g[s] = 0;
            self.parent[s] = s as u32;
            self.stamp[s] = job.epoch;
            let h = octile(
                job.from.x as u32,
                job.from.y as u32,
                job.to.x as u32,
                job.to.y as u32,
            );
            self.heap.push(Reverse(Node {
                score: h,
                cost: 0,
                cell: s as u32,
            }));
        }
        let ep = job.epoch;
        let t = idx_of(job.to, w) as u32;
        let slice = slice.max(1);
        let mut n = 0u32;
        while n < slice {
            let Some(Reverse(node)) = self.heap.pop() else {
                job.state = JobState::Done;
                return Poll::No;
            };
            let c = node.cell as usize;
            if self.stamp[c] != ep || node.cost != self.g[c] {
                continue; // 懒删除过期条目
            }
            if node.cell == t {
                job.state = JobState::Done;
                self.last_cost = node.cost;
                return Poll::Found(self.retrace(job));
            }
            if job.expanded >= job.budget {
                // 保留节点，允许调度器提高 budget 后续跑
                self.heap.push(Reverse(node));
                return Poll::Unknown;
            }
            let cur = cell_from(c, w, job.layer);
            if cancel(cur) {
                job.state = JobState::Done;
                return Poll::Cancelled;
            }
            job.expanded += 1;
            n += 1;
            let cost = node.cost;
            let (cx, cy) = (cur.x as i32, cur.y as i32);
            for &(dx, dy) in dirs(job.mode) {
                let nx = cx + dx;
                let ny = cy + dy;
                if nx < 0 || ny < 0 || nx >= self.w as i32 || ny >= self.h as i32 {
                    continue;
                }
                let nb = Cell {
                    x: nx as u16,
                    y: ny as u16,
                    layer: job.layer as u8,
                };
                let Some(st) = grid.step(cur, nb, job.layer, &p) else {
                    continue;
                };
                let ng = cost.saturating_add(st);
                let ni = (ny as usize) * (w as usize) + (nx as usize);
                if self.stamp[ni] == ep && self.g[ni] <= ng {
                    continue;
                }
                self.g[ni] = ng;
                self.parent[ni] = c as u32;
                self.stamp[ni] = ep;
                self.pushes += 1;
                self.heap.push(Reverse(Node {
                    score: ng.saturating_add(octile(
                        nx as u32,
                        ny as u32,
                        job.to.x as u32,
                        job.to.y as u32,
                    )),
                    cost: ng,
                    cell: ni as u32,
                }));
            }
        }
        Poll::Pending
    }
}

// ---------------------------------------------------------------------------
// SparseJob：每 job 自有稀疏状态（可交错 poll）
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Entry {
    cell: u32,
    g: u32,
    parent: u32,
}

#[inline(always)]
fn hash_cell(cell: u32) -> u32 {
    let mut x = cell.wrapping_mul(0x9E37_79B1);
    x ^= x >> 16;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^ (x >> 13)
}

pub struct SparseJob {
    pub job: AStarJob,
    table: Vec<u32>, // 0 = 空；否则 entry 下标 + 1
    entries: Vec<Entry>,
    heap: BinaryHeap<Reverse<Node>>,
    pub pushed: u64,
    pub last_cost: u32,
}

impl SparseJob {
    pub fn new(from: Cell, to: Cell, layer: Layer, profile: u8, budget: u32) -> Self {
        SparseJob {
            job: AStarJob::new(from, to, layer, profile, budget),
            table: vec![0u32; 64],
            entries: Vec::with_capacity(64),
            heap: BinaryHeap::with_capacity(256),
            pushed: 0,
            last_cost: 0,
        }
    }

    pub fn mem_bytes(&self) -> usize {
        self.table.capacity() * 4
            + self.entries.capacity() * std::mem::size_of::<Entry>()
            + self.heap.capacity() * std::mem::size_of::<Reverse<Node>>()
    }

    #[inline(always)]
    fn get(&self, cell: u32) -> Option<u32> {
        let mask = self.table.len() - 1;
        let mut i = (hash_cell(cell) as usize) & mask;
        loop {
            let v = self.table[i];
            if v == 0 {
                return None;
            }
            let e = v - 1;
            if self.entries[e as usize].cell == cell {
                return Some(e);
            }
            i = (i + 1) & mask;
        }
    }

    fn grow(&mut self) {
        let new_len = self.table.len() * 2;
        let mut new_table = vec![0u32; new_len];
        let mask = new_len - 1;
        for (e, ent) in self.entries.iter().enumerate() {
            let mut i = (hash_cell(ent.cell) as usize) & mask;
            while new_table[i] != 0 {
                i = (i + 1) & mask;
            }
            new_table[i] = e as u32 + 1;
        }
        self.table = new_table;
    }

    #[inline(always)]
    fn get_or_insert(&mut self, cell: u32, g: u32, parent: u32) -> u32 {
        if (self.entries.len() + 1) * 10 >= self.table.len() * 7 {
            self.grow();
        }
        let mask = self.table.len() - 1;
        let mut i = (hash_cell(cell) as usize) & mask;
        loop {
            let v = self.table[i];
            if v == 0 {
                let e = self.entries.len() as u32;
                self.entries.push(Entry { cell, g, parent });
                self.table[i] = e + 1;
                return e;
            }
            let e = v - 1;
            if self.entries[e as usize].cell == cell {
                return e;
            }
            i = (i + 1) & mask;
        }
    }

    fn retrace(&self, w: u32) -> Vec<Cell> {
        let s = idx_of(self.job.from, w) as u32;
        let mut cur = idx_of(self.job.to, w) as u32;
        let mut path = Vec::with_capacity(64);
        loop {
            path.push(cell_from(cur as usize, w, self.job.layer));
            if cur == s {
                break;
            }
            let Some(ei) = self.get(cur) else { break };
            let p = self.entries[ei as usize].parent;
            if p == cur {
                break;
            }
            cur = p;
        }
        path.reverse();
        path
    }

    pub fn poll(
        &mut self,
        grid: &impl PassGrid,
        slice: u32,
        cancel: &impl Fn(Cell) -> bool,
    ) -> Poll {
        let (w, h) = grid.size();
        let job_from = self.job.from;
        let job_to = self.job.to;
        let layer = self.job.layer;
        let p = grid.profile(self.job.profile);
        if self.job.state == JobState::New {
            if grid.stand(job_from, layer, &p).is_none() || grid.stand(job_to, layer, &p).is_none()
            {
                self.job.state = JobState::Done;
                return Poll::No;
            }
            if job_from == job_to {
                self.job.state = JobState::Done;
                self.last_cost = 0;
                return Poll::Found(vec![job_from]);
            }
            if let Some(st) = grid.step(job_from, job_to, layer, &p) {
                self.job.state = JobState::Done;
                self.last_cost = st;
                return Poll::Found(vec![job_from, job_to]);
            }
            self.job.state = JobState::Open;
            self.job.expanded = 0;
            self.heap.clear();
            let s = idx_of(job_from, w) as u32;
            let _ = self.get_or_insert(s, 0, s);
            let hval = octile(
                job_from.x as u32,
                job_from.y as u32,
                job_to.x as u32,
                job_to.y as u32,
            );
            self.heap.push(Reverse(Node {
                score: hval,
                cost: 0,
                cell: s,
            }));
        }
        let t = idx_of(job_to, w) as u32;
        let slice = slice.max(1);
        let mut n = 0u32;
        let mode = self.job.mode;
        while n < slice {
            let Some(Reverse(node)) = self.heap.pop() else {
                self.job.state = JobState::Done;
                return Poll::No;
            };
            let Some(ei) = self.get(node.cell) else {
                continue;
            };
            let ent = self.entries[ei as usize];
            if ent.g != node.cost {
                continue; // 懒删除
            }
            if node.cell == t {
                self.job.state = JobState::Done;
                self.last_cost = node.cost;
                return Poll::Found(self.retrace(w));
            }
            if self.job.expanded >= self.job.budget {
                self.heap.push(Reverse(node));
                return Poll::Unknown;
            }
            let cur = cell_from(node.cell as usize, w, layer);
            if cancel(cur) {
                self.job.state = JobState::Done;
                return Poll::Cancelled;
            }
            self.job.expanded += 1;
            n += 1;
            let cost = node.cost;
            let (cx, cy) = (cur.x as i32, cur.y as i32);
            for &(dx, dy) in dirs(mode) {
                let nx = cx + dx;
                let ny = cy + dy;
                if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                    continue;
                }
                let nb = Cell {
                    x: nx as u16,
                    y: ny as u16,
                    layer: layer as u8,
                };
                let Some(st) = grid.step(cur, nb, layer, &p) else {
                    continue;
                };
                let ng = cost.saturating_add(st);
                let ni = ((ny as usize) * (w as usize) + (nx as usize)) as u32;
                match self.get(ni) {
                    Some(e) => {
                        if self.entries[e as usize].g <= ng {
                            continue;
                        }
                        self.entries[e as usize].g = ng;
                        self.entries[e as usize].parent = node.cell;
                    }
                    None => {
                        self.get_or_insert(ni, ng, node.cell);
                    }
                }
                self.pushed += 1;
                self.heap.push(Reverse(Node {
                    score: ng.saturating_add(octile(
                        nx as u32,
                        ny as u32,
                        job_to.x as u32,
                        job_to.y as u32,
                    )),
                    cost: ng,
                    cell: ni,
                }));
            }
        }
        Poll::Pending
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::RectGrid;
    use crate::rng::SplitMix64;
    use std::cmp::Reverse as Rev;
    use std::collections::BinaryHeap;

    fn reference_dijkstra(g: &RectGrid, from: Cell, to: Cell) -> Option<u32> {
        let (w, h) = (g.w, g.h);
        let p = g.profile(0);
        let n = (w * h) as usize;
        let mut dist = vec![u32::MAX; n];
        let mut heap: BinaryHeap<Rev<(u32, u32)>> = BinaryHeap::new();
        let s = idx_of(from, w);
        let t = idx_of(to, w);
        dist[s] = 0;
        heap.push(Rev((0, s as u32)));
        while let Some(Rev((d, ci))) = heap.pop() {
            let c = ci as usize;
            if d != dist[c] {
                continue;
            }
            if c == t {
                return Some(d);
            }
            let cur = cell_from(c, w, Layer::Ground);
            for &(dx, dy) in &DIR8 {
                let nx = cur.x as i32 + dx;
                let ny = cur.y as i32 + dy;
                if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                    continue;
                }
                let nb = Cell::new(nx as u16, ny as u16);
                if let Some(st) = g.step(cur, nb, Layer::Ground, &p) {
                    let ni = idx_of(nb, w);
                    let nd = d + st;
                    if nd < dist[ni] {
                        dist[ni] = nd;
                        heap.push(Rev((nd, ni as u32)));
                    }
                }
            }
        }
        None
    }

    fn run_dense(g: &RectGrid, astar: &mut DenseAStar, job: &mut AStarJob, slice: u32) -> Poll {
        loop {
            match astar.poll(job, g, slice, &|_| false) {
                Poll::Pending => continue,
                other => return other,
            }
        }
    }

    fn run_sparse(g: &RectGrid, job: &mut SparseJob, slice: u32) -> Poll {
        loop {
            match job.poll(g, slice, &|_| false) {
                Poll::Pending => continue,
                other => return other,
            }
        }
    }

    #[test]
    fn astar_slice_invariance_and_optimality() {
        let g = RectGrid::generate(128, 128, 99, 200);
        let mut rng = SplitMix64::new(1234);
        let mut dense = DenseAStar::new(g.w, g.h);
        let mut checked = 0;
        let mut paths = Vec::new();
        for _ in 0..60 {
            let mut pick_free = |rng: &mut SplitMix64| loop {
                let x = rng.below(g.w);
                let y = rng.below(g.h);
                if g.is_passable(x, y) {
                    break Cell::new(x as u16, y as u16);
                }
            };
            let from = pick_free(&mut rng);
            let to = pick_free(&mut rng);
            let mut job = AStarJob::new(from, to, Layer::Ground, 0, 2048);
            let res = run_dense(&g, &mut dense, &mut job, 64);
            let exp64 = job.expanded;
            // 不同切片参数必须得到相同路径/代价/扩展数
            for &slice in &[1u32, 7, 384, 100000] {
                let mut j2 = AStarJob::new(from, to, Layer::Ground, 0, 2048);
                let r2 = run_dense(&g, &mut dense, &mut j2, slice);
                assert_eq!(format!("{res:?}"), format!("{r2:?}"), "slice={slice}");
                assert_eq!(exp64, j2.expanded);
            }
            // 稀疏后端必须与密集后端逐字段一致
            let mut sj = SparseJob::new(from, to, Layer::Ground, 0, 2048);
            let sr = run_sparse(&g, &mut sj, 64);
            assert_eq!(format!("{res:?}"), format!("{sr:?}"));
            assert_eq!(exp64, sj.job.expanded);
            if let Poll::Found(path) = &res {
                // 路径合法：首尾正确、相邻 step 可走、总代价 == last_cost == Dijkstra 最优
                assert_eq!(path[0], from);
                assert_eq!(*path.last().unwrap(), to);
                let p = g.profile(0);
                let mut cost = 0u32;
                for w in path.windows(2) {
                    cost += g.step(w[0], w[1], Layer::Ground, &p).expect("illegal step");
                }
                assert_eq!(cost, dense.last_cost);
                assert_eq!(cost, sj.last_cost);
                assert_eq!(Some(cost), reference_dijkstra(&g, from, to));
                checked += 1;
            }
            paths.push((from, to, exp64, matches!(res, Poll::Found(_))));
        }
        assert!(checked > 10, "too few found paths: {checked}");
        // 相同输入二次运行（新 scratch）逐字节一致
        let mut d2 = DenseAStar::new(g.w, g.h);
        for (from, to, exp, _) in paths {
            let mut job = AStarJob::new(from, to, Layer::Ground, 0, 2048);
            let _ = run_dense(&g, &mut d2, &mut job, 64);
            assert_eq!(job.expanded, exp);
        }
    }

    #[test]
    fn astar_budget_unknown_then_extend() {
        let g = RectGrid::generate(256, 256, 5, 200);
        let (comp, main, _) = crate::grid::components_4(&g);
        let mut rng = SplitMix64::new(77);
        let mut dense = DenseAStar::new(g.w, g.h);
        // 找一条足够长的长距查询
        let mut found_long = false;
        for _ in 0..200 {
            let x1 = rng.below(g.w);
            let y1 = rng.below(g.h);
            let x2 = rng.below(g.w);
            let y2 = rng.below(g.h);
            let i1 = g.idx(x1, y1);
            let i2 = g.idx(x2, y2);
            if g.cost[i1] == 0 || g.cost[i2] == 0 || comp[i1] != comp[i2] || comp[i1] != main {
                continue;
            }
            let oct = octile(x1, y1, x2, y2);
            if !(1500..=2200).contains(&oct) {
                continue;
            }
            let from = Cell::new(x1 as u16, y1 as u16);
            let to = Cell::new(x2 as u16, y2 as u16);
            let mut job = AStarJob::new(from, to, Layer::Ground, 0, 384);
            let r1 = run_dense(&g, &mut dense, &mut job, 64);
            if r1 == Poll::Unknown {
                assert_eq!(job.expanded, 384);
                job.budget = 2048;
                let r2 = run_dense(&g, &mut dense, &mut job, 64);
                if let Poll::Found(path) = &r2 {
                    assert_eq!(path[0], from);
                    assert_eq!(*path.last().unwrap(), to);
                }
                assert!(job.expanded <= 2048);
                found_long = true;
                break;
            }
        }
        assert!(found_long, "expected a long query to exhaust budget 384");
    }

    #[test]
    fn astar_four_neighbor_legal_and_not_cheaper() {
        let g = RectGrid::generate(96, 96, 3, 150);
        let mut rng = SplitMix64::new(555);
        let mut dense = DenseAStar::new(g.w, g.h);
        let mut cmp = 0;
        for _ in 0..80 {
            let x1 = rng.below(g.w);
            let y1 = rng.below(g.h);
            let x2 = rng.below(g.w);
            let y2 = rng.below(g.h);
            if !g.is_passable(x1, y1) || !g.is_passable(x2, y2) {
                continue;
            }
            let from = Cell::new(x1 as u16, y1 as u16);
            let to = Cell::new(x2 as u16, y2 as u16);
            let mut j8 = AStarJob::new(from, to, Layer::Ground, 0, 4096);
            let r8 = run_dense(&g, &mut dense, &mut j8, 256);
            let c8 = dense.last_cost;
            let mut j4 =
                AStarJob::new(from, to, Layer::Ground, 0, 4096).with_mode(NeighborMode::Four);
            let r4 = run_dense(&g, &mut dense, &mut j4, 256);
            if let (Poll::Found(p8), Poll::Found(p4)) = (&r8, &r4) {
                let p = g.profile(0);
                for w in p4.windows(2) {
                    assert!(w[0].x == w[1].x || w[0].y == w[1].y, "4-neighbor diag step");
                    g.step(w[0], w[1], Layer::Ground, &p)
                        .expect("illegal 4-neighbor step");
                }
                assert!(dense.last_cost >= c8);
                cmp += 1;
            }
        }
        assert!(cmp > 5);
    }
}
