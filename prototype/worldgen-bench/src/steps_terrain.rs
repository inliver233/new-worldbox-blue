//! Steps 0–8: validate, mask, detail, erosion, flood, flux, rivers, coast.
#![forbid(unsafe_code)]

use crate::hot::*;
use crate::hydro::{self, Drain};
use crate::pipeline::*;
use crate::rng::{fbm, noise, StageSlot};

impl Gen {
    pub(crate) fn step0_validate(&mut self) {
        assert!(self.w >= 32, "size too small");
        assert!(self.w % 8 == 0, "size must be a multiple of 8");
        assert!(self.w <= 4096, "size too large");
        assert!(self.p.wind_dir <= 3, "wind_dir must be 0..=3");
        self.wm.header.data_hash = params_data_hash(&self.p);
        self.wm.header.content_hash = [0u8; 16];
    }

    pub(crate) fn step1_mask(&mut self) {
        let w = self.w;
        let l = (w / 8).max(4);
        let lus = l as usize;
        let seed = self.seeds.get(StageSlot::Mask);
        let plan = plan_style(self.p.style, seed);
        let warp = plan.warp;
        let s1 = seed ^ 0x101;
        let s2 = seed ^ 0x202;
        let s3 = seed ^ 0x303;
        let s4 = seed ^ 0x404;
        let s6 = seed ^ 0x606;
        let s7 = seed ^ 0x707;
        let s8 = seed ^ 0x808;
        let mut vals = vec![0f64; lus * lus];
        let threads = self.p.threads;
        par_rows(&mut vals, lus, threads, |ly, row| {
            let ny = (ly as f64 + 0.5) / lus as f64;
            for lx in 0..lus {
                let nx = (lx as f64 + 0.5) / lus as f64;
                let wx = nx
                    + warp
                        * (0.049 * noise(nx * 6.0, ny * 6.0, s1)
                            + 0.018 * noise(nx * 14.0, ny * 14.0, s3));
                let wy = ny
                    + warp
                        * (0.049 * noise(nx * 6.0, ny * 6.0, s2)
                            + 0.018 * noise(nx * 14.0, ny * 14.0, s4));
                let mut e = -80.0f64;
                for m in &plan.mounds {
                    if m.ring {
                        let dx = wx - m.cx;
                        let dy = wy - m.cy;
                        let d = (dx * dx + dy * dy).sqrt();
                        let t = (1.0 - (d - m.r).abs() / m.rw).max(0.0);
                        // channel: keep one cardinal sector open so the lagoon
                        // drains to the outer sea (no closed-ring mega lake)
                        let in_gap = match m.gap {
                            0 => dx > 0.0 && dy.abs() < 0.035,
                            1 => dx < 0.0 && dy.abs() < 0.035,
                            2 => dy > 0.0 && dx.abs() < 0.035,
                            _ => dy < 0.0 && dx.abs() < 0.035,
                        };
                        if in_gap {
                            e = e.min(-30.0);
                        } else if t > 0.0 {
                            e = e.max(t * m.h);
                        }
                    } else {
                        let dx = (wx - m.cx) / m.hw;
                        let dy = (wy - m.cy) / m.hh;
                        let v = 1.0 - dx * dx - dy * dy;
                        if v > 0.0 {
                            e = e.max(v * m.hw.min(m.hh) * m.h);
                        }
                    }
                }
                let f = fbm(wx * 8.0, wy * 8.0, s6, 5);
                let ridge = 1.0 - f.abs();
                e += 130.0 * f
                    + 55.0 * fbm(wx * 20.0, wy * 20.0, s7, 4)
                    + 38.0 * fbm(wx * 37.0, wy * 37.0, s8, 3);
                for b in &plan.belts {
                    let t = (1.0 - dist_seg(wx, wy, b) / b.hw).max(0.0);
                    e += b.h * t * t * ridge;
                }
                let edge = nx.min(1.0 - nx).min(ny).min(1.0 - ny);
                e = e.min(edge * 3200.0 - 22.0);
                row[lx] = e;
            }
        });
        // land-fraction correction via interior quantile (border is forced sea)
        let mut sorted: Vec<f64> = Vec::with_capacity(lus * lus);
        for ly in 1..lus - 1 {
            for lx in 1..lus - 1 {
                sorted.push(vals[ly * lus + lx]);
            }
        }
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let target_land =
            ((self.p.style.land_permille() as f64 / 1000.0) * (lus * lus) as f64).round() as usize;
        let target_land = target_land.min(sorted.len().saturating_sub(1)).max(1);
        let t = sorted[sorted.len() - target_land];
        let max_e = *sorted.last().unwrap_or(&t);
        let k = if max_e > t { plan.target_peak / (max_e - t) } else { 1.0 };
        let mut elev_lo = vec![0i16; lus * lus];
        let mut peak = i16::MIN;
        for ly in 0..lus {
            for lx in 0..lus {
                let idx = ly * lus + lx;
                let mut v = ((vals[idx] - t) * k).round().clamp(-2550.0, 3000.0) as i16;
                if lx == 0 || ly == 0 || lx == lus - 1 || ly == lus - 1 {
                    v = v.min(-16);
                }
                if v > peak {
                    peak = v;
                }
                elev_lo[idx] = v;
            }
        }
        self.elev_lo = elev_lo;
        self.wm.stats.mask_t = t;
        self.wm.stats.mask_k = k;
        self.wm.stats.mask_peak_dm = peak;
    }

    pub(crate) fn step2_detail(&mut self) {
        let (w, h) = (self.w, self.h);
        let l = (w / 8).max(4);
        let seed = self.seeds.get(StageSlot::Detail);
        let (s31, s32, s33, s34) = (seed ^ 0x31, seed ^ 0x32, seed ^ 0x33, seed ^ 0x34);
        let elev_lo = std::mem::take(&mut self.elev_lo);
        let rock = &mut self.wm.rock;
        let threads = self.p.threads;
        par_rows(rock, w as usize, threads, |y, row| {
            let yf = y as f64;
            for x in 0..w as usize {
                let xf = x as f64;
                let jx = 0.30 * noise(xf * 0.37, yf * 0.37, s31);
                let jy = 0.30 * noise(xf * 0.37, yf * 0.37, s32);
                let fx = (xf + 0.5 + jx) / 8.0;
                let fy = (yf + 0.5 + jy) / 8.0;
                let base = bilinear_i16(&elev_lo, l, fx, fy) as f64;
                let slope = base - bilinear_i16(&elev_lo, l, fx + 0.125, fy) as f64;
                let detail = (6.0 + 0.8 * slope.abs().min(60.0)) * fbm(xf * 0.5, yf * 0.5, s33, 3)
                    + 2.0 * fbm(xf * 2.0, yf * 2.0, s34, 2);
                row[x] = (base + detail).round().clamp(-2550.0, 3000.0) as i16;
            }
        });
        let _ = h;
        self.elev_lo = Vec::new();
        // full-res land-fraction correction: histogram threshold + rescale to target peak
        let n = self.n;
        let rock = &mut self.wm.rock;
        const LO: i32 = -2550;
        const HI: i32 = 3000;
        let nb = (HI - LO + 1) as usize;
        let mut hist = vec![0u32; nb];
        for y in 1..(h as usize - 1) {
            for x in 1..(w as usize - 1) {
                let v = rock[y * w as usize + x].clamp(LO as i16, HI as i16) as i32 - LO;
                hist[v as usize] += 1;
            }
        }
        let target_land =
            ((self.p.style.land_permille() as f64 / 1000.0) * n as f64).round() as u32;
        let mut cum = 0u32;
        let mut t2 = LO;
        for b in (0..nb).rev() {
            if cum >= target_land {
                break;
            }
            cum += hist[b];
            t2 = LO + b as i32;
        }
        let mut max_v = i16::MIN;
        for y in 1..(h as usize - 1) {
            for x in 1..(w as usize - 1) {
                let v = rock[y * w as usize + x];
                if v > max_v {
                    max_v = v;
                }
            }
        }
        let k2 = if (max_v as i32) > t2 {
            self.p.style.target_peak_dm() / ((max_v as i32 - t2) as f64)
        } else {
            1.0
        };
        let wu = w as usize;
        for y in 0..h as usize {
            for x in 0..wu {
                let i = y * wu + x;
                let mut v = (((rock[i] as i32 - t2) as f64) * k2).round().clamp(-2550.0, 3000.0) as i16;
                if x == 0 || y == 0 || x == wu - 1 || y == h as usize - 1 {
                    v = v.min(-16);
                }
                rock[i] = v;
            }
        }
        self.wm.stats.mask_t = t2 as f64;
        self.wm.stats.mask_k = k2;
    }

    pub(crate) fn step3_erosion(&mut self) {
        let (w, h) = (self.w, self.h);
        let rock = &mut self.wm.rock;
        let talus = TALUS_DM;
        for it in 0..THERMAL_ITERS {
            let (x0, dx, y0, dy): (i32, i32, i32, i32) = match it & 3 {
                0 => (0, 1, 0, 1),
                1 => (w as i32 - 1, -1, 0, 1),
                2 => (0, 1, h as i32 - 1, -1),
                _ => (w as i32 - 1, -1, h as i32 - 1, -1),
            };
            let mut y = y0;
            for _ in 0..h {
                let mut x = x0;
                for _ in 0..w {
                    let i = (y as u32 * w + x as u32) as usize;
                    let z = rock[i];
                    if z > 0 {
                        let mut lo = i16::MAX;
                        let mut j = i;
                        if x > 0 {
                            let ni = i - 1;
                            if rock[ni] < lo {
                                lo = rock[ni];
                                j = ni;
                            }
                        }
                        if (x as u32) + 1 < w {
                            let ni = i + 1;
                            if rock[ni] < lo {
                                lo = rock[ni];
                                j = ni;
                            }
                        }
                        if y > 0 {
                            let ni = i - w as usize;
                            if rock[ni] < lo {
                                lo = rock[ni];
                                j = ni;
                            }
                        }
                        if (y as u32) + 1 < h {
                            let ni = i + w as usize;
                            if rock[ni] < lo {
                                lo = rock[ni];
                                j = ni;
                            }
                        }
                        let d = z - lo;
                        if d > talus && rock[j] > 0 {
                            let mv = (d - talus) / 2;
                            if mv > 0 {
                                rock[i] -= mv;
                                rock[j] += mv;
                            }
                        }
                    }
                    x += dx;
                }
                y += dy;
            }
        }
    }

    pub(crate) fn step4_hydro_erosion(&mut self) {
        // Optional step 4 (droplet / stream-power hydraulic erosion): OFF by default.
        // Prototype: stub (not implemented) — see README "not covered".
        if self.p.enable_hydro_erosion {
            // intentionally empty
        }
    }

    pub(crate) fn step5_flood(&mut self) {
        let (w, h, n) = (self.w, self.h, self.n);
        let d: Drain = hydro::priority_flood(&self.wm.rock, w, h, self.p.sea_level_dm);
        self.mem.alloc(n * (4 + 2 + 4));
        // Drain target = D8 steepest descent on the filled surface `spill`,
        // ties broken by flood pop order (strictly decreasing key -> acyclic).
        // (Draft 03 uses the flood parent `out` directly; on flats that
        // degenerates into BFS corridors and inflates river cells ~4-5x.)
        let mut rank = vec![u32::MAX; n];
        for (r, &c) in d.order.iter().enumerate() {
            rank[c as usize] = r as u32;
        }
        self.mem.alloc(n * 4); // rank kept until step 7
        let rank = rank;
        let mut down = vec![0u32; n];
        let spill = &d.spill;
        let wu = w as usize;
        let hu = h as usize;
        for y in 0..hu {
            for x in 0..wu {
                let i = y * wu + x;
                if spill[i] <= 0 {
                    down[i] = i as u32;
                    continue;
                }
                let mut best = i as u32;
                let mut bk = (spill[i], rank[i]);
                let y0 = y.saturating_sub(1);
                let y1 = (y + 1).min(hu - 1);
                let x0 = x.saturating_sub(1);
                let x1 = (x + 1).min(wu - 1);
                for ny in y0..=y1 {
                    for nx in x0..=x1 {
                        if nx == x && ny == y {
                            continue;
                        }
                        let ni = ny * wu + nx;
                        let k = (spill[ni], rank[ni]);
                        if k < bk {
                            bk = k;
                            best = ni as u32;
                        }
                    }
                }
                down[i] = best;
            }
        }
        drop(d.out);
        self.out = down;
        self.spill = d.spill;
        self.rank = rank;
        self.order = d.order;
    }

    pub(crate) fn step6_flux(&mut self) {
        let (w, n, threads) = (self.w, self.n, self.p.threads);
        let s41 = self.seeds.get(StageSlot::Flux);
        let mut flux = vec![0u32; n];
        par_rows(&mut flux, w as usize, threads, |y, row| {
            let yf = y as f64;
            for x in 0..w as usize {
                let xf = x as f64;
                let m = 6.0 + 8.0 * (0.5 + 0.5 * fbm(xf * 0.05, yf * 0.05, s41, 4));
                row[x] = (m.round() as i32).clamp(1, 14) as u32;
            }
        });
        for &c in self.order.iter().rev() {
            let o = self.out[c as usize];
            if o != c {
                flux[o as usize] += flux[c as usize];
            }
        }
        self.mem.alloc(n * 4);
        self.flux = flux;
    }

    pub(crate) fn step7_rivers(&mut self) {
        let (w, h, n) = (self.w, self.h, self.n);
        let land = self.wm.rock.iter().filter(|&&z| z > 0).count() as u32;
        let gen_t = (land / RIVER_T_DIV).clamp(64, 4096);
        self.wm.gen_t = gen_t;
        let mut tag = vec![0u8; n];
        {
            let rock = &self.wm.rock;
            let spill = &self.spill;
            let out = &self.out;
            let order = &self.order;
            let rank = &self.rank;
            let flux = &self.flux;
            let elev = &mut self.wm.elev;
            let water = &mut self.wm.water;
            let flow_dir = &mut self.wm.flow_dir;
            for &c in order.iter() {
                let ci = c as usize;
                let z = rock[ci];
                let sp = spill[ci];
                let ox = out[ci];
                if sp <= 0 {
                    // sea cell: rock == 0 is still sea (water >= 1 dm), otherwise
                    // `water = -z = 0` would make it a "land" cell at sea level.
                    elev[ci] = z;
                    water[ci] = (-z).clamp(1, 255) as u8;
                    flow_dir[ci] = 0;
                    continue;
                }
                let lvl = (31 - flux[ci].leading_zeros()).min(31) as u8;
                let dir = dir8_between(c, ox, w);
                if sp - z >= POND_MIN_DROP_DM {
                    elev[ci] = z;
                    water[ci] = (sp - z).min(255) as u8;
                    flow_dir[ci] = encode_flow(dir, lvl);
                    continue;
                }
                let f = flux[ci];
                if f >= gen_t {
                    let (depth, wdt): (i16, u8) = if f >= 27 * gen_t {
                        (18, 4)
                    } else if f >= 9 * gen_t {
                        (15, 3)
                    } else if f >= 3 * gen_t {
                        (8, 2)
                    } else {
                        (3, 1)
                    };
                    elev[ci] = sp - depth;
                    water[ci] = depth as u8;
                    flow_dir[ci] = encode_flow(dir, lvl);
                    tag[ci] = wdt << 6;
                    if sp - spill[ox as usize] >= FALLS_DROP_DM {
                        tag[ci] |= 0b0000_0010;
                    }
                } else {
                    elev[ci] = z;
                    water[ci] = 0;
                    flow_dir[ci] = 0;
                }
            }
            // widening pass (order = deterministic parent-first)
            for &c in order.iter() {
                let ci = c as usize;
                let wdt = tag[ci] >> 6;
                if wdt < 2 {
                    continue;
                }
                let x = c % w;
                let y = c / w;
                let spc = spill[ci];
                let flvl = flow_level(flow_dir[ci]);
                let key_c = (spill[ci], rank[ci]);
                let mut nbs = [u32::MAX; 4];
                let mut k = 0usize;
                if x > 0 {
                    nbs[k] = c - 1;
                    k += 1;
                }
                if x + 1 < w {
                    nbs[k] = c + 1;
                    k += 1;
                }
                if y > 0 {
                    nbs[k] = c - w;
                    k += 1;
                }
                if y + 1 < h {
                    nbs[k] = c + w;
                    k += 1;
                }
                for &nb in &nbs[..k] {
                    let ni = nb as usize;
                    // key(nb) > key(c) keeps the flow chain strictly descending in
                    // (spill, rank) -> acyclic (draft 03 omits this check).
                    if water[ni] == 0
                        && rock[ni] < spc
                        && spill[ni] - rock[ni] < POND_MIN_DROP_DM
                        && key_c < (spill[ni], rank[ni])
                    {
                        elev[ni] = spc - 3;
                        water[ni] = 3;
                        flow_dir[ni] = encode_flow(dir8_between(nb, c, w), flvl);
                        tag[ni] = wdt << 6; // copy width class (gap fix: draft forgot this)
                    }
                }
            }
        }
        // lakes / ponds: flood-fill depressions (spill > 0 && spill - rock >= 5)
        let mut seen = vec![false; n];
        let min_lake = ((n as u32) / 700).max(8) as usize;
        let mut patch: Vec<u32> = Vec::new();
        for c0 in 0..n as u32 {
            let ci0 = c0 as usize;
            if seen[ci0] || !(self.spill[ci0] > 0 && self.spill[ci0] - self.wm.rock[ci0] >= POND_MIN_DROP_DM)
            {
                continue;
            }
            patch.clear();
            let mut head = 0usize;
            patch.push(c0);
            seen[ci0] = true;
            while head < patch.len() {
                let c = patch[head];
                head += 1;
                let x = c % w;
                let y = c / w;
                let mut nbs = [u32::MAX; 4];
                let mut k = 0usize;
                if x > 0 {
                    nbs[k] = c - 1;
                    k += 1;
                }
                if x + 1 < w {
                    nbs[k] = c + 1;
                    k += 1;
                }
                if y > 0 {
                    nbs[k] = c - w;
                    k += 1;
                }
                if y + 1 < h {
                    nbs[k] = c + w;
                    k += 1;
                }
                for &nb in &nbs[..k] {
                    let ni = nb as usize;
                    if !seen[ni]
                        && self.spill[ni] > 0
                        && self.spill[ni] - self.wm.rock[ni] >= POND_MIN_DROP_DM
                    {
                        seen[ni] = true;
                        patch.push(nb);
                    }
                }
            }
            let is_lake = patch.len() >= min_lake;
            for &p in patch.iter() {
                let pi = p as usize;
                if is_lake {
                    tag[pi] |= 0b0000_0001;
                }
                if !seen[self.out[pi] as usize] {
                    tag[pi] |= 0b0000_0100;
                }
            }
        }
        self.mem.alloc(n);
        self.tag = tag;
        // release flood temporaries (out/order/flux/rank)
        self.mem.free(n * (4 + 4 + 4 + 4));
        self.out = Vec::new();
        self.order = Vec::new();
        self.flux = Vec::new();
        self.rank = Vec::new();
    }

    pub(crate) fn step8_coast(&mut self) {
        let (w, h, n, threads) = (self.w, self.h, self.n, self.p.threads);
        {
            let water = &self.wm.water;
            let rock = &self.wm.rock;
            let spill = &self.spill;
            let tag = &mut self.tag;
            par_rows(tag, w as usize, threads, |y, row| {
                let wu = w as usize;
                let hu = h as usize;
                for x in 0..wu {
                    let i = y * wu + x;
                    let mut bits = 0u8;
                    if water[i] == 0 {
                        if rock[i] <= BEACH_MAX_ELEV_DM {
                            let mut adj_sea = false;
                            if x > 0 && spill[i - 1] <= 0 && water[i - 1] > 0 {
                                adj_sea = true;
                            }
                            if x + 1 < wu && spill[i + 1] <= 0 && water[i + 1] > 0 {
                                adj_sea = true;
                            }
                            if y > 0 && spill[i - wu] <= 0 && water[i - wu] > 0 {
                                adj_sea = true;
                            }
                            if y + 1 < hu && spill[i + wu] <= 0 && water[i + wu] > 0 {
                                adj_sea = true;
                            }
                            if adj_sea {
                                bits |= 0b0000_1000; // beach candidate
                            }
                        }
                    } else if spill[i] <= 0 && water[i] <= REEF_MAX_WATER_DM {
                        let mut adj_land = false;
                        if x > 0 && water[i - 1] == 0 {
                            adj_land = true;
                        }
                        if x + 1 < wu && water[i + 1] == 0 {
                            adj_land = true;
                        }
                        if y > 0 && water[i - wu] == 0 {
                            adj_land = true;
                        }
                        if y + 1 < hu && water[i + wu] == 0 {
                            adj_land = true;
                        }
                        if adj_land {
                            bits |= 0b0001_0000; // reef candidate
                        }
                    }
                    row[x] |= bits;
                }
            });
        }
        // dist_coast: multi-source BFS from sea cells (spill <= 0)
        let mut src = vec![0u8; n];
        for i in 0..n {
            if self.spill[i] <= 0 {
                src[i] = 1;
            }
        }
        self.mem.alloc(n);
        let dc = hydro::dist_bfs(&src, w, h);
        self.mem.alloc(n);
        self.mem.free(n);
        drop(src);
        self.dist_coast = dc;
    }
}
