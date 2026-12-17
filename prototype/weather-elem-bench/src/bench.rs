//! 基准与确定性验证（输出到 stdout；`results/run{1,2,3}.txt` 为完整 3 次运行日志）。

use crate::elem::{self, ElemLayer, K_ACID, K_ASH, K_EMBER, K_GAS, K_ICE, K_LAVA, K_OIL, K_SAND, K_SMOKE, K_SPARK, K_STEAM, K_WATER};
use crate::hazard::{HazardKind, IMPLEMENTED_KINDS, HAZARD_BUDGET_CELLS_PER_TICK};
use crate::rng::{cell_key, hash, SYS_ELEM};
use crate::sim::Sim;
use crate::weather::WeatherKind;
use std::time::Instant;

// ---------------------------------------------------------------------------
// 统计工具
// ---------------------------------------------------------------------------

/// 最近秩分位数（输入须已升序）。
pub fn pct(sorted: &[f64], q: f64) -> f64 {
    let n = sorted.len();
    if n == 0 {
        return 0.0;
    }
    let idx = ((q * n as f64).ceil() as usize).saturating_sub(1).min(n - 1);
    sorted[idx]
}

pub fn median_p95(v: &mut Vec<f64>) -> (f64, f64) {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    (pct(v, 0.5), pct(v, 0.95))
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 }
}

// ---------------------------------------------------------------------------
// 元素填充（12 种样例元素加权：沙/水/熔岩/油/酸/灰/冰/气/蒸汽/烟/火粒/火花）
// ---------------------------------------------------------------------------

const POP_TABLE: [(u8, u32); 12] = [
    (K_SAND, 22),
    (K_WATER, 28),
    (K_LAVA, 5),
    (K_OIL, 7),
    (K_ACID, 4),
    (K_ASH, 6),
    (K_ICE, 6),
    (K_GAS, 6),
    (K_STEAM, 5),
    (K_SMOKE, 4),
    (K_EMBER, 4),
    (K_SPARK, 3),
];

fn pick_pop_kind(r: u64) -> u8 {
    let v = (r % 100) as u32;
    let mut acc = 0u32;
    for (k, w) in POP_TABLE {
        acc += w;
        if v < acc {
            return k;
        }
    }
    K_SAND
}

/// 稠密布局：在连续块区域按 ~70% 填充率放 `n` 个元素（确定性哈希决定格与种类）。
pub fn populate_dense(elems: &mut ElemLayer, seed: u64, n: u32) {
    if n == 0 {
        return;
    }
    let blocks_needed = ((n + 716) / 717) + 2;
    let mut placed = 0u32;
    'outer: for b in 0..blocks_needed {
        let bx = b % elems.blocks_x;
        let by = b / elems.blocks_x;
        if by >= elems.blocks_y {
            break;
        }
        for ly in 0..32u32 {
            for lx in 0..32u32 {
                let x = (bx << 5) + lx;
                let y = (by << 5) + ly;
                let h0 = hash(seed, SYS_ELEM, cell_key(x, y), 0, 0x9001);
                if h0 % 1000 < 700 {
                    let k = pick_pop_kind(h0 >> 16);
                    elems.place(x, y, k);
                    placed += 1;
                    if placed >= n {
                        break 'outer;
                    }
                }
            }
        }
    }
}

/// 分散布局：均匀随机撒 `n` 个元素到全图（最坏情形：几乎每块都被激活）。
pub fn populate_scattered(elems: &mut ElemLayer, seed: u64, n: u32) {
    let w = elems.w as u64;
    let h = elems.h as u64;
    let mut placed = 0u32;
    let mut salt = 0u64;
    while placed < n {
        let h0 = hash(seed, SYS_ELEM, salt, 0, 0x9100);
        let x = (h0 % w) as u32;
        let y = ((h0 >> 32) % h) as u32;
        if elems.get(x, y) == 0 {
            let k = pick_pop_kind(h0 >> 8);
            elems.place(x, y, k);
            placed += 1;
        }
        salt += 1;
    }
}

fn quiet_weather(sim: &mut Sim) {
    sim.weather.state.manual = true;
    sim.weather.state.kind = WeatherKind::Clear;
    sim.weather.state.left = u32::MAX / 2;
    sim.weather.cells.clear();
}

// ---------------------------------------------------------------------------
// 1. 网格物理（2b）
// ---------------------------------------------------------------------------

pub struct GridRow {
    pub label: String,
    pub avg_elems: f64,
    pub avg_blocks: f64,
    pub avg_coarse: f64,
    pub coarse_backlog: f64,
    pub grid_med: f64,
    pub grid_p95: f64,
    pub field_med: f64,
    pub trans_med: f64,
    pub update_med: f64,
    pub move_med: f64,
    pub bridge_med: f64,
    pub backlog_avg: f64,
    pub transitions_avg: f64,
    pub reactions_avg: f64,
    pub moved_avg: f64,
    pub step_total_med: f64,
}

#[allow(clippy::too_many_arguments)]
fn grid_scenario(
    seed: u64,
    w: u32,
    h: u32,
    label: &str,
    n: u32,
    scattered: bool,
    forced_coarse: Option<usize>,
    ticks: usize,
    warmup: usize,
) -> GridRow {
    let mut sim = Sim::new(seed, w, h);
    quiet_weather(&mut sim);
    if n > 0 {
        if scattered {
            populate_scattered(&mut sim.elems, seed, n);
        } else {
            populate_dense(&mut sim.elems, seed, n);
        }
    }
    if let Some(k) = forced_coarse {
        sim.field.forced = Some((0..k as u32).collect());
        sim.field.cap = 0;
    }
    for _ in 0..warmup {
        sim.step();
    }
    let mut grid = Vec::with_capacity(ticks);
    let mut field = Vec::with_capacity(ticks);
    let mut trans = Vec::with_capacity(ticks);
    let mut upd = Vec::with_capacity(ticks);
    let mut mov = Vec::with_capacity(ticks);
    let mut brg = Vec::with_capacity(ticks);
    let mut step_tot = Vec::with_capacity(ticks);
    let (mut elems_s, mut blocks_s, mut coarse_s, mut cback_s) = (0.0, 0.0, 0.0, 0.0);
    let (mut backlog_s, mut trans_s, mut react_s, mut moved_s) = (0.0, 0.0, 0.0, 0.0);
    for _ in 0..ticks {
        let st = sim.step_timed();
        grid.push(st.grid_ms());
        field.push(st.field_ms);
        trans.push(st.transition_ms);
        upd.push(st.update_ms);
        mov.push(st.move_ms);
        brg.push(st.bridge_ms);
        step_tot.push(st.total_ms);
        let es = sim.last_elems;
        elems_s += es.active_cells as f64;
        blocks_s += es.active_blocks as f64;
        coarse_s += es.coarse_active as f64;
        cback_s += es.coarse_backlog as f64;
        backlog_s += es.backlog_cells as f64;
        trans_s += es.transitions as f64;
        react_s += es.reactions as f64;
        moved_s += es.moved as f64;
    }
    let t = ticks as f64;
    let (grid_med, grid_p95) = median_p95(&mut grid);
    let (field_med, _) = median_p95(&mut field);
    let (trans_med, _) = median_p95(&mut trans);
    let (update_med, _) = median_p95(&mut upd);
    let (move_med, _) = median_p95(&mut mov);
    let (bridge_med, _) = median_p95(&mut brg);
    let (step_total_med, _) = median_p95(&mut step_tot);
    GridRow {
        label: label.to_string(),
        avg_elems: elems_s / t,
        avg_blocks: blocks_s / t,
        avg_coarse: coarse_s / t,
        coarse_backlog: cback_s / t,
        grid_med,
        grid_p95,
        field_med,
        trans_med,
        update_med,
        move_med,
        bridge_med,
        backlog_avg: backlog_s / t,
        transitions_avg: trans_s / t,
        reactions_avg: react_s / t,
        moved_avg: moved_s / t,
        step_total_med,
    }
}

pub fn run_grid(out: &mut String) {
    let _ = writeln!(out, "\n== 1. 网格物理 2b：稀疏元素层 ElemChunk + 粗格空气/热场（CELL=4） ==");
    let _ = writeln!(
        out,
        "口径：grid_ms = field(粗格场) + transition(相变/热传导/反应) + update(寿命/Ember 放热) + move + bridge；每项取 tick 中位，grid_p95 为整项 P95。"
    );
    for (w, h) in [(1024u32, 1024u32), (2048u32, 2048u32)] {
        let _ = writeln!(out, "\n-- {w}×{h} --");
        let _ = writeln!(
            out,
            "{:<34} {:>8} {:>7} {:>7} {:>7} {:>8} {:>8} {:>7} {:>7} {:>7} {:>7} {:>7} {:>7} {:>7} {:>7}",
            "scenario", "elems", "blocks", "coarse", "cbklg", "grid_p50", "grid_p95", "field", "trans", "update", "move", "bridge", "backlog", "trans/t", "moved/t"
        );
        let seed = 0x5EED_1001u64;
        // A) 元素扫描（dense 70% 填充）
        for n in [0u32, 1000, 16000, 64000] {
            let ticks = if n >= 64000 { 120 } else { 160 };
            let label = format!("dense N={n}");
            let r = grid_scenario(seed, w, h, &label, n, false, None, ticks, 12);
            print_grid_row(out, &r);
        }
        // B) 粗格压力：强制活跃粗格 16k / 64k（N=0 与 N=64k dense）
        for k in [16_000usize, 64_000] {
            let r = grid_scenario(seed, w, h, &format!("N=0 coarse={k}"), 0, false, Some(k), 120, 12);
            print_grid_row(out, &r);
            let r = grid_scenario(seed, w, h, &format!("N=64k dense coarse={k}"), 64000, false, Some(k), 120, 12);
            print_grid_row(out, &r);
        }
        // C) 分散布局（最坏情形：全图块几乎都活跃）
        {
            let ticks = if w >= 2048 { 10 } else { 20 };
            let warm = if w >= 2048 { 2 } else { 3 };
            let r = grid_scenario(seed, w, h, "scattered N=64k", 64000, true, None, ticks, warm);
            print_grid_row(out, &r);
        }
    }
}

fn print_grid_row(out: &mut String, r: &GridRow) {
    let _ = writeln!(
        out,
        "{:<34} {:>8.0} {:>7.0} {:>7.0} {:>7.0} {:>8.3} {:>8.3} {:>7.3} {:>7.3} {:>7.3} {:>7.3} {:>7.3} {:>7.0} {:>7.1} {:>7.1}",
        r.label,
        r.avg_elems,
        r.avg_blocks,
        r.avg_coarse,
        r.coarse_backlog,
        r.grid_med,
        r.grid_p95,
        r.field_med,
        r.trans_med,
        r.update_med,
        r.move_med,
        r.bridge_med,
        r.backlog_avg,
        r.transitions_avg,
        r.moved_avg
    );
    let _ = writeln!(
        out,
        "{:<34}   reactions/t={:.1}  step_total_p50={:.3} ms",
        "", r.reactions_avg, r.step_total_med
    );
}

// ---------------------------------------------------------------------------
// 2. 天气
// ---------------------------------------------------------------------------

pub struct WeatherRow {
    pub w: u32,
    pub avg_cells: f64,
    pub avg_covered: f64,
    pub wx_med: f64,
    pub wx_p95: f64,
    pub global_med: f64,
    pub advect_med: f64,
    pub effect_med: f64,
    pub effect_p95: f64,
    pub cover_blocked: u64,
    pub refused: u64,
    pub blocks_per_tick: f64,
    pub spawned: u64,
    pub expired: u64,
    pub dropped: u64,
    pub strikes: u64,
}

fn weather_scenario(seed: u64, w: u32, h: u32, ticks: usize, warmup: usize) -> WeatherRow {
    let mut sim = Sim::new(seed, w, h);
    let kinds = [
        WeatherKind::Rain,
        WeatherKind::Snow,
        WeatherKind::Blizzard,
        WeatherKind::Thunderstorm,
        WeatherKind::Fog,
        WeatherKind::HeatWave,
        WeatherKind::ColdWave,
        WeatherKind::Drought,
        WeatherKind::Sandstorm,
    ];
    let radii = [48u16, 48, 56, 64, 28, 80, 80, 120, 48];
    let cols = 6i32;
    let rows = 4i32;
    let mut idx = 0usize;
    for r in 0..rows {
        for c in 0..cols {
            let k = kinds[idx % kinds.len()];
            let rad = radii[idx % radii.len()];
            let cx = ((c * (w as i32 / cols) + 80) as i32).min(w as i32 - 1);
            let cy = ((r * (h as i32 / rows) + 80) as i32).min(h as i32 - 1);
            let _ = sim.weather.spawn_cell(k, cx, cy, rad, 220, 1_000_000, 1);
            idx += 1;
        }
    }
    for _ in 0..warmup {
        sim.step();
    }
    let mut wx = Vec::with_capacity(ticks);
    let mut glob = Vec::with_capacity(ticks);
    let mut adv = Vec::with_capacity(ticks);
    let mut eff = Vec::with_capacity(ticks);
    let mut cells_s = 0.0;
    let mut cov_s = 0.0;
    for _ in 0..ticks {
        let st = sim.step_timed();
        wx.push(st.weather_ms);
        glob.push(st.wx_global_ms);
        adv.push(st.wx_advect_ms);
        eff.push(st.wx_effect_ms);
        cells_s += sim.weather.cells.len() as f64;
        cov_s += sim.weather.covered.len() as f64;
    }
    let t = ticks as f64;
    let (wx_med, wx_p95) = median_p95(&mut wx);
    let (global_med, _) = median_p95(&mut glob);
    let (advect_med, _) = median_p95(&mut adv);
    let (effect_med, effect_p95) = median_p95(&mut eff);
    WeatherRow {
        w,
        avg_cells: cells_s / t,
        avg_covered: cov_s / t,
        wx_med,
        wx_p95,
        global_med,
        advect_med,
        effect_med,
        effect_p95,
        cover_blocked: sim.weather.cover_blocked,
        refused: sim.weather.refused,
        blocks_per_tick: sim.weather.blocks_processed as f64 / t,
        spawned: sim.weather.cells_spawned,
        expired: sim.weather.cells_expired,
        dropped: sim.weather.cells_dropped,
        strikes: sim.weather.strikes,
    }
}

pub fn run_weather(out: &mut String) {
    let _ = writeln!(out, "\n== 2. 天气：WeatherState(13) + ≤24 WeatherCell（8 tick 平流）+ 区块级 moist/snow 效果 ==");
    let _ = writeln!(
        out,
        "口径：24 个局部天气体（9 类循环：Rain/Snow/Blizzard/Thunderstorm/Fog/HeatWave/ColdWave/Drought/Sandstorm，r=28..120）；360 tick（预热 40）；天气子帽 R0 C-04/ENV-01 ≤0.13 ms。"
    );
    let _ = writeln!(
        out,
        "{:<11} {:>7} {:>7} {:>8} {:>8} {:>8} {:>7} {:>7} {:>7} {:>7} {:>9} {:>7} {:>8} {:>7}",
        "size", "cells", "covered", "wx_p50", "wx_p95", "global", "advect", "effect", "eff_p95", "blocked", "refused", "blk/tick", "spawn/exp"
    );
    for (w, h) in [(1024u32, 1024u32), (2048u32, 2048u32)] {
        let r = weather_scenario(0x5EED_2002, w, h, 360, 40);
        let _ = writeln!(
            out,
            "{:<11} {:>7.1} {:>7.0} {:>8.4} {:>8.4} {:>8.4} {:>7.4} {:>7.4} {:>7.4} {:>9} {:>7} {:>8.1} {:>7}",
            format!("{}x{}", w, h),
            r.avg_cells,
            r.avg_covered,
            r.wx_med,
            r.wx_p95,
            r.global_med,
            r.advect_med,
            r.effect_med,
            r.effect_p95,
            r.cover_blocked,
            r.refused,
            r.blocks_per_tick,
            format!("{}/{}", r.spawned, r.expired)
        );
        let _ = writeln!(out, "            dropped={} strikes={}", r.dropped, r.strikes);
    }
}

// ---------------------------------------------------------------------------
// 3. 灾害 FSM
// ---------------------------------------------------------------------------

pub struct HazardRow {
    pub w: u32,
    pub label: &'static str,
    pub haz_med: f64,
    pub haz_p95: f64,
    pub cells_med: f64,
    pub cells_max: f64,
    pub budget_exc_per_tick: f64,
    pub flood_avg: f64,
    pub lava_avg: f64,
    pub spawned: u64,
    pub ended: u64,
    pub in_flight: f64,
}

fn hazard_scenario(seed: u64, w: u32, h: u32, per_kind: usize, ticks: usize, warmup: usize) -> HazardRow {
    let mut sim = Sim::new(seed, w, h);
    quiet_weather(&mut sim);
    populate_dense(&mut sim.elems, seed, 8000);
    let mut placed = 0usize;
    for kind in IMPLEMENTED_KINDS {
        for _ in 0..per_kind {
            let idx = placed as i32;
            let x = 120 + (idx * 97) % (w as i32 - 240);
            let y = 120 + (idx * 53) % (h as i32 - 240);
            let radius = match kind {
                HazardKind::Earthquake => 40,
                HazardKind::Flood => 32,
                HazardKind::Wildfire => 36,
                HazardKind::Volcano => 28,
                HazardKind::Tornado => 24,
                _ => 24,
            };
            let _ = sim.hazards.spawn_with_active(kind, x, y, radius, 900, sim.tick, Some(100_000));
            placed += 1;
        }
    }
    for _ in 0..warmup {
        sim.step();
    }
    let mut haz = Vec::with_capacity(ticks);
    let mut cells = Vec::with_capacity(ticks);
    let mut flood_s = 0.0;
    let mut lava_s = 0.0;
    let mut inflight_s = 0.0;
    let be0 = sim.hazards.budget_exceeded;
    for _ in 0..ticks {
        let st = sim.step_timed();
        haz.push(st.hazard_ms);
        cells.push(sim.last_hazard.cells_processed as f64);
        flood_s += sim.hazards.flood.len() as f64;
        lava_s += sim.hazards.lava.len() as f64;
        inflight_s += sim.last_hazard.in_flight as f64;
    }
    let t = ticks as f64;
    let (haz_med, haz_p95) = median_p95(&mut haz);
    let mut cs = cells.clone();
    cs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let cells_med = pct(&cs, 0.5);
    let cells_max = cs.last().copied().unwrap_or(0.0);
    let label = if per_kind == 1 { "5 kinds x1" } else { "20 hazards (5x4)" };
    HazardRow {
        w,
        label,
        haz_med,
        haz_p95,
        cells_med,
        cells_max,
        budget_exc_per_tick: (sim.hazards.budget_exceeded - be0) as f64 / t,
        flood_avg: flood_s / t,
        lava_avg: lava_s / t,
        spawned: sim.hazards.elems_spawned,
        ended: sim.hazards.ended,
        in_flight: inflight_s / t,
    }
}

pub fn run_hazard(out: &mut String) {
    let _ = writeln!(out, "\n== 3. 灾害 FSM：稀疏 Hazard（≤32）+ 5 类效果（Wildfire/Flood/Volcano/Earthquake/Tornado） ==");
    let _ = writeln!(
        out,
        "口径：5 类各 1 个 vs 5 类各 4 个（20 个）；基准令 Active 时长=100000 以测稳态（Earthquake 正常为 1 tick 瞬时）；共享格预算 {}/tick；160 tick（预热 12）；底图 8000 元素 dense。",
        HAZARD_BUDGET_CELLS_PER_TICK
    );
    let _ = writeln!(
        out,
        "{:<11} {:<20} {:>8} {:>8} {:>9} {:>9} {:>9} {:>8} {:>8} {:>8} {:>6} {:>8}",
        "size", "scenario", "haz_p50", "haz_p95", "cells_p50", "cells_max", "bud_exc/t", "flood", "lava", "spawn", "ended", "in_flight"
    );
    for (w, h) in [(1024u32, 1024u32), (2048u32, 2048u32)] {
        for per_kind in [1usize, 4] {
            let r = hazard_scenario(0x5EED_3003, w, h, per_kind, 160, 12);
            let _ = writeln!(
                out,
                "{:<11} {:<20} {:>8.4} {:>8.4} {:>9.1} {:>9.1} {:>9.3} {:>8.1} {:>8.1} {:>8} {:>6} {:>8.1}",
                format!("{}x{}", w, h),
                r.label,
                r.haz_med,
                r.haz_p95,
                r.cells_med,
                r.cells_max,
                r.budget_exc_per_tick,
                r.flood_avg,
                r.lava_avg,
                r.spawned,
                r.ended,
                r.in_flight
            );
        }
    }
}

// ---------------------------------------------------------------------------
// 4. 确定性
// ---------------------------------------------------------------------------

pub struct DetRow {
    pub ticks: u64,
    pub hash_mismatch: u64,
    pub bytes_mismatch: u64,
    pub hash_a: u64,
    pub hash_b: u64,
    pub hash_seed2: u64,
    pub seed2_ok: bool,
    pub elapsed_ms: f64,
    pub final_cells: u32,
    pub final_blocks: u32,
    pub weather_cells: usize,
    pub hazard_ended: u64,
    pub hazard_in_flight: usize,
}

fn build_det_world(seed: u64, w: u32, h: u32) -> Sim {
    let mut sim = Sim::new(seed, w, h);
    populate_dense(&mut sim.elems, seed, 4096);
    let kinds = [
        WeatherKind::Rain,
        WeatherKind::Snow,
        WeatherKind::Thunderstorm,
        WeatherKind::HeatWave,
        WeatherKind::Drought,
        WeatherKind::Fog,
        WeatherKind::Sandstorm,
        WeatherKind::Blizzard,
    ];
    for (i, k) in kinds.iter().enumerate() {
        let cx = 150 + (i as i32 * 110) % (w as i32 - 300);
        let cy = 150 + (i as i32 * 73) % (h as i32 - 300);
        sim.weather.spawn_cell(*k, cx, cy, 40, 200, 5000, 1);
    }
    sim
}

pub fn determinism_check() -> DetRow {
    let seed = 0x5EED_2026u64;
    let (w, h) = (1024u32, 1024u32);
    let ticks = 600u64;
    let mut a = build_det_world(seed, w, h);
    let mut b = build_det_world(seed, w, h);
    let mut hash_mismatch = 0u64;
    let mut bytes_mismatch = 0u64;
    let t0 = Instant::now();
    for _ in 0..ticks {
        let t = a.tick;
        if t == 5 || t == 15 || t == 25 || t == 35 || t == 45 {
            let kind = IMPLEMENTED_KINDS[((t - 5) / 10) as usize % 5];
            let _ = a.hazards.spawn(kind, 300 + (t as i32) * 5, 400, 30, 800, t);
            let _ = b.hazards.spawn(kind, 300 + (t as i32) * 5, 400, 30, 800, t);
        }
        a.step();
        b.step();
        if a.state_hash() != b.state_hash() {
            hash_mismatch += 1;
        }
        if !a.state_bytes_equal(&b) {
            bytes_mismatch += 1;
        }
    }
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1e3;
    let hash_a = a.state_hash();
    let hash_b = b.state_hash();

    // 另一 seed 的同构世界：自身双实例一致，且与 seed1 哈希不同
    let seed2 = seed ^ 0xDEAD_BEEF;
    let mut c = build_det_world(seed2, w, h);
    let mut d = build_det_world(seed2, w, h);
    for _ in 0..80 {
        c.step();
        d.step();
    }
    let seed2_ok = c.state_hash() == d.state_hash() && c.state_bytes_equal(&d) && c.state_hash() != hash_a;
    DetRow {
        ticks,
        hash_mismatch,
        bytes_mismatch,
        hash_a,
        hash_b,
        hash_seed2: c.state_hash(),
        seed2_ok,
        elapsed_ms,
        final_cells: a.elems.count_nonempty(),
        final_blocks: a.elems.active.len() as u32,
        weather_cells: a.weather.cells.len(),
        hazard_ended: a.hazards.ended,
        hazard_in_flight: a.hazards.list.len(),
    }
}

pub fn run_determinism(out: &mut String) {
    let _ = writeln!(out, "\n== 4. 确定性：同种子双实例 600 tick 逐字节一致（1024², 4096 元素 dense, 8 天气体, 5 灾害） ==");
    let r = determinism_check();
    let _ = writeln!(
        out,
        "ticks={} hash_mismatch={} bytes_mismatch={} final_hash=0x{:016x} twin_hash=0x{:016x} elapsed={:.1} ms",
        r.ticks, r.hash_mismatch, r.bytes_mismatch, r.hash_a, r.hash_b, r.elapsed_ms
    );
    let _ = writeln!(
        out,
        "seed2: hash=0x{:016x} twin_ok={} differs_from_seed1={}",
        r.hash_seed2,
        r.seed2_ok,
        r.hash_seed2 != r.hash_a
    );
    let _ = writeln!(
        out,
        "final: elems={} active_blocks={} weather_cells={} hazards_ended={} hazards_in_flight={}",
        r.final_cells, r.final_blocks, r.weather_cells, r.hazard_ended, r.hazard_in_flight
    );
}

// ---------------------------------------------------------------------------
// 入口
// ---------------------------------------------------------------------------

pub fn run(only: Option<&str>) {
    let mut out = String::new();
    let _ = writeln!(out, "weather-elem-bench — 元素稀疏层 ElemChunk / 粗格空气热场 / 天气 / 灾害 FSM 最小实测原型");
    let _ = writeln!(out, "std-only（零外部依赖），release: opt-level=3 lto=thin cgu=1；整数/定点，无浮点累加");
    let cpu = std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "unknown".into());
    let nproc = std::env::var("NUMBER_OF_PROCESSORS").unwrap_or_else(|_| "?".into());
    let _ = writeln!(out, "host: {} | logical_cpus={} | os={} | arch={}", cpu, nproc, std::env::consts::OS, std::env::consts::ARCH);
    let _ = writeln!(out, "elem: ElemChunk={} B (4 B/cell) + moved 128 B/block (0.125 B/cell) = 4.125 B/cell; 24 ElemKind; 15 reaction entries");
    let _ = writeln!(out, "budgets: R0 C-04 STG-2B 1024² 0.25(常规)/0.50(峰值) ms [R-WG 0.5–0.6]；2048² 1.50 ms；ENV-04 ELEM 0.40–0.50 + AIR+HEAT ≤0.10 ms；ENV-01 天气 ≤0.13 ms；R-WX §7.1 灾害(野火/熔岩/洪水/龙卷风/雪崩) 0.08 ms、地震 0.05 ms");

    let do_all = only.is_none();
    if do_all || only == Some("grid") {
        run_grid(&mut out);
    }
    if do_all || only == Some("weather") {
        run_weather(&mut out);
    }
    if do_all || only == Some("hazard") {
        run_hazard(&mut out);
    }
    if do_all || only == Some("det") {
        run_determinism(&mut out);
    }
    print!("{out}");
}
