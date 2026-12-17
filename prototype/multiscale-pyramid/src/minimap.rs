//! 小地图 / 概览重建（从 `SummaryPyramid` 采样 vs 直接扫全图）。
//!
//! `render_minimap_pyramid`：每像素取对应世界格所在摘要层的摘要（O(mw×mh)，与地图格数解耦）；
//! `render_minimap_direct`：直接扫全图 W×H 格做面积平均（O(W×H)，对照基线）。
//! 两者产物语义不同：前者为**摘要点采样**（可核对到摘要格），后者为**精确面积平均**（总量=全图真值）。

use crate::pyramid::{NUM_BIOMES, NUM_OWNERS, SummaryPyramid};
use crate::world::World;

/// 小地图像素（16 B）。
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct MinimapPixel {
    pub biome: u8,
    pub owner: u16,
    pub pop: u32,
    pub food: u32,
    pub biomass: u32,
}

/// 选择小地图采样层：目标每像素覆盖格数 = max(W/mw, H/mh)；若 ≤1 取 L0 格级，
/// 否则在摘要层中取对数距离最近者（平局取更细层）。
pub fn choose_minimap_level(
    world_w: u32,
    world_h: u32,
    mw: u32,
    mh: u32,
    pyr: &SummaryPyramid,
) -> u8 {
    if world_w <= mw && world_h <= mh {
        return 0;
    }
    let tx = ((world_w as u128) << 16) / (mw as u128);
    let ty = ((world_h as u128) << 16) / (mh as u128);
    let target = tx.max(ty).max(1);
    let mut best_l = 1u8;
    let mut best_max = 0u128;
    let mut best_min = 1u128;
    for l in 1..=pyr.top_level() {
        let cell = ((pyr.cell_size(l) as u128) << 16).max(1);
        let (mx, mn) = if cell >= target {
            (cell, target)
        } else {
            (target, cell)
        };
        if l == 1 || mx * best_min < best_max * mn {
            best_l = l;
            best_max = mx;
            best_min = mn;
        }
    }
    best_l
}

/// 从摘要金字塔生成 `mw×mh` 小地图；返回 (像素, 所用摘要层号)。
pub fn render_minimap_pyramid(
    world: &World,
    pyr: &SummaryPyramid,
    mw: u32,
    mh: u32,
) -> (Vec<MinimapPixel>, u8) {
    assert!(mw > 0 && mh > 0);
    let level = choose_minimap_level(world.w, world.h, mw, mh, pyr);
    let mut out = Vec::with_capacity((mw as usize) * (mh as usize));
    if level == 0 {
        for py in 0..mh {
            let y = ((py as u64 * world.h as u64) / mh as u64).min(world.h as u64 - 1) as u32;
            for px in 0..mw {
                let x = ((px as u64 * world.w as u64) / mw as u64).min(world.w as u64 - 1) as u32;
                let c = world.get(x, y);
                out.push(MinimapPixel {
                    biome: c.biome % NUM_BIOMES as u8,
                    owner: c.owner % NUM_OWNERS as u16,
                    pop: c.pop,
                    food: c.food,
                    biomass: c.biomass,
                });
            }
        }
        return (out, 0);
    }
    let l = pyr.level(level);
    for py in 0..mh {
        let y = ((py as u64 * world.h as u64) / mh as u64).min(world.h as u64 - 1) as u32;
        let gy = (y / l.cell_size).min(l.gh - 1);
        for px in 0..mw {
            let x = ((px as u64 * world.w as u64) / mw as u64).min(world.w as u64 - 1) as u32;
            let gx = (x / l.cell_size).min(l.gw - 1);
            let s = l.get(gx, gy);
            out.push(MinimapPixel {
                biome: s.mode_biome % NUM_BIOMES as u8,
                owner: s.mode_owner % NUM_OWNERS as u16,
                pop: s.sum_pop.min(u32::MAX as u64) as u32,
                food: s.sum_food.min(u32::MAX as u64) as u32,
                biomass: s.sum_biomass.min(u32::MAX as u64) as u32,
            });
        }
    }
    (out, level)
}

#[derive(Clone)]
struct Acc {
    pop: u64,
    food: u64,
    biomass: u64,
    bc: [u32; NUM_BIOMES],
    oc: [u32; NUM_OWNERS],
}

impl Default for Acc {
    fn default() -> Self {
        Self {
            pop: 0,
            food: 0,
            biomass: 0,
            bc: [0; NUM_BIOMES],
            oc: [0; NUM_OWNERS],
        }
    }
}

/// 直接扫全图生成 `mw×mh` 小地图（面积平均；总量守恒；对照基线）。
pub fn render_minimap_direct(world: &World, mw: u32, mh: u32) -> Vec<MinimapPixel> {
    assert!(mw > 0 && mh > 0);
    let n = (mw as usize) * (mh as usize);
    let mut acc = vec![Acc::default(); n];
    let w = world.w as u64;
    let h = world.h as u64;
    for y in 0..world.h {
        let py = ((y as u64 * mh as u64) / h).min(mh as u64 - 1) as usize;
        let row = (y as usize) * (world.w as usize);
        for x in 0..world.w {
            let px = ((x as u64 * mw as u64) / w).min(mw as u64 - 1) as usize;
            let c = world.cells[row + x as usize];
            let a = &mut acc[py * mw as usize + px];
            a.pop += c.pop as u64;
            a.food += c.food as u64;
            a.biomass += c.biomass as u64;
            a.bc[(c.biome as usize) % NUM_BIOMES] += 1;
            a.oc[(c.owner as usize) % NUM_OWNERS] += 1;
        }
    }
    acc.into_iter()
        .map(|a| {
            let mut bi = 0usize;
            let mut best = 0u32;
            for (i, &c) in a.bc.iter().enumerate() {
                if c > best {
                    best = c;
                    bi = i;
                }
            }
            let mut oi = 0usize;
            let mut best = 0u32;
            for (i, &c) in a.oc.iter().enumerate() {
                if c > best {
                    best = c;
                    oi = i;
                }
            }
            MinimapPixel {
                biome: bi as u8,
                owner: oi as u16,
                pop: a.pop.min(u32::MAX as u64) as u32,
                food: a.food.min(u32::MAX as u64) as u32,
                biomass: a.biomass.min(u32::MAX as u64) as u32,
            }
        })
        .collect()
}
