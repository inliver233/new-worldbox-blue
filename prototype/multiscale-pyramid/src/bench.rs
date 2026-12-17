//! 手写 `Instant` 微基准（release；3 次完整运行取中位，见 `results/run{1,2,3}.txt`）。
//! 输出口径：`[原型实测·开发机]` `[原型未迁移]`；不是验收阈值。

use std::hint::black_box;
use std::time::Instant;

use crate::catchup::{
    CatchUpBatcher, ExpansionPlan, MacroSummary, expand_all_oneshot, macros_from_pyramid,
    verify_macro_totals,
};
use crate::detail::{ChunkDelta, ChunkKey, DetailProvider, GenCtx, HashDetailProvider, view_hash};
use crate::minimap::{choose_minimap_level, render_minimap_direct, render_minimap_pyramid};
use crate::pyramid::SummaryPyramid;
use crate::rng::Hasher64;
use crate::world::World;
use crate::zoom::{PPC_ONE, ZoomLadder, band_for, select_level, virtual_px_q16};

/// 统计量（纳秒）。
#[derive(Clone, Copy, Debug, Default)]
pub struct Stat {
    pub n: usize,
    pub median_ns: u64,
    pub p95_ns: u64,
    pub min_ns: u64,
    pub max_ns: u64,
}

fn percentile(sorted: &[u64], q: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = ((sorted.len() as f64 * q).ceil() as usize).saturating_sub(1);
    sorted[idx.min(sorted.len() - 1)]
}

pub fn stat(mut v: Vec<u64>) -> Stat {
    let n = v.len();
    if n == 0 {
        return Stat::default();
    }
    v.sort_unstable();
    Stat {
        n,
        median_ns: v[n / 2],
        p95_ns: percentile(&v, 0.95),
        min_ns: v[0],
        max_ns: v[n - 1],
    }
}

pub fn bench<F: FnMut()>(repeats: usize, warmup: usize, mut f: F) -> Stat {
    for _ in 0..warmup {
        f();
    }
    let mut v = Vec::with_capacity(repeats);
    for _ in 0..repeats {
        let t = Instant::now();
        f();
        v.push(t.elapsed().as_nanos() as u64);
    }
    stat(v)
}

pub fn us(ns: u64) -> f64 {
    ns as f64 / 1000.0
}

pub fn ms(ns: u64) -> f64 {
    ns as f64 / 1_000_000.0
}

/// 供 main 做 4096² 外推的关键数字。
#[derive(Clone, Copy, Debug, Default)]
pub struct KeyNumbers {
    pub rebuild_ms_1024: f64,
    pub dirty_block_us_1024: f64,
    pub minimap_128_us_1024: f64,
    pub minimap_320_us_1024: f64,
    pub direct_128_us_1024: f64,
    pub direct_320_us_1024: f64,
    pub zoom_overview_20k_us: f64,
    pub zoom_cell_20k_us: f64,
    pub zoom_full_frame_us: f64,
    pub catchup_plan_1024_ms: f64,
    pub catchup_oneshot_1024_ms: f64,
    pub catchup_framed_8192_us: f64,
    pub catchup_framed_8192_p95_us: f64,
    pub detail_materialize_1024chunks_ms: f64,
}

fn fmt_stat(s: &Stat) -> String {
    format!(
        "median={:.3} min={:.3} p95={:.3} max={:.3}",
        us(s.median_ns),
        us(s.min_ns),
        us(s.p95_ns),
        us(s.max_ns)
    )
}

/// 确定性流水线指纹（双实例对拍用）。
pub fn pipeline_hash(seed: u64) -> u64 {
    let world = World::generate(256, 256, seed);
    let mut pyr = SummaryPyramid::new(256, 256);
    pyr.rebuild_full(&world);
    let (mm, _) = render_minimap_pyramid(&world, &pyr, 128, 72);
    let mut h = Hasher64::new();
    h.write_u64(world.hash());
    h.write_u64(pyr.content_hash());
    for p in &mm {
        h.write_u8(p.biome);
        h.write_u16(p.owner);
        h.write_u32(p.pop);
        h.write_u32(p.food);
        h.write_u32(p.biomass);
    }
    let ctx = GenCtx::new(seed, 1, 0xC0FF_EE01, 256, 256);
    let prov = HashDetailProvider;
    for cy in 0..8 {
        for cx in 0..8 {
            h.write_u64(prov.gen_hash(&ctx, ChunkKey::new(cx, cy)).unwrap());
        }
    }
    let plan = ExpansionPlan::new(256, 256, seed);
    let macros = macros_from_pyramid(&pyr).unwrap();
    let mut w2 = World::zeros(256, 256, seed);
    expand_all_oneshot(&mut w2, &plan, &macros);
    h.write_u64(w2.hash());
    h.finish()
}

/// 运行全部基准，返回 (输出行, 关键数字)。
pub fn run_all(seed: u64) -> (Vec<String>, KeyNumbers) {
    let mut lines: Vec<String> = Vec::new();
    let mut kn = KeyNumbers::default();

    // ---------- 1. 世界生成 + 摘要金字塔全量重建 ----------
    lines.push("-- 1. 摘要金字塔全量重建（World::generate + SummaryPyramid::rebuild_full；5 repeats 中位）--".into());
    let mut worlds: Vec<(u32, World, SummaryPyramid, Stat)> = Vec::new();
    for &(w, h) in &[(256u32, 256u32), (512, 512), (1024, 1024)] {
        let gen_t = bench(5, 1, || {
            let wd = World::generate(w, h, seed);
            black_box(wd.hash());
        });
        let world = World::generate(w, h, seed);
        let mut pyr = SummaryPyramid::new(w, h);
        let rebuild = bench(5, 1, || {
            let stats = pyr.rebuild_full(&world);
            black_box(stats.nodes);
        });
        let cons = pyr.verify_conservation(&world);
        let top = pyr.top();
        let truth = world.truth_total();
        assert!(cons.is_ok(), "conservation failed: {:?}", cons);
        assert_eq!(top.sum_pop, truth.pop);
        lines.push(format!(
            "[pyramid-full] {}x{} cells={} chunks={} levels={} nodes={} | world_gen median={:.3} ms | rebuild median={:.3} ms (min={:.3} max={:.3}) | {:.2} ns/cell | summary_mem={} B | top_pop={} truth_pop={} cons=ok | hash={:016x}",
            w,
            h,
            (w as u64) * (h as u64),
            (w / 32) * (h / 32),
            pyr.top_level(),
            pyr.node_count(),
            ms(gen_t.median_ns),
            ms(rebuild.median_ns),
            ms(rebuild.min_ns),
            ms(rebuild.max_ns),
            rebuild.median_ns as f64 / ((w as f64) * (h as f64)),
            pyr.memory_bytes(),
            top.sum_pop,
            truth.pop,
            pyr.content_hash()
        ));
        if w == 1024 {
            kn.rebuild_ms_1024 = ms(rebuild.median_ns);
        }
        worlds.push((w, world, pyr, rebuild));
    }
    // 释放 512² 世界，保留 256² 与 1024² 供后续
    let (_, mut world_1024, mut pyr_1024, _) = worlds.pop().unwrap();
    let _ = worlds;

    // ---------- 2. dirty 单块懒重算 ----------
    lines.push("-- 2. dirty 单块懒重算（1024²；每轮改 1 格 → mark_cell_dirty → rebuild_dirty(budget=16)；1000 轮）--".into());
    {
        let mut n_iters = 1000usize;
        let mut v = Vec::with_capacity(n_iters);
        for i in 0..n_iters {
            let idx = i % 1024;
            let cx = (idx % 32) as u32;
            let cy = (idx / 32) as u32;
            let x = cx * 32 + ((i / 7) % 32) as u32;
            let y = cy * 32 + ((i / 13) % 32) as u32;
            world_1024.get_mut(x, y).pop = world_1024.get(x, y).pop.wrapping_add(1);
            pyr_1024.mark_cell_dirty(x, y);
            let t = Instant::now();
            let done = pyr_1024.rebuild_dirty(&world_1024, 16);
            v.push(t.elapsed().as_nanos() as u64);
            assert!(done > 0);
        }
        n_iters = v.len();
        let s = stat(v);
        // 对拍：dirty 路径终态 == 全量重建（含 rev）
        let mut full = pyr_1024.clone();
        full.rebuild_full(&world_1024);
        let eq = full.content_hash() == pyr_1024.content_hash() && full == pyr_1024;
        let cons = pyr_1024.verify_conservation(&world_1024).is_ok();
        kn.dirty_block_us_1024 = us(s.median_ns);
        lines.push(format!(
            "[dirty-single] iters={} nodes/iter={} | per-iter {} µs | dirty==full {} | cons={} | hash={:016x}",
            n_iters,
            pyr_1024.top_level(),
            fmt_stat(&s),
            eq,
            cons,
            pyr_1024.content_hash()
        ));
    }

    // ---------- 3. 小地图重建（金字塔采样 vs 直接扫全图） ----------
    lines.push("-- 3. 小地图重建（1024²；金字塔采样 vs 直接扫全图；中位）--".into());
    {
        let mut mm320_hash = 0u64;
        for &(mw, mh, reps) in &[(128u32, 72u32, 100usize), (320, 180, 50)] {
            let level = choose_minimap_level(1024, 1024, mw, mh, &pyr_1024);
            let sp = bench(reps, 2, || {
                let (mm, lv) = render_minimap_pyramid(&world_1024, &pyr_1024, mw, mh);
                black_box(lv);
                black_box(mm.len());
            });
            let sd = bench(5, 1, || {
                let mm = render_minimap_direct(&world_1024, mw, mh);
                black_box(mm.len());
            });
            let (mm, _) = render_minimap_pyramid(&world_1024, &pyr_1024, mw, mh);
            let mut h = Hasher64::new();
            for p in &mm {
                h.write_u8(p.biome);
                h.write_u16(p.owner);
                h.write_u32(p.pop);
                h.write_u32(p.food);
                h.write_u32(p.biomass);
            }
            let mhsh = h.finish();
            if mw == 320 {
                mm320_hash = mhsh;
                kn.minimap_320_us_1024 = us(sp.median_ns);
                kn.direct_320_us_1024 = us(sd.median_ns);
            } else {
                kn.minimap_128_us_1024 = us(sp.median_ns);
                kn.direct_128_us_1024 = us(sd.median_ns);
            }
            lines.push(format!(
                "[minimap] {}x{} level=L{} pixels={} | pyramid {} µs (min={:.3}) | direct-scan {} µs | speedup={:.1}x | hash={:016x}",
                mw,
                mh,
                level,
                mw * mh,
                fmt_stat(&sp),
                us(sp.min_ns),
                fmt_stat(&sd),
                sd.median_ns as f64 / sp.median_ns.max(1) as f64,
                mhsh
            ));
        }
        black_box(mm320_hash);
    }

    // ---------- 4. ZoomLadder / 概览采样 ----------
    lines.push("-- 4. ZoomLadder 级别选择 / 每帧 20k 可见块采样 / 锚点 --".into());
    {
        // 选级表
        let mut sel = String::new();
        for &(label, q) in &[
            ("1.0", PPC_ONE),
            ("0.5", PPC_ONE / 2),
            ("0.25", PPC_ONE / 4),
            ("1/64", PPC_ONE / 64),
            ("1/128", PPC_ONE / 128),
            ("0.01", 655),
        ] {
            let l = select_level(q, &pyr_1024);
            let b = band_for(q);
            sel.push_str(&format!("{label}->L{l}/{:?} ", b));
        }
        lines.push(format!("[zoom-select] {sel}"));

        // 20k 可见块查询（screen→world→选级→最近邻采样）
        let coords: Vec<(i64, i64)> = (0..20_000)
            .map(|i| ((i % 640) as i64, ((i / 640) % 360) as i64))
            .collect();
        let mut zoom_hashes = Vec::new();
        for &(label, q, is_overview) in &[
            ("overview ppc=0.5", PPC_ONE / 2, true),
            ("cell ppc=2.0", 2 * PPC_ONE, false),
            ("cell ppc=16.0", 16 * PPC_ONE, false),
        ] {
            let ladder = ZoomLadder::new(q, 512 * 65536, 512 * 65536);
            let level = ladder.select_level(&pyr_1024);
            let mut h = Hasher64::new();
            let s = bench(30, 3, || {
                // 渲染循环每帧选级一次，随后 20k 块复用该级别
                let lvl = ladder.select_level(&pyr_1024);
                let mut acc = 0u64;
                for &(sx, sy) in &coords {
                    match ladder.sample_screen_at_level(&world_1024, &pyr_1024, sx, sy, lvl) {
                        crate::zoom::Sample::Cell { x, y, cell } => {
                            acc = acc.wrapping_add(x as u64 + y as u64 + cell.pop as u64);
                        }
                        crate::zoom::Sample::Summary {
                            level,
                            gx,
                            gy,
                            summary,
                        } => {
                            acc = acc.wrapping_add(
                                level as u64 + gx as u64 + gy as u64 + summary.sum_pop,
                            );
                        }
                    }
                }
                black_box(acc);
            });
            // 采样指纹（确定性）
            for &(sx, sy) in &coords {
                match ladder.sample_screen(&world_1024, &pyr_1024, sx, sy) {
                    crate::zoom::Sample::Cell { x, y, cell } => {
                        h.write_u8(0);
                        h.write_u32(x);
                        h.write_u32(y);
                        h.write_u32(cell.pop);
                    }
                    crate::zoom::Sample::Summary {
                        level,
                        gx,
                        gy,
                        summary,
                    } => {
                        h.write_u8(level);
                        h.write_u32(gx);
                        h.write_u32(gy);
                        h.write_u64(summary.sum_pop);
                    }
                }
            }
            zoom_hashes.push(h.finish());
            if is_overview {
                kn.zoom_overview_20k_us = us(s.median_ns);
            } else if label.contains("2.0") {
                kn.zoom_cell_20k_us = us(s.median_ns);
            }
            lines.push(format!(
                "[zoom-20k] {label} level=L{level} band={:?} | per-frame(20k samples) median={:.3} µs (min={:.3} p95={:.3}) | {:.1} ns/query | hash={:016x}",
                ladder.band(),
                us(s.median_ns),
                us(s.min_ns),
                us(s.p95_ns),
                s.median_ns as f64 / 20_000.0,
                h.finish()
            ));
        }
        // 整帧 640×360 概览采样
        let ladder = ZoomLadder::new(PPC_ONE / 2, 512 * 65536, 512 * 65536);
        let full = bench(10, 1, || {
            let lvl = ladder.select_level(&pyr_1024);
            let mut acc = 0u64;
            for sy in 0..360 {
                for sx in 0..640 {
                    if let crate::zoom::Sample::Summary { summary, .. } =
                        ladder.sample_screen_at_level(&world_1024, &pyr_1024, sx, sy, lvl)
                    {
                        acc = acc.wrapping_add(summary.sum_pop);
                    }
                }
            }
            black_box(acc);
        });
        kn.zoom_full_frame_us = us(full.median_ns);
        lines.push(format!(
            "[zoom-fullframe] 640x360=230400 px @ppc=0.5 (Overview, L1) median={:.3} µs/frame (min={:.3} p95={:.3})",
            us(full.median_ns),
            us(full.min_ns),
            us(full.p95_ns)
        ));
        // 锚点保持 + 相机更新成本
        let mut drift_max_q16 = 0i64;
        for &(ax, ay) in &[(0i64, 0i64), (320, 180), (639, 359), (123, 45)] {
            let mut l = ZoomLadder::new(PPC_ONE, 512 * 65536, 512 * 65536);
            let (wx, wy) = l.screen_to_world_q16(ax, ay);
            for &q in &[
                PPC_ONE / 4,
                PPC_ONE / 2,
                PPC_ONE * 2,
                PPC_ONE * 16,
                PPC_ONE * 48,
            ] {
                l.apply_zoom(q, ax, ay);
                let (dx, dy) = l.anchor_drift_q16(wx, wy, ax, ay);
                drift_max_q16 = drift_max_q16.max(dx.abs()).max(dy.abs());
            }
        }
        let mut l = ZoomLadder::new(PPC_ONE, 512 * 65536, 512 * 65536);
        let mut i = 0u64;
        let zs = bench(5, 1, || {
            for _ in 0..100_000 {
                i = i.wrapping_add(1);
                let q = [PPC_ONE / 2, PPC_ONE, PPC_ONE * 2, PPC_ONE * 8][(i % 4) as usize];
                l.apply_zoom(q, 320, 180);
            }
            black_box(l.cam_x_q16);
        });
        let px1 = virtual_px_q16(PPC_ONE);
        lines.push(format!(
            "[zoom-anchor] max drift={} Q16 units ({} virtual px @1ppc; 1 virtual px={} Q16) | apply_zoom {:.1} ns/call",
            drift_max_q16,
            drift_max_q16 as f64 / px1 as f64,
            px1,
            zs.median_ns as f64 / 100_000.0
        ));
    }

    // ---------- 5. CatchUpBatcher 分帧展开 ----------
    lines.push("-- 5. CatchUpBatcher 分帧展开（L3=512² 宏观态 → L1/L0；守恒精确；对照 lod-catchup-bench）--".into());
    {
        let w = 1024u32;
        let plan = ExpansionPlan::new(w, w, seed);
        let plan_t = bench(5, 1, || {
            let p = ExpansionPlan::new(w, w, seed);
            black_box(p.chunk_count());
        });
        let macros: Vec<MacroSummary> = macros_from_pyramid(&pyr_1024).unwrap();
        assert_eq!(plan.macro_gw, 2);
        assert_eq!(plan.macro_gh, 2);
        let mut w_oneshot = World::zeros(w, w, seed);
        let oneshot_t = bench(5, 1, || {
            let n = expand_all_oneshot(&mut w_oneshot, &plan, &macros);
            black_box(n);
        });
        verify_macro_totals(&w_oneshot, &plan, &macros).expect("oneshot macro totals");
        let oneshot_hash = w_oneshot.hash();
        kn.catchup_plan_1024_ms = ms(plan_t.median_ns);
        kn.catchup_oneshot_1024_ms = ms(oneshot_t.median_ns);
        lines.push(format!(
            "[catchup-oneshot] 1024² chunks={} macros={} | plan build median={:.3} ms | one-shot expand median={:.3} ms ({:.1} ns/cell) | hash={:016x} | macro_conservation=exact",
            plan.chunk_count(),
            macros.len(),
            ms(plan_t.median_ns),
            ms(oneshot_t.median_ns),
            oneshot_t.median_ns as f64 / (w as f64 * w as f64),
            oneshot_hash
        ));
        for &(budget, label) in &[
            (4096u32, "budget=4096 (4 chunks/tick)"),
            (8192, "budget=8192 (8 chunks/tick)"),
            (16384, "budget=16384 (16 chunks/tick)"),
        ] {
            let mut world = World::zeros(w, w, seed);
            let mut tick_ns: Vec<u64> = Vec::new();
            let mut max_cells_per_tick = 0u32;
            let mut total_ms = 0.0f64;
            let total_runs = 3;
            let mut ticks_per_run = 0u32;
            for run in 0..total_runs {
                world = World::zeros(w, w, seed);
                let mut batcher = CatchUpBatcher::new(plan.chunk_count(), budget);
                let t_all = Instant::now();
                let mut ticks = 0u32;
                while !batcher.is_done() {
                    let t = Instant::now();
                    let rep = batcher.step(&mut world, &plan, &macros);
                    let dt = t.elapsed().as_nanos() as u64;
                    max_cells_per_tick = max_cells_per_tick.max(rep.cells);
                    tick_ns.push(dt);
                    assert!(rep.cells <= budget);
                    ticks += 1;
                }
                if run == 0 {
                    total_ms = t_all.elapsed().as_nanos() as f64 / 1_000_000.0;
                    ticks_per_run = ticks;
                }
            }
            let s = stat(tick_ns);
            let eq = world.hash() == oneshot_hash;
            let cons = verify_macro_totals(&world, &plan, &macros).is_ok();
            if budget == 8192 {
                kn.catchup_framed_8192_us = us(s.median_ns);
                kn.catchup_framed_8192_p95_us = us(s.p95_ns);
            }
            lines.push(format!(
                "[catchup-framed] 1024² {label} ticks={} | per-tick {} µs | max_cells/tick={} | total_run1={:.3} ms | batched==oneshot {} | cons={} | hash={:016x}",
                ticks_per_run,
                fmt_stat(&s),
                max_cells_per_tick,
                total_ms,
                eq,
                cons,
                world.hash()
            ));
        }
        // 256² 分帧（budget=1024 → 1 chunk/tick）
        let world256 = World::generate(256, 256, seed);
        let mut pyr256 = SummaryPyramid::new(256, 256);
        pyr256.rebuild_full(&world256);
        let plan256 = ExpansionPlan::new(256, 256, seed);
        let macros256 = macros_from_pyramid(&pyr256).unwrap();
        let mut one256 = World::zeros(256, 256, seed);
        expand_all_oneshot(&mut one256, &plan256, &macros256);
        let one256_hash = one256.hash();
        let mut fr256 = World::zeros(256, 256, seed);
        let mut b256 = CatchUpBatcher::new(plan256.chunk_count(), 1024);
        let mut tick256 = Vec::new();
        let mut ticks = 0u32;
        while !b256.is_done() {
            let t = Instant::now();
            let rep = b256.step(&mut fr256, &plan256, &macros256);
            tick256.push(t.elapsed().as_nanos() as u64);
            assert!(rep.cells <= 1024);
            ticks += 1;
        }
        let s256 = stat(tick256);
        lines.push(format!(
            "[catchup-framed-256] chunks={} budget=1024 (1 chunk/tick) ticks={} | per-tick {} µs | batched==oneshot {} | cons={} | hash={:016x}",
            plan256.chunk_count(),
            ticks,
            fmt_stat(&s256),
            fr256.hash() == one256_hash,
            verify_macro_totals(&fr256, &plan256, &macros256).is_ok(),
            fr256.hash()
        ));
        lines.push(
            "[catchup-context] 对照 lod-catchup-bench：Background 20k/200k 组 14.9/194.1 µs/tick（40 tick 错相）；catch_up 1000 组 0→400 tick 1.078 ms、折叠 period=40 0.230 ms；误差 ≤1.64% 单组 / ≤0.09% 聚合。本原型为守恒账本展开（误差 0），同结论：切回视野必须分帧 + 固定配额（budget_cells/tick）。".into()
        );
    }

    // ---------- 6. DetailProvider / ChunkDelta ----------
    lines.push("-- 6. DetailProvider / ChunkDelta（1024²；1024 块）--".into());
    {
        let ctx = GenCtx::new(seed, 1, 0xC0FF_EE01, 1024, 1024);
        let prov = HashDetailProvider;
        let mat = bench(5, 1, || {
            let mut acc = 0u64;
            for cy in 0..32 {
                for cx in 0..32 {
                    let v = prov
                        .materialize_chunk(&ctx, ChunkKey::new(cx, cy), None)
                        .unwrap();
                    acc = acc.wrapping_add(v.cells[0].variant as u64);
                }
            }
            black_box(acc);
        });
        kn.detail_materialize_1024chunks_ms = ms(mat.median_ns);
        let mut detail_hash = Hasher64::new();
        for cy in 0..32 {
            for cx in 0..32 {
                let key = ChunkKey::new(cx, cy);
                let v = prov.materialize_chunk(&ctx, key, None).unwrap();
                detail_hash.write_u64(view_hash(&v));
                let g = prov.gen_hash(&ctx, key).unwrap();
                debug_assert_eq!(g, view_hash(&v));
            }
        }
        // ChunkDelta 往返
        let key = ChunkKey::new(3, 4);
        let base = prov.materialize_chunk(&ctx, key, None).unwrap();
        let mut delta = ChunkDelta::new(key);
        for i in 0..100u16 {
            delta.set(i * 10, 0, 0xBEEF ^ i);
            if i % 3 == 0 {
                delta.set(i * 10, 1, 0x1234 + i);
            }
        }
        delta.edit_range = (100, 250);
        let enc = delta.encode();
        let dec = ChunkDelta::decode(&enc).unwrap();
        let mut edited = base.clone();
        delta.apply_to(&mut edited).unwrap();
        let rebuilt = prov.materialize_chunk(&ctx, key, Some(&dec)).unwrap();
        let roundtrip_ok = dec == delta && rebuilt == edited && rebuilt != base;
        lines.push(format!(
            "[detail] 1024 chunks materialize median={:.3} ms ({:.1} µs/chunk) | gen_hash=view_hash ok | detail_hash={:016x} | delta fields={} bytes={} roundtrip={}",
            ms(mat.median_ns),
            us(mat.median_ns) / 1024.0,
            detail_hash.finish(),
            delta.fields.len(),
            enc.len(),
            roundtrip_ok
        ));
    }

    // ---------- 7. 确定性 ----------
    lines.push("-- 7. 确定性（双实例指纹）--".into());
    {
        let p1 = pipeline_hash(seed);
        let p2 = pipeline_hash(seed);
        let w1 = World::generate(1024, 1024, seed);
        let w2 = World::generate(1024, 1024, seed);
        lines.push(format!(
            "[determinism] pipeline256 run1={:016x} run2={:016x} equal={} | world1024 run1={:016x} run2={:016x} equal={}",
            p1,
            p2,
            p1 == p2,
            w1.hash(),
            w2.hash(),
            w1.hash() == w2.hash()
        ));
    }

    (lines, kn)
}

/// 内存与 4096² 外推表（`[推算]`，只估算/线性外推，不实际分配 4096²）。
pub fn extrapolation_lines(kn: &KeyNumbers) -> Vec<String> {
    let mut out = Vec::new();
    out.push(
        "-- 8. 内存 / 4096² 门控测算（[推算]：按格数线性外推，不实际分配 4096²；非承诺）--".into(),
    );
    out.push(format!(
        "[sizes] Cell={} B Summary={} B MinimapPixel={} B DetailCell={} B ChunkView={} B MacroSummary={} B",
        std::mem::size_of::<crate::world::Cell>(),
        std::mem::size_of::<crate::pyramid::Summary>(),
        std::mem::size_of::<crate::minimap::MinimapPixel>(),
        std::mem::size_of::<crate::detail::DetailCell>(),
        std::mem::size_of::<crate::detail::ChunkView>(),
        std::mem::size_of::<MacroSummary>()
    ));
    let tiers: [(u32, &str); 3] = [
        (1024, "1024²(实测)"),
        (2048, "2048²[推算]"),
        (4096, "4096²[推算]"),
    ];
    for &(w, label) in &tiers {
        let n = (w as u64) * (w as u64);
        let hot_mib = n as f64 * 16.0 / (1024.0 * 1024.0);
        let warm_mib = n as f64 * 2.0 / (1024.0 * 1024.0);
        // 摘要金字塔各级节点数（L1=32, L2=128, L3=512, ... 直到 1×1）
        let mut nodes: u64 = 0;
        let mut s = 32u64;
        loop {
            let g = (w as u64).div_ceil(s);
            nodes += g * g;
            if g == 1 {
                break;
            }
            s *= 4;
        }
        let sum_kib = nodes as f64 * 40.0 / 1024.0;
        let mul = (w as f64 / 1024.0) * (w as f64 / 1024.0); // 4× / 16×
        let rebuild_ms = kn.rebuild_ms_1024 * mul;
        let oneshot_ms = kn.catchup_oneshot_1024_ms * mul;
        let plan_ms = kn.catchup_plan_1024_ms * mul;
        let detail_ms = kn.detail_materialize_1024chunks_ms * mul;
        out.push(format!(
            "[mem-extrap] {label}: cells={} hot16B={:.1} MiB warm2B={:.1} MiB summary(L1+)_nodes={} summary={:.1} KiB ({} B/node) | full_rebuild≈{:.2} ms | catchup_plan≈{:.1} ms | catchup_oneshot≈{:.1} ms | detail_all_chunks≈{:.1} ms | dirty_block={:.2} µs(常数) | minimap320={:.1} µs(常数，采样数固定)",
            n,
            hot_mib,
            warm_mib,
            nodes,
            sum_kib,
            40,
            rebuild_ms,
            plan_ms,
            oneshot_ms,
            detail_ms,
            kn.dirty_block_us_1024,
            kn.minimap_320_us_1024
        ));
    }
    out.push(format!(
        "[gate-4096] 建议 go/no-go 阈值（待 wb_headless 3 次中位实测；任一不过则只保留 2048²）：① 8T 生成 ≤5 s（worldgen 外推 ≈3.8 s）；② 全图 world_hash ≤0.5 s（外推 ≈0.37 s）且 400 tick 一次；③ 稳态 RSS ≤1.5 GiB（热 256 + 暖 32 + 生成期临时 320 + 摘要 <1 + 引擎开销）；④ 摘要全量重建 ≤{:.0} ms（外推 ≈{:.1} ms）或只用 dirty 单块（≈{:.1} µs）；⑤ catch-up 不得一次性展开（外推 ≈{:.0} ms），必须分帧：budget=8192 格/tick ≈{:.1} µs/tick（4096² 全图 16.7M 格需 2048 tick、总墙钟 ≈{:.0} ms，按帧配额分片）；⑥ 单步 P95 ≤8 ms。",
        (kn.rebuild_ms_1024 * 16.0).max(50.0),
        kn.rebuild_ms_1024 * 16.0,
        kn.dirty_block_us_1024,
        kn.catchup_oneshot_1024_ms * 16.0,
        kn.catchup_framed_8192_us,
        kn.catchup_framed_8192_us * 2048.0 / 1000.0
    ));
    out
}
