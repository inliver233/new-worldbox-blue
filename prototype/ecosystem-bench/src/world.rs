//! 网格世界：每格 `biome / temp / moist / nutrient / veg / tree / grazed / pft`（256² 或 512²），
//! 粗格 NPP 场（4×4 格/粗格）、区域（16×16 格/区域）汇总与栖息地适宜度、植被 PFT + NPP 慢层。
//! 全整数/定点（Q8/Q10）；无浮点累加。

use crate::rng::{SYS_WORLDGEN, hash};
use crate::species::{Catalog, PFT_FOREST, PFT_GRASS, PFT_SHRUB, PFT_WETLAND, suitability_q10};

pub const N_BIOMES: usize = 10;
pub const B_WATER: u8 = 0;
pub const B_BEACH: u8 = 1;
pub const B_DESERT: u8 = 2;
pub const B_GRASSLAND: u8 = 3;
pub const B_SAVANNA: u8 = 4;
pub const B_FOREST: u8 = 5;
pub const B_PINE: u8 = 6;
pub const B_TUNDRA: u8 = 7;
pub const B_WETLAND: u8 = 8;
pub const B_MOUNTAIN: u8 = 9;
pub const BIOME_NAMES: [&str; N_BIOMES] = [
    "water",
    "beach",
    "desert",
    "grassland",
    "savanna",
    "forest",
    "pine",
    "tundra",
    "wetland",
    "mountain",
];

/// 区域边长（格）：16×16 = 256 格/区域（原型取 04 §7.2 的 ECO_BLOCK 64×64 的 1/16 简化）。
pub const RS: usize = 16;
pub const RS_CELLS: u16 = (RS * RS) as u16;
/// 粗格边长（格）：4×4（与 R-WG §3.4 的 `ClimateGrid` CELL=4 一致）。
pub const COARSE: usize = 4;
/// 区域所含粗格边长（个）。
pub const COARSE_PER_REGION: usize = RS / COARSE;

/// 植被功能型基础权重 `[草, 灌, 林, 湿地]`（和 = 255），按群系。
pub const PFT_BASE: [[u8; 4]; N_BIOMES] = [
    [0, 0, 0, 0],       // water
    [100, 60, 0, 95],   // beach
    [60, 160, 0, 35],   // desert
    [180, 50, 10, 15],  // grassland
    [150, 70, 25, 10],  // savanna
    [40, 40, 160, 15],  // forest
    [35, 35, 170, 15],  // pine
    [90, 80, 70, 15],   // tundra
    [110, 30, 20, 95],  // wetland
    [70, 90, 70, 25],   // mountain
];

/// 每 10 tick 的植被再生基率（最大，Q10 因子乘积前；见 `vegetation_region`）。
pub const REGEN_BASE: [u8; N_BIOMES] = [0, 3, 4, 8, 8, 7, 6, 5, 10, 5];

/// 月度温度偏移（×10 单位，乘纬度季节振幅 /100 得 0.1°C）。
pub const MONTH_TEMP_X10: [i8; 10] = [0, 6, 10, 9, 4, -2, -7, -10, -8, -3];
/// 月度湿度偏移（0..255 尺度）。
pub const MONTH_MOIST: [i8; 10] = [-5, 0, 8, 14, 12, 4, -6, -14, -18, -12];
/// 月度光照（0..255）。
pub const MONTH_LIGHT: [u8; 10] = [235, 250, 255, 250, 240, 225, 210, 205, 215, 225];

/// `grazed` 每 10 tick 衰减量（04 §5.2 为 1；原型取 2 以在 50–100 年尺度上可见恢复）。
pub const GRAZE_DECAY: u8 = 4;

/// 生物温度加权 LUT：`w(Te) = round(255 / (1 + exp(-0.2 (Te - 10))))`，
/// 索引 = `Te(×10) + 300`，覆盖 −30.0..45.0°C，步长 0.5°C（151 项）。
pub const TEMP_W_LUT: [u8; 151] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2,
    2, 2, 3, 3, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 9, 10, 11, 12, 13, 15, 16, 18, 19, 21, 23, 25, 28,
    30, 33, 36, 39, 43, 47, 50, 55, 59, 64, 69, 74, 79, 85, 90, 96, 102, 109, 115, 121, 128, 134,
    140, 146, 153, 159, 165, 170, 176, 181, 186, 191, 196, 200, 205, 208, 212, 216, 219, 222, 225,
    227, 230, 232, 234, 236, 237, 239, 240, 242, 243, 244, 245, 246, 247, 248, 248, 249, 249, 250,
    250, 251, 251, 252, 252, 252, 252, 253, 253, 253, 253, 253, 254, 254, 254, 254, 254, 254, 254,
    254, 254, 254, 254, 255, 255, 255, 255, 255, 255, 255, 255,
];

pub const NPP_MAX: u16 = 8191;

/// 0..=1024 Q10 范围拟合：x 在 `[lo,hi]` 内为 1024，两侧线性降到 0（04 §7.2）。
#[inline]
pub fn range_fit_q10(x: u16, lo: u16, hi: u16) -> u16 {
    if lo > hi {
        return 0;
    }
    if x >= lo && x <= hi {
        return 1024;
    }
    if x < lo {
        ((x as u32 * 1024) / lo.max(1) as u32) as u16
    } else {
        (((255u16.saturating_sub(x - hi).min(255)) as u32 * 1024) / 255) as u16
    }
}

/// 温度因子（Q10 0..1024）：≤0°C 为 0，0–10 线性升，10–40 为 1，40–50 线性降，≥50 为 0。
#[inline]
pub fn temp_factor_q10(temp: i8) -> u32 {
    let t = temp as i32;
    if t <= 0 {
        0
    } else if t < 10 {
        (t * 1024 / 10) as u32
    } else if t <= 40 {
        1024
    } else if t < 50 {
        ((50 - t) * 1024 / 10) as u32
    } else {
        0
    }
}

/// 生物温度加权 `w(Te)`：`te_x10` 为 0.1°C 单位。
#[inline]
pub fn temp_weight(te_x10: i32) -> u8 {
    let idx = (te_x10 + 300).clamp(0, 600) / 5;
    TEMP_W_LUT[idx as usize]
}

/// 水分因子 0..255：0→0，160→255 封顶。
#[inline]
pub fn moist_factor(moist: u16) -> u8 {
    if moist >= 160 {
        255
    } else {
        ((moist as u32 * 255) / 160) as u8
    }
}

/// 由 PFT 权重（和 255）与温度/水分/光照/养分计算单粗格 NPP（u16，0..=NPP_MAX）。
/// `prod = (128*草 + 102*灌 + 77*林 + 64*湿) >> 8`；`npp = prod × w × mf × light × nutrient >> 26`。
#[inline]
pub fn npp_from_parts(pft: [u8; 4], temp_x10: i32, moist: u16, light: u8, nutrient: u8) -> u16 {
    let prod = (128u32 * pft[PFT_GRASS] as u32
        + 102u32 * pft[PFT_SHRUB] as u32
        + 77u32 * pft[PFT_FOREST] as u32
        + 64u32 * pft[PFT_WETLAND] as u32)
        >> 8;
    let w = temp_weight(temp_x10) as u64;
    let mf = moist_factor(moist) as u64;
    let v = (prod as u64) * w * mf * light as u64 * nutrient as u64;
    (v >> 26).min(NPP_MAX as u64) as u16
}

/// 04 §5.1 `pft_mix(biome, tree)` 派生函数（不落盘；O(1)；和 = 255）。
/// 返回 `[草, 灌, 林, 湿地]`；林冠成熟度 `tq = min(255, tree*255/200)`。
pub fn pft_mix(biome: u8, tree: u8) -> [u8; 4] {
    let b = PFT_BASE[biome as usize];
    let tq = ((tree as u32 * 255) / 200).min(255);
    let woody_base = b[PFT_FOREST] as u32 + b[PFT_SHRUB] as u32 / 2;
    let woody = woody_base * tq / 255;
    let herb = 255 - woody;
    let hb = (b[PFT_GRASS] as u32 + b[PFT_WETLAND] as u32).max(1);
    let grass = herb * b[PFT_GRASS] as u32 / hb;
    let wet = herb - grass;
    let forest = woody * b[PFT_FOREST] as u32 / woody_base.max(1);
    let shrub = woody - forest;
    [grass as u8, shrub as u8, forest as u8, wet as u8]
}

/// 顶极/理想 PFT 混合（群系基础 + 温度/湿度调整；和 = 255）。
pub fn pft_ideal(biome: u8, temp_c: i32, moist: u8) -> [u8; 4] {
    let base = PFT_BASE[biome as usize];
    let mut g = base[PFT_GRASS] as i32;
    let mut s = base[PFT_SHRUB] as i32;
    let mut f = base[PFT_FOREST] as i32;
    let mut w = base[PFT_WETLAND] as i32;
    // 寒冷：林 → 灌
    let cold = ((8 - temp_c) * 5).clamp(0, 90);
    let mc = f.min(cold / 2);
    f -= mc;
    s += mc;
    // 干旱：林 → 灌
    let dry = (90 - moist as i32).clamp(0, 90);
    let md = f.min(dry / 2);
    f -= md;
    s += md;
    // 过湿：草/灌/林 → 湿地
    let wet = ((moist as i32 - 170) * 2).clamp(0, 70);
    if wet > 0 {
        let mut need = wet;
        let tg = (need / 2).min(g);
        g -= tg;
        need -= tg;
        let ts = need.min(s);
        s -= ts;
        need -= ts;
        let tf = need.min(f);
        f -= tf;
        need -= tf;
        w += wet - need;
    }
    [g as u8, s as u8, f as u8, w as u8]
}

/// 世界状态（格层 + 区域层 + 粗格 NPP）。
#[derive(Clone)]
pub struct World {
    pub n: usize,
    pub seed: u64,
    pub month: u32,
    pub light: u8,
    // ---- 每格（热层 + 暖层简化；原型未做 16 B 紧凑布局） ----
    pub biome: Vec<u8>,
    pub base_temp: Vec<i8>,
    pub temp: Vec<i8>,
    pub base_moist: Vec<u8>,
    pub moist: Vec<u8>,
    pub nutrient: Vec<u8>,
    pub veg: Vec<u8>,
    pub tree: Vec<u8>,
    pub grazed: Vec<u8>,
    /// PFT 权重 Q8 定点（每分量 0..=65280，和 = 65280）。
    pub pft_q: Vec<[u16; 4]>,
    pub veg_cap: Vec<u8>,
    pub tree_cap: Vec<u8>,
    // ---- 粗格 NPP ----
    pub cside: usize,
    pub npp: Vec<u16>,
    // ---- 区域层 ----
    pub rps: usize,
    pub n_regions: usize,
    pub reg_land: Vec<u16>,
    pub reg_biome_cnt: Vec<[u16; N_BIOMES]>,
    pub reg_temp_x10: Vec<i16>,
    pub reg_moist: Vec<u16>,
    /// 区域可采食草本生物量（Q8 食料单位：Σ veg << 8，已扣待应用放牧债务）。
    pub reg_veg_q8: Vec<u32>,
    /// 区域可采食木本生物量（Q8）。
    pub reg_tree_q8: Vec<u32>,
    pub reg_graze_debt_g: Vec<u32>,
    pub reg_graze_debt_b: Vec<u32>,
    /// 区域碎屑池（Q8 质量单位）。
    pub reg_detritus: Vec<u32>,
    /// 区域×物种 栖息地适宜度（Q10），布局 `r * max_sp + s`。
    pub reg_suit: Vec<u16>,
    pub max_sp: usize,
    pub total_npp_sum: u64,
}

#[inline]
fn value_noise(x: usize, y: usize, seed: u64, scale: usize, salt: u64) -> u16 {
    let scale = scale.max(1);
    let gx = (x / scale) as u64;
    let gy = (y / scale) as u64;
    let fx = ((x % scale) * 256 / scale) as u64;
    let fy = ((y % scale) * 256 / scale) as u64;
    let h = |ix: u64, iy: u64| -> u64 {
        hash(seed, SYS_WORLDGEN, iy.wrapping_mul(4096).wrapping_add(ix), 0, salt) & 0xff
    };
    let v00 = h(gx, gy);
    let v10 = h(gx + 1, gy);
    let v01 = h(gx, gy + 1);
    let v11 = h(gx + 1, gy + 1);
    let a = v00 * (256 - fx) + v10 * fx;
    let b = v01 * (256 - fx) + v11 * fx;
    ((a * (256 - fy) + b * fy) >> 16) as u16
}

fn fbm(x: usize, y: usize, seed: u64, n: usize, salt: u64) -> u16 {
    let s1 = (n / 4).max(1);
    let s2 = (n / 8).max(1);
    let s3 = (n / 16).max(1);
    let a = value_noise(x, y, seed, s1, salt) as u32;
    let b = value_noise(x, y, seed, s2, salt + 100) as u32;
    let c = value_noise(x, y, seed, s3, salt + 200) as u32;
    ((a * 2 + b + c) / 4) as u16
}

const INIT_VEG: [u8; N_BIOMES] = [0, 55, 30, 175, 150, 95, 80, 75, 205, 65];
const INIT_TREE: [u8; N_BIOMES] = [0, 5, 8, 18, 42, 190, 185, 38, 45, 30];

fn biome_rule(elev: i32, temp_c: i32, moist: i32) -> u8 {
    if elev < 100 {
        B_WATER
    } else if elev < 105 {
        B_BEACH
    } else if elev > 198 {
        B_MOUNTAIN
    } else if temp_c < -2 {
        B_TUNDRA
    } else if moist > 172 && elev < 142 && temp_c > 4 {
        B_WETLAND
    } else if temp_c < 6 {
        if moist > 95 { B_PINE } else { B_TUNDRA }
    } else if moist > 150 {
        B_FOREST
    } else if moist < 62 {
        if temp_c > 13 { B_DESERT } else { B_GRASSLAND }
    } else if temp_c > 21 && moist < 108 {
        B_SAVANNA
    } else if moist < 92 {
        if temp_c > 22 { B_SAVANNA } else { B_GRASSLAND }
    } else if temp_c > 23 && moist < 124 {
        B_SAVANNA
    } else {
        B_GRASSLAND
    }
}

impl World {
    /// 生成 `n×n` 世界（`n` 为 256 或 512；须被 RS 与 COARSE 整除）。
    pub fn generate(n: usize, seed: u64, max_sp: usize) -> World {
        assert!(n % RS == 0 && n % COARSE == 0 && n >= RS);
        let cells = n * n;
        let cside = n / COARSE;
        let rps = n / RS;
        let n_regions = rps * rps;
        let mut w = World {
            n,
            seed,
            month: 0,
            light: MONTH_LIGHT[0],
            biome: vec![0; cells],
            base_temp: vec![0; cells],
            temp: vec![0; cells],
            base_moist: vec![0; cells],
            moist: vec![0; cells],
            nutrient: vec![0; cells],
            veg: vec![0; cells],
            tree: vec![0; cells],
            grazed: vec![0; cells],
            pft_q: vec![[0; 4]; cells],
            veg_cap: vec![0; cells],
            tree_cap: vec![0; cells],
            cside,
            npp: vec![0; cside * cside],
            rps,
            n_regions,
            reg_land: vec![0; n_regions],
            reg_biome_cnt: vec![[0; N_BIOMES]; n_regions],
            reg_temp_x10: vec![0; n_regions],
            reg_moist: vec![0; n_regions],
            reg_veg_q8: vec![0; n_regions],
            reg_tree_q8: vec![0; n_regions],
            reg_graze_debt_g: vec![0; n_regions],
            reg_graze_debt_b: vec![0; n_regions],
            reg_detritus: vec![2048; n_regions],
            reg_suit: vec![0; n_regions * max_sp],
            max_sp,
            total_npp_sum: 0,
        };

        // ---- Pass 1：高程、基础温度、基础湿度 ----
        for y in 0..n {
            let lat = ((y as i32 * 2 - (n as i32 - 1)).abs() * 100 / n as i32).min(100);
            for x in 0..n {
                let i = y * n + x;
                let f = fbm(x, y, seed, n, 1) as i32; // 0..255
                let dx = ((x as i32 * 2 - (n as i32 - 1)).abs() * 100 / n as i32).min(100);
                let dy = lat;
                let d = dx.max(dy);
                let fall = if d > 70 { (d - 70) * 2 } else { 0 };
                let elev = (f - fall).clamp(0, 255);
                // 温度：赤道 30°C → 极地 −4°C，再按高程递减（100 高程单位 ≈ 11°C），加 ±2°C 噪声
                let nz = value_noise(x, y, seed, (n / 8).max(1), 7) as i32 - 128;
                let base_x10 = 310 - lat * 310 / 100 - (elev - 100).max(0) * 90 / 100 + nz * 20 / 128;
                let base_temp = (base_x10 / 10).clamp(-30, 40) as i8;
                let fm0 = fbm(x, y, seed, n, 11) as i32;
                let fm = ((fm0 - 128) * 2 + 128).clamp(0, 255);
                let base_moist = (20 + fm * 215 / 255).clamp(0, 255) as u8;
                w.base_temp[i] = base_temp;
                w.base_moist[i] = base_moist;
                w.temp[i] = base_temp;
                w.moist[i] = base_moist;
                let _ = elev;
            }
        }
        // ---- Pass 2：近水加成（半径 2 内含水格则 +24 湿度） ----
        let mut bonus = vec![0u8; cells];
        for y in 0..n {
            for x in 0..n {
                // 先判水：用高程规则
                let f = fbm(x, y, seed, n, 1) as i32;
                let dx = ((x as i32 * 2 - (n as i32 - 1)).abs() * 100 / n as i32).min(100);
                let dy = ((y as i32 * 2 - (n as i32 - 1)).abs() * 100 / n as i32).min(100);
                let d = dx.max(dy);
                let fall = if d > 70 { (d - 70) * 2 } else { 0 };
                let elev = (f - fall).clamp(0, 255);
                if elev < 100 {
                    let y0 = y.saturating_sub(1);
                    let y1 = (y + 1).min(n - 1);
                    let x0 = x.saturating_sub(1);
                    let x1 = (x + 1).min(n - 1);
                    for yy in y0..=y1 {
                        for xx in x0..=x1 {
                            bonus[yy * n + xx] = bonus[yy * n + xx].saturating_add(10);
                        }
                    }
                }
            }
        }
        for i in 0..cells {
            w.base_moist[i] = w.base_moist[i].saturating_add(bonus[i]);
            w.moist[i] = w.base_moist[i];
        }
        // ---- Pass 3：群系、养分、初始植被/PFT ----
        for y in 0..n {
            for x in 0..n {
                let i = y * n + x;
                let f = fbm(x, y, seed, n, 1) as i32;
                let dx = ((x as i32 * 2 - (n as i32 - 1)).abs() * 100 / n as i32).min(100);
                let dy = ((y as i32 * 2 - (n as i32 - 1)).abs() * 100 / n as i32).min(100);
                let d = dx.max(dy);
                let fall = if d > 70 { (d - 70) * 2 } else { 0 };
                let elev = (f - fall).clamp(0, 255);
                let b = biome_rule(elev, w.base_temp[i] as i32, w.base_moist[i] as i32);
                w.biome[i] = b;
                let fnz = fbm(x, y, seed, n, 31) as u32;
                w.nutrient[i] = (70 + fnz * 140 / 255) as u8;
                let f1 = 180 + value_noise(x, y, seed, (n / 32).max(1), 21) as u32 * 75 / 255;
                let f2 = 180 + value_noise(x, y, seed, (n / 32).max(1), 22) as u32 * 75 / 255;
                w.veg[i] = ((INIT_VEG[b as usize] as u32 * f1) / 255).min(255) as u8;
                w.tree[i] = ((INIT_TREE[b as usize] as u32 * f2) / 255).min(255) as u8;
                let base = PFT_BASE[b as usize];
                w.pft_q[i] = [
                    base[0] as u16 * 256,
                    base[1] as u16 * 256,
                    base[2] as u16 * 256,
                    base[3] as u16 * 256,
                ];
                w.veg_cap[i] = 255;
                w.tree_cap[i] = 255;
            }
        }
        // 初始 NPP 与上限
        w.climate_pass(0);
        w.npp_pass();
        w.update_caps();
        w.recompute_region_summaries();
        w
    }

    #[inline]
    pub fn idx(&self, x: usize, y: usize) -> usize {
        y * self.n + x
    }

    /// 月度气候：按月份更新每格 `temp/moist` 与全局 `light`。
    pub fn climate_pass(&mut self, month: u32) {
        let m = (month % 10) as usize;
        self.month = month;
        self.light = MONTH_LIGHT[m];
        let n = self.n;
        let td = MONTH_TEMP_X10[m] as i32;
        let md = MONTH_MOIST[m] as i32;
        for y in 0..n {
            let lat = ((y as i32 * 2 - (n as i32 - 1)).abs() * 100 / n as i32).min(100);
            let amp_x10 = 15 + lat * 95 / 100; // 1.5°C 赤道 .. 11°C 极地
            let delta = td * amp_x10 / 100;
            for x in 0..n {
                let i = y * n + x;
                self.temp[i] = (self.base_temp[i] as i32 + delta).clamp(-60, 60) as i8;
                self.moist[i] = (self.base_moist[i] as i32 + md).clamp(0, 255) as u8;
            }
        }
    }

    /// 月度 NPP 粗格场：对每个 4×4 粗格求均值后调用 `npp_from_parts`（O(C²)）。
    pub fn npp_pass(&mut self) {
        let n = self.n;
        let cside = self.cside;
        let light = self.light;
        let mut sum = 0u64;
        for cy in 0..cside {
            for cx in 0..cside {
                let mut t_sum = 0i32;
                let mut m_sum = 0u32;
                let mut nut_sum = 0u32;
                let mut p = [0u32; 4];
                for yy in 0..COARSE {
                    let y = cy * COARSE + yy;
                    let row = y * n;
                    for xx in 0..COARSE {
                        let i = row + cx * COARSE + xx;
                        t_sum += self.temp[i] as i32;
                        m_sum += self.moist[i] as u32;
                        nut_sum += self.nutrient[i] as u32;
                        let q = self.pft_q[i];
                        p[0] += (q[0] >> 8) as u32;
                        p[1] += (q[1] >> 8) as u32;
                        p[2] += (q[2] >> 8) as u32;
                        p[3] += (q[3] >> 8) as u32;
                    }
                }
                let cnt = (COARSE * COARSE) as u32;
                let temp_x10 = t_sum * 10 / cnt as i32;
                let moist = (m_sum / cnt) as u16;
                let nutrient = (nut_sum / cnt) as u8;
                let pft = [
                    (p[0] / cnt) as u8,
                    (p[1] / cnt) as u8,
                    (p[2] / cnt) as u8,
                    (p[3] / cnt) as u8,
                ];
                let v = npp_from_parts(pft, temp_x10, moist, light, nutrient);
                self.npp[cy * cside + cx] = v;
                sum += v as u64;
            }
        }
        self.total_npp_sum = sum;
    }

    /// 由粗格 NPP 与每格 PFT 更新每格 `veg_cap / tree_cap`（月度）。
    pub fn update_caps(&mut self) {
        let n = self.n;
        let cside = self.cside;
        for y in 0..n {
            for x in 0..n {
                let i = y * n + x;
                let b = self.biome[i];
                if b == B_WATER {
                    self.veg_cap[i] = 0;
                    self.tree_cap[i] = 0;
                    continue;
                }
                let npp_c = self.npp[(y / COARSE) * cside + (x / COARSE)] as u32;
                let prod_cap = ((npp_c * 3) >> 4).min(255);
                let q = self.pft_q[i];
                let g = (q[0] >> 8) as u32;
                let s = (q[1] >> 8) as u32;
                let f = (q[2] >> 8) as u32;
                let w = (q[3] >> 8) as u32;
                let herb = (g + w + s / 2).min(255);
                let woody = 255 - herb;
                self.veg_cap[i] = ((prod_cap * herb) / 255) as u8;
                self.tree_cap[i] = ((prod_cap * woody) / 255) as u8;
                let _ = f;
            }
        }
    }

    /// 月度 PFT 弛豫（每格，0.5%/月；定点 Q8）：`pft += (ideal − pft) / 200`，和归一 65280。
    pub fn pft_relax_pass(&mut self) {
        let n = self.n;
        for i in 0..n * n {
            let b = self.biome[i];
            if b == B_WATER {
                continue;
            }
            let ideal = pft_ideal(b, self.temp[i] as i32, self.moist[i]);
            let mut q = self.pft_q[i];
            let mut sum = 0i32;
            for k in 0..4 {
                let target = ideal[k] as i32 * 256;
                let cur = q[k] as i32;
                let d = target - cur;
                // 向目标弛豫 1/200，带四舍五入（|d| < 100 时收敛到 0）
                let step = if d > 0 { (d + 100) / 200 } else if d < 0 { -((-d + 100) / 200) } else { 0 };
                let nv = (cur + step).clamp(0, 65280);
                q[k] = nv as u16;
                sum += nv;
            }
            // 归一：把差值加/减到最大分量
            let diff = 65280 - sum;
            if diff != 0 {
                let mut big = 0usize;
                for k in 1..4 {
                    if q[k] > q[big] {
                        big = k;
                    }
                }
                q[big] = (q[big] as i32 + diff).clamp(0, 65280) as u16;
            }
            self.pft_q[i] = q;
        }
    }

    /// 月度区域汇总（温度/湿度/群系计数/植被总量，扣减未应用放牧债务）。
    pub fn recompute_region_summaries(&mut self) {
        let n = self.n;
        let rps = self.rps;
        for r in 0..self.n_regions {
            self.reg_land[r] = 0;
            self.reg_biome_cnt[r] = [0; N_BIOMES];
            self.reg_temp_x10[r] = 0;
            self.reg_moist[r] = 0;
        }
        // 累加用 i32/u32（i16 对 256 格 × ±600 会溢出）
        let mut t_sum = vec![0i32; self.n_regions];
        let mut m_sum = vec![0u32; self.n_regions];
        let mut veg_sum = vec![0u64; self.n_regions];
        let mut tree_sum = vec![0u64; self.n_regions];
        for y in 0..n {
            let ry = y / RS;
            for x in 0..n {
                let i = y * n + x;
                let r = ry * rps + x / RS;
                let b = self.biome[i];
                if b != B_WATER {
                    self.reg_land[r] += 1;
                    self.reg_biome_cnt[r][b as usize] += 1;
                    t_sum[r] += self.temp[i] as i32 * 10;
                    m_sum[r] += self.moist[i] as u32;
                }
                veg_sum[r] += self.veg[i] as u64;
                tree_sum[r] += self.tree[i] as u64;
            }
        }
        for r in 0..self.n_regions {
            let land = self.reg_land[r];
            if land > 0 {
                self.reg_temp_x10[r] = (t_sum[r] / land as i32) as i16;
                self.reg_moist[r] = (m_sum[r] / land as u32) as u16;
            }
            self.reg_veg_q8[r] = ((veg_sum[r] << 8) as u64)
                .saturating_sub(self.reg_graze_debt_g[r] as u64)
                .min(u32::MAX as u64) as u32;
            self.reg_tree_q8[r] = ((tree_sum[r] << 8) as u64)
                .saturating_sub(self.reg_graze_debt_b[r] as u64)
                .min(u32::MAX as u64) as u32;
        }
    }

    /// 区域×物种 栖息地适宜度（Q10）。
    pub fn recompute_suitability(&mut self, catalog: &Catalog) {
        let n_sp = catalog.species.len().min(self.max_sp);
        for r in 0..self.n_regions {
            let land = self.reg_land[r];
            let temp = self.reg_temp_x10[r];
            let moist = self.reg_moist[r];
            let cnt = self.reg_biome_cnt[r];
            let base = r * self.max_sp;
            for s in 0..n_sp {
                self.reg_suit[base + s] =
                    suitability_q10(&catalog.species[s], land, temp, moist, &cnt);
            }
            for s in n_sp..self.max_sp {
                self.reg_suit[base + s] = 0;
            }
        }
    }

    /// 某区域所含粗格 NPP 之和。
    #[inline]
    pub fn region_npp_sum(&self, r: usize) -> u32 {
        let rx = r % self.rps;
        let ry = r / self.rps;
        let cx0 = rx * COARSE_PER_REGION;
        let cy0 = ry * COARSE_PER_REGION;
        let mut sum = 0u32;
        for yy in 0..COARSE_PER_REGION {
            let row = (cy0 + yy) * self.cside;
            for xx in 0..COARSE_PER_REGION {
                sum += self.npp[row + cx0 + xx] as u32;
            }
        }
        sum
    }

    /// 植被快速层（每 10 tick，按区域错峰）：`grazed` 衰减 → 再生（`regen_delta` 风格）→
    /// 应用放牧债务到格 → 重算区域可采食总量。返回 `(regen_units, consumed_units)`。
    pub fn vegetation_region(&mut self, r: usize) -> (u64, u64) {
        let n = self.n;
        let rps = self.rps;
        let rx = r % rps;
        let ry = r / rps;
        let x0 = rx * RS;
        let y0 = ry * RS;
        let light = self.light as u64;
        let mut tot_g = 0u64;
        let mut tot_b = 0u64;
        let mut regen_total = 0u64;
        for y in y0..y0 + RS {
            let row = y * n;
            for x in x0..x0 + RS {
                let i = row + x;
                let b = self.biome[i];
                if b == B_WATER {
                    continue;
                }
                let gz = self.grazed[i].saturating_sub(GRAZE_DECAY);
                self.grazed[i] = gz;
                let tf = temp_factor_q10(self.temp[i]) as u64;
                let cap = self.veg_cap[i];
                if tf > 0 && self.veg[i] < cap {
                    let mf = ((self.moist[i] as u64) * light) >> 8; // 0..255
                    let gf = (255 - (gz as u64 >> 2)) as u64 * 4; // Q10（grazed 最多抑制 25% 再生）
                    let base = REGEN_BASE[b as usize] as u64;
                    // 密度因子（种子/根系限制）：低植被时再生按比例下降（logistic 型恢复，避免无恢复力的中性漂移）
                    let vf = ((self.veg[i] as u64 * 256) / (cap.max(1) as u64)).clamp(24, 256);
                    let regen = (((base * tf * mf * gf) >> 26) * vf) >> 8;
                    let nv = (self.veg[i] as u64 + regen).min(cap as u64) as u8;
                    regen_total += (nv - self.veg[i]) as u64;
                    self.veg[i] = nv;
                }
                tot_g += self.veg[i] as u64;
                tot_b += self.tree[i] as u64;
            }
        }
        // 应用草本放牧债务（整数食料单位，按格生物量比例，余数顺序补足）
        let mut consumed_total = 0u64;
        let debt_g = self.reg_graze_debt_g[r] as u64;
        if debt_g > 0 && tot_g > 0 {
            let debt_u = (debt_g >> 8).min(tot_g);
            let mut applied = 0u64;
            for y in y0..y0 + RS {
                let row = y * n;
                for x in x0..x0 + RS {
                    let i = row + x;
                    let v = self.veg[i] as u64;
                    if v == 0 {
                        continue;
                    }
                    let take = (debt_u * v / tot_g).min(v);
                    if take > 0 {
                        let frac = (take * 64 / v).min(255) as u8;
                        self.veg[i] = (v - take) as u8;
                        self.grazed[i] = self.grazed[i].saturating_add(frac);
                        applied += take;
                    }
                }
            }
            let mut left = debt_u - applied;
            if left > 0 {
                'outer_g: for y in y0..y0 + RS {
                    let row = y * n;
                    for x in x0..x0 + RS {
                        let i = row + x;
                        let v = self.veg[i] as u64;
                        if v == 0 {
                            continue;
                        }
                        let take = v.min(left);
                        self.veg[i] = (v - take) as u8;
                        left -= take;
                        applied += take;
                        if left == 0 {
                            break 'outer_g;
                        }
                    }
                }
            }
            consumed_total += applied;
        }
        let debt_b = self.reg_graze_debt_b[r] as u64;
        if debt_b > 0 && tot_b > 0 {
            let debt_u = (debt_b >> 8).min(tot_b);
            let mut applied = 0u64;
            for y in y0..y0 + RS {
                let row = y * n;
                for x in x0..x0 + RS {
                    let i = row + x;
                    let v = self.tree[i] as u64;
                    if v == 0 {
                        continue;
                    }
                    let take = (debt_u * v / tot_b).min(v);
                    if take > 0 {
                        let frac = (take * 64 / v).min(255) as u8;
                        self.tree[i] = (v - take) as u8;
                        self.grazed[i] = self.grazed[i].saturating_add(frac);
                        applied += take;
                    }
                }
            }
            let mut left = debt_u - applied;
            if left > 0 {
                'outer_b: for y in y0..y0 + RS {
                    let row = y * n;
                    for x in x0..x0 + RS {
                        let i = row + x;
                        let v = self.tree[i] as u64;
                        if v == 0 {
                            continue;
                        }
                        let take = v.min(left);
                        self.tree[i] = (v - take) as u8;
                        left -= take;
                        applied += take;
                        if left == 0 {
                            break 'outer_b;
                        }
                    }
                }
            }
            consumed_total += applied;
        }
        self.reg_graze_debt_g[r] = 0;
        self.reg_graze_debt_b[r] = 0;
        // 从格重算区域可采食总量
        let mut vg = 0u64;
        let mut tb = 0u64;
        for y in y0..y0 + RS {
            let row = y * n;
            for x in x0..x0 + RS {
                let i = row + x;
                vg += self.veg[i] as u64;
                tb += self.tree[i] as u64;
            }
        }
        self.reg_veg_q8[r] = ((vg << 8) as u64).min(u32::MAX as u64) as u32;
        self.reg_tree_q8[r] = ((tb << 8) as u64).min(u32::MAX as u64) as u32;
        (regen_total, consumed_total)
    }

    /// 年度顶极弛豫（每 400 tick，按区域）：`tree += (tree_cap − tree) / 2`。
    pub fn tree_climax_region(&mut self, r: usize) {
        let n = self.n;
        let rps = self.rps;
        let rx = r % rps;
        let ry = r / rps;
        let x0 = rx * RS;
        let y0 = ry * RS;
        let mut tb = 0u64;
        for y in y0..y0 + RS {
            let row = y * n;
            for x in x0..x0 + RS {
                let i = row + x;
                if self.biome[i] == B_WATER {
                    continue;
                }
                let cap = self.tree_cap[i] as i32;
                let cur = self.tree[i] as i32;
                let d = cap - cur;
                let step = if d > 0 { (d + 1) / 2 } else if d < 0 { -((-d + 1) / 2) } else { 0 };
                let nv = (cur + step).clamp(0, 255) as u8;
                self.tree[i] = nv;
                tb += nv as u64;
            }
        }
        self.reg_tree_q8[r] = ((tb << 8) as u64)
            .saturating_sub(self.reg_graze_debt_b[r] as u64)
            .min(u32::MAX as u64) as u32;
    }

    /// 统计：陆地格数、各群系格数、平均植被（Q8）、覆盖率（% 格 veg>20）、平均树。
    pub fn grid_stats(&self) -> GridStats {
        let mut st = GridStats::default();
        let n = self.n;
        for y in 0..n {
            for x in 0..n {
                let i = y * n + x;
                let b = self.biome[i];
                st.biome_cnt[b as usize] += 1;
                if b != B_WATER {
                    st.land += 1;
                    st.veg_sum += self.veg[i] as u64;
                    st.tree_sum += self.tree[i] as u64;
                    if self.veg[i] > 20 {
                        st.veg_cover += 1;
                    }
                    if self.tree[i] > 20 {
                        st.tree_cover += 1;
                    }
                }
            }
        }
        st
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub struct GridStats {
    pub land: u64,
    pub veg_sum: u64,
    pub tree_sum: u64,
    pub veg_cover: u64,
    pub tree_cover: u64,
    pub biome_cnt: [u64; N_BIOMES],
}

impl GridStats {
    pub fn veg_mean_q8(&self) -> u64 {
        if self.land == 0 { 0 } else { self.veg_sum * 256 / self.land }
    }
    pub fn tree_mean_q8(&self) -> u64 {
        if self.land == 0 { 0 } else { self.tree_sum * 256 / self.land }
    }
    pub fn veg_cover_permille(&self) -> u64 {
        if self.land == 0 { 0 } else { self.veg_cover * 1000 / self.land }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_fit_q10_behaviour() {
        assert_eq!(range_fit_q10(50, 100, 200), 512);
        assert_eq!(range_fit_q10(100, 100, 200), 1024);
        assert_eq!(range_fit_q10(150, 100, 200), 1024);
        assert_eq!(range_fit_q10(200, 100, 200), 1024);
        assert!(range_fit_q10(210, 100, 200) < 1024 && range_fit_q10(210, 100, 200) > 900);
        assert!(range_fit_q10(300, 100, 200) < 700);
        assert_eq!(range_fit_q10(455, 100, 200), 0);
        assert_eq!(range_fit_q10(50, 200, 100), 0);
    }

    #[test]
    fn temp_factor_and_weight_monotonic() {
        assert_eq!(temp_factor_q10(-5), 0);
        assert_eq!(temp_factor_q10(0), 0);
        assert_eq!(temp_factor_q10(5), 512);
        assert_eq!(temp_factor_q10(10), 1024);
        assert_eq!(temp_factor_q10(40), 1024);
        assert_eq!(temp_factor_q10(45), 512);
        assert_eq!(temp_factor_q10(50), 0);
        assert_eq!(temp_factor_q10(60), 0);
        let mut prev = 0u8;
        for te in (-300..=450).step_by(5) {
            let w = temp_weight(te);
            assert!(w >= prev, "non-monotonic at {te}: {w} < {prev}");
            prev = w;
        }
        assert!(temp_weight(100) >= 120 && temp_weight(100) <= 136); // 10°C ≈ 0.5
        assert!(temp_weight(200) > 220);
        assert!(temp_weight(-200) < 5);
    }

    #[test]
    fn pft_mix_and_base_sum_to_255() {
        for b in 0..N_BIOMES {
            let s: u32 = PFT_BASE[b].iter().map(|&v| v as u32).sum();
            if b == B_WATER as usize {
                assert_eq!(s, 0, "water PFT_BASE should be zero");
            } else {
                assert_eq!(s, 255, "PFT_BASE[{b}] sum {s}");
            }
            for tree in [0u8, 20, 100, 200, 255] {
                let m = pft_mix(b as u8, tree);
                let sm: u32 = m.iter().map(|&v| v as u32).sum();
                assert_eq!(sm, 255, "pft_mix biome {b} tree {tree} sum {sm}");
            }
            if b != B_WATER as usize {
                for (t, m) in [(-10, 30), (5, 80), (15, 120), (25, 200), (30, 255)] {
                    let id = pft_ideal(b as u8, t, m);
                    let sm: u32 = id.iter().map(|&v| v as u32).sum();
                    assert_eq!(sm, 255, "pft_ideal biome {b} t {t} m {m} sum {sm}");
                }
            }
        }
    }

    #[test]
    fn npp_bounds_and_zero_cases() {
        // 全零 → 0
        assert_eq!(npp_from_parts([0, 0, 0, 0], 200, 200, 255, 200), 0);
        assert_eq!(npp_from_parts([255, 0, 0, 0], -300, 200, 255, 200), 0); // 太冷（−30°C）
        assert_eq!(npp_from_parts([255, 0, 0, 0], 200, 0, 255, 200), 0); // 无水
        assert_eq!(npp_from_parts([255, 0, 0, 0], 200, 200, 0, 200), 0); // 无光
        assert_eq!(npp_from_parts([255, 0, 0, 0], 200, 200, 255, 0), 0); // 无养分
        // 满值有界
        let v = npp_from_parts([255, 0, 0, 0], 200, 255, 255, 255);
        assert!(v > 0 && v <= NPP_MAX, "v={v}");
        // 水分/养分单调
        let a = npp_from_parts([150, 60, 30, 15], 180, 60, 230, 120);
        let b = npp_from_parts([150, 60, 30, 15], 180, 140, 230, 120);
        let c = npp_from_parts([150, 60, 30, 15], 180, 140, 230, 200);
        assert!(b > a && c > b);
        // 森林与草地量级
        let forest = npp_from_parts([40, 40, 160, 15], 150, 180, 240, 160);
        let grass = npp_from_parts([180, 50, 10, 15], 180, 120, 240, 160);
        assert!(forest > 200 && grass > 200 && forest < NPP_MAX && grass < NPP_MAX);
    }

    #[test]
    fn world_generation_is_deterministic_and_covers_biomes() {
        let a = World::generate(256, 135, 96);
        let b = World::generate(256, 135, 96);
        assert_eq!(a.biome, b.biome);
        assert_eq!(a.temp, b.temp);
        assert_eq!(a.moist, b.moist);
        assert_eq!(a.veg, b.veg);
        assert_eq!(a.pft_q, b.pft_q);
        assert_eq!(a.npp, b.npp);
        assert_eq!(a.reg_suit, b.reg_suit);
        let st = a.grid_stats();
        let land_frac = st.land * 100 / (256 * 256);
        assert!((35..=85).contains(&land_frac), "land_frac={land_frac}");
        // 所有 10 个群系（含水）至少出现 1 格
        for (i, &c) in st.biome_cnt.iter().enumerate() {
            assert!(c > 0, "biome {} absent", BIOME_NAMES[i]);
        }
        // 不同种子不同
        let c = World::generate(256, 136, 96);
        assert_ne!(a.biome, c.biome);
    }
}
