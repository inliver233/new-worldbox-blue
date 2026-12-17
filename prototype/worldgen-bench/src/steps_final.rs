//! Steps 13–16 + prewarm: resources/soil, fresh flags, stats/hash, sites/regions.
#![forbid(unsafe_code)]

use crate::biomes::{
    DEEP_SEA, HABITABILITY, ICE, REEF, SHALLOW_SEA, SOIL_BONUS, TREE_DENSITY_PERMILLE, VEG_BONUS,
};
use crate::hash::Hasher128;
use crate::hot::*;
use crate::pipeline::*;
use crate::rng::{fbm, hash_local, roll_permille, StageSlot, GEN_VERSION};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

impl Gen {
    pub(crate) fn step13_resource(&mut self) {
        let (w, h, n, threads) = (self.w, self.h, self.n, self.p.threads);
        let seed = self.seeds.get(StageSlot::Resource);
        let s_ore = seed ^ 0x6F72_65;
        let gen_t = self.wm.gen_t;

        // (a) soil / fertility (derived cache, 1 B/cell)
        {
            let biome = &self.wm.biome;
            let elev = &self.wm.elev;
            let moist = &self.wm.moist;
            let dr = &self.dist_river;
            let soil = &mut self.wm.soil;
            par_rows(soil, w as usize, threads, |y, row| {
                let wu = w as usize;
                let hu = h as usize;
                for x in 0..wu {
                    let i = y * wu + x;
                    if biome[i] >= SHALLOW_SEA && biome[i] <= ICE {
                        row[x] = 0;
                        continue;
                    }
                    let e0 = elev[i];
                    let mut slope = 0i32;
                    if x > 0 {
                        slope = slope.max((elev[i - 1] - e0).abs() as i32);
                    }
                    if x + 1 < wu {
                        slope = slope.max((elev[i + 1] - e0).abs() as i32);
                    }
                    if y > 0 {
                        slope = slope.max((elev[i - wu] - e0).abs() as i32);
                    }
                    if y + 1 < hu {
                        slope = slope.max((elev[i + wu] - e0).abs() as i32);
                    }
                    let rb = if dr[i] <= 6 { (6 - dr[i] as i32) * 4 } else { 0 };
                    let v = (moist[i] as i32 * 3) / 5 + SOIL_BONUS[biome[i] as usize] + rb - slope / 8;
                    row[x] = v.clamp(0, 255) as u8;
                }
            });
        }
        // (b) tree (forest cover height 4..8 m)
        {
            let biome = &self.wm.biome;
            let water = &self.wm.water;
            let tree = &mut self.wm.tree;
            par_rows(tree, w as usize, threads, |y, row| {
                let wu = w as usize;
                for x in 0..wu {
                    let i = y * wu + x;
                    let b = biome[i] as usize;
                    let dens = TREE_DENSITY_PERMILLE[b];
                    if water[i] == 0 && dens > 0 && roll_permille(seed, i as u32, 81) < dens as u64 {
                        row[x] = 4 + (hash_local(seed, i as u32, 82) % 5) as u8;
                    } else {
                        row[x] = 0;
                    }
                }
            });
        }
        // (c) ore (sparse, ridge > 0.80 && elev >= 300 dm) + fish (sea cells)
        {
            let biome = &self.wm.biome;
            let elev = &self.wm.elev;
            let water = &self.wm.water;
            let temp = &self.wm.temp;
            let flow_dir = &self.wm.flow_dir;
            let resource = &mut self.wm.resource;
            par_rows(resource, w as usize, threads, |y, row| {
                let wu = w as usize;
                let yf = y as f64;
                for x in 0..wu {
                    let i = y * wu + x;
                    let mut res = 0u8;
                    if water[i] == 0 {
                        if elev[i] >= ORE_MIN_ELEV_DM {
                            let xf = x as f64;
                            let ridge = 1.0 - fbm(xf / 24.0, yf / 24.0, s_ore, 3).abs();
                            if ridge > ORE_RIDGE_TH {
                                let h = hash_local(seed, i as u32, 83);
                                let kinds: [u8; 8] = [1, 2, 3, 4, 6, 7, 8, 9];
                                let weights: [u32; 8] = [4, 3, 1, 1, 2, 3, 2, 1];
                                let pick = (h % 17) as u32;
                                let mut acc = 0u32;
                                let mut kind = 1u8;
                                for k in 0..8 {
                                    acc += weights[k];
                                    if pick < acc {
                                        kind = kinds[k];
                                        break;
                                    }
                                }
                                let abund = 1 + (hash_local(seed, i as u32, 84) % 15) as u8;
                                res = (kind << 4) | abund;
                            }
                        }
                    } else {
                        let b = biome[i];
                        if b == DEEP_SEA {
                            res = (5 << 4) | 1;
                        } else if b == SHALLOW_SEA || b == REEF {
                            let mut ab = 0u8;
                            if temp[i] >= 18 {
                                ab += 2;
                            }
                            if (4..=20).contains(&water[i]) {
                                ab += 2;
                            }
                            if river_class(flow_dir[i], gen_t) >= RiverClass::Trunk {
                                ab += 2;
                            }
                            if ab > 6 {
                                ab = 6;
                            }
                            if ab > 0 {
                                res = (5 << 4) | ab;
                            }
                        }
                    }
                    row[x] = res;
                }
            });
        }
        // (d) veg (grass cover 0..255)
        {
            let biome = &self.wm.biome;
            let water = &self.wm.water;
            let moist = &self.wm.moist;
            let veg = &mut self.wm.veg;
            par_rows(veg, w as usize, threads, |y, row| {
                let wu = w as usize;
                for x in 0..wu {
                    let i = y * wu + x;
                    if water[i] == 0 {
                        let v = (moist[i] as i32 * 3) / 5 + VEG_BONUS[biome[i] as usize];
                        row[x] = v.clamp(0, 255) as u8;
                    } else {
                        row[x] = 0;
                    }
                }
            });
        }
        // free dist_river (no longer needed)
        self.mem.free(n);
        self.dist_river = Vec::new();
    }

    pub(crate) fn step14_fresh(&mut self) {
        let (w, h, threads) = (self.w, self.h, self.p.threads);
        let water = &self.wm.water;
        let flow_dir = &self.wm.flow_dir;
        let spill = &self.spill;
        let tag = &self.tag;
        let flags = &mut self.wm.flags;
        par_rows(flags, w as usize, threads, |y, row| {
            let wu = w as usize;
            for x in 0..wu {
                let i = y * wu + x;
                let mut f = 0u8;
                if water[i] > 0 && spill[i] > 0 {
                    let width = tag[i] >> 6;
                    if width >= 1 && near_sea_2(i, flow_dir, spill, w, h) {
                        f = FLAG_BRACKISH;
                    } else {
                        f = FLAG_FRESH;
                    }
                    if tag[i] & 0b0100 != 0 {
                        f |= FLAG_LAKE_OUTLET;
                    }
                }
                row[x] = f;
            }
        });
    }

    /// Simplified prewarm: `PREWARM_PASSES` passes of 4-neighbour vegetation relax.
    pub(crate) fn prewarm(&mut self) {
        let (w, h, n, threads) = (self.w, self.h, self.n, self.p.threads);
        let mut delta_sum = 0u64;
        let mut delta_cnt = 0u64;
        for pass in 0..PREWARM_PASSES {
            let old = self.wm.veg.clone();
            self.mem.alloc(n);
            {
                let water = &self.wm.water;
                let veg = &mut self.wm.veg;
                par_rows(veg, w as usize, threads, |y, row| {
                    let wu = w as usize;
                    let hu = h as usize;
                    for x in 0..wu {
                        let i = y * wu + x;
                        if water[i] > 0 {
                            row[x] = 0;
                            continue;
                        }
                        let mut sum = 3i32 * old[i] as i32;
                        let mut cnt = 3i32;
                        if x > 0 && water[i - 1] == 0 {
                            sum += old[i - 1] as i32;
                            cnt += 1;
                        }
                        if x + 1 < wu && water[i + 1] == 0 {
                            sum += old[i + 1] as i32;
                            cnt += 1;
                        }
                        if y > 0 && water[i - wu] == 0 {
                            sum += old[i - wu] as i32;
                            cnt += 1;
                        }
                        if y + 1 < hu && water[i + wu] == 0 {
                            sum += old[i + wu] as i32;
                            cnt += 1;
                        }
                        row[x] = ((sum + cnt / 2) / cnt).clamp(0, 255) as u8;
                    }
                });
            }
            if pass + 1 == PREWARM_PASSES {
                for i in 0..n {
                    if self.wm.water[i] == 0 {
                        delta_sum += (self.wm.veg[i] as i32 - old[i] as i32).unsigned_abs() as u64;
                        delta_cnt += 1;
                    }
                }
            }
            self.mem.free(n);
        }
        self.wm.stats.prewarm_mean_delta_milli = if delta_cnt > 0 {
            ((delta_sum * 1000) / delta_cnt) as u32
        } else {
            0
        };
    }

    pub(crate) fn step15_write_stats_hash(&mut self) {
        let n = self.n;
        let gen_t = self.wm.gen_t;
        let mut st = GenStats::default();
        st.mask_t = self.wm.stats.mask_t;
        st.mask_k = self.wm.stats.mask_k;
        st.mask_peak_dm = self.wm.stats.mask_peak_dm;
        st.prewarm_mean_delta_milli = self.wm.stats.prewarm_mean_delta_milli;
        st.violations_before_repair = self.wm.stats.violations_before_repair;
        st.repairs = self.wm.stats.repairs;
        st.viol_breakdown = self.wm.stats.viol_breakdown;
        st.reject_attempt = self.wm.header.reject_attempt;
        for i in 0..n {
            let b = self.wm.biome[i] as usize;
            if b < BIOME_COUNT {
                st.biome_cells[b] += 1;
            }
            let wt = self.wm.water[i];
            let fl = self.wm.flags[i];
            if self.wm.rock[i] > 0 {
                st.land_surface_cells += 1;
            }
            if wt == 0 {
                st.land_cells += 1;
            } else if fl & FLAG_BRACKISH != 0 {
                st.brackish_cells += 1;
            } else if fl & FLAG_FRESH != 0 {
                st.fresh_cells += 1;
            } else {
                st.sea_cells += 1;
            }
            if wt > 0 {
                let tg = self.tag[i];
                if tg & 0b0001 != 0 {
                    st.lake_cells += 1;
                }
                if tg & 0b0010 != 0 {
                    st.falls_cells += 1;
                }
                if tg & 0b0100 != 0 {
                    st.lake_outlet_cells += 1;
                }
                let width = tg >> 6;
                if width >= 1 {
                    st.river_cells += 1;
                    if river_class(self.wm.flow_dir[i], gen_t) == RiverClass::None {
                        st.river_cells_class_none += 1;
                    }
                } else if fl & FLAG_FRESH != 0 && tg & 0b0011 == 0 {
                    st.pond_cells += 1;
                }
            }
            if self.wm.tree[i] > 0 {
                st.tree_cells += 1;
            }
            let r = self.wm.resource[i];
            if r != 0 {
                if r >> 4 == 5 {
                    st.fish_cells += 1;
                } else {
                    st.ore_cells += 1;
                }
            }
            let e = self.wm.elev[i];
            if e > st.max_elev {
                st.max_elev = e;
            }
            if e < st.min_elev {
                st.min_elev = e;
            }
        }
        st.land_permille = (st.land_surface_cells as u64 * 1000 / n as u64) as u32;
        st.hot_bytes = n * 16;
        st.temp_peak_bytes = self.mem.peak;
        st.climate_bytes = self.wm.climate.bytes();
        self.wm.stats = st;

        // content_hash: header + 12 hot columns in fixed byte-plane order
        let mut h = Hasher128::new();
        h.write_u32(GEN_VERSION);
        h.write_u32(gen_t);
        h.write_u8(self.wm.header.wind_dir);
        h.write_u8(self.wm.header.style);
        h.write_u32(self.wm.header.reject_attempt);
        h.write_u32(self.wm.header.size);
        h.write_u32(self.wm.header.land_permille as u32);
        hash_columns(&mut h, &self.wm);
        self.wm.header.content_hash = h.finish();

        // world_hash: hot columns + (empty) warm/elem sections in prototype
        let mut wh = Hasher128::new();
        wh.write_bytes(b"WBWORLD1");
        wh.write_u32(GEN_VERSION);
        wh.write_u32(gen_t);
        hash_columns(&mut wh, &self.wm);
        wh.write_u32(0); // allocated warm layers (none in prototype)
        wh.write_u32(0); // ElemChunk count (none in prototype)
        self.wm.world_hash = wh.finish();
    }

    pub(crate) fn step16_sites(&mut self) {
        let (w, h) = (self.w, self.h);
        let seed = self.seeds.get(StageSlot::Sites);
        // regions: 64x64 blocks + deterministic names
        let rb = 64u32;
        let rx = w.div_ceil(rb);
        let ry = h.div_ceil(rb);
        let mut regions = Vec::with_capacity((rx * ry) as usize);
        for by in 0..ry {
            for bx in 0..rx {
                let id = by * rx + bx;
                regions.push(Region { id, block_x: bx, block_y: by, name: region_name(seed, id) });
            }
        }
        // site pre-score: top-K land cells by (score, -cell)
        let mut heap: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();
        let water = &self.wm.water;
        let biome = &self.wm.biome;
        let elev = &self.wm.elev;
        let spill = &self.spill;
        let dist_coast = &self.dist_coast;
        for y in 0..h as usize {
            for x in 0..w as usize {
                let i = y * w as usize + x;
                if water[i] != 0 {
                    continue;
                }
                let b = biome[i] as usize;
                let mut score = HABITABILITY[b] as i32;
                let mut adj_fresh = false;
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;
                        if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                            continue;
                        }
                        let ni = (ny as usize) * w as usize + nx as usize;
                        if water[ni] > 0 && spill[ni] > 0 {
                            adj_fresh = true;
                        }
                    }
                }
                if adj_fresh {
                    score += 40;
                }
                if dist_coast[i] <= 2 {
                    score += 25;
                }
                let e0 = elev[i];
                let mut slope = 0i32;
                if x > 0 {
                    slope = slope.max((elev[i - 1] - e0).abs() as i32);
                }
                if x + 1 < w as usize {
                    slope = slope.max((elev[i + 1] - e0).abs() as i32);
                }
                if y > 0 {
                    slope = slope.max((elev[i - w as usize] - e0).abs() as i32);
                }
                if y + 1 < h as usize {
                    slope = slope.max((elev[i + w as usize] - e0).abs() as i32);
                }
                if slope <= 20 {
                    score += 20;
                }
                score -= slope / 4;
                let sc = score.max(0) as u32;
                let key = (sc, u32::MAX - i as u32);
                if heap.len() < SITE_TOP_K {
                    heap.push(Reverse(key));
                } else if let Some(&Reverse(top)) = heap.peek() {
                    if key > top {
                        heap.pop();
                        heap.push(Reverse(key));
                    }
                }
            }
        }
        let mut sites: Vec<SiteCandidate> = heap
            .into_iter()
            .map(|Reverse((score, inv))| {
                let cell = u32::MAX - inv;
                let x = cell % w;
                let y = cell / w;
                let region = (y / rb) * rx + (x / rb);
                SiteCandidate { cell, x, y, score, biome: biome[cell as usize], region }
            })
            .collect();
        sites.sort_by(|a, b| b.score.cmp(&a.score).then(a.cell.cmp(&b.cell)));
        self.wm.regions = regions;
        self.wm.sites = sites;
    }
}

const SYL_A: [&str; 26] = [
    "Ael", "Bran", "Cor", "Dun", "Eld", "Fyr", "Gal", "Harth", "Ith", "Jor", "Kel", "Lor", "Mor",
    "Nyx", "Orin", "Pyr", "Quel", "Rav", "Syl", "Tor", "Ul", "Vex", "Wyn", "Xan", "Yr", "Zeph",
];
const SYL_B: [&str; 26] = [
    "a", "e", "i", "o", "u", "ae", "ia", "or", "en", "ar", "is", "os", "un", "yr", "al", "el",
    "in", "on", "ur", "an", "ir", "om", "ys", "eth", "ath", "ond",
];
const SUF: [&str; 16] = [
    "vale", "mere", "ridge", "fall", "moor", "wood", "reach", "haven", "stead", "crest", "march",
    "fen", "crag", "isle", "dale", "holm",
];

pub fn region_name(seed: u64, region_id: u32) -> String {
    let h = hash_local(seed, region_id, 0x5245_47);
    let a = (h & 0xFF) as usize % SYL_A.len();
    let b = ((h >> 8) & 0xFF) as usize % SYL_B.len();
    let c = ((h >> 16) & 0xFF) as usize % SUF.len();
    format!("{}{} {}", SYL_A[a], SYL_B[b], SUF[c])
}
