//! Temperature, rain-shadow sweep (`sweep_line`) and coarse `ClimateGrid`
//! (R-WG §3.1–§3.4; draft 03 §4.8–§4.9, 04 §2.3).
#![forbid(unsafe_code)]

use crate::rng::noise;

pub const CONVERGE_RUNS: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WindDir {
    West = 0,
    East = 1,
    North = 2,
    South = 3,
}

#[derive(Clone, Copy, Debug)]
pub struct Wind {
    pub dir: WindDir,
    pub base_vapor: u8,
    pub refill: u8,
    pub rain_k: u8,
    pub lee_dry: u8,
    pub recover: u8,
}

pub const DEFAULT_WIND: Wind = Wind {
    dir: WindDir::West,
    base_vapor: 200,
    refill: 40,
    rain_k: 12,
    lee_dry: 18,
    recover: 3,
};

#[derive(Clone, Copy, Debug)]
pub struct TempParams {
    pub north_c: f64,
    pub south_c: f64,
    pub lapse_c_per_m: f64,
    pub sea_blend_dist: u8,
    pub sea_blend: f64,
    pub noise_amp: f64,
}

pub const DEFAULT_TEMP: TempParams = TempParams {
    north_c: -12.0,
    south_c: 34.0,
    lapse_c_per_m: 0.35,
    sea_blend_dist: 8,
    sea_blend: 0.5,
    noise_amp: 2.0,
};

/// Latitude-driven base temperature at row `y` (north cold, south warm).
#[inline]
pub fn lat_c(y: u32, h: u32, p: &TempParams) -> f64 {
    p.north_c + (p.south_c - p.north_c) * (y as f64 + 0.5) / h as f64
}

/// Unified `base_temp()` (R-WG §3.1 / draft 03 §4.8).
/// Only whitelist f64 ops: `+ - * / floor round sqrt`.
#[allow(clippy::too_many_arguments)]
pub fn base_temp(
    y: u32,
    h: u32,
    elev_dm: i16,
    x: u32,
    w: u32,
    seed: u64,
    sea_dist: u8,
    sea_temp: i8,
    p: &TempParams,
) -> i8 {
    let lat = lat_c(y, h, p);
    let n = p.noise_amp * noise(x as f64 * 7.0 / w as f64, y as f64 * 7.0 / h as f64, seed ^ 54);
    let mut t = lat - p.lapse_c_per_m * (elev_dm as f64 / 10.0) + n;
    if sea_dist <= p.sea_blend_dist {
        t = t * (1.0 - p.sea_blend) + sea_temp as f64 * p.sea_blend;
    }
    t.round().clamp(-60.0, 60.0) as i8
}

/// Rain-shadow scan over one line (west/east wind = row; draft 04 §2.3 model).
/// `old` is `Some(prev_shadow)` for edit-time convergence (stop after
/// `CONVERGE_RUNS` equal cells); `None` for generation (full scan).
/// Returns the number of positions scanned.
pub fn sweep_line(
    elev: &[i16],
    is_sea: &[bool],
    old: Option<&[i8]>,
    out: &mut [i8],
    p: &Wind,
) -> u32 {
    let mut vapor = p.base_vapor as i32;
    let mut prev = 0i32;
    let mut conv = 0u32;
    let n = elev.len();
    for i in 0..n {
        let e = elev[i] as i32;
        if is_sea[i] {
            vapor = (vapor + p.refill as i32).min(255);
        }
        let rise = e - prev;
        let raw: i32 = if rise > 0 {
            let rain = ((vapor * rise * p.rain_k as i32) / 1000).min(vapor);
            vapor -= rain;
            rain.min(127)
        } else if rise < 0 {
            -((-rise * p.lee_dry as i32) / 100).min(127)
        } else {
            0
        };
        if !is_sea[i] {
            vapor = (vapor + p.recover as i32).min(255);
        }
        let new = raw.clamp(-128, 127) as i8;
        out[i] = new;
        conv = if old.is_some_and(|o| o[i] == new) {
            conv + 1
        } else {
            0
        };
        if old.is_some() && conv >= CONVERGE_RUNS {
            return i as u32 + 1;
        }
        prev = e;
    }
    n as u32
}

/// Coarse climate grid (R-WG §3.4). `C = clamp(size/4, 128, 256)` (capped to size
/// for tiny test maps); `cell_shift = size / C`.
///
/// NOTE: R-WG lists `season_amp: Vec<u8>` "千分比" while `season_amp_permille=1000`
/// does not fit in u8 — prototype stores `u16` (9 B/coarse cell total).
#[derive(Clone, Debug, Default)]
pub struct ClimateGrid {
    pub c: u32,
    pub cell_shift: u32,
    pub temp_sea: Vec<i8>,
    pub precip: Vec<u8>,
    pub humidity: Vec<u8>,
    pub wind_dir: Vec<u8>,
    pub wind_speed: Vec<u8>,
    pub season_amp: Vec<u16>,
    pub npp: Vec<u16>,
}

impl ClimateGrid {
    pub fn new(size: u32) -> Self {
        let c = (size / 4).clamp(128, 256).min(size).max(1);
        let cell_shift = (size / c).max(1);
        let cells = (c * c) as usize;
        Self {
            c,
            cell_shift,
            temp_sea: vec![0; cells],
            precip: vec![0; cells],
            humidity: vec![0; cells],
            wind_dir: vec![0; cells],
            wind_speed: vec![128; cells],
            season_amp: vec![1000; cells],
            npp: vec![0; cells],
        }
    }
    pub fn bytes(&self) -> usize {
        self.temp_sea.len()
            + self.precip.len()
            + self.humidity.len()
            + self.wind_dir.len()
            + self.wind_speed.len()
            + self.season_amp.len() * 2
            + self.npp.len() * 2
    }
    /// Bilinear sample of `temp_sea` at world cell (x, y), clamped at borders.
    #[inline]
    pub fn sample_temp_sea(&self, x: u32, y: u32) -> f64 {
        let c = self.c as i32;
        let shift = self.cell_shift as f64;
        let fx = ((x as f64 + 0.5) / shift - 0.5).clamp(0.0, (c - 1) as f64);
        let fy = ((y as f64 + 0.5) / shift - 0.5).clamp(0.0, (c - 1) as f64);
        let x0 = fx.floor() as i32;
        let y0 = fy.floor() as i32;
        let x1 = (x0 + 1).min(c - 1);
        let y1 = (y0 + 1).min(c - 1);
        let tx = fx - x0 as f64;
        let ty = fy - y0 as f64;
        let g = |xx: i32, yy: i32| self.temp_sea[(yy * c + xx) as usize] as f64;
        let r0 = g(x0, y0) * (1.0 - tx) + g(x1, y0) * tx;
        let r1 = g(x0, y1) * (1.0 - tx) + g(x1, y1) * tx;
        r0 * (1.0 - ty) + r1 * ty
    }
}

/// Fill `temp_sea` from the latitude profile at each coarse row center.
pub fn build_temp_sea(grid: &mut ClimateGrid, size: u32, p: &TempParams) {
    let c = grid.c as usize;
    let shift = grid.cell_shift as f64;
    for gy in 0..c {
        let yc = (gy as f64 + 0.5) * shift - 0.5;
        let lat = p.north_c + (p.south_c - p.north_c) * (yc + 0.5) / size as f64;
        let t = lat.round().clamp(-60.0, 60.0) as i8;
        for gx in 0..c {
            grid.temp_sea[gy * c + gx] = t;
        }
    }
}
