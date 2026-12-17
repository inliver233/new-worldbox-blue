//! `ZoomLadder` / 概览采样（MS-03/MS-04/MS-05；纯函数、全定点整数）。
//!
//! 坐标约定：
//! - `ppc_q16`：像素/格，Q16.16（`PPC_ONE = 65536` 即 1 px/格）；
//! - 相机中心 `cam_{x,y}_q16`：连续世界坐标（格，Q16.16；格 i 覆盖 `[i, i+1)`）；
//! - 屏幕像素 `(sx, sy)` 的采样点为其**像素中心** `(sx + 0.5, sy + 0.5)`；
//! - 世界点 `w` 在屏幕上的连续像素坐标：`(w − cam)·ppc + view/2`；像素中心采样即
//!   `w = cam + (sx + 0.5 − view_w/2) / ppc`，全部用 `i128` 定点整数实现，无浮点。
//!
//! 级别选择（`select_level`）：`ppc ≥ 1` → L0 格级；`ppc < 1` → 在摘要层 L1..top 中取
//! 摘要格边长与 `1/ppc`（每像素覆盖格数）**对数距离最近**者（平局取更细层）。
//! 采样始终为最近邻（floor 到格/摘要格），边界钳制到 `[0, w-1]`。

use crate::pyramid::SummaryPyramid;
use crate::rng::{div_round_i128, floor_div_i64};
use crate::world::{Cell, World};

pub const VIEW_W: i64 = 640;
pub const VIEW_H: i64 = 360;
pub const Q16: i64 = 1 << 16;
pub const PPC_ONE: u64 = 1 << 16;

/// 渲染带（阈值沿用 10 章：Overview `ppc<1` 为新增 `[设计]`；Far `<4`；Mid `4..16`；Near `≥16`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RenderBand {
    Overview,
    Far,
    Mid,
    Near,
}

pub fn band_for(ppc_q16: u64) -> RenderBand {
    if ppc_q16 < PPC_ONE {
        RenderBand::Overview
    } else if ppc_q16 < (4 * PPC_ONE) {
        RenderBand::Far
    } else if ppc_q16 < (16 * PPC_ONE) {
        RenderBand::Mid
    } else {
        RenderBand::Near
    }
}

/// 采样结果。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sample {
    /// L0 格级。
    Cell { x: u32, y: u32, cell: Cell },
    /// L1..top 摘要级（`level` 为 1 起的层号）。
    Summary {
        level: u8,
        gx: u32,
        gy: u32,
        summary: crate::pyramid::Summary,
    },
}

impl Sample {
    pub fn level(&self) -> u8 {
        match self {
            Sample::Cell { .. } => 0,
            Sample::Summary { level, .. } => *level,
        }
    }
}

/// 连续缩放阶梯状态（只读渲染侧；不进 `wb_sim`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ZoomLadder {
    pub ppc_q16: u64,
    pub cam_x_q16: i64,
    pub cam_y_q16: i64,
    pub view_w: i64,
    pub view_h: i64,
}

impl ZoomLadder {
    pub fn new(ppc_q16: u64, cam_x_q16: i64, cam_y_q16: i64) -> Self {
        assert!(ppc_q16 > 0);
        Self {
            ppc_q16,
            cam_x_q16,
            cam_y_q16,
            view_w: VIEW_W,
            view_h: VIEW_H,
        }
    }

    pub fn with_view(mut self, w: i64, h: i64) -> Self {
        assert!(w > 0 && h > 0);
        self.view_w = w;
        self.view_h = h;
        self
    }

    pub fn band(&self) -> RenderBand {
        band_for(self.ppc_q16)
    }

    /// 选级：0 = 格级；1..=top = 摘要层。
    pub fn select_level(&self, pyr: &SummaryPyramid) -> u8 {
        select_level(self.ppc_q16, pyr)
    }

    /// 屏幕像素中心 → 世界坐标（格，Q16.16）。
    #[inline]
    pub fn screen_to_world_q16(&self, sx: i64, sy: i64) -> (i64, i64) {
        let dx2 = 2 * sx + 1 - self.view_w; // 半像素单位
        let dy2 = 2 * sy + 1 - self.view_h;
        let ox = div_round_i128((dx2 as i128) << 31, self.ppc_q16 as i128) as i64;
        let oy = div_round_i128((dy2 as i128) << 31, self.ppc_q16 as i128) as i64;
        (self.cam_x_q16 + ox, self.cam_y_q16 + oy)
    }

    /// 世界坐标（格，Q16.16）→ 屏幕像素坐标（四舍五入到最近像素；用于可见性/批次构建）。
    pub fn world_q16_to_screen_px(&self, wx_q16: i64, wy_q16: i64) -> (i64, i64) {
        let f = |w: i64, cam: i64, view: i64| -> i64 {
            let dx = (w - cam) as i128;
            // sx = (w - cam) * ppc + view/2 - 0.5
            let num = dx * (self.ppc_q16 as i128) * 2 + ((view - 1) as i128) * (1i128 << 32);
            div_round_i128(num, 1i128 << 33) as i64
        };
        (
            f(wx_q16, self.cam_x_q16, self.view_w),
            f(wy_q16, self.cam_y_q16, self.view_h),
        )
    }

    /// 缩放锚点保持（Z-4）：缩放前记录锚点下世界点，缩放后反解相机中心使该点不动。
    /// 相机平移量化到 1/ppc 的整数倍（此处 Q16.16 反解已精确到 1/65536 格）。
    pub fn apply_zoom(&mut self, new_ppc_q16: u64, anchor_sx: i64, anchor_sy: i64) {
        assert!(new_ppc_q16 > 0);
        let (wx, wy) = self.screen_to_world_q16(anchor_sx, anchor_sy);
        let dx2 = 2 * anchor_sx + 1 - self.view_w;
        let dy2 = 2 * anchor_sy + 1 - self.view_h;
        let ox = div_round_i128((dx2 as i128) << 31, new_ppc_q16 as i128) as i64;
        let oy = div_round_i128((dy2 as i128) << 31, new_ppc_q16 as i128) as i64;
        self.ppc_q16 = new_ppc_q16;
        self.cam_x_q16 = wx - ox;
        self.cam_y_q16 = wy - oy;
    }

    /// 锚点漂移（Q16.16 格单位）：给定缩放前记录的世界点 `(wx, wy)` 与锚点屏幕坐标。
    pub fn anchor_drift_q16(
        &self,
        wx_q16: i64,
        wy_q16: i64,
        anchor_sx: i64,
        anchor_sy: i64,
    ) -> (i64, i64) {
        let (ax, ay) = self.screen_to_world_q16(anchor_sx, anchor_sy);
        (ax - wx_q16, ay - wy_q16)
    }

    /// 世界坐标（Q16.16）→ 格索引（floor + 边界钳制）。
    #[inline]
    pub fn cell_at_world_q16(world: &World, wx_q16: i64, wy_q16: i64) -> (u32, u32) {
        let cx = floor_div_i64(wx_q16, Q16).clamp(0, world.w as i64 - 1) as u32;
        let cy = floor_div_i64(wy_q16, Q16).clamp(0, world.h as i64 - 1) as u32;
        (cx, cy)
    }

    /// 最近邻采样（世界坐标 Q16.16，给定已选级别；渲染循环每帧选一次级别后复用）。
    pub fn sample_world_q16_at_level(
        &self,
        world: &World,
        pyr: &SummaryPyramid,
        wx_q16: i64,
        wy_q16: i64,
        lvl: u8,
    ) -> Sample {
        let (cx, cy) = Self::cell_at_world_q16(world, wx_q16, wy_q16);
        if lvl == 0 {
            Sample::Cell {
                x: cx,
                y: cy,
                cell: world.get(cx, cy),
            }
        } else {
            let l = pyr.level(lvl);
            let gx = (cx / l.cell_size).min(l.gw - 1);
            let gy = (cy / l.cell_size).min(l.gh - 1);
            Sample::Summary {
                level: lvl,
                gx,
                gy,
                summary: l.get(gx, gy),
            }
        }
    }

    /// 最近邻采样（世界坐标 Q16.16）：ppc≥1 读 L0 格；ppc<1 读摘要层（内部选级）。
    pub fn sample_world_q16(
        &self,
        world: &World,
        pyr: &SummaryPyramid,
        wx_q16: i64,
        wy_q16: i64,
    ) -> Sample {
        let lvl = self.select_level(pyr);
        self.sample_world_q16_at_level(world, pyr, wx_q16, wy_q16, lvl)
    }

    /// 屏幕像素 → 最近邻采样（给定已选级别；每帧选级一次）。
    pub fn sample_screen_at_level(
        &self,
        world: &World,
        pyr: &SummaryPyramid,
        sx: i64,
        sy: i64,
        lvl: u8,
    ) -> Sample {
        let (wx, wy) = self.screen_to_world_q16(sx, sy);
        self.sample_world_q16_at_level(world, pyr, wx, wy, lvl)
    }

    /// 屏幕像素 → 最近邻采样（内部选级）。
    pub fn sample_screen(&self, world: &World, pyr: &SummaryPyramid, sx: i64, sy: i64) -> Sample {
        let lvl = self.select_level(pyr);
        self.sample_screen_at_level(world, pyr, sx, sy, lvl)
    }
}

/// 级别选择纯函数：`ppc ≥ 1` → 0；否则在摘要层中取对数距离最近者（平局取更细层）。
pub fn select_level(ppc_q16: u64, pyr: &SummaryPyramid) -> u8 {
    assert!(ppc_q16 > 0);
    if ppc_q16 >= PPC_ONE {
        return 0;
    }
    // 每像素覆盖的格数（Q16.16）：cells_per_px = 1/ppc
    let target = (1u128 << 32) / (ppc_q16 as u128);
    let mut best_l = 1u8;
    let mut best_max = 0u128;
    let mut best_min = 1u128;
    for l in 1..=pyr.top_level() {
        let cell = ((pyr.cell_size(l) as u128) << 16).max(1);
        let (mx, mn) = if cell >= target {
            (cell, target.max(1))
        } else {
            (target.max(1), cell)
        };
        // 严格小于才替换：平局保留更细层（更小层号）。
        if l == 1 || mx * best_min < best_max * mn {
            best_l = l;
            best_max = mx;
            best_min = mn;
        }
    }
    best_l
}

/// 1 虚拟像素对应的 Q16.16 格单位（= 1/ppc 格）。
pub fn virtual_px_q16(ppc_q16: u64) -> i64 {
    ((1u128 << 32) / (ppc_q16 as u128)) as i64
}
