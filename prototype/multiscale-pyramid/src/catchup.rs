//! `CatchUpBatcher` 最小实现（MS-17；概览/宏观态按预算分帧展开到 L1/L0）。
//!
//! 场景：概览/远区只保留 L3（512×512 格）宏观态（pop/food/biomass 总量）；切回近景时，
//! 需要把这些总量**展开**为格级数值。一次性展开 1024² 全图（1,048,576 格）会造成帧尖峰；
//! 本模块按 `budget_cells/tick` 分帧（每帧固定工作量），并保证：
//! 1. **守恒精确**：每个宏观区展开后的格总和 == 宏观总量（整数误差 0）；
//! 2. **分帧 == 一次性**：每块的分配只依赖 `(plan, macros, chunk_idx)`，与调度顺序无关，
//!    因此任意预算/任意分帧次数的终态逐位相同；
//! 3. 预算守卫：未完成块保持 `pending_chunks` 计数（对应 `CatchingUp` 过渡态/`deferred_catchup`）。
//!
//! 与 `prototype/lod-catchup-bench` 对照：那里补结的是闭式积分 `F_n`（有 ≤1.64% 误差界），
//! 这里展开的是守恒账本（误差 0）；相同的是“切回视野必须分帧 + 固定工作量配额”的结论。

use crate::pyramid::SummaryPyramid;
use crate::rng::{ceil_div_u32, hash2};
use crate::world::{CHUNK, CHUNK_CELLS, World};

/// 宏观摘要单位：L3 = 512×512 格（= 16×16 个 32×32 块）。
pub const MACRO_CELL: u32 = 512;
pub const MACRO_CHUNKS_SIDE: u32 = MACRO_CELL / CHUNK;
pub const TAG_EXPAND: u32 = 0x4558_5044; // "EXPD"
pub const WEIGHT_MOD: u64 = 64;

/// 单个 L3 宏观区的总量（守恒账本口径）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct MacroSummary {
    pub pop: u64,
    pub food: u64,
    pub biomass: u64,
}

/// 展开计划：确定性权重（`1 + hash2 % 64`）与每块在所属宏观区内的权重前缀区间。
/// 只在“进入概览/宏观模拟”时构建一次；之后每块展开为纯函数。
#[derive(Clone, Debug)]
pub struct ExpansionPlan {
    pub world_w: u32,
    pub world_h: u32,
    pub seed: u64,
    /// 每格权重 1..=64（u16 足够；1024² 占 2 MiB）。
    pub weights: Vec<u16>,
    pub chunk_gw: u32,
    pub chunk_gh: u32,
    pub macro_gw: u32,
    pub macro_gh: u32,
    /// 每个宏观区的权重总和。
    pub macro_w_total: Vec<u64>,
    /// 每块在其宏观区权重前缀中的起点（按宏观区内 (cy,cx) 行主序累积）。
    pub chunk_w_start: Vec<u64>,
    pub chunk_w_total: Vec<u64>,
    /// 每块所属宏观区索引。
    pub chunk_macro: Vec<u32>,
}

impl ExpansionPlan {
    pub fn new(world_w: u32, world_h: u32, seed: u64) -> Self {
        let w = world_w as usize;
        let h = world_h as usize;
        let mut weights = vec![0u16; w * h];
        for y in 0..world_h {
            let row = (y as usize) * w;
            for x in 0..world_w {
                let hh = hash2(seed, TAG_EXPAND, x as i32, y as i32, 0);
                weights[row + x as usize] = 1 + (hh % WEIGHT_MOD) as u16;
            }
        }
        let chunk_gw = ceil_div_u32(world_w, CHUNK);
        let chunk_gh = ceil_div_u32(world_h, CHUNK);
        let macro_gw = ceil_div_u32(world_w, MACRO_CELL);
        let macro_gh = ceil_div_u32(world_h, MACRO_CELL);
        let n_chunks = (chunk_gw as usize) * (chunk_gh as usize);
        let n_macros = (macro_gw as usize) * (macro_gh as usize);
        let mut chunk_w_total = vec![0u64; n_chunks];
        let mut chunk_macro = vec![0u32; n_chunks];
        let mut macro_w_total = vec![0u64; n_macros];
        for cy in 0..chunk_gh {
            for cx in 0..chunk_gw {
                let idx = (cy as usize) * (chunk_gw as usize) + (cx as usize);
                let x0 = cx * CHUNK;
                let y0 = cy * CHUNK;
                let x1 = (x0 + CHUNK).min(world_w);
                let y1 = (y0 + CHUNK).min(world_h);
                let mut sum = 0u64;
                for y in y0..y1 {
                    let row = (y as usize) * w;
                    for x in x0..x1 {
                        sum += weights[row + x as usize] as u64;
                    }
                }
                chunk_w_total[idx] = sum;
                let m = (y0 / MACRO_CELL) * macro_gw + (x0 / MACRO_CELL);
                chunk_macro[idx] = m;
                macro_w_total[m as usize] += sum;
            }
        }
        let mut chunk_w_start = vec![0u64; n_chunks];
        for my in 0..macro_gh {
            for mx in 0..macro_gw {
                let cy0 = my * MACRO_CHUNKS_SIDE;
                let cy1 = (cy0 + MACRO_CHUNKS_SIDE).min(chunk_gh);
                let cx0 = mx * MACRO_CHUNKS_SIDE;
                let cx1 = (cx0 + MACRO_CHUNKS_SIDE).min(chunk_gw);
                let mut prefix = 0u64;
                for cy in cy0..cy1 {
                    for cx in cx0..cx1 {
                        let idx = (cy as usize) * (chunk_gw as usize) + (cx as usize);
                        chunk_w_start[idx] = prefix;
                        prefix += chunk_w_total[idx];
                    }
                }
                debug_assert_eq!(prefix, macro_w_total[(my * macro_gw + mx) as usize]);
            }
        }
        Self {
            world_w,
            world_h,
            seed,
            weights,
            chunk_gw,
            chunk_gh,
            macro_gw,
            macro_gh,
            macro_w_total,
            chunk_w_start,
            chunk_w_total,
            chunk_macro,
        }
    }

    pub fn chunk_count(&self) -> u32 {
        self.chunk_gw * self.chunk_gh
    }
}

#[inline]
fn mul_div(a: u64, b: u64, d: u64) -> u64 {
    debug_assert!(d > 0);
    debug_assert!(a == 0 || b <= u64::MAX / a, "mul_div overflow: {a}*{b}");
    (a * b) / d
}

/// 区间分配：`floor(total*b/W) − floor(total*a/W)`（对相邻区间可望远镜求和为 total）。
#[inline]
fn alloc_range(total: u64, a: u64, b: u64, w_total: u64) -> u64 {
    if w_total == 0 {
        return 0;
    }
    mul_div(total, b, w_total) - mul_div(total, a, w_total)
}

/// 展开单个块到 `world` 格级；返回写入的格数。纯函数（只依赖 plan/macros/chunk_idx）。
pub fn expand_chunk_into(
    world: &mut World,
    plan: &ExpansionPlan,
    macros: &[MacroSummary],
    chunk_idx: u32,
) -> u32 {
    let cx = chunk_idx % plan.chunk_gw;
    let cy = chunk_idx / plan.chunk_gw;
    let x0 = cx * CHUNK;
    let y0 = cy * CHUNK;
    let x1 = (x0 + CHUNK).min(world.w);
    let y1 = (y0 + CHUNK).min(world.h);
    let i = chunk_idx as usize;
    let m = plan.chunk_macro[i] as usize;
    let ms = macros[m];
    let wm = plan.macro_w_total[m];
    let start = plan.chunk_w_start[i];
    let cwt = plan.chunk_w_total[i];
    let (a_pop, a_food, a_biom) = if cwt == 0 || wm == 0 {
        (0u64, 0u64, 0u64)
    } else {
        (
            alloc_range(ms.pop, start, start + cwt, wm),
            alloc_range(ms.food, start, start + cwt, wm),
            alloc_range(ms.biomass, start, start + cwt, wm),
        )
    };
    let mut prefix = 0u64;
    let mut p_pop = 0u64;
    let mut p_food = 0u64;
    let mut p_biom = 0u64;
    let mut cells = 0u32;
    for y in y0..y1 {
        for x in x0..x1 {
            let w = plan.weights[world.idx(x, y)] as u64;
            let np = prefix + w;
            let c_pop = if cwt == 0 { 0 } else { mul_div(a_pop, np, cwt) };
            let c_food = if cwt == 0 {
                0
            } else {
                mul_div(a_food, np, cwt)
            };
            let c_biom = if cwt == 0 {
                0
            } else {
                mul_div(a_biom, np, cwt)
            };
            let cell = world.get_mut(x, y);
            cell.pop = (c_pop - p_pop) as u32;
            cell.food = (c_food - p_food) as u32;
            cell.biomass = (c_biom - p_biom) as u32;
            prefix = np;
            p_pop = c_pop;
            p_food = c_food;
            p_biom = c_biom;
            cells += 1;
        }
    }
    cells
}

/// 一次性展开全部块（对照基线）；返回写入格数。
pub fn expand_all_oneshot(world: &mut World, plan: &ExpansionPlan, macros: &[MacroSummary]) -> u32 {
    let mut cells = 0;
    for idx in 0..plan.chunk_count() {
        cells += expand_chunk_into(world, plan, macros, idx);
    }
    cells
}

/// 从摘要金字塔 L3（512×512 宏观层）取宏观总量（要求地图至少 512 级）。
pub fn macros_from_pyramid(pyr: &SummaryPyramid) -> Result<Vec<MacroSummary>, String> {
    if pyr.top_level() < 3 {
        return Err("pyramid has no L3".into());
    }
    let l3 = pyr.level(3);
    if l3.cell_size != MACRO_CELL {
        return Err(format!("L3 cell_size {} != {}", l3.cell_size, MACRO_CELL));
    }
    Ok(l3
        .cells
        .iter()
        .map(|s| MacroSummary {
            pop: s.sum_pop,
            food: s.sum_food,
            biomass: s.sum_biomass,
        })
        .collect())
}

/// 校验展开后每个宏观区的格总和 == 宏观总量（误差 0）。
pub fn verify_macro_totals(
    world: &World,
    plan: &ExpansionPlan,
    macros: &[MacroSummary],
) -> Result<(), String> {
    let n = (plan.macro_gw as usize) * (plan.macro_gh as usize);
    let mut acc = vec![MacroSummary::default(); n];
    for y in 0..world.h {
        for x in 0..world.w {
            let m = ((y / MACRO_CELL) * plan.macro_gw + (x / MACRO_CELL)) as usize;
            let c = world.get(x, y);
            acc[m].pop += c.pop as u64;
            acc[m].food += c.food as u64;
            acc[m].biomass += c.biomass as u64;
        }
    }
    for i in 0..n {
        if acc[i] != macros[i] {
            return Err(format!(
                "macro {i} mismatch: got {:?} want {:?}",
                acc[i], macros[i]
            ));
        }
    }
    Ok(())
}

/// 一步分帧报告。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct StepReport {
    pub chunks: u32,
    pub cells: u32,
    pub done: bool,
}

/// 批量分帧补结器：按 `budget_cells/tick`（向下取整到整块，至少 1 块）推进。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatchUpBatcher {
    pub next_chunk: u32,
    pub chunk_count: u32,
    pub budget_cells: u32,
    pub chunks_per_tick: u32,
}

impl CatchUpBatcher {
    pub fn new(chunk_count: u32, budget_cells: u32) -> Self {
        let chunks_per_tick = (budget_cells / (CHUNK_CELLS as u32)).max(1);
        Self {
            next_chunk: 0,
            chunk_count,
            budget_cells,
            chunks_per_tick,
        }
    }

    pub fn is_done(&self) -> bool {
        self.next_chunk >= self.chunk_count
    }

    pub fn pending_chunks(&self) -> u32 {
        self.chunk_count - self.next_chunk
    }

    pub fn ticks_remaining(&self) -> u32 {
        let p = self.pending_chunks();
        if p == 0 {
            0
        } else {
            p.div_ceil(self.chunks_per_tick)
        }
    }

    /// 处理一帧配额；返回本帧完成的块/格数。未完成块保持 pending（不静默丢）。
    pub fn step(
        &mut self,
        world: &mut World,
        plan: &ExpansionPlan,
        macros: &[MacroSummary],
    ) -> StepReport {
        let limit = self
            .next_chunk
            .saturating_add(self.chunks_per_tick)
            .min(self.chunk_count);
        let mut chunks = 0;
        let mut cells = 0;
        while self.next_chunk < limit {
            let idx = self.next_chunk;
            cells += expand_chunk_into(world, plan, macros, idx);
            chunks += 1;
            self.next_chunk += 1;
        }
        StepReport {
            chunks,
            cells,
            done: self.is_done(),
        }
    }
}
