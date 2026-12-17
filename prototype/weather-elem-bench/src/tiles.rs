//! tile 层最小子集（只保留天气/灾害/桥接桩会用到的列）。
//!
//! - 可写：`moist`（0..=255 动态湿度）、`snow`（0..=3 雪位，对应 R-WX §2.5 的 `state` 位 4–5）、
//!   `fire_bits`/`ice_bits`（桥接桩写入的 `state.fire`/`state.ice` 简化位）。
//! - 只读（天气/灾害/元素层永不修改，测试断言）：`shadow`、`base_moist`、`water`。

use crate::rng::{hash, SYS_WEATHER};

pub struct TileLayer {
    pub w: u32,
    pub h: u32,
    /// 动态湿度 0..=255（天气/灾害可写）
    pub moist: Vec<u8>,
    /// 雪位 0..=3（天气可写）
    pub snow: Vec<u8>,
    /// 基准水深（分米；0=陆，>0=水体）——天气生成约束只读
    pub water: Vec<u8>,
    /// 雨影底值（只读；断言不变）
    pub shadow: Vec<i8>,
    /// 基准湿度（只读；断言不变）
    pub base_moist: Vec<u8>,
    /// 桥接桩：tile `state.fire` 0/1
    pub fire_bits: Vec<u8>,
    /// 桥接桩：tile `state.ice` 0..=3
    pub ice_bits: Vec<u8>,
}

impl TileLayer {
    /// 用世界种子确定性初始化：约 12% 水格（海/湖）、moist 60..199、shadow −20..19。
    pub fn new(seed: u64, w: u32, h: u32) -> Self {
        let n = (w as usize) * (h as usize);
        let mut moist = vec![0u8; n];
        let mut water = vec![0u8; n];
        let mut shadow = vec![0i8; n];
        let mut base_moist = vec![0u8; n];
        for y in 0..h {
            for x in 0..w {
                let i = (y as usize) * (w as usize) + (x as usize);
                let h0 = hash(seed, SYS_WEATHER, crate::rng::cell_key(x, y), 0, TILE_SEED);
                let bm = 60 + (h0 % 140) as u8;
                base_moist[i] = bm;
                moist[i] = bm;
                let h1 = hash(seed, SYS_WEATHER, crate::rng::cell_key(x, y), 0, TILE_WATER);
                water[i] = if h1 % 100 < 12 { 120 } else { 0 };
                let h2 = hash(seed, SYS_WEATHER, crate::rng::cell_key(x, y), 0, TILE_SHADOW);
                shadow[i] = ((h2 % 40) as i32 - 20) as i8;
            }
        }
        Self {
            w,
            h,
            moist,
            snow: vec![0u8; n],
            water,
            shadow,
            base_moist,
            fire_bits: vec![0u8; n],
            ice_bits: vec![0u8; n],
        }
    }

    #[inline(always)]
    pub fn idx(&self, x: u32, y: u32) -> usize {
        (y as usize) * (self.w as usize) + (x as usize)
    }

    #[inline(always)]
    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as u32) < self.w && (y as u32) < self.h
    }
}

// 十六进制常量写成表达式避免非法数字面量
const TILE_SEED: u64 = 0x71_1e;
const TILE_WATER: u64 = 0x77_a7;
const TILE_SHADOW: u64 = 0x5a_ad;
