//! path-bench：寻路原型微基准入口。
//!
//! 用法：
//!   path-bench [--seed <u64|0xhex>] [--only all|spatial|astar|flow|queue|det]
//!
//! 全部确定性、可复现（同种子同输出；跨运行确定性哈希打印在 [det] 行）。

#![forbid(unsafe_code)]
#![allow(dead_code)]

mod astar;
mod flow;
mod grid;
mod queue;
mod rng;
mod spatial;
mod util;

use std::hint::black_box;
use std::time::Instant;

use astar::{AStarJob, DenseAStar, NeighborMode, Poll, SparseJob};
use flow::{FlowBuild, Rect, build_flow};
use grid::{Cell, Layer, PassGrid, RectGrid, components_4, octile};
use queue::{PathQueue, PathReq, QueueCfg, ReqKind, ReqOutcome};
use rng::{SplitMix64, mix_seed};
use spatial::{BlockPresenceSet, Occupancy, SpatialIndex, naive_radius, pack};
use util::{Fnv1a64, fmt_ns, fmt_per, stats};

const DEFAULT_SEED: u64 = 0x5EED_2026_1217;

fn parse_u64(s: &str) -> u64 {
    if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u64::from_str_radix(h, 16).unwrap_or(0)
    } else {
        s.parse().unwrap_or(0)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut seed = DEFAULT_SEED;
    let mut only = String::from("all");
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--seed" => {
                if i + 1 < args.len() {
                    i += 1;
                    seed = parse_u64(&args[i]);
                }
            }
            "--only" => {
                if i + 1 < args.len() {
                    i += 1;
                    only = args[i].clone();
                }
            }
            other => {
                eprintln!(
                    "unknown arg: {other} (usage: --seed <u64> --only all|spatial|astar|flow|queue|det)"
                );
            }
        }
        i += 1;
    }
    print_header(seed);
    let t_all = Instant::now();
    if only == "all" || only == "spatial" {
        bench_spatial(seed);
    }
    if only == "all" || only == "astar" {
        bench_astar(seed);
    }
    if only == "all" || only == "flow" {
        bench_flow(seed);
    }
    if only == "all" || only == "queue" {
        bench_queue(seed);
    }
    if only == "all" || only == "det" {
        bench_determinism(seed);
    }
    println!(
        "\n[done] seed=0x{seed:016X} total_wall={:.2} s",
        t_all.elapsed().as_secs_f64()
    );
}

fn print_header(seed: u64) {
    let cpu = std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "unknown".into());
    let logical = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(0);
    let os = std::env::var("OS").unwrap_or_else(|_| "unknown".into());
    println!("=== path-bench 寻路原型微基准（《新世界盒》）===");
    println!(
        "seed=0x{seed:016X} | host: CPU={cpu} | logical_cpus={logical} | OS={os} | rustc 1.100.1 | profile=release(opt-level=3, lto=thin, codegen-units=1)"
    );
    println!(
        "说明: 单线程；每项先预热再多次取中位；P50/P95/P99 为最近秩；计时 std::time::Instant；[原型实测·开发机] [原型未迁移]"
    );
}

// ===========================================================================
// 1. 8×8 空间桶 CSR
// ===========================================================================

fn gen_positions(w: u32, h: u32, n: usize, seed: u64) -> Vec<u32> {
    let mut rng = SplitMix64::new(seed);
    (0..n).map(|_| pack(rng.below(w), rng.below(h))).collect()
}

fn bench_spatial(seed: u64) {
    println!("\n## 1. 8×8 空间桶 CSR（位图 + 计数排序构建 + 覆盖层 delta/gone）");
    let configs: &[(u32, u32, usize)] = &[
        (1024, 1024, 2_000),
        (1024, 1024, 20_000),
        (1024, 1024, 100_000),
        (2048, 2048, 2_000),
        (2048, 2048, 20_000),
    ];
    for &(w, h, n) in configs {
        let pos = gen_positions(
            w,
            h,
            n,
            mix_seed(seed, 0x100, ((w as u64) << 32) | n as u64),
        );
        let ids: Vec<u32> = (0..n as u32).collect();
        let mut idx = SpatialIndex::new();
        let mut pres = BlockPresenceSet::new();
        let mut occ = Occupancy::new();

        // 预热
        for _ in 0..3 {
            idx.rebuild(w, h, &ids, &pos, 0);
            pres.build(w, h, &pos);
            occ.build(w, h, &pos);
        }
        let reps = if n >= 100_000 {
            15
        } else if n >= 20_000 {
            31
        } else {
            51
        };
        let mut b_ns = Vec::with_capacity(reps);
        for _ in 0..reps {
            let t0 = Instant::now();
            idx.rebuild(w, h, &ids, &pos, 0);
            b_ns.push(t0.elapsed().as_secs_f64() * 1e9);
        }
        black_box(idx.starts.len());
        let mut p_ns = Vec::with_capacity(reps);
        for _ in 0..reps {
            let t0 = Instant::now();
            pres.build(w, h, &pos);
            p_ns.push(t0.elapsed().as_secs_f64() * 1e9);
        }
        let mut o_ns = Vec::with_capacity(reps);
        for _ in 0..reps {
            let t0 = Instant::now();
            occ.build(w, h, &pos);
            o_ns.push(t0.elapsed().as_secs_f64() * 1e9);
        }
        let (bmed, bp95, _, _, _) = stats(&b_ns);
        let (pmed, _, _, _, _) = stats(&p_ns);
        let (omed, _, _, _, _) = stats(&o_ns);
        println!(
            "[spatial] {}² N={}: build median={} P95={} ({}) | presence={} | occupancy={} | idx_mem={} KiB",
            w,
            n,
            fmt_ns(bmed),
            fmt_ns(bp95),
            fmt_per(bmed / n as f64),
            fmt_ns(pmed),
            fmt_ns(omed),
            idx.mem_bytes() / 1024
        );

        // 半径查询：20,000 次，r∈[4,24]
        let mut rng = SplitMix64::new(mix_seed(seed, 0x101, n as u64));
        let nq = 20_000usize;
        let queries: Vec<(u32, u32, u32)> = (0..nq)
            .map(|_| (rng.below(w), rng.below(h), rng.range(4, 24)))
            .collect();
        let mut out = Vec::with_capacity(256);
        for &(x, y, r) in &queries[..2000] {
            idx.query_radius(Layer::Ground, x, y, r, &pres, &pos, &mut out);
        }
        let qreps = 5;
        let mut q_tot = Vec::with_capacity(qreps);
        let mut hits = 0u64;
        let mut probes = 0u64;
        for _ in 0..qreps {
            let mut acc = 0u64;
            let mut pr = 0u64;
            let t0 = Instant::now();
            for &(x, y, r) in &queries {
                pr += idx.query_radius(Layer::Ground, x, y, r, &pres, &pos, &mut out);
                acc += out.len() as u64;
            }
            let dt = t0.elapsed().as_secs_f64() * 1e9;
            hits = acc;
            probes = pr;
            q_tot.push(dt);
        }
        let q_mean_ns = util::median(&q_tot) / nq as f64;
        let mut per = Vec::with_capacity(2000);
        for &(x, y, r) in &queries[..2000] {
            let t0 = Instant::now();
            idx.query_radius(Layer::Ground, x, y, r, &pres, &pos, &mut out);
            per.push(t0.elapsed().as_secs_f64() * 1e9);
        }
        let (p50, p95, p99, _, _) = stats(&per);
        // 朴素 O(N²) 样本
        let alive = vec![true; n];
        let sample = 200usize.min(nq);
        let mut naive_per = Vec::with_capacity(3);
        for _ in 0..3 {
            let t0 = Instant::now();
            for &(x, y, r) in &queries[..sample] {
                naive_radius(&pos, &alive, x, y, r, &mut out);
            }
            naive_per.push(t0.elapsed().as_secs_f64() * 1e9 / sample as f64);
        }
        let naive_ns = util::median(&naive_per);
        let mut ok = true;
        for &(x, y, r) in &queries[..50] {
            idx.query_radius(Layer::Ground, x, y, r, &pres, &pos, &mut out);
            let mut b = Vec::new();
            naive_radius(&pos, &alive, x, y, r, &mut b);
            if out != b {
                ok = false;
            }
        }
        println!(
            "[spatial] {}² N={}: 半径查询 20,000 次(r∈[4,24]) mean={} | 逐次 P50={} P95={} P99={} | 命中={:.1} 候选={:.1} | 朴素={} | 加速={:.0}x | 校验={}",
            w,
            n,
            fmt_per(q_mean_ns),
            fmt_ns(p50),
            fmt_ns(p95),
            fmt_ns(p99),
            hits as f64 / nq as f64,
            probes as f64 / nq as f64,
            fmt_per(naive_ns),
            naive_ns / q_mean_ns,
            if ok { "PASS" } else { "FAIL" }
        );

        // 动态操作：20 万次（50% move / 25% remove / 25% insert，随机重定位到全图任意格）
        let nops = 200_000usize;
        let mut ops: Vec<(u8, u32, u32)> = Vec::with_capacity(nops);
        {
            let mut r = SplitMix64::new(mix_seed(seed, 0x102, n as u64));
            let mut alive_sim = vec![true; n];
            for _ in 0..nops {
                let id = r.below(n as u32);
                let roll = r.below(100);
                if alive_sim[id as usize] {
                    if roll < 50 {
                        ops.push((0u8, id, pack(r.below(w), r.below(h))));
                    } else {
                        alive_sim[id as usize] = false;
                        ops.push((1u8, id, 0));
                    }
                } else {
                    alive_sim[id as usize] = true;
                    ops.push((2u8, id, pack(r.below(w), r.below(h))));
                }
            }
        }
        // (a) 原始覆盖层（不重建）
        let dyn_reps = 5;
        let mut raw_ns = Vec::with_capacity(dyn_reps);
        let mut overlay_end = (0usize, 0usize);
        for _ in 0..dyn_reps {
            let mut p = pos.clone();
            let mut ix = SpatialIndex::new();
            ix.rebuild(w, h, &ids, &p, 0);
            let t0 = Instant::now();
            for &(kind, id, np) in &ops {
                let old = p[id as usize];
                let from_b = ix.bucket_of(Layer::Ground, old & 0xFFFF, old >> 16);
                match kind {
                    0 => {
                        p[id as usize] = np;
                        let to_b = ix.bucket_of(Layer::Ground, np & 0xFFFF, np >> 16);
                        ix.moved(id, from_b, to_b);
                    }
                    1 => ix.remove(id),
                    _ => {
                        p[id as usize] = np;
                        let to_b = ix.bucket_of(Layer::Ground, np & 0xFFFF, np >> 16);
                        ix.insert(id, to_b);
                    }
                }
            }
            let dt = t0.elapsed().as_secs_f64() * 1e9;
            overlay_end = (ix.gone.len(), ix.delta_bucket.len());
            raw_ns.push(dt);
            black_box(ix.gone.len() + ix.delta.len());
        }
        let (rmed, _, _, _, _) = stats(&raw_ns);
        // (b) 带阈值重建（overlay > live/4 时重建，重建成本计入）
        let mut p = pos.clone();
        let mut alive2 = vec![true; n];
        let mut live = n;
        let mut ix = SpatialIndex::new();
        ix.rebuild(w, h, &ids, &p, 0);
        let mut rebuilds = 0u64;
        let mut live_ids: Vec<u32> = Vec::with_capacity(n);
        let t0 = Instant::now();
        for &(kind, id, np) in &ops {
            let old = p[id as usize];
            let from_b = ix.bucket_of(Layer::Ground, old & 0xFFFF, old >> 16);
            match kind {
                0 => {
                    p[id as usize] = np;
                    let to_b = ix.bucket_of(Layer::Ground, np & 0xFFFF, np >> 16);
                    ix.moved(id, from_b, to_b);
                }
                1 => {
                    ix.remove(id);
                    if alive2[id as usize] {
                        alive2[id as usize] = false;
                        live -= 1;
                    }
                }
                _ => {
                    p[id as usize] = np;
                    let to_b = ix.bucket_of(Layer::Ground, np & 0xFFFF, np >> 16);
                    ix.insert(id, to_b);
                    if !alive2[id as usize] {
                        alive2[id as usize] = true;
                        live += 1;
                    }
                }
            }
            ix.note_overlay(live);
            if ix.needs_rebuild {
                live_ids.clear();
                for (i, &a) in alive2.iter().enumerate() {
                    if a {
                        live_ids.push(i as u32);
                    }
                }
                ix.rebuild(w, h, &live_ids, &p, 0);
                rebuilds += 1;
            }
        }
        let amort_ns = t0.elapsed().as_secs_f64() * 1e9 / nops as f64;
        // (c) 邻近移动（move 目标为 ±1 格，多数为桶内移动 → moved 空操作；insert 仍为全图随机）
        let mut near_ns = Vec::with_capacity(3);
        for _ in 0..3 {
            let mut p = pos.clone();
            let mut ix = SpatialIndex::new();
            ix.rebuild(w, h, &ids, &p, 0);
            let mut r = SplitMix64::new(mix_seed(seed, 0x104, n as u64));
            let t0 = Instant::now();
            for &(kind, id, _) in &ops {
                let old = p[id as usize];
                let (ox, oy) = (old & 0xFFFF, old >> 16);
                let from_b = ix.bucket_of(Layer::Ground, ox, oy);
                match kind {
                    0 => {
                        let nx =
                            (ox as i32 + r.range(0, 2) as i32 - 1).clamp(0, w as i32 - 1) as u32;
                        let ny =
                            (oy as i32 + r.range(0, 2) as i32 - 1).clamp(0, h as i32 - 1) as u32;
                        let np = pack(nx, ny);
                        p[id as usize] = np;
                        let to_b = ix.bucket_of(Layer::Ground, nx, ny);
                        ix.moved(id, from_b, to_b);
                    }
                    1 => ix.remove(id),
                    _ => {
                        let nx = r.below(w);
                        let ny = r.below(h);
                        let np = pack(nx, ny);
                        p[id as usize] = np;
                        let to_b = ix.bucket_of(Layer::Ground, nx, ny);
                        ix.insert(id, to_b);
                    }
                }
            }
            near_ns.push(t0.elapsed().as_secs_f64() * 1e9 / nops as f64);
            black_box(ix.delta.len());
        }
        let near_med = util::median(&near_ns);
        // 校验：重放同一操作序列后与朴素对照 100 次
        let mut p = pos.clone();
        let mut alive3 = vec![true; n];
        let mut ix = SpatialIndex::new();
        ix.rebuild(w, h, &ids, &p, 0);
        for &(kind, id, np) in &ops {
            let old = p[id as usize];
            let from_b = ix.bucket_of(Layer::Ground, old & 0xFFFF, old >> 16);
            match kind {
                0 => {
                    p[id as usize] = np;
                    let to_b = ix.bucket_of(Layer::Ground, np & 0xFFFF, np >> 16);
                    ix.moved(id, from_b, to_b);
                }
                1 => {
                    ix.remove(id);
                    alive3[id as usize] = false;
                }
                _ => {
                    p[id as usize] = np;
                    let to_b = ix.bucket_of(Layer::Ground, np & 0xFFFF, np >> 16);
                    ix.insert(id, to_b);
                    alive3[id as usize] = true;
                }
            }
        }
        let mut pres3 = BlockPresenceSet::new();
        pres3.build(w, h, &p);
        let mut ok2 = true;
        let mut rng2 = SplitMix64::new(mix_seed(seed, 0x103, n as u64));
        for _ in 0..100 {
            let cx = rng2.below(w);
            let cy = rng2.below(h);
            let r = rng2.range(4, 24);
            ix.query_radius(Layer::Ground, cx, cy, r, &pres3, &p, &mut out);
            let mut b = Vec::new();
            naive_radius(&p, &alive3, cx, cy, r, &mut b);
            if out != b {
                ok2 = false;
            }
        }
        println!(
            "[spatial] {}² N={}: 动态 200,000 次(50% move/25% rm/25% ins) 原始 overlay={} | 阈值重建={} (重建 {} 次) | 邻近移动(±1格)={} | 期末 gone={} delta={} | 查询校验={}",
            w,
            n,
            fmt_per(rmed / nops as f64),
            fmt_per(amort_ns),
            rebuilds,
            fmt_per(near_med),
            overlay_end.0,
            overlay_end.1,
            if ok2 { "PASS" } else { "FAIL" }
        );
    }
    println!(
        "[spatial] 对照 EV-P07/P08/P09: FxHashMap 10 万点构建 3.29 ms(32.9 ns/点)、查询 1.03–1.11 µs、朴素 81.4 µs、动态 46.6 ns/op"
    );
}

// ===========================================================================
// 2. A* poll 分帧
// ===========================================================================

#[derive(Clone, Copy)]
struct AStarQuery {
    from: Cell,
    to: Cell,
    oct: u32,
}

fn make_pairs(grid: &RectGrid, n: usize, oct_lo: u32, oct_hi: u32, seed: u64) -> Vec<AStarQuery> {
    let mut rng = SplitMix64::new(seed);
    let mut out = Vec::with_capacity(n);
    let max_d = oct_hi / 10 + 1;
    let mut guard = 0usize;
    while out.len() < n && guard < n * 500 {
        guard += 1;
        let fx = rng.below(grid.w);
        let fy = rng.below(grid.h);
        if !grid.is_passable(fx, fy) {
            continue;
        }
        let dx = rng.range(0, max_d);
        let dy = rng.range(0, max_d);
        let oct = octile(0, 0, dx, dy);
        if oct < oct_lo || oct > oct_hi {
            continue;
        }
        let tx = if rng.below(2) == 0 {
            fx as i32 + dx as i32
        } else {
            fx as i32 - dx as i32
        };
        let ty = if rng.below(2) == 0 {
            fy as i32 + dy as i32
        } else {
            fy as i32 - dy as i32
        };
        if tx < 0 || ty < 0 || tx >= grid.w as i32 || ty >= grid.h as i32 {
            continue;
        }
        let (tx, ty) = (tx as u32, ty as u32);
        if !grid.is_passable(tx, ty) {
            continue;
        }
        out.push(AStarQuery {
            from: Cell::new(fx as u16, fy as u16),
            to: Cell::new(tx as u16, ty as u16),
            oct,
        });
    }
    out
}

#[derive(Clone, Copy)]
struct QueryRun {
    ns: f64,
    expanded: u32,
    outcome: u8, // 0 Found / 1 No / 2 Unknown / 3 Cancelled
    slices: u32,
    cost: u32,
    path_hash: u64,
}

#[allow(clippy::too_many_arguments)]
fn run_dense_query(
    g: &RectGrid,
    astar: &mut DenseAStar,
    q: AStarQuery,
    budget: u32,
    budget_max: u32,
    allow_extend: bool,
    slice: u32,
    mode: NeighborMode,
) -> QueryRun {
    let t0 = Instant::now();
    let mut job = AStarJob::new(q.from, q.to, Layer::Ground, 0, budget).with_mode(mode);
    let mut slices = 0u32;
    let mut path_hash = 0u64;
    let (outcome, cost) = loop {
        let r = astar.poll(&mut job, g, slice, &|_| false);
        slices += 1;
        match r {
            Poll::Pending => continue,
            Poll::Found(cells) => {
                let mut h = Fnv1a64::new();
                for c in &cells {
                    h.write_u16(c.x);
                    h.write_u16(c.y);
                }
                path_hash = h.finish();
                break (0u8, astar.last_cost);
            }
            Poll::No => break (1u8, 0),
            Poll::Unknown => {
                if allow_extend && job.budget < budget_max {
                    job.budget = budget_max;
                    continue;
                }
                break (2u8, 0);
            }
            Poll::Cancelled => break (3u8, 0),
        }
    };
    let ns = t0.elapsed().as_secs_f64() * 1e9;
    QueryRun {
        ns,
        expanded: job.expanded,
        outcome,
        slices,
        cost,
        path_hash,
    }
}

#[allow(clippy::too_many_arguments)]
fn run_sparse_query(
    g: &RectGrid,
    q: AStarQuery,
    budget: u32,
    budget_max: u32,
    allow_extend: bool,
    slice: u32,
    mode: NeighborMode,
) -> (QueryRun, usize) {
    let t0 = Instant::now();
    let mut job = SparseJob::new(q.from, q.to, Layer::Ground, 0, budget);
    job.job.mode = mode;
    let mut slices = 0u32;
    let mut path_hash = 0u64;
    let (outcome, cost) = loop {
        let r = job.poll(g, slice, &|_| false);
        slices += 1;
        match r {
            Poll::Pending => continue,
            Poll::Found(cells) => {
                let mut h = Fnv1a64::new();
                for c in &cells {
                    h.write_u16(c.x);
                    h.write_u16(c.y);
                }
                path_hash = h.finish();
                break (0u8, job.last_cost);
            }
            Poll::No => break (1u8, 0),
            Poll::Unknown => {
                if allow_extend && job.job.budget < budget_max {
                    job.job.budget = budget_max;
                    continue;
                }
                break (2u8, 0);
            }
            Poll::Cancelled => break (3u8, 0),
        }
    };
    let ns = t0.elapsed().as_secs_f64() * 1e9;
    (
        QueryRun {
            ns,
            expanded: job.job.expanded,
            outcome,
            slices,
            cost,
            path_hash,
        },
        job.mem_bytes(),
    )
}

fn summarize_queries(label: &str, runs: &[QueryRun], extra: &str) {
    let times: Vec<f64> = runs.iter().map(|r| r.ns).collect();
    let exps: Vec<f64> = runs.iter().map(|r| r.expanded as f64).collect();
    let (t50, t95, t99, tmax, tmean) = stats(&times);
    let (e50, e95, e99, _, emean) = stats(&exps);
    let found = runs.iter().filter(|r| r.outcome == 0).count();
    let no = runs.iter().filter(|r| r.outcome == 1).count();
    let unk = runs.iter().filter(|r| r.outcome == 2).count();
    let total_exp: u64 = runs.iter().map(|r| r.expanded as u64).sum();
    let total_ns: f64 = times.iter().sum();
    let ns_exp = total_ns / total_exp.max(1) as f64;
    println!(
        "[astar] {label}: n={} Found={} No={} Unknown={} | time P50={} P95={} P99={} max={} mean={} | expanded P50={:.0} P95={:.0} P99={:.0} mean={:.0} | ns/扩展={:.1}{extra}",
        runs.len(),
        found,
        no,
        unk,
        fmt_ns(t50),
        fmt_ns(t95),
        fmt_ns(t99),
        fmt_ns(tmax),
        fmt_ns(tmean),
        e50,
        e95,
        e99,
        emean,
        ns_exp
    );
}

fn bench_astar(seed: u64) {
    println!(
        "\n## 2. A* poll 分帧（整数代价 10/14 + 地形代价，BinaryHeap + 懒删除 + epoch/stamp，octile 启发，不穿角）"
    );

    // ---- 1024² 主夹具 ----
    let g = RectGrid::generate(1024, 1024, mix_seed(seed, 0xA0, 1024), 200);
    let short = make_pairs(&g, 1000, 80, 320, mix_seed(seed, 0xA1, 1));
    let long = make_pairs(&g, 1000, 1600, 2400, mix_seed(seed, 0xA2, 2));
    let mut astar = DenseAStar::new(g.w, g.h);
    for q in short.iter().take(30) {
        black_box(run_dense_query(
            &g,
            &mut astar,
            *q,
            384,
            2048,
            true,
            384,
            NeighborMode::Eight,
        ));
    }

    // 短路径：budget 384，Unknown 可续扩至 2048；slice=384
    let short_runs: Vec<QueryRun> = short
        .iter()
        .map(|q| {
            run_dense_query(
                &g,
                &mut astar,
                *q,
                384,
                2048,
                true,
                384,
                NeighborMode::Eight,
            )
        })
        .collect();
    summarize_queries(
        "1024² 短距(octile 8–32,~20格) budget=384→2048 slice=384",
        &short_runs,
        "",
    );
    let short_ext = short_runs.iter().filter(|r| r.expanded > 384).count();

    // 长路径 budget 384（不续扩）→ Unknown 率
    let long384_runs: Vec<QueryRun> = long
        .iter()
        .map(|q| {
            run_dense_query(
                &g,
                &mut astar,
                *q,
                384,
                384,
                false,
                384,
                NeighborMode::Eight,
            )
        })
        .collect();
    summarize_queries("1024² 长距(~200格) budget=384 不续扩", &long384_runs, "");

    // 长路径 budget 2048
    let long2048_runs: Vec<QueryRun> = long
        .iter()
        .map(|q| {
            run_dense_query(
                &g,
                &mut astar,
                *q,
                2048,
                2048,
                false,
                384,
                NeighborMode::Eight,
            )
        })
        .collect();
    summarize_queries("1024² 长距(~200格) budget=2048", &long2048_runs, "");

    // 长路径成功：扩预算到 32768（超出 2048 硬上限，仅用于测「成功长路径」耗时/扩展数）
    let long_full_runs: Vec<QueryRun> = long
        .iter()
        .take(500)
        .map(|q| {
            run_dense_query(
                &g,
                &mut astar,
                *q,
                32768,
                32768,
                false,
                384,
                NeighborMode::Eight,
            )
        })
        .collect();
    summarize_queries(
        "1024² 长距(~200格) 成功预算=32768(超出 2048 上限)",
        &long_full_runs,
        "",
    );

    // 失败 No：封闭小室（9×9 可站 + 1 圈墙）起点在内、目标在外
    let mut g_no = g.clone();
    let mut rooms: Vec<(u32, u32)> = Vec::new();
    for gy in 0..25u32 {
        for gx in 0..25u32 {
            let cx = 20 + gx * 40 + (gx * 7 % 13);
            let cy = 20 + gy * 40 + (gy * 5 % 11);
            if cx + 12 < g.w && cy + 12 < g.h {
                g_no.carve_sealed_room(cx, cy, 4, 5);
                rooms.push((cx, cy));
            }
        }
    }
    let mut rng_no = SplitMix64::new(mix_seed(seed, 0xA3, 0));
    let mut no_runs: Vec<QueryRun> = Vec::new();
    for &(cx, cy) in rooms.iter().take(600) {
        for _ in 0..2 {
            let mut tgt = Cell::new(0, 0);
            for _ in 0..200 {
                let tx = rng_no.below(g_no.w);
                let ty = rng_no.below(g_no.h);
                if (tx as i32 - cx as i32).abs() > 8
                    && (ty as i32 - cy as i32).abs() > 8
                    && g_no.is_passable(tx, ty)
                {
                    tgt = Cell::new(tx as u16, ty as u16);
                    break;
                }
            }
            if tgt == Cell::new(0, 0) && !g_no.is_passable(0, 0) {
                continue;
            }
            let q = AStarQuery {
                from: Cell::new(cx as u16, cy as u16),
                to: tgt,
                oct: 0,
            };
            no_runs.push(run_dense_query(
                &g_no,
                &mut astar,
                q,
                2048,
                2048,
                false,
                384,
                NeighborMode::Eight,
            ));
        }
    }
    summarize_queries("1024² 失败(封闭小室→真 No) budget=2048", &no_runs, "");

    // 4 邻接 vs 8 邻接（同一批 300 条短距）
    let mut astar4 = DenseAStar::new(g.w, g.h);
    let short300: Vec<AStarQuery> = short.iter().take(300).copied().collect();
    let four_runs: Vec<QueryRun> = short300
        .iter()
        .map(|q| {
            run_dense_query(
                &g,
                &mut astar4,
                *q,
                2048,
                2048,
                false,
                384,
                NeighborMode::Four,
            )
        })
        .collect();
    let eight_runs: Vec<QueryRun> = short300
        .iter()
        .map(|q| {
            run_dense_query(
                &g,
                &mut astar,
                *q,
                2048,
                2048,
                false,
                384,
                NeighborMode::Eight,
            )
        })
        .collect();
    summarize_queries("1024² 短距 4 邻接 budget=2048", &four_runs, "");
    summarize_queries("1024² 短距 8 邻接 budget=2048", &eight_runs, "");
    let (c4, c8): (u64, u64) = (
        four_runs
            .iter()
            .filter(|r| r.outcome == 0)
            .map(|r| r.cost as u64)
            .sum(),
        eight_runs
            .iter()
            .filter(|r| r.outcome == 0)
            .map(|r| r.cost as u64)
            .sum(),
    );
    println!(
        "[astar] 4 邻接 vs 8 邻接（300 条同批短距）: 总代价 4 邻接={} 8 邻接={} (比值 {:.2}x)",
        c4,
        c8,
        c4 as f64 / c8.max(1) as f64
    );

    // SparseJob（每 job 自有稀疏状态；PathQueue 交错 poll 用）vs DenseAStar
    let mut sp_short: Vec<QueryRun> = Vec::new();
    let mut sp_long: Vec<QueryRun> = Vec::new();
    let mut sp_mem: Vec<f64> = Vec::new();
    let mut eq_ok = true;
    for (i, q) in short.iter().take(300).enumerate() {
        let (r, mem) = run_sparse_query(&g, *q, 384, 2048, true, 64, NeighborMode::Eight);
        if i < 60 {
            let d = &short_runs[i];
            if d.outcome != r.outcome
                || d.expanded != r.expanded
                || d.cost != r.cost
                || d.path_hash != r.path_hash
            {
                eq_ok = false;
            }
        }
        sp_mem.push(mem as f64);
        sp_short.push(r);
    }
    for (i, q) in long.iter().take(300).enumerate() {
        let (r, mem) = run_sparse_query(&g, *q, 2048, 2048, false, 64, NeighborMode::Eight);
        if i < 60 {
            let d = &long2048_runs[i];
            if d.outcome != r.outcome
                || d.expanded != r.expanded
                || d.cost != r.cost
                || d.path_hash != r.path_hash
            {
                eq_ok = false;
            }
        }
        sp_mem.push(mem as f64);
        sp_long.push(r);
    }
    summarize_queries(
        "1024² 短距 SparseJob slice=64(逐 job)",
        &sp_short,
        &format!(" | 与 Dense 一致={eq_ok}"),
    );
    summarize_queries(
        "1024² 长距 SparseJob slice=64(逐 job) budget=2048",
        &sp_long,
        "",
    );
    let sp_long_full: Vec<QueryRun> = long
        .iter()
        .take(100)
        .map(|q| run_sparse_query(&g, *q, 32768, 32768, false, 64, NeighborMode::Eight).0)
        .collect();
    let mut lf_eq = true;
    for (i, r) in sp_long_full.iter().enumerate() {
        let d = &long_full_runs[i];
        if d.outcome != r.outcome
            || d.expanded != r.expanded
            || d.cost != r.cost
            || d.path_hash != r.path_hash
        {
            lf_eq = false;
        }
    }
    summarize_queries(
        "1024² 长距 SparseJob slice=64 成功预算=32768",
        &sp_long_full,
        &format!(" | 与 Dense 一致={lf_eq}"),
    );
    let (mm50, _, _, mmax, _) = stats(&sp_mem);
    println!(
        "[astar] SparseJob 每 job 内存: P50={} B max={} B (1024² 下 Dense scratch={} MiB/job)",
        mm50 as usize,
        mmax as usize,
        astar.scratch_bytes() as f64 / (1024.0 * 1024.0)
    );

    // ---- 2048² 抽样 ----
    let g2 = RectGrid::generate(2048, 2048, mix_seed(seed, 0xA4, 2048), 200);
    let short2 = make_pairs(&g2, 200, 80, 320, mix_seed(seed, 0xA5, 1));
    let long2 = make_pairs(&g2, 200, 1600, 2400, mix_seed(seed, 0xA6, 2));
    let mut astar2 = DenseAStar::new(g2.w, g2.h);
    for q in short2.iter().take(10) {
        black_box(run_dense_query(
            &g2,
            &mut astar2,
            *q,
            384,
            2048,
            true,
            384,
            NeighborMode::Eight,
        ));
    }
    let s2: Vec<QueryRun> = short2
        .iter()
        .map(|q| {
            run_dense_query(
                &g2,
                &mut astar2,
                *q,
                384,
                2048,
                true,
                384,
                NeighborMode::Eight,
            )
        })
        .collect();
    summarize_queries(
        "2048² 短距(octile 8–32) budget=384→2048 slice=384",
        &s2,
        &format!(
            " | Dense scratch={} MiB",
            astar2.scratch_bytes() / (1024 * 1024)
        ),
    );
    let l2: Vec<QueryRun> = long2
        .iter()
        .map(|q| {
            run_dense_query(
                &g2,
                &mut astar2,
                *q,
                2048,
                2048,
                false,
                384,
                NeighborMode::Eight,
            )
        })
        .collect();
    summarize_queries("2048² 长距(~200格) budget=2048", &l2, "");
    let l2f: Vec<QueryRun> = long2
        .iter()
        .take(100)
        .map(|q| {
            run_dense_query(
                &g2,
                &mut astar2,
                *q,
                32768,
                32768,
                false,
                384,
                NeighborMode::Eight,
            )
        })
        .collect();
    summarize_queries("2048² 长距(~200格) 成功预算=32768", &l2f, "");

    // ---- 容量推算 ----
    let pct = |runs: &[QueryRun], p: f64| -> f64 {
        let v: Vec<f64> = runs.iter().map(|r| r.ns).collect();
        util::percentile(&v, p)
    };
    let s50 = pct(&short_runs, 0.50);
    let s95 = pct(&short_runs, 0.95);
    let s99 = pct(&short_runs, 0.99);
    let l50 = pct(&long2048_runs, 0.50);
    let l95 = pct(&long2048_runs, 0.95);
    let l99 = pct(&long2048_runs, 0.99);
    let lf50 = pct(&long_full_runs, 0.50);
    let lf95 = pct(&long_full_runs, 0.95);
    let lf99 = pct(&long_full_runs, 0.99);
    let total_exp: u64 = short_runs.iter().map(|r| r.expanded as u64).sum::<u64>()
        + long2048_runs.iter().map(|r| r.expanded as u64).sum::<u64>();
    let total_ns: f64 = short_runs.iter().map(|r| r.ns).sum::<f64>()
        + long2048_runs.iter().map(|r| r.ns).sum::<f64>();
    let ns_exp = total_ns / total_exp.max(1) as f64;
    let cap = |budget_ms: f64, t: f64| -> f64 { budget_ms * 1e6 / t };
    println!(
        "[astar] 每 tick 请求容量(0.70 ms 典型 / 1.0 ms 守卫): 短 P50={} → {:.0}/{:.0} 次; 短 P95={} → {:.0}/{:.0} 次; 短 P99={} → {:.0}/{:.0} 次; 长(2048 耗尽) P50={} → {:.1}/{:.1} 次; 长成功 P50={} → {:.1}/{:.1} 次; 长成功 P95={} → {:.1}/{:.1} 次",
        fmt_ns(s50),
        cap(0.70, s50),
        cap(1.0, s50),
        fmt_ns(s95),
        cap(0.70, s95),
        cap(1.0, s95),
        fmt_ns(s99),
        cap(0.70, s99),
        cap(1.0, s99),
        fmt_ns(l50),
        cap(0.70, l50),
        cap(1.0, l50),
        fmt_ns(lf50),
        cap(0.70, lf50),
        cap(1.0, lf50),
        fmt_ns(lf95),
        cap(0.70, lf95),
        cap(1.0, lf95)
    );
    let _ = (l95, l99, lf99);
    println!(
        "[astar] 固定工作量: 4096 扩展 × {:.1} ns/扩展 = {:.2} ms (占 0.70 ms 的 {:.0}% / 1.0 ms 的 {:.0}%) | 384 预算={} 片(64/片), 2048 预算={} 片; 短距超 384 续扩={}/{}",
        ns_exp,
        4096.0 * ns_exp / 1e6,
        4096.0 * ns_exp / 1e6 / 0.70 * 100.0,
        4096.0 * ns_exp / 1e6 / 1.0 * 100.0,
        384 / 64,
        2048 / 64,
        short_ext,
        short_runs.len()
    );
}

// ===========================================================================
// 3. 反向流场
// ===========================================================================

fn random_free_cell(g: &RectGrid, rng: &mut SplitMix64) -> Cell {
    loop {
        let x = rng.below(g.w);
        let y = rng.below(g.h);
        if g.is_passable(x, y) {
            return Cell::new(x as u16, y as u16);
        }
    }
}

fn sample_reachable(f: &flow::FlowField, rng: &mut SplitMix64, n: usize) -> Vec<Cell> {
    let mut out = Vec::with_capacity(n);
    let mut guard = 0usize;
    while out.len() < n && guard < n * 200 {
        guard += 1;
        let x = f.region.x0 + rng.below(f.region.w);
        let y = f.region.y0 + rng.below(f.region.h);
        let c = Cell::new(x as u16, y as u16);
        if f.dist_at(c) != u32::MAX {
            out.push(c);
        }
    }
    out
}

fn flow_sliced_fixed(
    g: &RectGrid,
    goals: &[Cell],
    region: Rect,
    pops_per_slice: u32,
) -> (usize, Vec<f64>, u64) {
    let p = g.profile(0);
    let mut b = FlowBuild::new(g, goals, Layer::Ground, &p, region);
    let mut slice_ms = Vec::new();
    let mut slices = 0usize;
    while !b.done {
        let t0 = Instant::now();
        b.advance(g, Layer::Ground, &p, pops_per_slice);
        slice_ms.push(t0.elapsed().as_secs_f64() * 1e3);
        slices += 1;
        if slices > 10_000_000 {
            break;
        }
    }
    (slices, slice_ms, b.pops_done)
}

fn flow_sliced_wall(
    g: &RectGrid,
    goals: &[Cell],
    region: Rect,
    slice_us: u64,
    chunk: u32,
) -> (usize, Vec<f64>, u64) {
    let p = g.profile(0);
    let mut b = FlowBuild::new(g, goals, Layer::Ground, &p, region);
    let mut frame_ms = Vec::new();
    while !b.done {
        let t0 = Instant::now();
        loop {
            if b.advance(g, Layer::Ground, &p, chunk) {
                break;
            }
            if t0.elapsed().as_micros() as u64 >= slice_us {
                break;
            }
        }
        frame_ms.push(t0.elapsed().as_secs_f64() * 1e3);
        if frame_ms.len() > 1_000_000 {
            break;
        }
    }
    (frame_ms.len(), frame_ms, b.pops_done)
}

fn bench_flow(seed: u64) {
    println!("\n## 3. 反向流场（多源 Dijkstra 10/14 代价，8 邻域不穿角；dist u32 + next u8）");
    let region = Rect::full(256, 256);
    let g = RectGrid::generate(256, 256, mix_seed(seed, 0x300, 256), 200);
    let p = g.profile(0);
    let mut rng = SplitMix64::new(mix_seed(seed, 0x301, 0));
    let goal = random_free_cell(&g, &mut rng);

    // ---- 256² 单目标 ----
    for _ in 0..2 {
        black_box(build_flow(&g, &[goal], Layer::Ground, 0, region).pops);
    }
    let reps = 9usize;
    let mut ms = Vec::with_capacity(reps);
    let mut pops = 0u64;
    let mut field = None;
    for _ in 0..reps {
        let t0 = Instant::now();
        let f = build_flow(&g, &[goal], Layer::Ground, 0, region);
        ms.push(t0.elapsed().as_secs_f64() * 1e3);
        pops = f.pops;
        field = Some(f);
    }
    let f = field.unwrap();
    let (m50, m95, m99, mmax, _) = stats(&ms);
    println!(
        "[flow] 256² 单目标全图建场: median={:.2} ms P95={:.2} ms P99={:.2} ms max={:.2} ms | pops={} reachable={} ({:.1}%) | mem={} KiB | 对照 EV-P12 BFS 1.96 ms(P95 2.40)",
        m50,
        m95,
        m99,
        mmax,
        pops,
        f.reachable(),
        f.reachable() as f64 / (256.0 * 256.0) * 100.0,
        f.mem_bytes() / 1024
    );

    // 回溯 & 单步
    let cells = sample_reachable(&f, &mut rng, 500);
    let mut chk_ns = Vec::new();
    let mut raw_ns = Vec::new();
    let mut out = Vec::with_capacity(512);
    let mut retrace_ok = true;
    for &c in &cells {
        let t0 = Instant::now();
        let cost = f.retrace(&g, c, Layer::Ground, &p, &mut out);
        chk_ns.push(t0.elapsed().as_secs_f64() * 1e9);
        let t0 = Instant::now();
        let raw = f.retrace_raw(c, &mut out);
        raw_ns.push(t0.elapsed().as_secs_f64() * 1e9);
        if cost != Some(f.dist_at(c)) || raw != cost {
            retrace_ok = false;
        }
    }
    let (c50, c95, _, _, _) = stats(&chk_ns);
    let (r50, r95, _, _, _) = stats(&raw_ns);
    let nstep = 200_000usize;
    let t0 = Instant::now();
    let mut acc = 0u64;
    for i in 0..nstep {
        let c = cells[i % cells.len()];
        if let Some(nb) = f.next_step(&g, c, Layer::Ground, &p) {
            acc += nb.x as u64 + nb.y as u64;
        }
    }
    let step_ns = t0.elapsed().as_secs_f64() * 1e9 / nstep as f64;
    black_box(acc);
    println!(
        "[flow] 256² 回溯(500 条随机可达): 复核回溯 P50={} P95={} | 原始指针回溯 P50={} P95={} | 单次 next_step(含 grid.step 复核)={} | 校验={}",
        fmt_ns(c50),
        fmt_ns(c95),
        fmt_ns(r50),
        fmt_ns(r95),
        fmt_per(step_ns),
        if retrace_ok { "PASS" } else { "FAIL" }
    );

    // 与 A* 对拍 30 条
    let mut astar = DenseAStar::new(g.w, g.h);
    let mut cmp_ok = true;
    let mut compared = 0usize;
    for &c in cells.iter().take(30) {
        let mut job = AStarJob::new(c, goal, Layer::Ground, 0, 2_000_000);
        let res = loop {
            match astar.poll(&mut job, &g, 1024, &|_| false) {
                Poll::Pending => continue,
                other => break other,
            }
        };
        match res {
            Poll::Found(_) => {
                if astar.last_cost != f.dist_at(c) {
                    cmp_ok = false;
                }
            }
            _ => cmp_ok = false,
        }
        compared += 1;
    }
    println!("[flow] 256² 与 A* 对拍 {compared} 条可达格代价一致={cmp_ok}");

    // 512 源
    let mut goals512: Vec<Cell> = (0..512).map(|_| random_free_cell(&g, &mut rng)).collect();
    goals512.sort_by_key(|c| (c.y, c.x));
    goals512.dedup();
    for _ in 0..2 {
        black_box(build_flow(&g, &goals512, Layer::Ground, 0, region).pops);
    }
    let mut ms512 = Vec::new();
    let mut pops512 = 0u64;
    let mut reach512 = 0usize;
    for _ in 0..7 {
        let t0 = Instant::now();
        let f2 = build_flow(&g, &goals512, Layer::Ground, 0, region);
        ms512.push(t0.elapsed().as_secs_f64() * 1e3);
        pops512 = f2.pops;
        reach512 = f2.reachable();
    }
    let (m512, m512p95, _, _, _) = stats(&ms512);
    println!(
        "[flow] 256² 多源 512 目标建场: median={:.2} ms P95={:.2} ms | pops={} reachable={} ({:.1}%)",
        m512,
        m512p95,
        pops512,
        reach512,
        reach512 as f64 / (256.0 * 256.0) * 100.0
    );

    // 墙体 / 多连通域
    let mut gw = g.clone();
    gw.wall_row(128);
    let (comp, _, _) = components_4(&gw);
    let mut goal_top = None;
    let mut goal_bot = None;
    for y in 0..128u32 {
        for x in 0..256u32 {
            if gw.is_passable(x, y) {
                goal_top = Some(Cell::new(x as u16, y as u16));
                break;
            }
        }
        if goal_top.is_some() {
            break;
        }
    }
    for y in 129..256u32 {
        for x in 0..256u32 {
            if gw.is_passable(x, y) {
                goal_bot = Some(Cell::new(x as u16, y as u16));
                break;
            }
        }
        if goal_bot.is_some() {
            break;
        }
    }
    let gt = goal_top.unwrap();
    let gb = goal_bot.unwrap();
    let ct = comp[gw.idx(gt.x as u32, gt.y as u32)];
    let cb = comp[gw.idx(gb.x as u32, gb.y as u32)];
    let mut size_t = 0usize;
    let mut size_b = 0usize;
    for &c in comp.iter() {
        if c == ct {
            size_t += 1;
        }
        if c == cb {
            size_b += 1;
        }
    }
    let f_top = build_flow(&gw, &[gt], Layer::Ground, 0, region);
    let f_both = build_flow(&gw, &[gt, gb], Layer::Ground, 0, region);
    let expect_both = if ct == cb { size_t } else { size_t + size_b };
    let wall_ok = f_top.reachable() == size_t && f_both.reachable() == expect_both;
    println!(
        "[flow] 256² 整行墙(第 128 行)多连通域: 上分量={} 下分量={} (不同分量={}) | 单目标可达={} 多源可达={} 期望={} | 校验={}",
        size_t,
        size_b,
        ct != cb,
        f_top.reachable(),
        f_both.reachable(),
        expect_both,
        if wall_ok { "PASS" } else { "FAIL" }
    );

    // 分片：固定工作量 vs 墙钟 1 ms
    let (slices, slice_ms, _) = flow_sliced_fixed(&g, &[goal], region, 4096);
    let ticks = slices.div_ceil(4);
    let (sm50, sm95, _, smax, _) = stats(&slice_ms);
    println!(
        "[flow] 256² 固定工作量分片(4096 pops/片, 4 片/tick=16384 pops/tick): slices={} ticks={} | 单片 P50={:.3} ms P95={:.3} ms max={:.3} ms",
        slices, ticks, sm50, sm95, smax
    );
    let mut frames_v = Vec::new();
    let mut total_v = Vec::new();
    let mut fms_all: Vec<f64> = Vec::new();
    for _ in 0..3 {
        let t0 = Instant::now();
        let (frames, fms, _) = flow_sliced_wall(&g, &[goal], region, 1000, 128);
        total_v.push(t0.elapsed().as_secs_f64() * 1e3);
        frames_v.push(frames as f64);
        fms_all.extend(fms.iter().copied());
    }
    let (fm50, _, _, fmmax, _) = stats(&fms_all);
    println!(
        "[flow] 256² 墙钟分片(1 ms/tick, 128 pops/块): frames={:.0}(三次 {:.0}/{:.0}/{:.0}) total={:.2} ms | 帧 ms P50={:.3} max={:.3} | 对照 EV-P12: BFS 1.96 ms → 2–3 帧",
        util::median(&frames_v),
        frames_v[0],
        frames_v[1],
        frames_v[2],
        util::median(&total_v),
        fm50,
        fmmax
    );

    // ---- 1024² / 2048² 全图 ----
    for &(w, single_reps) in &[(1024u32, 5usize), (2048u32, 2usize)] {
        let gg = RectGrid::generate(w, w, mix_seed(seed, 0x310, w as u64), 200);
        let reg = Rect::full(w, w);
        let pp = gg.profile(0);
        let mut rr = SplitMix64::new(mix_seed(seed, 0x311, w as u64));
        let goal_w = random_free_cell(&gg, &mut rr);
        // warmup
        black_box(build_flow(&gg, &[goal_w], Layer::Ground, 0, reg).pops);
        let mut msv = Vec::new();
        let mut popsv = 0u64;
        let mut reachv = 0usize;
        let mut memv = 0usize;
        for _ in 0..single_reps {
            let t0 = Instant::now();
            let ff = build_flow(&gg, &[goal_w], Layer::Ground, 0, reg);
            msv.push(t0.elapsed().as_secs_f64() * 1e3);
            popsv = ff.pops;
            reachv = ff.reachable();
            memv = ff.mem_bytes();
        }
        let (w50, w95, _, wmax, _) = stats(&msv);
        println!(
            "[flow] {}² 单目标全图 Dijkstra 建场: median={:.2} ms P95={:.2} ms max={:.2} ms (n={}) | pops={} reachable={} ({:.1}%) | mem={:.1} MiB",
            w,
            w50,
            w95,
            wmax,
            single_reps,
            popsv,
            reachv,
            reachv as f64 / (w as f64 * w as f64) * 100.0,
            memv as f64 / (1024.0 * 1024.0)
        );
        // 回溯抽样
        let ff = build_flow(&gg, &[goal_w], Layer::Ground, 0, reg);
        let cellsv = sample_reachable(&ff, &mut rr, 100);
        let mut chkv = Vec::new();
        let mut outv = Vec::new();
        for &c in &cellsv {
            let t0 = Instant::now();
            let cost = ff.retrace(&gg, c, Layer::Ground, &pp, &mut outv);
            chkv.push(t0.elapsed().as_secs_f64() * 1e9);
            assert_eq!(cost, Some(ff.dist_at(c)));
        }
        let (v50, v95, _, _, _) = stats(&chkv);
        // 固定分片
        let (sl, slms, _) = flow_sliced_fixed(&gg, &[goal_w], reg, 4096);
        let tk = sl.div_ceil(4);
        let (sl50, _, _, slmax, _) = stats(&slms);
        // 墙钟分片
        let (fr, frms, _) = flow_sliced_wall(&gg, &[goal_w], reg, 1000, 128);
        let (fr50, _, _, frmax, _) = stats(&frms);
        println!(
            "[flow] {}² 回溯 P50={} P95={} | 固定分片(4096/片): slices={} ticks={} 单片 P50={:.3} ms max={:.3} ms | 墙钟 1 ms/tick: frames={} 帧 P50={:.3} ms max={:.3} ms",
            w,
            fmt_ns(v50),
            fmt_ns(v95),
            sl,
            tk,
            sl50,
            slmax,
            fr,
            fr50,
            frmax
        );
    }
}

// ===========================================================================
// 4. PathQueue 分帧循环
// ===========================================================================

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mix {
    ShortOnly,
    Mixed,
}

fn sample_target(g: &RectGrid, rng: &mut SplitMix64, from: Cell, lo: u32, hi: u32) -> Cell {
    let max_d = hi / 10 + 2;
    for _ in 0..64 {
        let dx = rng.range(0, max_d);
        let dy = rng.range(0, max_d);
        let oct = octile(0, 0, dx, dy);
        if oct < lo || oct > hi {
            continue;
        }
        let tx = if rng.below(2) == 0 {
            from.x as i32 + dx as i32
        } else {
            from.x as i32 - dx as i32
        };
        let ty = if rng.below(2) == 0 {
            from.y as i32 + dy as i32
        } else {
            from.y as i32 - dy as i32
        };
        if tx < 0 || ty < 0 || tx >= g.w as i32 || ty >= g.h as i32 {
            continue;
        }
        if g.is_passable(tx as u32, ty as u32) {
            return Cell::new(tx as u16, ty as u16);
        }
    }
    for _ in 0..64 {
        let tx = (from.x as i32 + rng.range(0, 20) as i32 - 10).clamp(0, g.w as i32 - 1) as u32;
        let ty = (from.y as i32 + rng.range(0, 20) as i32 - 10).clamp(0, g.h as i32 - 1) as u32;
        if g.is_passable(tx, ty) {
            return Cell::new(tx as u16, ty as u16);
        }
    }
    from
}

fn gen_arrivals(
    g: &RectGrid,
    seed: u64,
    ticks: u64,
    per_tick: usize,
    mix: Mix,
) -> Vec<Vec<PathReq>> {
    let mut rng = SplitMix64::new(seed);
    let n_ent = 2000usize;
    let mut ent_pos = vec![Cell::new(0, 0); n_ent];
    for e in 0..n_ent {
        let (x, y) = loop {
            let x = rng.below(g.w);
            let y = rng.below(g.h);
            if g.is_passable(x, y) {
                break (x, y);
            }
        };
        ent_pos[e] = Cell::new(x as u16, y as u16);
    }
    let mut last_issue = vec![u64::MAX; n_ent];
    let mut next_id = 0u64;
    let mut out = vec![Vec::new(); ticks as usize];
    for t in 0..ticks {
        for _ in 0..per_tick {
            let mut chosen = None;
            for _ in 0..8 {
                let e = rng.below(n_ent as u32) as usize;
                if last_issue[e] == u64::MAX || last_issue[e] + 6 <= t {
                    chosen = Some(e);
                    break;
                }
            }
            let Some(e) = chosen else { continue };
            last_issue[e] = t;
            let (lo, hi) = match mix {
                Mix::ShortOnly => (80u32, 320u32),
                Mix::Mixed => {
                    let r = rng.below(100);
                    if r < 70 {
                        (80, 320)
                    } else if r < 90 {
                        (480, 960)
                    } else {
                        (1600, 2400)
                    }
                }
            };
            let from = ent_pos[e];
            let to = sample_target(g, &mut rng, from, lo, hi);
            let pr = rng.below(100);
            let priority: u8 = if pr < 10 {
                0
            } else if pr < 30 {
                1
            } else if pr < 70 {
                2
            } else {
                3
            };
            let kind = match priority {
                0 => ReqKind::Flee,
                1 => ReqKind::Job,
                2 => ReqKind::Move,
                _ => ReqKind::Idle,
            };
            let req = PathReq::new(next_id, e as u32, from, to, priority, kind, t);
            next_id += 1;
            out[t as usize].push(req);
        }
    }
    out
}

/// 每个实体只发 1 次请求（唯一实体）的到达序列；用于切片无关性对照（不会因完成 tick 不同触发替换）。
fn gen_unique_arrivals(
    g: &RectGrid,
    seed: u64,
    n: usize,
    per_tick: usize,
    mix: Mix,
) -> Vec<Vec<PathReq>> {
    let mut rng = SplitMix64::new(seed);
    let ticks = n.div_ceil(per_tick);
    let mut out = vec![Vec::new(); ticks];
    for id in 0..n {
        let (fx, fy) = loop {
            let x = rng.below(g.w);
            let y = rng.below(g.h);
            if g.is_passable(x, y) {
                break (x, y);
            }
        };
        let (lo, hi) = match mix {
            Mix::ShortOnly => (80u32, 320u32),
            Mix::Mixed => {
                let r = rng.below(100);
                if r < 70 {
                    (80, 320)
                } else if r < 90 {
                    (480, 960)
                } else {
                    (1600, 2400)
                }
            }
        };
        let from = Cell::new(fx as u16, fy as u16);
        let to = sample_target(g, &mut rng, from, lo, hi);
        let pr = rng.below(100);
        let priority: u8 = if pr < 10 {
            0
        } else if pr < 30 {
            1
        } else if pr < 70 {
            2
        } else {
            3
        };
        let kind = match priority {
            0 => ReqKind::Flee,
            1 => ReqKind::Job,
            2 => ReqKind::Move,
            _ => ReqKind::Idle,
        };
        let t = (id / per_tick) as u64;
        let req = PathReq::new(id as u64, id as u32, from, to, priority, kind, t);
        out[t as usize].push(req);
    }
    out
}

struct QueueReport {
    tick_ms: Vec<f64>,
    exp_per_tick: Vec<f64>,
    comp_per_tick: Vec<f64>,
    total_ms: f64,
    total_expansions: u64,
    found: u64,
    no: u64,
    unknown: u64,
    cancelled: u64,
    rejected: u64,
    dropped: u64,
    admitted: u64,
    wait_ticks: Vec<f64>,
    wait_us: Vec<f64>,
    max_in_flight: usize,
    max_pending: usize,
    deferred_ticks: u64,
    deferred_req_ticks: u64,
    result_hash: u64,
    pending_end: usize,
    in_flight_end: usize,
    results_len: usize,
    skipped_busy: u64,
}

fn run_queue_scenario(
    g: &RectGrid,
    arrivals: &[Vec<PathReq>],
    cfg: QueueCfg,
) -> (QueueReport, PathQueue) {
    let mut q = PathQueue::new(cfg);
    let mut now_us = 0u64;
    let ticks = arrivals.len();
    let mut tick_ms = Vec::with_capacity(ticks);
    let mut exp_per_tick = Vec::with_capacity(ticks);
    let mut comp_per_tick = Vec::with_capacity(ticks);
    let mut deferred_ticks = 0u64;
    let mut skipped_busy = 0u64;
    let t_all = Instant::now();
    for (t, reqs) in arrivals.iter().enumerate() {
        for r in reqs {
            // 每实体在途 ≤1：模拟「已有路径请求的实体不再重复发起」（防请求风暴）
            if q.is_busy(r.entity) {
                skipped_busy += 1;
                continue;
            }
            q.submit(r.clone(), now_us);
        }
        let st = q.tick(g, t as u64, now_us);
        now_us += (st.tick_ms * 1000.0) as u64;
        tick_ms.push(st.tick_ms);
        exp_per_tick.push(st.expansions as f64);
        comp_per_tick.push(st.completed as f64);
        if st.deferred {
            deferred_ticks += 1;
        }
    }
    let total_ms = t_all.elapsed().as_secs_f64() * 1e3;
    let (found, no, unknown, cancelled, rejected, dropped) = q.outcome_counts();
    let mut wait_ticks = Vec::new();
    let mut wait_us = Vec::new();
    for r in &q.results {
        if matches!(
            r.outcome,
            ReqOutcome::Found { .. } | ReqOutcome::No { .. } | ReqOutcome::Unknown { .. }
        ) {
            wait_ticks.push((r.done_tick - r.issued_tick) as f64);
            wait_us.push(r.wait_us as f64);
        }
    }
    let rep = QueueReport {
        tick_ms,
        exp_per_tick,
        comp_per_tick,
        total_ms,
        total_expansions: q.total_expansions,
        found,
        no,
        unknown,
        cancelled,
        rejected,
        dropped,
        admitted: q.total_admitted,
        wait_ticks,
        wait_us,
        max_in_flight: q.max_in_flight,
        max_pending: q.max_pending,
        deferred_ticks,
        deferred_req_ticks: q.deferred_req_ticks,
        result_hash: q.result_hash(),
        pending_end: q.pending,
        in_flight_end: q.in_flight_len(),
        results_len: q.results.len(),
        skipped_busy,
    };
    (rep, q)
}

fn print_queue_report(label: &str, rep: &QueueReport, ticks: usize) {
    let (t50, t95, t99, tmax, tmean) = stats(&rep.tick_ms);
    let (w50, w95, w99, _, _) = stats(&rep.wait_ticks);
    let (u50, u95, u99, _, _) = stats(&rep.wait_us);
    let exp_total: f64 = rep.exp_per_tick.iter().sum();
    let comp_total: f64 = rep.comp_per_tick.iter().sum();
    let throughput = comp_total / (rep.total_ms / 1000.0);
    let ns_exp = rep.total_ms * 1e6 / rep.total_expansions.max(1) as f64;
    println!(
        "[queue] {label}: ticks={ticks} wall={:.1} ms | tick_ms P50={:.3} P95={:.3} P99={:.3} max={:.3} mean={:.3} | exp/tick mean={:.0} | admitted={} skipped_busy={} completed={:.0} (found={} no={} unknown={} cancelled={} rejected={} dropped={}) | 每 tick 完成均值={:.1} | 吞吐={:.0} req/s | 等待 ticks P50={:.0} P95={:.0} P99={:.0} | 等待墙钟 P50={:.2} ms P95={:.2} ms P99={:.2} ms | max_inflight={} max_pending={} | deferred_ticks={} deferred_req_ticks={} | 期末 pending={} inflight={} | ns/扩展={:.1}",
        rep.total_ms,
        t50,
        t95,
        t99,
        tmax,
        tmean,
        exp_total / ticks as f64,
        rep.admitted,
        rep.skipped_busy,
        comp_total,
        rep.found,
        rep.no,
        rep.unknown,
        rep.cancelled,
        rep.rejected,
        rep.dropped,
        comp_total / ticks as f64,
        throughput,
        w50,
        w95,
        w99,
        u50 / 1000.0,
        u95 / 1000.0,
        u99 / 1000.0,
        rep.max_in_flight,
        rep.max_pending,
        rep.deferred_ticks,
        rep.deferred_req_ticks,
        rep.pending_end,
        rep.in_flight_end,
        ns_exp
    );
}

fn bench_queue(seed: u64) {
    println!(
        "\n## 4. PathQueue 分帧循环（优先级桶 0–3，每请求单片 64 扩展，每 tick ≤4096 扩展，墙钟守卫 slice_us）"
    );
    let g = RectGrid::generate(1024, 1024, mix_seed(seed, 0x400, 1024), 200);
    let ticks = 200usize;
    let mixed = gen_arrivals(&g, mix_seed(seed, 0x401, 0), ticks as u64, 40, Mix::Mixed);
    let short_only = gen_arrivals(
        &g,
        mix_seed(seed, 0x402, 1),
        ticks as u64,
        60,
        Mix::ShortOnly,
    );
    let n_mixed: usize = mixed.iter().map(|v| v.len()).sum();
    let n_short: usize = short_only.iter().map(|v| v.len()).sum();
    println!(
        "[queue] 工作负载: 1024² 20% 障碍, 2000 实体, ticks={ticks} | mixed: 40 req/tick 共 {} (70% 短 8–32格 / 20% 中 48–96格 / 10% 长 160–240格; 优先级 10/20/40/30%) | short_only: 60 req/tick 共 {}",
        n_mixed, n_short
    );

    // 1) mixed 700 µs
    let cfg700 = QueueCfg {
        wall_clock: true,
        slice_us: 700,
        ..QueueCfg::default()
    };
    let (rep, _q) = run_queue_scenario(&g, &mixed, cfg700);
    print_queue_report("mixed 700µs(典型预算)", &rep, ticks);
    // 2) mixed 1000 µs
    let cfg1000 = QueueCfg {
        wall_clock: true,
        slice_us: 1000,
        ..QueueCfg::default()
    };
    let (rep, _q) = run_queue_scenario(&g, &mixed, cfg1000);
    print_queue_report("mixed 1000µs(P95 守卫)", &rep, ticks);
    // 3) short_only 700 µs
    let (rep, _q) = run_queue_scenario(&g, &short_only, cfg700);
    print_queue_report("short_only 700µs", &rep, ticks);
    // 4) short_only 1000 µs
    let (rep, _q) = run_queue_scenario(&g, &short_only, cfg1000);
    print_queue_report("short_only 1000µs", &rep, ticks);
    // 4b) 轻载 mixed（2 req/tick，700 µs）：需求低于预算时的等待延迟
    let light = gen_arrivals(&g, mix_seed(seed, 0x404, 3), ticks as u64, 2, Mix::Mixed);
    let (rep, _q) = run_queue_scenario(&g, &light, cfg700);
    print_queue_report("light mixed 2req/tick 700µs", &rep, ticks);

    // 5) 固定工作量（4096 扩展/tick，无墙钟）——确定性模式
    let cfg_fixed = QueueCfg {
        wall_clock: false,
        slice_us: 0,
        ..QueueCfg::default()
    };
    let (rep, q_fixed) = run_queue_scenario(&g, &mixed, cfg_fixed);
    print_queue_report("mixed 固定工作量(4096 扩展/tick, 无墙钟)", &rep, ticks);
    println!(
        "[queue] 固定工作量结果哈希=0x{:016X} (跨运行应一致; 供 3 次运行对拍)",
        rep.result_hash
    );

    // 6) 切片无关性：固定工作量下 slice=64/128/256 结果哈希一致（300 个唯一实体各发 1 条短距请求，避免因完成 tick 不同触发替换）
    let mut mixed_s = gen_unique_arrivals(&g, mix_seed(seed, 0x403, 2), 300, 20, Mix::ShortOnly);
    let ticks_s = 400usize;
    mixed_s.resize(ticks_s, Vec::new());
    let mut hashes: Vec<(u32, u64, [u64; 6])> = Vec::new();
    for &slice in &[64u32, 128, 256] {
        let cfg = QueueCfg {
            wall_clock: false,
            slice_us: 0,
            slice_expansions: slice,
            ..QueueCfg::default()
        };
        let (r, _) = run_queue_scenario(&g, &mixed_s, cfg);
        hashes.push((
            slice,
            r.result_hash,
            [r.found, r.no, r.unknown, r.cancelled, r.rejected, r.dropped],
        ));
    }
    let eq = hashes.iter().all(|h| h.1 == hashes[0].1);
    println!(
        "[queue] 切片无关性(固定工作量, 300 唯一实体各 1 条短距请求, ticks={ticks_s}): slice64=0x{:016X} slice128=0x{:016X} slice256=0x{:016X} | 结果一致={} | counts={:?}",
        hashes[0].1, hashes[1].1, hashes[2].1, eq, hashes[0].2
    );
    println!(
        "[queue] 参数关系: 384 预算=6 片(64/片), 2048 预算=32 片; 每 tick 4096 扩展=64 片; 单片 64 扩展实测 ≈ {:.1} ns/扩展 → 4096 扩展 ≈ {:.2} ms",
        rep.total_ms * 1e6 / rep.total_expansions.max(1) as f64,
        rep.total_ms / ticks as f64
    );
    let _ = q_fixed;
}

// ===========================================================================
// 5. 确定性
// ===========================================================================

fn determinism_fingerprint(seed: u64) -> (u64, String) {
    // --- grid ---
    let g = RectGrid::generate(512, 512, mix_seed(seed, 0xD0, 0), 200);
    let mut hs = Fnv1a64::new();
    for &c in &g.cost {
        hs.write_u16(c);
    }
    // --- spatial ---
    let w = 512u32;
    let n = 3000usize;
    let mut rng = SplitMix64::new(mix_seed(seed, 0xD1, 0));
    let pos: Vec<u32> = (0..n).map(|_| pack(rng.below(w), rng.below(w))).collect();
    let ids: Vec<u32> = (0..n as u32).collect();
    let mut idx = SpatialIndex::new();
    idx.rebuild(w, w, &ids, &pos, 0);
    for &v in &idx.starts {
        hs.write_u32(v);
    }
    for &v in &idx.ids {
        hs.write_u32(v);
    }
    let mut pres = BlockPresenceSet::new();
    pres.build(w, w, &pos);
    for c in &pres.data {
        for &b in &c.bits {
            hs.write_u64(b);
        }
        hs.write_u16(c.count);
    }
    let mut occ = Occupancy::new();
    occ.build(w, w, &pos);
    for &v in &occ.ground {
        hs.write_u32(v);
    }
    let spatial_h = hs.finish();

    // --- astar (dense & sparse 对拍) ---
    let mut ha = Fnv1a64::new();
    let mut astar = DenseAStar::new(g.w, g.h);
    let pairs = make_pairs(&g, 60, 80, 320, mix_seed(seed, 0xD2, 0));
    for q in &pairs {
        let d = run_dense_query(&g, &mut astar, *q, 384, 2048, true, 64, NeighborMode::Eight);
        let (s, _) = run_sparse_query(&g, *q, 384, 2048, true, 64, NeighborMode::Eight);
        assert_eq!(d.outcome, s.outcome, "dense/sparse outcome mismatch");
        assert_eq!(d.expanded, s.expanded, "dense/sparse expanded mismatch");
        assert_eq!(d.cost, s.cost, "dense/sparse cost mismatch");
        assert_eq!(d.path_hash, s.path_hash, "dense/sparse path mismatch");
        ha.write_u32(d.expanded);
        ha.write_u32(d.cost);
        ha.write_bytes(&[d.outcome]);
        ha.write_u64(d.path_hash);
    }
    let astar_h = ha.finish();

    // --- flow ---
    let mut hf = Fnv1a64::new();
    let region = Rect::full(256, 256);
    let mut rf = SplitMix64::new(mix_seed(seed, 0xD3, 0));
    let goal = random_free_cell(&g, &mut rf);
    let f = build_flow(&g, &[goal], Layer::Ground, 0, region);
    for &d in &f.dist {
        hf.write_u32(d);
    }
    hf.write_bytes(&f.next);
    let flow_h = hf.finish();

    // --- queue (固定工作量) ---
    let cfg = QueueCfg {
        wall_clock: false,
        slice_us: 0,
        expansions_per_tick: 1024,
        admit_per_tick: 64,
        ..QueueCfg::default()
    };
    let arrivals = gen_arrivals(&g, mix_seed(seed, 0xD4, 0), 60, 12, Mix::ShortOnly);
    let (rep, _q) = run_queue_scenario(&g, &arrivals, cfg);
    let mut hq = Fnv1a64::new();
    hq.write_u64(rep.result_hash);
    hq.write_u64(rep.total_expansions);
    for v in [
        rep.found,
        rep.no,
        rep.unknown,
        rep.cancelled,
        rep.rejected,
        rep.dropped,
        rep.admitted,
    ] {
        hq.write_u64(v);
    }
    let queue_h = hq.finish();

    let mut h = Fnv1a64::new();
    h.write_u64(spatial_h);
    h.write_u64(astar_h);
    h.write_u64(flow_h);
    h.write_u64(queue_h);
    (
        h.finish(),
        format!(
            "spatial={spatial_h:016X} astar={astar_h:016X} flow={flow_h:016X} queue={queue_h:016X}"
        ),
    )
}

fn bench_determinism(seed: u64) {
    println!("\n## 5. 确定性（同种子双实例逐字节一致）");
    let (a, ba) = determinism_fingerprint(seed);
    let (b, bb) = determinism_fingerprint(seed);
    println!(
        "[det] 双实例 A=0x{a:016X} B=0x{b:016X} equal={} | A: {ba} | B: {bb}",
        a == b
    );
    println!("[det] 本进程确定性指纹=0x{a:016X}（同种子跨运行应一致；与 run1/run2/run3 对照）");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn determinism_two_instances_identical() {
        let (a, _) = determinism_fingerprint(0xABCD_1234);
        let (b, _) = determinism_fingerprint(0xABCD_1234);
        assert_eq!(a, b);
    }

    #[test]
    fn passgrid_adapter_costs_are_admissible() {
        let g = RectGrid::generate(64, 64, 1, 100);
        let p = g.profile(0);
        for y in 0..64u32 {
            for x in 0..64u32 {
                if !g.is_passable(x, y) {
                    continue;
                }
                for &(dx, dy) in &grid::DIR8 {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx < 0 || ny < 0 || nx >= 64 || ny >= 64 {
                        continue;
                    }
                    let a = Cell::new(x as u16, y as u16);
                    let b = Cell::new(nx as u16, ny as u16);
                    if let Some(c) = g.step(a, b, Layer::Ground, &p) {
                        let oct = octile(x, y, nx as u32, ny as u32);
                        assert!(c >= oct, "inadmissible step cost {c} < octile {oct}");
                        assert!(c >= 10);
                    }
                }
            }
        }
    }
}
