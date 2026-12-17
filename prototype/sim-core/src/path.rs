//! 寻路微基准：256×256 网格（20% 障碍）上
//!   - A*（二叉堆 BinaryHeap + 懒删除 + 时间戳）+ octile 启发 + 10/14 代价 + 不穿角
//!   - 流场：单目标全图 8 邻域 BFS（不穿角），反向 next 指针回溯路径
//! 各 1000 次查询，记录耗时、路径长度、扩展节点数，并互相/独立校验。

use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::time::Instant;

use crate::rng::Pcg32;
use crate::util::{fmt_ms, fmt_ns_per, stats};

pub const W: usize = 256;
pub const H: usize = 256;
const NCELL: usize = W * H;
const DIR8: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];
const C_STRAIGHT: u32 = 10;
const C_DIAG: u32 = 14;

#[inline(always)]
fn octile(a: usize, b: usize) -> u32 {
    let (ax, ay) = ((a % W) as i32, (a / W) as i32);
    let (bx, by) = ((b % W) as i32, (b / W) as i32);
    let dx = (ax - bx).unsigned_abs();
    let dy = (ay - by).unsigned_abs();
    10 * dx.max(dy) + 4 * dx.min(dy)
}

pub struct PathGrid {
    pub blocked: Vec<bool>,
    pub comp: Vec<u32>,
    pub main_comp: u32,
    pub main_cells: Vec<usize>,
}

impl PathGrid {
    pub fn generate(seed: u64, obstacle_permille: u32) -> Self {
        let mut rng = Pcg32::new(seed, 0xB10C_C0DE);
        let blocked: Vec<bool> = (0..NCELL).map(|_| rng.below(1000) < obstacle_permille).collect();
        // 4 邻域连通分量（与“不穿角”的 8 邻域可达性等价）
        let mut comp = vec![u32::MAX; NCELL];
        let mut best = (0u32, 0usize);
        let mut queue = Vec::with_capacity(NCELL);
        let mut ncomp = 0u32;
        for start in 0..NCELL {
            if blocked[start] || comp[start] != u32::MAX {
                continue;
            }
            comp[start] = ncomp;
            queue.clear();
            queue.push(start as u32);
            let mut head = 0;
            while head < queue.len() {
                let c = queue[head] as usize;
                head += 1;
                let x = c % W;
                let y = c / W;
                let nb = [
                    if x + 1 < W { Some(c + 1) } else { None },
                    if x > 0 { Some(c - 1) } else { None },
                    if y + 1 < H { Some(c + W) } else { None },
                    if y > 0 { Some(c - W) } else { None },
                ];
                for n in nb.into_iter().flatten() {
                    if !blocked[n] && comp[n] == u32::MAX {
                        comp[n] = ncomp;
                        queue.push(n as u32);
                    }
                }
            }
            if queue.len() > best.1 {
                best = (ncomp, queue.len());
            }
            ncomp += 1;
        }
        let main_cells: Vec<usize> = (0..NCELL).filter(|&i| comp[i] == best.0).collect();
        PathGrid {
            blocked,
            comp,
            main_comp: best.0,
            main_cells,
        }
    }

    #[inline(always)]
    pub fn free(&self, i: usize) -> bool {
        !self.blocked[i]
    }
}

// ---------------------------------------------------------------------------
// A*
// ---------------------------------------------------------------------------

#[derive(Copy, Clone, Eq, PartialEq)]
struct Node {
    f: u32,
    g: u32,
    cell: u32,
}
impl Ord for Node {
    fn cmp(&self, o: &Self) -> Ordering {
        // Reverse 包裹后在最大堆中：f 小者优先；同 f 时 g 大者（更深）优先；再按 cell 升序
        self.f
            .cmp(&o.f)
            .then(o.g.cmp(&self.g))
            .then(self.cell.cmp(&o.cell))
    }
}
impl PartialOrd for Node {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

pub struct AStarResult {
    pub found: bool,
    pub path: Vec<u32>,
    pub cost: u32,
    pub expanded: u32,
}

pub struct AStar {
    g: Vec<u32>,
    parent: Vec<u32>,
    stamp: Vec<u32>,
    epoch: u32,
    heap: BinaryHeap<std::cmp::Reverse<Node>>,
}

impl AStar {
    pub fn new() -> Self {
        AStar {
            g: vec![0; NCELL],
            parent: vec![0; NCELL],
            stamp: vec![0; NCELL],
            epoch: 0,
            heap: BinaryHeap::with_capacity(8192),
        }
    }

    pub fn search(&mut self, grid: &PathGrid, start: usize, goal: usize) -> AStarResult {
        if !grid.free(start) || !grid.free(goal) {
            return AStarResult {
                found: false,
                path: Vec::new(),
                cost: 0,
                expanded: 0,
            };
        }
        self.epoch = self.epoch.wrapping_add(1);
        if self.epoch == 0 {
            self.stamp.fill(0);
            self.epoch = 1;
        }
        let ep = self.epoch;
        self.heap.clear();
        self.g[start] = 0;
        self.parent[start] = start as u32;
        self.stamp[start] = ep;
        self.heap.push(std::cmp::Reverse(Node {
            f: octile(start, goal),
            g: 0,
            cell: start as u32,
        }));
        let mut expanded = 0u32;
        while let Some(std::cmp::Reverse(node)) = self.heap.pop() {
            let c = node.cell as usize;
            if self.stamp[c] != ep || node.g != self.g[c] {
                continue; // 懒删除过期条目
            }
            if c == goal {
                let mut path = Vec::with_capacity(64);
                let mut cur = c;
                loop {
                    path.push(cur as u32);
                    if cur == start {
                        break;
                    }
                    cur = self.parent[cur] as usize;
                }
                path.reverse();
                return AStarResult {
                    found: true,
                    path,
                    cost: node.g,
                    expanded,
                };
            }
            expanded += 1;
            let cx = (c % W) as i32;
            let cy = (c / W) as i32;
            for &(dx, dy) in DIR8.iter() {
                let nx = cx + dx;
                let ny = cy + dy;
                if nx < 0 || ny < 0 || nx >= W as i32 || ny >= H as i32 {
                    continue;
                }
                let ni = ny as usize * W + nx as usize;
                if grid.blocked[ni] {
                    continue;
                }
                let diag = dx != 0 && dy != 0;
                if diag {
                    // 不穿角：两条正交邻格都必须可走
                    if grid.blocked[cy as usize * W + nx as usize]
                        || grid.blocked[ny as usize * W + cx as usize]
                    {
                        continue;
                    }
                }
                let ng = node.g + if diag { C_DIAG } else { C_STRAIGHT };
                if self.stamp[ni] == ep && self.g[ni] <= ng {
                    continue;
                }
                self.g[ni] = ng;
                self.parent[ni] = c as u32;
                self.stamp[ni] = ep;
                self.heap.push(std::cmp::Reverse(Node {
                    f: ng + octile(ni, goal),
                    g: ng,
                    cell: ni as u32,
                }));
            }
        }
        AStarResult {
            found: false,
            path: Vec::new(),
            cost: 0,
            expanded,
        }
    }
}

fn validate_path(grid: &PathGrid, path: &[u32], cost: u32) {
    assert!(!path.is_empty(), "空路径");
    let mut total = 0u32;
    for w in path.windows(2) {
        let (a, b) = (w[0] as usize, w[1] as usize);
        assert!(grid.free(a) && grid.free(b), "路径经过障碍");
        let ax = (a % W) as i32;
        let ay = (a / W) as i32;
        let bx = (b % W) as i32;
        let by = (b / W) as i32;
        let (dx, dy) = ((bx - ax).abs(), (by - ay).abs());
        assert!(dx <= 1 && dy <= 1 && dx + dy > 0, "路径不连续");
        if dx == 1 && dy == 1 {
            assert!(
                grid.free(ay as usize * W + bx as usize) && grid.free(by as usize * W + ax as usize),
                "路径穿角"
            );
            total += C_DIAG;
        } else {
            total += C_STRAIGHT;
        }
    }
    assert_eq!(total, cost, "路径代价不等于 A* 报告代价");
}

// ---------------------------------------------------------------------------
// 流场：单目标全图 8 邻域 BFS（不穿角）
// ---------------------------------------------------------------------------

pub struct FlowField {
    pub dist: Vec<u32>,
    pub next: Vec<u8>, // 255 = 不可达/目标
    pub queue: Vec<u32>,
    pub goal: usize,
    pub reached: u32,
}

impl FlowField {
    pub fn new() -> Self {
        FlowField {
            dist: vec![u32::MAX; NCELL],
            next: vec![255; NCELL],
            queue: Vec::with_capacity(NCELL),
            goal: 0,
            reached: 0,
        }
    }

    pub fn build(&mut self, grid: &PathGrid, goal: usize) -> u32 {
        self.dist.fill(u32::MAX);
        self.next.fill(255);
        self.queue.clear();
        self.goal = goal;
        self.dist[goal] = 0;
        self.queue.push(goal as u32);
        let mut head = 0usize;
        while head < self.queue.len() {
            let c = self.queue[head] as usize;
            head += 1;
            let cx = (c % W) as i32;
            let cy = (c / W) as i32;
            let nd = self.dist[c] + 1;
            for (di, &(dx, dy)) in DIR8.iter().enumerate() {
                let nx = cx + dx;
                let ny = cy + dy;
                if nx < 0 || ny < 0 || nx >= W as i32 || ny >= H as i32 {
                    continue;
                }
                let ni = ny as usize * W + nx as usize;
                if grid.blocked[ni] || self.dist[ni] != u32::MAX {
                    continue;
                }
                if dx != 0 && dy != 0 {
                    if grid.blocked[cy as usize * W + nx as usize]
                        || grid.blocked[ny as usize * W + cx as usize]
                    {
                        continue;
                    }
                }
                self.dist[ni] = nd;
                self.next[ni] = ((di + 4) & 7) as u8; // ni → c 的方向
                self.queue.push(ni as u32);
            }
        }
        self.reached = self.queue.len() as u32;
        self.reached
    }

    /// 从 start 沿 next 指针走到目标，返回步数（边数）。
    pub fn trace(&self, grid: &PathGrid, start: usize) -> Option<u32> {
        let d = self.dist[start];
        if d == u32::MAX {
            return None;
        }
        let mut cur = start;
        let mut steps = 0u32;
        while cur != self.goal {
            let k = self.next[cur];
            if k == 255 {
                return None;
            }
            let (dx, dy) = DIR8[k as usize];
            let nx = (cur % W) as i32 + dx;
            let ny = (cur / W) as i32 + dy;
            if nx < 0 || ny < 0 || nx >= W as i32 || ny >= H as i32 {
                return None;
            }
            let ni = ny as usize * W + nx as usize;
            if !grid.free(ni) {
                return None;
            }
            cur = ni;
            steps += 1;
            if steps > NCELL as u32 {
                return None;
            }
        }
        Some(steps)
    }
}

fn gen_pairs(grid: &PathGrid, seed: u64, n: usize, min_steps: u32, max_steps: u32) -> Vec<(usize, usize)> {
    let mut rng = Pcg32::new(seed, 0x0042);
    let mut pairs = Vec::with_capacity(n);
    let mut att = 0u32;
    while pairs.len() < n {
        att += 1;
        let a = grid.main_cells[rng.below(grid.main_cells.len() as u32) as usize];
        let b = grid.main_cells[rng.below(grid.main_cells.len() as u32) as usize];
        let d = octile(a, b) / 10;
        if d >= min_steps && d <= max_steps {
            pairs.push((a, b));
        }
    }
    pairs
}

fn run_astar_set(grid: &PathGrid, pairs: &[(usize, usize)], label: &str) -> f64 {
    let n = pairs.len();
    let mut astar = AStar::new();
    for &(s, g) in &pairs[..100.min(n)] {
        let r = astar.search(grid, s, g);
        assert!(r.found);
        validate_path(grid, &r.path, r.cost);
    }
    let mut ns = Vec::with_capacity(n);
    let mut steps = Vec::with_capacity(n);
    let mut exp = Vec::with_capacity(n);
    let mut cost = Vec::with_capacity(n);
    for &(s, g) in pairs {
        let t0 = Instant::now();
        let r = astar.search(grid, s, g);
        ns.push(t0.elapsed().as_secs_f64() * 1e9);
        assert!(r.found, "A* 未找到路径");
        validate_path(grid, &r.path, r.cost);
        steps.push((r.path.len() - 1) as f64);
        exp.push(r.expanded as f64);
        cost.push(r.cost as f64);
    }
    let total: f64 = ns.iter().sum();
    let (med, p95, max, mean) = stats(&ns);
    let (emed, ep95, emax, emean) = stats(&exp);
    let over384 = exp.iter().filter(|&&e| e > 384.0).count();
    let over2048 = exp.iter().filter(|&&e| e > 2048.0).count();
    let mean_steps = steps.iter().sum::<f64>() / n as f64;
    println!(
        "[path] A* {label}: 合计={} | 每次 median={} p95={} max={} mean={} | 路径均值 {:.1} 步 (代价 {:.1}) | 扩展 median={:.0} p95={:.0} max={:.0} mean={:.0} | 超 384: {over384}/{n}, 超 2048: {over2048}/{n}",
        fmt_ms(total),
        fmt_ms(med),
        fmt_ms(p95),
        fmt_ms(max),
        fmt_ms(mean),
        mean_steps,
        cost.iter().sum::<f64>() / n as f64,
        emed,
        ep95,
        emax,
        emean
    );
    mean_steps
}

pub fn run() {
    let grid = PathGrid::generate(3271, 200);
    let blocked = grid.blocked.iter().filter(|&&b| b).count();
    println!(
        "[path] 256x256 网格: 障碍 {}/{} = {:.1}%, 最大连通分量 {}/{} 格",
        blocked,
        NCELL,
        100.0 * blocked as f64 / NCELL as f64,
        grid.main_cells.len(),
        NCELL
    );

    // 查询集 1：长距离 1000 对（同一最大分量内、octile 距离 >= 48 步）
    let pairs = gen_pairs(&grid, 0x3271 ^ 0x9A7, 1000, 48, u32::MAX);
    let dists: Vec<f64> = pairs.iter().map(|&(a, b)| octile(a, b) as f64 / 10.0).collect();
    println!(
        "[path] 查询集(长): 1000 对 (最大分量内随机, octile 距离≥48): 平均 {:.1} 格, 中位 {:.1}, 最大 {:.1}",
        dists.iter().sum::<f64>() / 1000.0,
        stats(&dists).0,
        dists.iter().cloned().fold(0.0, f64::max)
    );
    let astar_mean_steps = run_astar_set(&grid, &pairs, "(长距离, 1000 次)");

    // 查询集 2：短距离 1000 对（octile 距离 8..32 步，对应“局部 A* 走短线”）
    let short_pairs = gen_pairs(&grid, 0x3271 ^ 0x51A, 1000, 8, 32);
    let sd: Vec<f64> = short_pairs.iter().map(|&(a, b)| octile(a, b) as f64 / 10.0).collect();
    println!(
        "[path] 查询集(短): 1000 对 (octile 距离 8..32): 平均 {:.1} 格, 中位 {:.1}, 最大 {:.1}",
        sd.iter().sum::<f64>() / 1000.0,
        stats(&sd).0,
        sd.iter().cloned().fold(0.0, f64::max)
    );
    run_astar_set(&grid, &short_pairs, "(短距离, 1000 次)");

    // ---- 流场：1000 次独立目标（每次建场 + 回溯） ----
    let mut ff = FlowField::new();
    let mut build_ns = Vec::with_capacity(1000);
    let mut trace_ns = Vec::with_capacity(1000);
    let mut flow_steps = Vec::with_capacity(1000);
    let mut flow_reached = Vec::with_capacity(1000);
    let mut flow_total = 0.0f64;
    for &(s, g) in &pairs {
        let t0 = Instant::now();
        ff.build(&grid, g);
        let t1 = Instant::now();
        let st = ff.trace(&grid, s).expect("流场不可达");
        let t2 = Instant::now();
        assert_eq!(st, ff.dist[s], "BFS 步数不一致");
        flow_total += (t2 - t0).as_secs_f64() * 1e9;
        build_ns.push((t1 - t0).as_secs_f64() * 1e9);
        trace_ns.push((t2 - t1).as_secs_f64() * 1e9);
        flow_steps.push(st as f64);
        flow_reached.push(ff.reached as f64);
    }
    let (med_b, p95_b, max_b, mean_b) = stats(&build_ns);
    let (med_t, p95_t, _, mean_t) = stats(&trace_ns);
    println!(
        "[path] 流场 1000 个独立目标 (256² 全图 BFS 建场 + 路径回溯): 合计={} | 建场 median={} p95={} max={} mean={} | 回溯 median={} p95={} mean={} | 平均展开/访问 {:.0} 格",
        fmt_ms(flow_total),
        fmt_ms(med_b),
        fmt_ms(p95_b),
        fmt_ms(max_b),
        fmt_ms(mean_b),
        fmt_ms(med_t),
        fmt_ms(p95_t),
        fmt_ms(mean_t),
        flow_reached.iter().sum::<f64>() / 1000.0
    );
    println!(
        "[path] 流场路径: 平均 {:.1} 步, 中位 {:.1} 步 (与 A* 平均步数差 {:.1})",
        flow_steps.iter().sum::<f64>() / 1000.0,
        stats(&flow_steps).0,
        flow_steps.iter().sum::<f64>() / 1000.0 - astar_mean_steps
    );

    // ---- 共享目标：1 次建场 + 1000 次回溯（同一目标，随机起点） ----
    let goal = pairs[0].1;
    ff.build(&grid, goal);
    let mut shared_ns = Vec::with_capacity(1000);
    let mut shared_steps = 0f64;
    for i in 0..1000 {
        let s = grid.main_cells[(i * 7919 + 13) % grid.main_cells.len()];
        if s == goal {
            continue;
        }
        let t0 = Instant::now();
        let st = ff.trace(&grid, s).expect("共享目标流场不可达");
        shared_ns.push(t0.elapsed().as_secs_f64() * 1e9);
        shared_steps += st as f64;
    }
    let (med_s, p95_s, _, mean_s) = stats(&shared_ns);
    println!(
        "[path] 流场共享目标 (1 次建场 + {} 次回溯): 回溯 median={} p95={} mean={} | 平均 {:.1} 步 | 摊薄后每查询 ≈ {} + {}",
        shared_ns.len(),
        fmt_ms(med_s),
        fmt_ms(p95_s),
        fmt_ms(mean_s),
        shared_steps / shared_ns.len() as f64,
        fmt_ms(med_b),
        fmt_ns_per(med_s / 1.0)
    );

    // 交叉校验：A* 与流场都能到达；流场覆盖最大分量的全部格
    assert_eq!(ff.reached as usize, grid.main_cells.len(), "BFS 可达集应等于最大连通分量");
    println!("[path] 校验: 1000 条 A* 路径全部合法且代价自洽; 流场 BFS 可达集 == 最大连通分量 ({} 格). PASS", ff.reached);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn astar_and_flow_consistent() {
        let grid = PathGrid::generate(123, 200);
        let mut astar = AStar::new();
        let mut ff = FlowField::new();
        let mut rng = Pcg32::new(9, 9);
        for _ in 0..50 {
            let s = grid.main_cells[rng.below(grid.main_cells.len() as u32) as usize];
            let g = grid.main_cells[rng.below(grid.main_cells.len() as u32) as usize];
            let r = astar.search(&grid, s, g);
            assert!(r.found);
            validate_path(&grid, &r.path, r.cost);
            ff.build(&grid, g);
            let st = ff.trace(&grid, s).unwrap();
            assert_eq!(st, ff.dist[s]);
            assert!(st as usize + 1 <= r.path.len(), "BFS 步数不应多于 A* 步数");
        }
    }
}
