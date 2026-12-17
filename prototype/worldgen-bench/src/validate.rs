//! Invariants check + repair (task ⑫; R0 C-01/INV-03, draft 03 §4.13–§4.14).
#![forbid(unsafe_code)]

use crate::biomes::{is_land_biome, is_water_biome, DEEP_SEA, SHALLOW_SEA, STREAM, LAKE};
use crate::hot::*;
use crate::pipeline::WorldMap;

#[derive(Clone, Debug)]
pub struct CheckResult {
    pub name: &'static str,
    pub violations: u32,
}

#[derive(Clone, Debug)]
pub struct ValidateReport {
    pub checks: Vec<CheckResult>,
    pub total_violations: u32,
    pub remaining_violations: u32,
    pub repairs: u32,
}

impl ValidateReport {
    pub fn ok(&self) -> bool {
        self.remaining_violations == 0
    }
    pub fn get(&self, name: &str) -> u32 {
        self.checks
            .iter()
            .find(|c| c.name == name)
            .map(|c| c.violations)
            .unwrap_or(0)
    }
}

/// O(n) memoized orphan-water analysis.
/// state: 0 unknown, 1 visiting, 2 good (sea / lake-outlet chain), 3 bad.
pub fn orphan_states(wm: &WorldMap) -> Vec<u8> {
    let n = wm.n();
    let w = wm.w;
    let h = wm.h;
    let mut state = vec![0u8; n];
    let mut stack: Vec<u32> = Vec::new();
    for start in 0..n {
        if wm.water[start] == 0 || state[start] != 0 {
            continue;
        }
        stack.clear();
        let mut cur = start as u32;
        let res: u8;
        loop {
            let ci = cur as usize;
            if wm.water[ci] == 0 {
                res = 3;
                break;
            }
            match state[ci] {
                2 => {
                    res = 2;
                    break;
                }
                3 => {
                    res = 3;
                    break;
                }
                1 => {
                    res = 3; // cycle
                    break;
                }
                _ => {}
            }
            state[ci] = 1;
            stack.push(cur);
            let fd = wm.flow_dir[ci];
            let lvl = fd & 0x1F;
            if wm.flags[ci] & FLAG_LAKE_OUTLET != 0 {
                res = 2;
                break;
            }
            if lvl == 0 {
                // sea cell: water > 0 with no fresh/brackish/outlet flag
                res = if wm.flags[ci] & (FLAG_FRESH | FLAG_BRACKISH | FLAG_LAKE_OUTLET) == 0 {
                    2
                } else {
                    3
                };
                break;
            }
            let (dx, dy) = DIR8[(fd >> 5) as usize];
            let x = (ci as u32 % w) as i32 + dx;
            let y = (ci as u32 / w) as i32 + dy;
            if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                res = 3;
                break;
            }
            cur = (y as u32) * w + x as u32;
        }
        for &c in &stack {
            state[c as usize] = res;
        }
    }
    state
}

pub fn check(wm: &WorldMap) -> ValidateReport {
    let n = wm.n();
    let mut biome_range = 0u32;
    let mut flow_enc = 0u32;
    let mut flags_excl = 0u32;
    let mut flags_water = 0u32;
    let mut state_res = 0u32;
    let mut biome_water = 0u32;
    let mut deep_sea = 0u32;
    let mut fresh_flag = 0u32;
    let mut owner_zero = 0u32;
    for i in 0..n {
        let b = wm.biome[i];
        if b as usize >= BIOME_COUNT {
            biome_range += 1;
        }
        let fd = wm.flow_dir[i];
        if (fd & 0x1F) == 0 && fd != 0 {
            flow_enc += 1;
        }
        let fl = wm.flags[i];
        if fl & 0b11 == 0b11 {
            flags_excl += 1;
        }
        if wm.water[i] == 0 && (fl & (FLAG_FRESH | FLAG_BRACKISH | FLAG_LAKE_OUTLET)) != 0 {
            flags_water += 1;
        }
        let st = wm.state[i];
        if (st & STATE_FIRE_MASK) == 3 || ((st & STATE_ICE_MASK) >> STATE_ICE_SHIFT) == 3 {
            state_res += 1;
        }
        if (b as usize) < BIOME_COUNT {
            if (is_water_biome(b) && wm.water[i] == 0) || (is_land_biome(b) && wm.water[i] > 0) {
                biome_water += 1;
            }
            if b == DEEP_SEA && wm.water[i] < 40 {
                deep_sea += 1;
            }
            if (STREAM..=LAKE).contains(&b) && (fl & (FLAG_FRESH | FLAG_BRACKISH)) == 0 {
                fresh_flag += 1;
            }
        }
        if wm.owner[i] != 0 {
            owner_zero += 1;
        }
    }
    let ost = orphan_states(wm);
    let orphan = ost.iter().filter(|&&s| s == 3).count() as u32;
    if std::env::var("WB_DEBUG").is_ok() {
        let mut shown = 0;
        for i in 0..n {
            let b = wm.biome[i];
            if ((is_water_biome(b) && wm.water[i] == 0) || (is_land_biome(b) && wm.water[i] > 0)) && shown < 6 {
                eprintln!("DBG biome-water i={i} ({},{}) biome={} water={} flags={} flow={} rock={} elev={}", i % wm.w as usize, i / wm.w as usize, b, wm.water[i], wm.flags[i], wm.flow_dir[i], wm.rock[i], wm.elev[i]);
                shown += 1;
            }
        }
        let mut shown = 0;
        for i in 0..n {
            if ost[i] == 3 && shown < 2 {
                eprintln!("DBG orphan start i={i} ({},{})", i % wm.w as usize, i / wm.w as usize);
                let mut cur = i;
                for _ in 0..40 {
                    let ci = cur;
                    eprintln!("   ({},{}) biome={} water={} flags={} flow={} (dir={},lvl={}) rock={} elev={}", ci % wm.w as usize, ci / wm.w as usize, wm.biome[ci], wm.water[ci], wm.flags[ci], wm.flow_dir[ci], wm.flow_dir[ci] >> 5, wm.flow_dir[ci] & 31, wm.rock[ci], wm.elev[ci]);
                    let fd = wm.flow_dir[ci]; let lvl = fd & 31; if lvl == 0 { break; }
                    let (dx, dy) = DIR8[(fd >> 5) as usize];
                    let x = (ci % wm.w as usize) as i32 + dx; let y = (ci / wm.w as usize) as i32 + dy;
                    if x < 0 || y < 0 || x >= wm.w as i32 || y >= wm.h as i32 { eprintln!("   OUT OF BOUNDS"); break; }
                    cur = (y as usize) * wm.w as usize + x as usize;
                }
                shown += 1;
            }
        }
    }
    let checks = vec![
        CheckResult { name: "biome_range", violations: biome_range },
        CheckResult { name: "flow_dir_encoding", violations: flow_enc },
        CheckResult { name: "flags_fresh_brackish_exclusive", violations: flags_excl },
        CheckResult { name: "flags_water_required", violations: flags_water },
        CheckResult { name: "state_reserved_codes", violations: state_res },
        CheckResult { name: "water_biome_consistency", violations: biome_water },
        CheckResult { name: "deep_sea_depth", violations: deep_sea },
        CheckResult { name: "fresh_biome_flag", violations: fresh_flag },
        CheckResult { name: "owner_zero_at_gen", violations: owner_zero },
        CheckResult { name: "no_orphan_water", violations: orphan },
    ];
    let total: u32 = checks.iter().map(|c| c.violations).sum();
    ValidateReport { checks, total_violations: total, remaining_violations: total, repairs: 0 }
}

/// Check; if any violation is found, repair deterministically and re-check.
pub fn check_and_repair(wm: &mut WorldMap) -> ValidateReport {
    let first = check(wm);
    if first.total_violations == 0 {
        return first;
    }
    let repairs = repair(wm);
    let second = check(wm);
    ValidateReport {
        checks: first.checks,
        total_violations: first.total_violations,
        remaining_violations: second.total_violations,
        repairs,
    }
}

pub fn repair(wm: &mut WorldMap) -> u32 {
    let n = wm.n();
    let mut repairs = 0u32;
    for i in 0..n {
        let mut changed = false;
        let mut b = wm.biome[i];
        let mut fd = wm.flow_dir[i];
        let mut fl = wm.flags[i];
        let mut st = wm.state[i];
        let wt = wm.water[i];
        if b as usize >= BIOME_COUNT {
            b = 0;
            changed = true;
        }
        if (fd & 0x1F) == 0 && fd != 0 {
            fd = 0;
            changed = true;
        }
        if fl & 0b11 == 0b11 {
            fl &= !FLAG_BRACKISH;
            changed = true;
        }
        if wt == 0 && (fl & (FLAG_FRESH | FLAG_BRACKISH | FLAG_LAKE_OUTLET)) != 0 {
            fl &= !(FLAG_FRESH | FLAG_BRACKISH | FLAG_LAKE_OUTLET);
            changed = true;
        }
        if (st & STATE_FIRE_MASK) == 3 {
            st &= !STATE_FIRE_MASK;
            changed = true;
        }
        if ((st & STATE_ICE_MASK) >> STATE_ICE_SHIFT) == 3 {
            st &= !STATE_ICE_MASK;
            changed = true;
        }
        if is_water_biome(b) && wt == 0 {
            b = 0;
            changed = true;
        }
        if is_land_biome(b) && wt > 0 {
            b = if wt >= 40 { DEEP_SEA } else { SHALLOW_SEA };
            changed = true;
        }
        if b == DEEP_SEA && wt < 40 {
            b = SHALLOW_SEA;
            changed = true;
        }
        if (STREAM..=LAKE).contains(&b) && (fl & (FLAG_FRESH | FLAG_BRACKISH)) == 0 {
            fl |= FLAG_FRESH;
            changed = true;
        }
        if wm.owner[i] != 0 {
            wm.owner[i] = 0;
            changed = true;
        }
        if changed {
            wm.biome[i] = b;
            wm.flow_dir[i] = fd;
            wm.flags[i] = fl;
            wm.state[i] = st;
            repairs += 1;
        }
    }
    // orphan water repair: turn bad water cells into land
    let ost = orphan_states(wm);
    for i in 0..n {
        if ost[i] == 3 && wm.water[i] > 0 {
            wm.water[i] = 0;
            wm.flow_dir[i] = 0;
            wm.flags[i] &= !(FLAG_FRESH | FLAG_BRACKISH | FLAG_LAKE_OUTLET);
            wm.biome[i] = 0;
            repairs += 1;
        }
    }
    repairs
}
