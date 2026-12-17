//! 网格存储与“沙/水”元胞自动机（32×32 分块 SoA：u8 类型 + u16 能量）。
//!
//! 规则（每 tick 读 tick 起始状态 `cur`，写 `next`，纯局部函数）：
//! - 4 邻域移动：沙只向下（可落入空或水，入水则交换：水被挤到上方并回满能量）；
//!   水优先下落（能量回满），否则以 `energy>0` 为预算向首选侧向扩散（每步 -1）；
//!   左右优先级由 `(x + tick) & 1` 交替，保证两侧不会同时抢占同一空格。
//! - 读取 3×3 邻域仅用于消歧：目标格上方若有沙/水正在落入，则侧向水不得抢占该格。
//! - `energy`：水 = 剩余扩散预算（0..=SPREAD）；沙 = 下落动量（每落一格 +1，受阻清零）。
//! - 地图边界视为 STONE（封闭）。
//!
//! 因规则是 `cur` 的纯函数，串行/并行/脏块跳过三者逐字节一致（见 tests 与运行时校验）。

use std::time::Instant;

use rayon::prelude::*;
use rayon::ThreadPool;

use crate::rng::Pcg32;
use crate::util::{fmt_ms, stats};

pub const CHUNK: usize = 32;
pub const CHUNK_CELLS: usize = CHUNK * CHUNK;
pub const EMPTY: u8 = 0;
pub const SAND: u8 = 1;
pub const WATER: u8 = 2;
pub const STONE: u8 = 3;
pub const SPREAD: u16 = 5;

const PAD: usize = 2; // 上下左右各 2 格 halo：上 2 格用于识别“被沙挤上来的水”，其余 1 格足够
const HALO: usize = CHUNK + 2 * PAD; // 36
const HALO_CELLS: usize = HALO * HALO; // 1296

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ChunkBuf {
    pub kind: [u8; CHUNK_CELLS],
    pub energy: [u16; CHUNK_CELLS],
}

impl ChunkBuf {
    fn stone() -> Self {
        ChunkBuf {
            kind: [STONE; CHUNK_CELLS],
            energy: [0; CHUNK_CELLS],
        }
    }
    fn empty() -> Self {
        ChunkBuf {
            kind: [EMPTY; CHUNK_CELLS],
            energy: [0; CHUNK_CELLS],
        }
    }
    #[inline]
    fn changed_vs(&self, other: &ChunkBuf) -> bool {
        self.kind != other.kind || self.energy != other.energy
    }
}

pub struct Grid {
    pub w: usize,
    pub h: usize,
    pub cols: usize,
    pub rows: usize,
    pub cur: Vec<ChunkBuf>,
    pub next: Vec<ChunkBuf>,
    pub active: Vec<bool>,
    scratch_active: Vec<bool>,
    /// 上一 tick / 本 tick 各块是否发生变化（奇偶交替规则需要变化后再多算 1 tick）
    changed_prev: Vec<bool>,
    changed_cur: Vec<bool>,
    pub tick: u64,
    pub last_active_count: usize,
}

impl Grid {
    pub fn new(w: usize, h: usize) -> Self {
        assert!(w % CHUNK == 0 && h % CHUNK == 0, "w/h 必须是 32 的倍数");
        let cols = w / CHUNK;
        let rows = h / CHUNK;
        let n = cols * rows;
        Grid {
            w,
            h,
            cols,
            rows,
            cur: vec![ChunkBuf::empty(); n],
            next: vec![ChunkBuf::empty(); n],
            active: vec![true; n],
            scratch_active: vec![false; n],
            changed_prev: vec![true; n],
            changed_cur: vec![false; n],
            tick: 0,
            last_active_count: n,
        }
    }

    #[inline]
    pub fn set(&mut self, x: usize, y: usize, kind: u8, energy: u16) {
        let ci = (y >> 5) * self.cols + (x >> 5);
        let li = (y & 31) * CHUNK + (x & 31);
        self.cur[ci].kind[li] = kind;
        self.cur[ci].energy[li] = energy;
    }

    #[inline]
    pub fn get(&self, x: usize, y: usize) -> (u8, u16) {
        let ci = (y >> 5) * self.cols + (x >> 5);
        let li = (y & 31) * CHUNK + (x & 31);
        (self.cur[ci].kind[li], self.cur[ci].energy[li])
    }

    /// 外部编辑后唤醒该格所在块及其 8 邻块。
    pub fn wake(&mut self, x: usize, y: usize) {
        let cx = x >> 5;
        let cy = y >> 5;
        self.wake_chunk(cx, cy);
    }

    pub fn wake_chunk(&mut self, cx: usize, cy: usize) {
        for ny in cy.saturating_sub(1)..=(cy + 1).min(self.rows - 1) {
            for nx in cx.saturating_sub(1)..=(cx + 1).min(self.cols - 1) {
                let ci = ny * self.cols + nx;
                self.active[ci] = true;
                // 规则含 tick 奇偶：编辑后再多保持 1 tick 活跃
                self.changed_prev[ci] = true;
            }
        }
    }

    pub fn wake_all(&mut self) {
        self.active.fill(true);
    }

    /// 统计某类格子数量（校验守恒用）。
    pub fn count(&self, kind: u8) -> usize {
        self.cur
            .iter()
            .map(|c| c.kind.iter().filter(|&&k| k == kind).count())
            .sum()
    }

    pub fn active_count(&self) -> usize {
        self.active.iter().filter(|&&a| a).count()
    }

    // ---- 串行：全量扫描（每块都算，交换双缓冲） ----
    pub fn step_serial_full(&mut self) {
        let tick = self.tick;
        let (cols, rows) = (self.cols, self.rows);
        let Grid { cur, next, .. } = self;
        for ci in 0..cols * rows {
            process_chunk(cur, cols, rows, ci % cols, ci / cols, tick, &mut next[ci]);
        }
        std::mem::swap(&mut self.cur, &mut self.next);
        self.tick += 1;
    }

    // ---- 串行：脏块跳过（只重算 active 块；未变化块不 copy-back） ----
    pub fn step_serial_skip(&mut self) -> usize {
        let tick = self.tick;
        let (cols, rows) = (self.cols, self.rows);
        let n = cols * rows;
        let Grid {
            cur,
            next,
            active,
            scratch_active,
            changed_prev,
            changed_cur,
            ..
        } = self;
        changed_cur.fill(false);
        let mut processed = 0usize;
        // 阶段 1：所有活跃块都从 tick 起始的 cur 读 halo、写 next（不能在读完全部块前回写 cur）
        for ci in 0..n {
            if !active[ci] {
                continue;
            }
            processed += 1;
            process_chunk(cur, cols, rows, ci % cols, ci / cols, tick, &mut next[ci]);
        }
        // 阶段 2：比较、回写 cur（未变化块 next==cur，无需拷贝）
        for ci in 0..n {
            if !active[ci] {
                continue;
            }
            if next[ci].changed_vs(&cur[ci]) {
                cur[ci] = next[ci];
                changed_cur[ci] = true;
            }
        }
        // 阶段 3：下一 tick 的活跃块 = 本 tick 或上一 tick 有变化的块及其 8 邻
        scratch_active.fill(false);
        for ci in 0..n {
            if changed_cur[ci] || changed_prev[ci] {
                let cx = ci % cols;
                let cy = ci / cols;
                for ny in cy.saturating_sub(1)..=(cy + 1).min(rows - 1) {
                    for nx in cx.saturating_sub(1)..=(cx + 1).min(cols - 1) {
                        scratch_active[ny * cols + nx] = true;
                    }
                }
            }
        }
        std::mem::swap(active, scratch_active);
        std::mem::swap(changed_prev, changed_cur);
        self.tick += 1;
        self.last_active_count = processed;
        processed
    }

    // ---- 并行：全量扫描（按块并行，读 cur 写 next） ----
    pub fn step_par_full(&mut self, pool: &ThreadPool) {
        let tick = self.tick;
        let (cols, rows) = (self.cols, self.rows);
        let Grid { cur, next, .. } = self;
        pool.install(|| {
            next.par_iter_mut().enumerate().for_each(|(ci, out)| {
                process_chunk(cur, cols, rows, ci % cols, ci / cols, tick, out);
            });
        });
        std::mem::swap(&mut self.cur, &mut self.next);
        self.tick += 1;
    }

    // ---- 并行：脏块跳过（active 块并行重算 + 串行收尾） ----
    pub fn step_par_skip(&mut self, pool: &ThreadPool) -> usize {
        let tick = self.tick;
        let (cols, rows) = (self.cols, self.rows);
        let n = cols * rows;
        let Grid {
            cur,
            next,
            active,
            scratch_active,
            changed_prev,
            changed_cur,
            ..
        } = self;
        let mut processed = 0usize;
        pool.install(|| {
            next.par_iter_mut().enumerate().for_each(|(ci, out)| {
                if active[ci] {
                    process_chunk(cur, cols, rows, ci % cols, ci / cols, tick, out);
                }
            });
        });
        changed_cur.fill(false);
        for ci in 0..n {
            if !active[ci] {
                continue;
            }
            processed += 1;
            if next[ci].changed_vs(&cur[ci]) {
                cur[ci] = next[ci];
                changed_cur[ci] = true;
            }
        }
        scratch_active.fill(false);
        for ci in 0..n {
            if changed_cur[ci] || changed_prev[ci] {
                let cx = ci % cols;
                let cy = ci / cols;
                for ny in cy.saturating_sub(1)..=(cy + 1).min(rows - 1) {
                    for nx in cx.saturating_sub(1)..=(cx + 1).min(cols - 1) {
                        scratch_active[ny * cols + nx] = true;
                    }
                }
            }
        }
        std::mem::swap(active, scratch_active);
        std::mem::swap(changed_prev, changed_cur);
        self.tick += 1;
        self.last_active_count = processed;
        processed
    }
}

/// 把块及其 PAD 格 halo 拷入 HALO×HALO 栈缓冲（越界 = STONE）。
#[inline]
fn load_halo(
    chunks: &[ChunkBuf],
    cols: usize,
    rows: usize,
    cx: usize,
    cy: usize,
    sk: &mut [u8; HALO_CELLS],
    se: &mut [u16; HALO_CELLS],
) {
    let map_h = rows * CHUNK;
    let map_w = cols * CHUNK;
    for sy in 0..HALO {
        let gy_i = cy as isize * CHUNK as isize + sy as isize - PAD as isize;
        let dst = sy * HALO;
        if gy_i < 0 || gy_i >= map_h as isize {
            sk[dst..dst + HALO].fill(STONE);
            se[dst..dst + HALO].fill(0);
            continue;
        }
        let gy = gy_i as usize;
        let cyy = gy >> 5;
        let ly = gy & 31;
        let row0 = ly * CHUNK;
        // 左侧 PAD 列（可能越界 → STONE）
        for sx in 0..PAD {
            let gx_i = cx as isize * CHUNK as isize + sx as isize - PAD as isize;
            if gx_i < 0 || gx_i >= map_w as isize {
                sk[dst + sx] = STONE;
                se[dst + sx] = 0;
            } else {
                let gx = gx_i as usize;
                let c = &chunks[cyy * cols + (gx >> 5)];
                let li = row0 + (gx & 31);
                sk[dst + sx] = c.kind[li];
                se[dst + sx] = c.energy[li];
            }
        }
        // 自身块整行
        let c = &chunks[cyy * cols + cx];
        sk[dst + PAD..dst + PAD + CHUNK].copy_from_slice(&c.kind[row0..row0 + CHUNK]);
        se[dst + PAD..dst + PAD + CHUNK].copy_from_slice(&c.energy[row0..row0 + CHUNK]);
        // 右侧 PAD 列
        for sx in 0..PAD {
            let gx_i = cx as isize * CHUNK as isize + CHUNK as isize + sx as isize;
            if gx_i < 0 || gx_i >= map_w as isize {
                sk[dst + PAD + CHUNK + sx] = STONE;
                se[dst + PAD + CHUNK + sx] = 0;
            } else {
                let gx = gx_i as usize;
                let c = &chunks[cyy * cols + (gx >> 5)];
                let li = row0 + (gx & 31);
                sk[dst + PAD + CHUNK + sx] = c.kind[li];
                se[dst + PAD + CHUNK + sx] = c.energy[li];
            }
        }
    }
}

/// 单格规则（纯函数）。`prefer_right` = `(gx + tick) & 1 == 1`。
/// 读 3×3 邻域（空格判定落水时额外读正上方第 2 格以识别“被沙挤上来的水”）。
#[inline(always)]
fn cell_next(
    sk: &[u8; HALO_CELLS],
    se: &[u16; HALO_CELLS],
    i: usize,
    prefer_right: bool,
) -> (u8, u16) {
    let k = sk[i];
    let above = sk[i - HALO];
    // 上方沙落入（空格或水格；水格入沙即交换：上方格自己会输出 WATER）
    if above == SAND && (k == EMPTY || k == WATER) {
        return (SAND, se[i - HALO].saturating_add(1));
    }
    match k {
        STONE => (STONE, 0),
        SAND => {
            let below = sk[i + HALO];
            if below == EMPTY {
                (EMPTY, 0)
            } else if below == WATER {
                (WATER, SPREAD) // 沙入水交换：水被挤到上方格
            } else {
                (SAND, 0) // 受阻沉降，动量清零
            }
        }
        WATER => {
            let below = sk[i + HALO];
            if below == EMPTY {
                (EMPTY, 0) // 下落，能量在落点回满
            } else {
                let e = se[i];
                if e > 0 {
                    let t = if prefer_right { i + 1 } else { i - 1 };
                    if sk[t] == EMPTY {
                        let ta = sk[t - HALO];
                        if ta == EMPTY || ta == STONE {
                            return (EMPTY, 0); // 侧向扩散成功（目标格会接住）
                        }
                    }
                }
                (WATER, e)
            }
        }
        _ => {
            // EMPTY
            if above == WATER {
                // 落水来自正上方；若上方水正被更上方的沙挤上来（再上一格是沙），它不会落下
                if sk[i - 2 * HALO] != SAND {
                    return (WATER, SPREAD);
                }
                return (EMPTY, 0);
            }
            // 上方为 EMPTY/STONE → 允许接收侧向水；按奇偶只可能有一侧推入
            let src = if prefer_right { i + 1 } else { i - 1 };
            if sk[src] == WATER
                && se[src] > 0
                && sk[src + HALO] != EMPTY   // 源水本身不在下落
                && sk[src - HALO] != SAND    // 源水本身不被上方沙挤走
            {
                (WATER, se[src] - 1)
            } else {
                (EMPTY, 0)
            }
        }
    }
}

#[inline]
pub fn process_chunk(
    cur: &[ChunkBuf],
    cols: usize,
    rows: usize,
    cx: usize,
    cy: usize,
    tick: u64,
    out: &mut ChunkBuf,
) {
    let mut sk = [STONE; HALO_CELLS];
    let mut se = [0u16; HALO_CELLS];
    load_halo(cur, cols, rows, cx, cy, &mut sk, &mut se);
    let t = (tick & 1) as usize;
    for ly in 0..CHUNK {
        let srow = (ly + PAD) * HALO + PAD;
        let orow = ly * CHUNK;
        for lx in 0..CHUNK {
            let i = srow + lx;
            let prefer_right = ((lx + t) & 1) == 1;
            let (k, e) = cell_next(&sk, &se, i, prefer_right);
            out.kind[orow + lx] = k;
            out.energy[orow + lx] = e;
        }
    }
    // 底部/顶部/侧边由 halo 的 STONE 保证封闭；无需额外处理。
}

// ---------------------------------------------------------------------------
// 场景与基准
// ---------------------------------------------------------------------------

/// 生成带地形、水池、沙柱与空中落水的动态场景。
pub fn init_dynamic(w: usize, h: usize, seed: u64) -> Grid {
    let mut g = Grid::new(w, h);
    let mut rng = Pcg32::new(seed, 0x51A7);
    let terrain_base = (h as f32 * 0.62) as usize;
    let water_level = (h as f32 * 0.52) as usize;
    // 起伏地形
    let mut heights = vec![0usize; w];
    for x in 0..w {
        let wave = ((x as f32 * 0.031).sin() * 22.0 + (x as f32 * 0.083 + 1.3).sin() * 9.0) as isize;
        heights[x] = (terrain_base as isize + wave).clamp(32, h as isize - 40) as usize;
    }
    for x in 0..w {
        for y in heights[x]..h {
            g.set(x, y, STONE, 0);
        }
    }
    // 水池（静水 energy=0）
    for x in 0..w {
        for y in water_level..heights[x] {
            g.set(x, y, WATER, 0);
        }
    }
    // 沙柱：从顶部向水池下沉
    let sand_cols = w / 2;
    for _ in 0..sand_cols {
        let x = rng.below(w as u32) as usize;
        let depth = 12 + rng.below(26) as usize;
        for y in 0..depth {
            if y < heights[x] {
                g.set(x, y, SAND, 0);
            }
        }
    }
    // 空中随机落水（提供持续扰动）
    for _ in 0..(w * 2) {
        let x = rng.below(w as u32) as usize;
        let y = rng.below(24) as usize;
        if g.get(x, y).0 == EMPTY {
            g.set(x, y, WATER, 0);
        }
    }
    g.wake_all();
    g
}

/// 把动态场景跑到静止（无活跃块），作为“稳态 + 局部扰动”的基底。
pub fn settle(grid: &mut Grid, max_ticks: usize) -> usize {
    let mut ticks = 0;
    while ticks < max_ticks {
        grid.step_serial_skip();
        ticks += 1;
        if grid.tick > 1 && grid.active.iter().all(|&a| !a) {
            break;
        }
    }
    ticks
}

/// 每 tick 在顶部注入 `drops` 格水 + `grains` 格沙（模拟降雨/神力笔刷），返回实际注入数。
pub fn inject(grid: &mut Grid, rng: &mut Pcg32, drops: usize, grains: usize) -> usize {
    let w = grid.w;
    let mut n = 0;
    for _ in 0..drops {
        let x = rng.below(w as u32) as usize;
        let y = rng.below(4) as usize;
        if grid.get(x, y).0 == EMPTY {
            grid.set(x, y, WATER, 0);
            grid.wake(x, y);
            n += 1;
        }
    }
    for _ in 0..grains {
        let x = rng.below(w as u32) as usize;
        let y = rng.below(4) as usize;
        if grid.get(x, y).0 == EMPTY {
            grid.set(x, y, SAND, 0);
            grid.wake(x, y);
            n += 1;
        }
    }
    n
}

/// 局部笔刷扰动：在以 (cx, cy) 为中心、半径 r 的正方形内随机注入水/沙（模拟玩家在近处编辑）。
pub fn inject_local(grid: &mut Grid, rng: &mut Pcg32, cx: usize, cy: usize, r: usize, drops: usize) -> usize {
    let w = grid.w as isize;
    let h = grid.h as isize;
    let span = (2 * r + 1) as u32;
    let mut n = 0;
    for _ in 0..drops {
        let x = (cx as isize - r as isize + rng.below(span) as isize).clamp(1, w - 2) as usize;
        let y = (cy as isize - r as isize + rng.below(span) as isize).clamp(1, h - 2) as usize;
        if grid.get(x, y).0 == EMPTY {
            let kind = if rng.below(2) == 0 { WATER } else { SAND };
            grid.set(x, y, kind, 0);
            grid.wake(x, y);
            n += 1;
        }
    }
    n
}

fn measure<F: FnMut() -> usize>(ticks: usize, mut f: F) -> (Vec<f64>, f64) {
    let mut per_tick = Vec::with_capacity(ticks);
    let mut active_sum = 0usize;
    for _ in 0..ticks {
        let t0 = Instant::now();
        let a = f();
        per_tick.push(t0.elapsed().as_secs_f64() * 1e9);
        active_sum += a;
    }
    (per_tick, active_sum as f64 / ticks as f64)
}

fn hash_grid(g: &Grid) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for c in &g.cur {
        for &k in &c.kind {
            h ^= k as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        for &e in &c.energy {
            h ^= e as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
    }
    h
}

fn bytes_equal(a: &Grid, b: &Grid) -> bool {
    a.cur == b.cur
}

fn run_size(w: usize) {
    let h = w;
    let chunks = (w / CHUNK) * (h / CHUNK);
    let cells = (w * h) as f64;
    println!("\n--- CA {w}x{h} ({chunks} 块, {:.1} MiB/缓冲) ---", (w * h * 3) as f64 / (1024.0 * 1024.0));

    // 场景 A：动态场景（沙柱下沉 + 水扩散），第 0..200 tick
    let mut g_dyn_serial = init_dynamic(w, h, 0x3271);
    let (sand0, water0) = (g_dyn_serial.count(SAND), g_dyn_serial.count(WATER));

    // 1) 串行全量扫描（动态期 200 tick）
    let (samples, _) = measure(200, || {
        g_dyn_serial.step_serial_full();
        chunks
    });
    let (med, p95, max, mean) = stats(&samples);
    println!(
        "[ca] {w}^2 串行·全量扫描·动态期(200 tick): median={} p95={} max={} mean={} | {:.2} ns/格",
        fmt_ms(med),
        fmt_ms(p95),
        fmt_ms(max),
        fmt_ms(mean),
        med / cells
    );

    // 2) 串行脏块跳过（同一初始状态，动态期 200 tick；记录活跃块）
    let mut g_dyn_skip = init_dynamic(w, h, 0x3271);
    let (samples, act) = measure(200, || g_dyn_skip.step_serial_skip());
    let (med, p95, max, mean) = stats(&samples);
    println!(
        "[ca] {w}^2 串行·脏块跳过·动态期(200 tick): median={} p95={} max={} mean={} | 活跃块均值={:.0}/{chunks}",
        fmt_ms(med),
        fmt_ms(p95),
        fmt_ms(max),
        fmt_ms(mean),
        act
    );

    // 3) 继续跑到 800 tick，再让脏块跳过版跑到完全静止；全量版跑相同 tick 数后各测 200 tick
    for _ in 200..600 {
        g_dyn_skip.step_serial_skip();
        g_dyn_serial.step_serial_full();
    }
    let extra = settle(&mut g_dyn_skip, 6000);
    for _ in 0..extra {
        g_dyn_serial.step_serial_full();
    }
    let settled_at = g_dyn_skip.tick;
    let (samples, act) = measure(200, || g_dyn_skip.step_serial_skip());
    let (med, p95, _, mean) = stats(&samples);
    println!(
        "[ca] {w}^2 串行·脏块跳过·完全静止后(第 {settled_at}..{end} tick): median={} p95={} mean={} | 活跃块均值={:.1}/{chunks}",
        fmt_ms(med),
        fmt_ms(p95),
        fmt_ms(mean),
        act,
        end = settled_at + 200
    );
    let (samples, _) = measure(200, || {
        g_dyn_serial.step_serial_full();
        chunks
    });
    let (med, p95, _, mean) = stats(&samples);
    println!(
        "[ca] {w}^2 串行·全量扫描·完全静止后: median={} p95={} mean={}",
        fmt_ms(med),
        fmt_ms(p95),
        fmt_ms(mean)
    );

    // 一致性：串行跳过 vs 串行全量，跑满相同 tick 后必须逐字节相等
    assert!(
        bytes_equal(&g_dyn_serial, &g_dyn_skip),
        "脏块跳过与全量扫描结果不一致"
    );
    let (sand1, water1) = (g_dyn_serial.count(SAND), g_dyn_serial.count(WATER));
    assert_eq!((sand0, water0), (sand1, water1), "沙/水数量不守恒");
    println!(
        "[ca] {w}^2 校验: 脏块跳过==全量扫描 逐字节一致 (hash={:016x}, {settled_at} tick); 守恒 SAND={sand1} WATER={water1} OK",
        hash_grid(&g_dyn_serial)
    );

    // 4) 稳态 + 局部扰动：两种模式——顶部降雨(32 水+2 沙/tick) 与 近水面 32×32 局部笔刷(16 格/tick)
    let mut g_rain_ref: Option<Grid> = None;
    let brush_cx = w / 2;
    let brush_cy = (h as f32 * 0.50) as usize; // 水面之上约 20 格：注入的水/沙落入近处水池
    for mode in 0..2u8 {
        let label = if mode == 0 {
            "顶部降雨 32 水+2 沙/tick"
        } else {
            "局部笔刷 33×33 区 16 格/tick"
        };
        let mut g_skip = init_dynamic(w, h, 0x3271);
        let settle_ticks = settle(&mut g_skip, 8000);
        let mut g_full = init_dynamic(w, h, 0x3271);
        settle(&mut g_full, 8000);
        let step_pair = |g_skip: &mut Grid, g_full: &mut Grid, rng_a: &mut Pcg32, rng_b: &mut Pcg32| {
            if mode == 0 {
                inject(g_skip, rng_a, 32, 2);
                inject(g_full, rng_b, 32, 2);
            } else {
                inject_local(g_skip, rng_a, brush_cx, brush_cy, 16, 16);
                inject_local(g_full, rng_b, brush_cx, brush_cy, 16, 16);
            }
        };
        let mut rng_a = Pcg32::new(0xBEEF, 7);
        let mut rng_b = Pcg32::new(0xBEEF, 7);
        for _ in 0..100 {
            step_pair(&mut g_skip, &mut g_full, &mut rng_a, &mut rng_b);
            g_skip.step_serial_skip();
            g_full.step_serial_full();
        }
        assert!(bytes_equal(&g_skip, &g_full), "扰动预热阶段 跳过 vs 全量 不一致");
        let mut inj_total = 0usize;
        let (samples, act) = measure(300, || {
            let n = if mode == 0 {
                inject(&mut g_skip, &mut rng_a, 32, 2)
            } else {
                inject_local(&mut g_skip, &mut rng_a, brush_cx, brush_cy, 16, 16)
            };
            inj_total += n;
            g_skip.step_serial_skip()
        });
        let (med_skip, p95_skip, _, mean_skip) = stats(&samples);
        let (samples, _) = measure(300, || {
            if mode == 0 {
                inject(&mut g_full, &mut rng_b, 32, 2);
            } else {
                inject_local(&mut g_full, &mut rng_b, brush_cx, brush_cy, 16, 16);
            }
            g_full.step_serial_full();
            chunks
        });
        let (med_full, p95_full, _, mean_full) = stats(&samples);
        assert!(bytes_equal(&g_skip, &g_full), "扰动场景 跳过 vs 全量 不一致 (mode={mode})");
        println!(
            "[ca] {w}^2 串行·稳态+扰动[{label}](300 tick; settle {settle_ticks} tick; 注入 {:.1} 格/tick): 脏块跳过 median={} p95={} mean={} 活跃块均值={:.1}/{chunks} | 全量 median={} p95={} mean={} | 跳过提速 {:.1}x",
            inj_total as f64 / 300.0,
            fmt_ms(med_skip),
            fmt_ms(p95_skip),
            fmt_ms(mean_skip),
            act,
            fmt_ms(med_full),
            fmt_ms(p95_full),
            fmt_ms(mean_full),
            med_full / med_skip
        );
        if mode == 0 {
            g_rain_ref = Some(g_skip);
        }
    }

    // 5) 并行扩展：全量扫描，动态场景（相同初始种子），线程数 1/2/4/8/20
    let mut serial_ref = init_dynamic(w, h, 0x3271);
    for _ in 0..65 {
        // 5 tick 预热 + 60 tick 测量
        serial_ref.step_serial_full();
    }
    let mut base_ms = 0.0f64;
    for &threads in &[1usize, 2, 4, 8, 20] {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap();
        let mut g = init_dynamic(w, h, 0x3271);
        // 预热 5 tick
        for _ in 0..5 {
            g.step_par_full(&pool);
        }
        let (samples, _) = measure(60, || {
            g.step_par_full(&pool);
            chunks
        });
        let (med, p95, _, mean) = stats(&samples);
        if threads == 1 {
            base_ms = med;
        }
        let equal = bytes_equal(&g, &serial_ref);
        assert!(equal, "并行 CA 与串行结果不一致 (threads={threads})");
        println!(
            "[ca] {w}^2 并行·全量扫描·动态期(60 tick) threads={threads}: median={} p95={} mean={} | 加速比 {:.2}x | 与串行逐字节一致={}",
            fmt_ms(med),
            fmt_ms(p95),
            fmt_ms(mean),
            base_ms / med,
            equal
        );
    }

    // 6) 并行 + 脏块跳过（稳态 + 降雨 32 水+2 沙，8 线程）
    let mut g_rain_par = init_dynamic(w, h, 0x3271);
    settle(&mut g_rain_par, 8000);
    let pool8 = rayon::ThreadPoolBuilder::new().num_threads(8).build().unwrap();
    let mut rng = Pcg32::new(0xBEEF, 7);
    for _ in 0..100 {
        inject(&mut g_rain_par, &mut rng, 32, 2);
        g_rain_par.step_par_skip(&pool8);
    }
    let (samples, act) = measure(300, || {
        inject(&mut g_rain_par, &mut rng, 32, 2);
        g_rain_par.step_par_skip(&pool8)
    });
    let (med_ps, p95_ps, _, mean_ps) = stats(&samples);
    println!(
        "[ca] {w}^2 并行(8 线程)·脏块跳过·稳态+降雨: median={} p95={} mean={} | 活跃块均值={:.1}/{chunks}",
        fmt_ms(med_ps),
        fmt_ms(p95_ps),
        fmt_ms(mean_ps),
        act
    );
    assert!(bytes_equal(g_rain_ref.as_ref().unwrap(), &g_rain_par), "并行跳过 vs 串行跳过 不一致");
    println!("[ca] {w}^2 校验: 并行(8) 跳过 == 串行 跳过 逐字节一致");
}

pub fn run() {
    run_size(1024);
    run_size(2048);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serial_skip_equals_full_and_conserves() {
        let mut a = init_dynamic(256, 256, 99);
        let mut b = init_dynamic(256, 256, 99);
        let s0 = (a.count(SAND), a.count(WATER));
        for _ in 0..120 {
            a.step_serial_full();
            b.step_serial_skip();
        }
        assert!(a.cur == b.cur);
        assert_eq!(s0, (a.count(SAND), a.count(WATER)));
    }

    #[test]
    fn parallel_equals_serial() {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(4).build().unwrap();
        let mut a = init_dynamic(256, 256, 7);
        let mut b = init_dynamic(256, 256, 7);
        for _ in 0..40 {
            a.step_serial_full();
            b.step_par_full(&pool);
        }
        assert!(a.cur == b.cur);
    }

    #[test]
    fn parallel_skip_equals_serial_with_edits() {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(4).build().unwrap();
        let mut a = init_dynamic(256, 256, 11);
        let mut b = init_dynamic(256, 256, 11);
        for t in 0..200 {
            if t % 10 == 0 {
                let (x, y) = (64 + (t % 97), 0);
                for g in [&mut a, &mut b] {
                    g.set(x, y, WATER, 0);
                    g.set(x + 1, y, SAND, 0);
                    g.wake(x, y);
                    g.wake(x + 1, y);
                }
            }
            a.step_serial_skip();
            b.step_par_skip(&pool);
        }
        assert!(a.cur == b.cur);
    }
}




