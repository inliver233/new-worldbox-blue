//! 空间哈希（均匀网格 + FxHashMap）动态插入/删除/移动/半径查询 vs 朴素 O(N²)。
//! 10 万点，世界 1024×1024，格边长 16（64×64 格）。

use std::hint::black_box;
use std::time::Instant;

use rustc_hash::FxHashMap;

use crate::rng::Pcg32;
use crate::util::{fmt_ms, fmt_ns_per, stats};

const WORLD: f32 = 1024.0;
const N: u32 = 100_000;
const CELL: f32 = 16.0;
const COLS: i32 = 64;
const ROWS: i32 = 64;
const DEAD: u64 = u64::MAX;

#[inline(always)]
fn key(cx: i32, cy: i32) -> u64 {
    ((cy as u32 as u64) << 32) | (cx as u32 as u64)
}

pub struct SpatialHash {
    inv: f32,
    buckets: FxHashMap<u64, Vec<u32>>,
    pos: Vec<(f32, f32)>,
    cell_of: Vec<u64>,
    pub probes: u64,
}

impl SpatialHash {
    pub fn new(cap: usize) -> Self {
        SpatialHash {
            inv: 1.0 / CELL,
            buckets: FxHashMap::with_capacity_and_hasher(cap, Default::default()),
            pos: vec![(0.0, 0.0); cap],
            cell_of: vec![DEAD; cap],
            probes: 0,
        }
    }

    #[inline(always)]
    fn cell_coords(&self, x: f32, y: f32) -> (i32, i32) {
        let cx = ((x * self.inv) as i32).clamp(0, COLS - 1);
        let cy = ((y * self.inv) as i32).clamp(0, ROWS - 1);
        (cx, cy)
    }

    #[inline]
    pub fn insert(&mut self, id: u32, x: f32, y: f32) {
        let (cx, cy) = self.cell_coords(x, y);
        let k = key(cx, cy);
        self.pos[id as usize] = (x, y);
        self.cell_of[id as usize] = k;
        self.buckets.entry(k).or_insert_with(|| Vec::with_capacity(8)).push(id);
    }

    #[inline]
    pub fn remove(&mut self, id: u32) {
        let k = self.cell_of[id as usize];
        if k == DEAD {
            return;
        }
        self.cell_of[id as usize] = DEAD;
        let mut empty = false;
        if let Some(v) = self.buckets.get_mut(&k) {
            if let Some(p) = v.iter().position(|&e| e == id) {
                v.swap_remove(p);
            }
            empty = v.is_empty();
        }
        if empty {
            self.buckets.remove(&k);
        }
    }

    #[inline]
    pub fn move_to(&mut self, id: u32, x: f32, y: f32) {
        self.remove(id);
        self.insert(id, x, y);
    }

    #[inline]
    pub fn is_alive(&self, id: u32) -> bool {
        self.cell_of[id as usize] != DEAD
    }

    /// 半径查询（闭区间，平方距离比较），结果写入 `out`（不保证有序）。
    pub fn query(&mut self, x: f32, y: f32, r: f32, out: &mut Vec<u32>) {
        out.clear();
        let r2 = r * r;
        let inv = self.inv;
        let x0 = (((x - r) * inv).floor() as i32).clamp(0, COLS - 1);
        let x1 = (((x + r) * inv).floor() as i32).clamp(0, COLS - 1);
        let y0 = (((y - r) * inv).floor() as i32).clamp(0, ROWS - 1);
        let y1 = (((y + r) * inv).floor() as i32).clamp(0, ROWS - 1);
        let mut probes = 0u64;
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                if let Some(v) = self.buckets.get(&key(cx, cy)) {
                    probes += v.len() as u64;
                    for &id in v {
                        let (px, py) = self.pos[id as usize];
                        let dx = px - x;
                        let dy = py - y;
                        if dx * dx + dy * dy <= r2 {
                            out.push(id);
                        }
                    }
                }
            }
        }
        self.probes += probes;
    }
}

fn naive_query(pos: &[(f32, f32)], alive: &[bool], x: f32, y: f32, r: f32, out: &mut Vec<u32>) {
    out.clear();
    let r2 = r * r;
    for (id, &(px, py)) in pos.iter().enumerate() {
        if alive[id] {
            let dx = px - x;
            let dy = py - y;
            if dx * dx + dy * dy <= r2 {
                out.push(id as u32);
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Op {
    kind: u8, // 0 = move, 1 = remove, 2 = insert
    id: u32,
    x: f32,
    y: f32,
}

fn make_ops(pts: &[(f32, f32)], n_ops: usize, seed: u64) -> Vec<Op> {
    let mut rng = Pcg32::new(seed, 0x0F5);
    let mut alive = vec![true; pts.len()];
    let mut ops = Vec::with_capacity(n_ops);
    for _ in 0..n_ops {
        let id = rng.below(pts.len() as u32);
        let roll = rng.below(100);
        if alive[id as usize] {
            if roll < 50 {
                ops.push(Op {
                    kind: 0,
                    id,
                    x: rng.f32() * WORLD,
                    y: rng.f32() * WORLD,
                });
            } else {
                alive[id as usize] = false;
                ops.push(Op {
                    kind: 1,
                    id,
                    x: 0.0,
                    y: 0.0,
                });
            }
        } else {
            let x = rng.f32() * WORLD;
            let y = rng.f32() * WORLD;
            alive[id as usize] = true;
            ops.push(Op { kind: 2, id, x, y });
        }
    }
    ops
}

pub fn run() {
    let mut rng = Pcg32::new(0x5EED_1001, 0xA11CE);
    let pts: Vec<(f32, f32)> = (0..N as usize)
        .map(|_| (rng.f32() * WORLD, rng.f32() * WORLD))
        .collect();

    // ---- 构建：10 万次插入 ----
    let runs = 11;
    let mut build_ns = Vec::with_capacity(runs);
    let mut sink = 0u64;
    for _ in 0..runs {
        let t0 = Instant::now();
        let mut h = SpatialHash::new(N as usize);
        for (i, &(x, y)) in pts.iter().enumerate() {
            h.insert(i as u32, x, y);
        }
        let dt = t0.elapsed().as_secs_f64() * 1e9;
        sink ^= black_box(h.buckets.len() as u64);
        build_ns.push(dt);
    }
    let (med, p95, _, _) = stats(&build_ns);
    println!(
        "[spatial] 构建 10 万点插入 (FxHashMap, cell=16): median={} p95={} | {}",
        fmt_ms(med),
        fmt_ms(p95),
        fmt_ns_per(med / N as f64)
    );

    // ---- 半径查询：2 万次 ----
    const NQ: usize = 20_000;
    let queries: Vec<(f32, f32, f32)> = (0..NQ)
        .map(|_| {
            let r = 4.0 + rng.f32() * 20.0;
            (rng.f32() * WORLD, rng.f32() * WORLD, r)
        })
        .collect();

    let mut hash = SpatialHash::new(N as usize);
    for (i, &(x, y)) in pts.iter().enumerate() {
        hash.insert(i as u32, x, y);
    }
    let mut out = Vec::with_capacity(256);
    hash.probes = 0;
    let mut hits = 0u64;
    let q_runs = 5;
    let mut q_ns = Vec::with_capacity(q_runs);
    for r in 0..q_runs {
        let t0 = Instant::now();
        let mut acc = 0u64;
        if r == 0 {
            hash.probes = 0;
        }
        for &(x, y, rad) in &queries {
            hash.query(x, y, rad, &mut out);
            acc += out.len() as u64;
        }
        let dt = t0.elapsed().as_secs_f64() * 1e9;
        hits = acc;
        sink ^= black_box(acc);
        q_ns.push(dt);
    }
    let (med_q, p95_q, _, _) = stats(&q_ns);
    let probes_per_q = hash.probes as f64 / (NQ as f64 * q_runs as f64);
    println!(
        "[spatial] 空间哈希半径查询 2 万次 (r∈[4,24]): 总 median={} p95={} | 每次 {} | 平均命中 {:.1}、平均候选检查 {:.1}",
        fmt_ms(med_q),
        fmt_ms(p95_q),
        fmt_ns_per(med_q / NQ as f64),
        hits as f64 / NQ as f64,
        probes_per_q
    );

    // ---- 朴素 O(N²)：同一批查询的前 500 个 ----
    const NN: usize = 500;
    let alive0 = vec![true; N as usize];
    let mut naive_ns = Vec::new();
    for _ in 0..3 {
        let t0 = Instant::now();
        let mut acc = 0u64;
        for &(x, y, rad) in &queries[..NN] {
            naive_query(&pts, &alive0, x, y, rad, &mut out);
            acc += out.len() as u64;
        }
        let dt = t0.elapsed().as_secs_f64() * 1e9;
        sink ^= black_box(acc);
        naive_ns.push(dt / NN as f64);
    }
    let naive_per_q = stats(&naive_ns).0;
    println!(
        "[spatial] 朴素 O(N²) 半径查询 (500 次样本): 每次 {} | 对比空间哈希加速比 {:.0}x",
        fmt_ns_per(naive_per_q),
        naive_per_q / (med_q / NQ as f64)
    );

    // ---- 动态操作：20 万次 move/remove/insert ----
    const NOPS: usize = 200_000;
    let ops = make_ops(&pts, NOPS, 0xD1A);
    let mut alive = vec![true; N as usize];
    let mut cur_pos = pts.clone();
    let mut dyn_ns = Vec::with_capacity(7);
    let mut base_hash = SpatialHash::new(N as usize);
    for (i, &(x, y)) in pts.iter().enumerate() {
        base_hash.insert(i as u32, x, y);
    }
    for _ in 0..7 {
        let mut h = SpatialHash::new(N as usize);
        // 不计时的重建
        for (i, &(x, y)) in pts.iter().enumerate() {
            h.insert(i as u32, x, y);
        }
        let t0 = Instant::now();
        for op in &ops {
            match op.kind {
                0 => h.move_to(op.id, op.x, op.y),
                1 => h.remove(op.id),
                _ => h.insert(op.id, op.x, op.y),
            }
        }
        let dt = t0.elapsed().as_secs_f64() * 1e9;
        sink ^= black_box(h.buckets.len() as u64);
        dyn_ns.push(dt);
    }
    let (med_d, p95_d, _, _) = stats(&dyn_ns);
    println!(
        "[spatial] 动态操作 20 万次 (50% move / 25% remove / 25% insert): median={} p95={} | {}",
        fmt_ms(med_d),
        fmt_ms(p95_d),
        fmt_ns_per(med_d / NOPS as f64)
    );
    let _ = base_hash.is_alive(0);

    // ---- 正确性：重放同一操作序列，与朴素逐查询对照 ----
    let mut h = SpatialHash::new(N as usize);
    for (i, &(x, y)) in pts.iter().enumerate() {
        h.insert(i as u32, x, y);
    }
    for op in &ops {
        match op.kind {
            0 => {
                h.move_to(op.id, op.x, op.y);
                cur_pos[op.id as usize] = (op.x, op.y);
            }
            1 => {
                h.remove(op.id);
                alive[op.id as usize] = false;
            }
            _ => {
                h.insert(op.id, op.x, op.y);
                cur_pos[op.id as usize] = (op.x, op.y);
                alive[op.id as usize] = true;
            }
        }
    }
    // 存活状态一致
    for id in 0..N {
        assert_eq!(h.is_alive(id), alive[id as usize], "存活状态不一致 id={id}");
    }
    let mut rng = Pcg32::new(0xC0FFEE, 3);
    let mut a = Vec::new();
    let mut b = Vec::new();
    for _ in 0..200 {
        let x = rng.f32() * WORLD;
        let y = rng.f32() * WORLD;
        let r = 4.0 + rng.f32() * 20.0;
        h.query(x, y, r, &mut a);
        naive_query(&cur_pos, &alive, x, y, r, &mut b);
        a.sort_unstable();
        b.sort_unstable();
        assert_eq!(a, b, "空间哈希查询与朴素不一致");
    }
    println!("[spatial] 校验: 动态操作后 200 次随机查询 与 朴素 O(N²) 结果完全一致 (PASS)");
    black_box(sink);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_matches_naive() {
        let mut rng = Pcg32::new(1, 2);
        let n = 2000usize;
        let pts: Vec<(f32, f32)> = (0..n).map(|_| (rng.f32() * WORLD, rng.f32() * WORLD)).collect();
        let mut h = SpatialHash::new(n);
        for (i, &(x, y)) in pts.iter().enumerate() {
            h.insert(i as u32, x, y);
        }
        let ops = make_ops(&pts, 3000, 5);
        let mut cur = pts.clone();
        let mut alive = vec![true; n];
        for op in &ops {
            match op.kind {
                0 => {
                    h.move_to(op.id, op.x, op.y);
                    cur[op.id as usize] = (op.x, op.y);
                }
                1 => {
                    h.remove(op.id);
                    alive[op.id as usize] = false;
                }
                _ => {
                    h.insert(op.id, op.x, op.y);
                    cur[op.id as usize] = (op.x, op.y);
                    alive[op.id as usize] = true;
                }
            }
        }
        let mut a = Vec::new();
        let mut b = Vec::new();
        for _ in 0..100 {
            let x = rng.f32() * WORLD;
            let y = rng.f32() * WORLD;
            let r = rng.f32() * 40.0;
            h.query(x, y, r, &mut a);
            naive_query(&cur, &alive, x, y, r, &mut b);
            a.sort_unstable();
            b.sort_unstable();
            assert_eq!(a, b);
        }
    }
}
