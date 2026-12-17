//! Steps 9–12: climate (temp + coarse grid), moist (dist + sweep + smooth),
//! biome classification (26 rules, later-wins), transition (borrow).
#![forbid(unsafe_code)]

use crate::biomes::{self, CellFeatures};
use crate::climate::{self, ClimateGrid, DEFAULT_TEMP, DEFAULT_WIND};
use crate::hot::*;
use crate::hydro;
use crate::pipeline::*;
use crate::rng::{fbm, noise, roll_permille, StageSlot};

impl Gen {
    pub(crate) fn step9_climate(&mut self) {
        let (w, h, threads) = (self.w, self.h, self.p.threads);
        let seed = self.seeds.get(StageSlot::Climate);
        let mut grid = ClimateGrid::new(w);
        climate::build_temp_sea(&mut grid, w, &DEFAULT_TEMP);
        {
            let rock = &self.wm.rock;
            let water = &self.wm.water;
            let spill = &self.spill;
            let dist_coast = &self.dist_coast;
            let temp = &mut self.wm.temp;
            let grid_ref = &grid;
            par_rows(temp, w as usize, threads, |y, row| {
                for x in 0..w as usize {
                    let i = y * w as usize + x;
                    let sea_t = grid_ref.sample_temp_sea(x as u32, y as u32);
                    row[x] = if water[i] > 0 && spill[i] <= 0 {
                        sea_t.round().clamp(-60.0, 60.0) as i8
                    } else {
                        let st = sea_t.round().clamp(-60.0, 60.0) as i8;
                        climate::base_temp(
                            y as u32,
                            h,
                            rock[i],
                            x as u32,
                            w,
                            seed,
                            dist_coast[i],
                            st,
                            &DEFAULT_TEMP,
                        )
                    };
                }
            });
        }
        self.wm.climate = grid;
    }

    pub(crate) fn step10_moist(&mut self) {
        let (w, h, n, threads) = (self.w, self.h, self.n, self.p.threads);
        // dist_river: BFS from river cells (water > 0 && river width >= 1)
        let mut src = vec![0u8; n];
        for i in 0..n {
            if self.wm.water[i] > 0 && (self.tag[i] >> 6) >= 1 {
                src[i] = 1;
            }
        }
        self.mem.alloc(n);
        let dr = hydro::dist_bfs(&src, w, h);
        self.mem.alloc(n);
        self.mem.free(n);
        drop(src);
        self.dist_river = dr;

        let seed = self.seeds.get(StageSlot::Moist);
        let s71 = seed ^ 0x71;
        let s72 = seed ^ 0x72;
        let s_moist = seed ^ 0x6D;

        // rain-shadow sweep per row (each row independent)
        let mut shadow_raw = vec![0i8; n];
        {
            let rock = &self.wm.rock;
            let spill = &self.spill;
            let wind = DEFAULT_WIND;
            par_rows(&mut shadow_raw, w as usize, threads, |y, row| {
                let wu = w as usize;
                let base = y * wu;
                let mut elev_row = vec![0i16; wu];
                let mut sea_row = vec![false; wu];
                for x in 0..wu {
                    elev_row[x] = rock[base + x];
                    sea_row[x] = spill[base + x] <= 0;
                }
                climate::sweep_line(&elev_row, &sea_row, None, row, &wind);
            });
        }
        self.mem.alloc(n);
        // 3-row (1,2,1)/4 smoothing (generation only) -> wm.shadow
        {
            let raw = &shadow_raw;
            let shadow = &mut self.wm.shadow;
            par_rows(shadow, w as usize, threads, |y, row| {
                let wu = w as usize;
                let hu = h as usize;
                let ym = y.saturating_sub(1);
                let yp = (y + 1).min(hu - 1);
                for x in 0..wu {
                    let v = raw[ym * wu + x] as i32
                        + 2 * raw[y * wu + x] as i32
                        + raw[yp * wu + x] as i32;
                    row[x] = ((v + 2) / 4).clamp(-128, 127) as i8;
                }
            });
        }
        self.mem.free(n);
        drop(shadow_raw);

        // moist = clamp(moist_base + 90*n_m + 60*coast_bonus + 50*river_bonus - shadow_s, 0, 255)
        {
            let sh = &self.wm.shadow;
            let dc = &self.dist_coast;
            let dr = &self.dist_river;
            let moist = &mut self.wm.moist;
            par_rows(moist, w as usize, threads, |y, row| {
                let yf = y as f64;
                for x in 0..w as usize {
                    let i = y * w as usize + x;
                    let xf = x as f64;
                    let n_m = fbm(xf * 0.05, yf * 0.05, s_moist, 4);
                    let coast_b = (1.0 - dc[i] as f64 / COAST_DIST_SCALE).max(0.0);
                    let river_b = (1.0 - dr[i] as f64 / RIVER_DIST_SCALE).max(0.0);
                    let m = MOIST_BASE + N_M_AMP * n_m + COAST_BONUS * coast_b
                        + RIVER_BONUS * river_b
                        - sh[i] as f64;
                    row[x] = m.round().clamp(0.0, 255.0) as u8;
                }
            });
        }

        // coarse ClimateGrid fill: humidity / precip / npp
        let c = self.wm.climate.c as usize;
        let shift = self.wm.climate.cell_shift;
        let mut sum = vec![0u64; c * c];
        let mut cnt = vec![0u64; c * c];
        let wu = w as usize;
        for y in 0..h as usize {
            let gy = (y as u32 / shift) as usize;
            for x in 0..wu {
                let gx = (x as u32 / shift) as usize;
                let g = gy * c + gx;
                sum[g] += self.wm.moist[y * wu + x] as u64;
                cnt[g] += 1;
            }
        }
        for g in 0..c * c {
            let m = if cnt[g] > 0 { (sum[g] / cnt[g]) as u8 } else { 0 };
            self.wm.climate.humidity[g] = m;
            self.wm.climate.precip[g] = m;
            let t = self.wm.climate.temp_sea[g] as i32;
            let p = m as i32;
            let npp = ((p * (t + 40).clamp(0, 80)) / 2).clamp(0, 65535) as u16;
            self.wm.climate.npp[g] = npp;
        }
    }

    pub(crate) fn step11_biome(&mut self) {
        let (w, h, n, threads) = (self.w, self.h, self.n, self.p.threads);
        let s_biome = self.seeds.get(StageSlot::Biome);
        let s71 = s_biome ^ 0x71;
        let s72 = s_biome ^ 0x72;

        // global peak: highest land cell (first in row-major order on ties)
        let mut peak_cell = u32::MAX;
        let mut max_e = i16::MIN;
        for i in 0..n {
            if self.wm.water[i] == 0 && self.wm.elev[i] > max_e {
                max_e = self.wm.elev[i];
                peak_cell = i as u32;
            }
        }
        let has_peak = max_e >= GLOBAL_PEAK_MIN_DM;

        {
            let water = &self.wm.water;
            let spill = &self.spill;
            let elev = &self.wm.elev;
            let moist = &self.wm.moist;
            let temp = &self.wm.temp;
            let state = &self.wm.state;
            let flow_dir = &self.wm.flow_dir;
            let tag = &self.tag;
            let flags = &self.wm.flags;
            let biome = &mut self.wm.biome;
            par_rows(biome, w as usize, threads, |y, row| {
                let wu = w as usize;
                let hu = h as usize;
                let yf = y as f64;
                for x in 0..wu {
                    let i = y * wu + x;
                    let xf = x as f64;
                    let wt = water[i];
                    let is_land = wt == 0;
                    let is_sea = spill[i] <= 0;
                    let inland = wt > 0 && spill[i] > 0;
                    let width = tag[i] >> 6;
                    let river_cell = wt > 0 && width >= 1;
                    let is_brackish =
                        inland && river_cell && near_sea_2(i, flow_dir, spill, w, h);
                    let is_fresh = inland && !is_brackish;
                    let mut relief = 0i16;
                    let mut adj_land = 0u8;
                    let mut adj_fresh = 0u8;
                    let e0 = elev[i];
                    let xi = x as i32;
                    let yi = y as i32;
                    for dy in -1i32..=1 {
                        for dx in -1i32..=1 {
                            if dx == 0 && dy == 0 {
                                continue;
                            }
                            let nx = xi + dx;
                            let ny = yi + dy;
                            if nx < 0 || ny < 0 || nx >= wu as i32 || ny >= hu as i32 {
                                continue;
                            }
                            let ni = (ny as usize) * wu + nx as usize;
                            let d = (elev[ni] - e0).abs();
                            if d > relief {
                                relief = d;
                            }
                            if water[ni] == 0 {
                                adj_land += 1;
                            } else if spill[ni] > 0 {
                                adj_fresh += 1;
                            }
                        }
                    }
                    // pre-classification jitter (seed = BIOME slot)
                    let jt = TRANSITION_JITTER_T * noise(xf / 3.0, yf / 3.0, s71);
                    let jm =
                        TRANSITION_JITTER_M * noise(xf / 3.0 + 7.0, yf / 3.0 + 7.0, s72);
                    let tj = (temp[i] as f64 + jt).round().clamp(-60.0, 60.0) as i8;
                    let mj = (moist[i] as f64 + jm).round().clamp(0.0, 255.0) as u8;
                    let f = CellFeatures {
                        temp: tj,
                        moist: mj,
                        elev: elev[i],
                        relief8: relief,
                        water: wt,
                        flags: flags[i],
                        state: state[i],
                        tag: tag[i],
                        is_land,
                        is_sea,
                        is_fresh,
                        is_brackish,
                        adj_land8: adj_land,
                        adj_fresh8: adj_fresh,
                        global_peak: has_peak && (i as u32) == peak_cell,
                    };
                    row[x] = biomes::classify_biome(&f);
                }
            });
        }
    }

    pub(crate) fn step12_transition(&mut self) {
        let (w, h, n, threads) = (self.w, self.h, self.n, self.p.threads);
        let seed = self.seeds.get(StageSlot::Transition);
        let old = self.wm.biome.clone();
        self.mem.alloc(n);
        {
            let water = &self.wm.water;
            let biome = &mut self.wm.biome;
            par_rows(biome, w as usize, threads, |y, row| {
                let wu = w as usize;
                let hu = h as usize;
                let xi = 0i32;
                let _ = xi;
                for x in 0..wu {
                    let i = y * wu + x;
                    let b = old[i];
                    if water[i] == 0
                        && biomes::is_land_biome(b)
                        && roll_permille(seed, i as u32, 73) < TRANSITION_BORROW_PERMILLE
                    {
                        let mut counts = [0u8; 26];
                        let mut any = false;
                        let x0 = x as i32;
                        let y0 = y as i32;
                        for dy in -1i32..=1 {
                            for dx in -1i32..=1 {
                                if dx == 0 && dy == 0 {
                                    continue;
                                }
                                let nx = x0 + dx;
                                let ny = y0 + dy;
                                if nx < 0 || ny < 0 || nx >= wu as i32 || ny >= hu as i32 {
                                    continue;
                                }
                                let nb = old[(ny as usize) * wu + nx as usize];
                                if nb != b && biomes::is_land_biome(nb) {
                                    counts[nb as usize] += 1;
                                    any = true;
                                }
                            }
                        }
                        if any {
                            let mut best = 0u8;
                            let mut bc = 0u8;
                            for (k, &c) in counts.iter().enumerate() {
                                if c > bc {
                                    bc = c;
                                    best = k as u8;
                                }
                            }
                            row[x] = best;
                            continue;
                        }
                    }
                    row[x] = b;
                }
            });
        }
        self.mem.free(n);
    }
}
