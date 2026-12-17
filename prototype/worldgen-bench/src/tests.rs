//! Unit tests (≥12 required; covers T-WG-01..16 analogues, invariants, rehydro).
#![forbid(unsafe_code)]

use crate::biomes::{self, CellFeatures};
use crate::climate::{self, TempParams, Wind, WindDir, DEFAULT_TEMP, DEFAULT_WIND};
use crate::hash::hex16;
use crate::hot::*;
use crate::pipeline::*;
use crate::rng::{self, StageSeeds, StageSlot, SplitMix64};
use crate::validate;

fn make_world(size: u32, style: Style, seed: u64, threads: usize) -> WorldMap {
    run_pipeline(&GenParams {
        size,
        seed,
        style,
        threads,
        ..GenParams::default()
    })
}

// 1. SplitMix64 reference vector (seed 0).
#[test]
fn t01_splitmix64_reference_vector() {
    let mut r = SplitMix64::new(0);
    assert_eq!(r.next_u64(), 0xE220_A839_7B1D_CDAF);
    assert_eq!(r.next_u64(), 0x6E78_9E6A_A1B9_65F4);
    assert_eq!(r.next_u64(), 0x06C4_5D18_8009_454F);
    assert_eq!(r.next_u64(), 0xF88B_B8A8_724C_81EC);
}

// 2. derive_seed / StageSeeds: deterministic, distinct, 32 slots, named slots 0..15.
#[test]
fn t02_derive_seed_and_stage_seeds() {
    let a = rng::derive_seed(42, rng::SYSTEM_WORLDGEN, 7, 100, 0xAB);
    let b = rng::derive_seed(42, rng::SYSTEM_WORLDGEN, 7, 100, 0xAB);
    assert_eq!(a, b);
    assert_ne!(a, rng::derive_seed(42, rng::SYSTEM_WORLDGEN, 8, 100, 0xAB));
    assert_ne!(a, rng::derive_seed(42, rng::SYSTEM_WORLDGEN, 7, 101, 0xAB));
    assert_ne!(a, rng::derive_seed(42, rng::SYSTEM_WORLDGEN, 7, 100, 0xAC));
    assert_ne!(a, rng::derive_seed(42, 0x0002, 7, 100, 0xAB));
    let s = StageSeeds::derive(3271);
    let t = StageSeeds::derive(3271);
    assert_eq!(s, t);
    let mut seen = std::collections::BTreeSet::new();
    for v in s.0.iter() {
        assert!(seen.insert(*v), "stage seeds must be distinct");
    }
    assert_eq!(s.get(StageSlot::Mask), s.0[0]);
    assert_eq!(s.get(StageSlot::Roads), s.0[15]);
    assert_ne!(StageSeeds::derive(1).0[0], StageSeeds::derive(2).0[0]);
    assert_eq!(rng::STAGE_SLOT_NAMES[0], "MASK");
    assert_eq!(rng::STAGE_SLOT_NAMES[15], "ROADS");
}

// 3. noise / fbm ranges and continuity.
#[test]
fn t03_noise_range_and_continuity() {
    let mut lo = f64::MAX;
    let mut hi = f64::MIN;
    for i in -40..40 {
        for j in -40..40 {
            let v = rng::noise(i as f64 * 0.37, j as f64 * 0.53, 99);
            lo = lo.min(v);
            hi = hi.max(v);
            assert!((-1.0..=1.0).contains(&v), "noise out of range: {v}");
            let f = rng::fbm(i as f64 * 0.11, j as f64 * 0.17, 7, 4);
            assert!((-1.0..=1.0).contains(&f), "fbm out of range: {f}");
        }
    }
    assert!(lo < -0.5 && hi > 0.5, "noise should cover a wide range: {lo}..{hi}");
    // continuity: small step -> small delta
    let x = 3.25;
    let y = -1.75;
    let v0 = rng::noise(x, y, 5);
    let v1 = rng::noise(x + 1e-4, y, 5);
    assert!((v0 - v1).abs() < 1e-2, "noise not continuous: {v0} vs {v1}");
    // determinism + salt sensitivity
    assert_eq!(rng::noise(1.5, 2.5, 3), rng::noise(1.5, 2.5, 3));
    assert_ne!(rng::noise(1.5, 2.5, 3), rng::noise(1.5, 2.5, 4));
}

// 4. 16 B hot-layer layout (R0 §1.2): size, align, offsets.
#[test]
fn t04_hot_layout_16b() {
    assert_eq!(core::mem::size_of::<TerrainBase>(), 16);
    assert_eq!(core::mem::align_of::<TerrainBase>(), 4);
    assert_eq!(core::mem::offset_of!(TerrainBase, biome), 0);
    assert_eq!(core::mem::offset_of!(TerrainBase, resource), 1);
    assert_eq!(core::mem::offset_of!(TerrainBase, elev), 2);
    assert_eq!(core::mem::offset_of!(TerrainBase, water), 4);
    assert_eq!(core::mem::offset_of!(TerrainBase, moist), 5);
    assert_eq!(core::mem::offset_of!(TerrainBase, temp), 6);
    assert_eq!(core::mem::offset_of!(TerrainBase, veg), 7);
    assert_eq!(core::mem::offset_of!(TerrainBase, tree), 8);
    assert_eq!(core::mem::offset_of!(TerrainBase, flags), 9);
    assert_eq!(core::mem::offset_of!(TerrainBase, flow_dir), 10);
    assert_eq!(core::mem::offset_of!(TerrainBase, state), 11);
    assert_eq!(core::mem::offset_of!(TerrainBase, owner), 12);
}

// 5. state / flags bitfields (fire 1:0, ice 3:2, stage 7:4).
#[test]
fn t05_state_and_flags_bitfields() {
    let s = state_pack(2, 1, 9);
    assert_eq!(state_fire(s), 2);
    assert_eq!(state_ice(s), 1);
    assert_eq!(state_stage(s), 9);
    assert_eq!(s, 0b1001_0110);
    assert_eq!(state_pack(0, 0, 0), 0);
    let s2 = state_pack(3, 3, 15);
    assert_eq!(s2, 0xFF);
    assert_eq!(state_fire(s2), 3);
    assert_eq!(state_ice(s2), 3);
    assert_eq!(state_stage(s2), 15);
    assert_eq!(FLAG_FRESH | FLAG_BRACKISH, 0b11);
    assert_eq!(FLAG_SNOW, 0b100);
    assert_eq!(FLAG_LAKE_OUTLET, 0b0100_0000);
}

// 6. flow_dir encoding + RiverClass thresholds (R0 C-01/H-10A).
#[test]
fn t06_flow_dir_encoding_and_river_class() {
    assert_eq!(encode_flow(5, 0), 0, "level 0 must encode to whole byte 0");
    assert_eq!(encode_flow(0, 10), 10);
    assert_eq!(encode_flow(7, 31), 0xFF);
    assert_eq!(flow_level(0xFF), 31);
    assert_eq!(flow_dir_of(0xFF), 7);
    assert_eq!(encode_flow(4, 12), (4 << 5) | 12);
    // round-trip for all dir/level
    for d in 0..8u8 {
        for l in 1..=31u8 {
            let fd = encode_flow(d, l);
            assert_eq!(flow_dir_of(fd), d);
            assert_eq!(flow_level(fd), l);
            assert!(fd != 0);
        }
    }
    assert_eq!(flux_est(encode_flow(1, 10)), 1024);
    // gen_t = 1833 -> T=1833, 3T=5499, 9T=16497, 27T=49491
    let t = 1833u32;
    assert_eq!(river_class(encode_flow(1, 10), t), RiverClass::None); // 1024 < 1833
    assert_eq!(river_class(encode_flow(1, 11), t), RiverClass::Creek); // 2048
    assert_eq!(river_class(encode_flow(1, 12), t), RiverClass::Creek); // 4096 < 5499
    assert_eq!(river_class(encode_flow(1, 13), t), RiverClass::Trunk); // 8192
    assert_eq!(river_class(encode_flow(1, 14), t), RiverClass::Trunk); // 16384 < 16497
    assert_eq!(river_class(encode_flow(1, 15), t), RiverClass::Great); // 32768
    assert_eq!(river_class(encode_flow(1, 16), t), RiverClass::Mega); // 65536
    assert_eq!(river_class(0, t), RiverClass::None);
    // gen_t = 64 boundaries: 64, 192, 576, 1728
    let t = 64u32;
    assert_eq!(river_class(encode_flow(0, 6), t), RiverClass::Creek); // 64
    assert_eq!(river_class(encode_flow(0, 7), t), RiverClass::Creek); // 128
    assert_eq!(river_class(encode_flow(0, 8), t), RiverClass::Trunk); // 256
    assert_eq!(river_class(encode_flow(0, 9), t), RiverClass::Trunk); // 512
    assert_eq!(river_class(encode_flow(0, 10), t), RiverClass::Great); // 1024
    assert_eq!(river_class(encode_flow(0, 11), t), RiverClass::Mega); // 2048
}

// 7. 26 biome rules: static validation (priority unique/10, fallback first, 16+10).
#[test]
fn t07_biome_rules_static_validation() {
    let v = biomes::validate_rules();
    assert!(v.ok, "errors: {:?}", v.errors);
    assert_eq!(v.land_rules, 16);
    assert_eq!(v.water_rules, 10);
    assert_eq!(biomes::RULE_PRIORITIES.len(), 26);
    assert_eq!(biomes::RULE_PRIORITIES[0], 0);
    assert_eq!(biomes::RULE_PRIORITIES[25], 250);
    for (i, &p) in biomes::RULE_PRIORITIES.iter().enumerate() {
        assert_eq!(p, (i as u16) * 10);
        assert_eq!(BIOME_COUNT, 26);
    }
    assert_eq!(biomes::RULE_KEYS[0], "rocky_wasteland");
    // fallback: default features classify to rocky_wasteland
    let f = CellFeatures { is_land: true, ..CellFeatures::default() };
    assert_eq!(biomes::classify_biome(&f), biomes::ROCKY_WASTELAND);
}

// 8. later-wins semantics (forest 70 then rainforest 80 both match -> rainforest).
#[test]
fn t08_biome_later_wins_and_fallback() {
    let rf = CellFeatures {
        is_land: true,
        temp: 25,
        moist: 205,
        elev: 100,
        relief8: 10,
        ..CellFeatures::default()
    };
    assert_eq!(biomes::classify_biome(&rf), biomes::RAINFOREST);
    let cold_dry = CellFeatures {
        is_land: true,
        temp: 10,
        moist: 50,
        elev: 100,
        ..CellFeatures::default()
    };
    assert_eq!(biomes::classify_biome(&cold_dry), biomes::ROCKY_WASTELAND);
    let meadow = CellFeatures {
        is_land: true,
        temp: 0,
        moist: 80,
        elev: 100,
        ..CellFeatures::default()
    };
    assert_eq!(biomes::classify_biome(&meadow), biomes::MEADOW);
    let desert = CellFeatures {
        is_land: true,
        temp: 30,
        moist: 10,
        elev: 100,
        ..CellFeatures::default()
    };
    assert_eq!(biomes::classify_biome(&desert), biomes::DESERT);
}

// 9. swamp & ice override later rules.
#[test]
fn t09_biome_swamp_and_ice_override() {
    let swamp = CellFeatures {
        is_land: true,
        temp: 25,
        moist: 210,
        elev: 20,
        adj_fresh8: 1,
        ..CellFeatures::default()
    };
    assert_eq!(biomes::classify_biome(&swamp), biomes::SWAMP);
    // ice overrides a fresh river cell
    let ice = CellFeatures {
        is_land: false,
        is_sea: false,
        is_fresh: true,
        water: 8,
        state: state_pack(0, 1, 0),
        tag: 2 << 6,
        ..CellFeatures::default()
    };
    assert_eq!(biomes::classify_biome(&ice), biomes::ICE);
    // brackish river mouth -> shallow sea
    let mouth = CellFeatures {
        is_land: false,
        is_sea: false,
        is_fresh: false,
        is_brackish: true,
        water: 8,
        tag: 2 << 6,
        ..CellFeatures::default()
    };
    assert_eq!(biomes::classify_biome(&mouth), biomes::SHALLOW_SEA);
}

// 10. hot layer cell view round-trip + 16 B/cell accounting.
#[test]
fn t10_hot_layer_cell_view_roundtrip() {
    let wm = make_world(512, Style::Continent, 135, 1);
    let n = wm.n();
    assert_eq!(wm.hot_bytes(), n * 16);
    assert_eq!(n * core::mem::size_of::<TerrainBase>(), n * 16);
    let cells = wm.to_cells();
    assert_eq!(cells.len(), n);
    for &i in &[0usize, 1, 137, n / 3, n / 2, n - 1] {
        let c = cells[i];
        assert_eq!(c.biome, wm.biome[i]);
        assert_eq!(c.elev, wm.elev[i]);
        assert_eq!(c.flow_dir, wm.flow_dir[i]);
        assert_eq!(c.owner, wm.owner[i]);
        assert_eq!(c, wm.cell(i));
    }
}

// 11. determinism: same seed, two instances, byte-identical.
#[test]
fn t11_gen_deterministic_same_seed() {
    let a = make_world(512, Style::Continent, 135, 1);
    let b = make_world(512, Style::Continent, 135, 1);
    assert_eq!(a.header.content_hash, b.header.content_hash);
    assert_eq!(a.world_hash, b.world_hash);
    assert_eq!(a.to_cells(), b.to_cells());
    assert_eq!(a.shadow, b.shadow);
    assert_eq!(a.soil, b.soil);
    assert_eq!(a.climate.temp_sea, b.climate.temp_sea);
    assert_eq!(a.sites, b.sites);
    assert_eq!(a.regions, b.regions);
}

// 12. different seed -> different terrain & hash.
#[test]
fn t12_gen_different_seed_differs() {
    let a = make_world(512, Style::Continent, 135, 1);
    let b = make_world(512, Style::Continent, 136, 1);
    assert_ne!(a.header.content_hash, b.header.content_hash);
    assert_ne!(a.world_hash, b.world_hash);
    assert_ne!(a.to_cells(), b.to_cells());
    let c = make_world(512, Style::Watershed, 135, 1);
    assert_ne!(a.header.content_hash, c.header.content_hash);
}

// 13. thread-count independence (1T vs 8T identical).
#[test]
fn t13_gen_parallel_equals_serial() {
    let a = make_world(512, Style::Watershed, 3271, 1);
    let b = make_world(512, Style::Watershed, 3271, 8);
    assert_eq!(a.header.content_hash, b.header.content_hash);
    assert_eq!(a.world_hash, b.world_hash);
    assert_eq!(a.to_cells(), b.to_cells());
    assert_eq!(a.shadow, b.shadow);
    assert_eq!(a.stats.biome_cells, b.stats.biome_cells);
    assert_eq!(a.stats.land_cells, b.stats.land_cells);
}

// 14. invariants on 10 fixed seeds (incl. 135, 136, 3271).
#[test]
fn t14_invariants_ten_seeds() {
    let seeds: [(u32, Style, u64); 10] = [
        (512, Style::Continent, 0),
        (512, Style::Watershed, 7),
        (512, Style::Archipelago, 42),
        (512, Style::Atoll, 111),
        (512, Style::Continent, 135),
        (512, Style::Watershed, 136),
        (1024, Style::Watershed, 3271),
        (1024, Style::Archipelago, 4096),
        (2048, Style::Continent, 8191),
        (512, Style::Atoll, 12345),
    ];
    for &(size, style, seed) in &seeds {
        let wm = make_world(size, style, seed, 1);
        let rep = validate::check(&wm);
        assert_eq!(wm.stats.violations_before_repair, 0, "{size} {style:?} {seed}");
        assert_eq!(wm.stats.repairs, 0, "{size} {style:?} {seed}");
        assert!(rep.ok(), "{size} {style:?} {seed}: {:?}", rep.checks);
        assert_eq!(wm.stats.biome_cells.iter().sum::<u32>() as usize, wm.n());
    }
}

// 15. explicit invariant checks on 1024² seed 3271 (all zero violations).
#[test]
fn t15_invariant_checks_zero_1024() {
    let wm = make_world(1024, Style::Watershed, 3271, 1);
    let rep = validate::check(&wm);
    assert!(rep.ok());
    for c in &rep.checks {
        assert_eq!(c.violations, 0, "check {} failed", c.name);
    }
    // spot-check the bit invariants directly
    for i in 0..wm.n() {
        let fd = wm.flow_dir[i];
        assert!((fd & 0x1F) != 0 || fd == 0, "flow_level==0 => dir==0");
        assert!(wm.biome[i] < 26);
        assert!(wm.flags[i] & 0b11 != 0b11);
        if wm.flags[i] & (FLAG_FRESH | FLAG_BRACKISH | FLAG_LAKE_OUTLET) != 0 {
            assert!(wm.water[i] > 0);
        }
        assert_ne!(wm.state[i] & 3, 3);
        assert_ne!((wm.state[i] >> 2) & 3, 3);
        assert_eq!(wm.state[i] >> 4, 0);
    }
    // fresh water actually exists (rivers/lakes/ponds) and sea exists
    assert!(wm.stats.fresh_cells > 0, "expected fresh water");
    assert!(wm.stats.sea_cells > 0, "expected sea");
    assert!(wm.stats.river_cells > 0, "expected rivers");
}

// 16. land fraction within ±3% of target for the 4 styles.
#[test]
fn t16_land_fraction_tolerance_four_styles() {
    for &style in &[Style::Continent, Style::Watershed, Style::Archipelago, Style::Atoll] {
        let wm = make_world(512, style, 3271, 1);
        let target = style.land_permille() as i32;
        let got = wm.stats.land_permille as i32;
        assert!(
            (got - target).abs() <= 30,
            "style {:?}: land {}‰ vs target {}‰",
            style,
            got,
            target
        );
    }
}

// 17. temperature lapse rate: +100 m -> -35 °C (±1).
#[test]
fn t17_temp_lapse_rate() {
    let p: TempParams = DEFAULT_TEMP;
    let t0 = climate::base_temp(100, 1024, 0, 300, 1024, 777, 200, 10, &p);
    let t1 = climate::base_temp(100, 1024, 1000, 300, 1024, 777, 200, 10, &p);
    let d = t0 as i32 - t1 as i32;
    assert!((34..=36).contains(&d), "lapse diff {d} (expected 35±1)");
    // sea blend pulls toward sea temp within sea_blend_dist
    let near_sea = climate::base_temp(100, 1024, 0, 300, 1024, 777, 0, -20, &p);
    let far_sea = climate::base_temp(100, 1024, 0, 300, 1024, 777, 200, -20, &p);
    assert!(near_sea != far_sea);
}

// 18. sweep_line: rain on windward rise, lee dry, convergence scan.
#[test]
fn t18_sweep_line_shadow_and_convergence() {
    let wind: Wind = DEFAULT_WIND;
    assert_eq!(wind.dir, WindDir::West);
    let n = 64usize;
    let mut elev = vec![10i16; n];
    for x in 24..28 {
        elev[x] = 10 + (x - 23) as i16 * 15; // rising 25..70 dm
    }
    for x in 28..32 {
        elev[x] = 70 - (x - 27) as i16 * 15; // falling 70..25 dm
    }
    let sea = vec![false; n];
    let mut sh = vec![0i8; n];
    let scanned = climate::sweep_line(&elev, &sea, None, &mut sh, &wind);
    assert_eq!(scanned as usize, n);
    assert!(sh[24..28].iter().any(|&v| v > 0), "windward must have rain: {:?}", &sh[24..28]);
    assert!(sh[28..32].iter().any(|&v| v < 0), "lee must be dry: {:?}", &sh[28..32]);
    assert!(sh[1..24].iter().all(|&v| v == 0));
    // edit locality: raise one cell near the line start, rescan with old shadow.
    // NOTE: draft sweep_line scans from 0 and stops after CONVERGE_RUNS equal cells;
    // an edit far from 0 makes it stop on the unchanged prefix (documented gap:
    // partial rescan from x0-1 needs (vapor, prev) state, absent from the signature).
    let mut elev2 = elev.clone();
    elev2[2] += 40;
    let mut full = vec![0i8; n];
    climate::sweep_line(&elev2, &sea, None, &mut full, &wind);
    let mut partial = sh.clone();
    let sc = climate::sweep_line(&elev2, &sea, Some(&sh), &mut partial, &wind);
    assert!(sc as usize <= n);
    assert!((sc as usize) < n, "expected early convergence stop, got {sc}");
    // scanned prefix is identical to a full rescan
    assert_eq!(&partial[..sc as usize], &full[..sc as usize]);
    // GAP: CONVERGE_RUNS=8 compares only shadow outputs; equal outputs for 8
    // cells do not imply equal internal vapor state, so the remainder can
    // diverge from a full rescan (small upstream bump -> vapor differs -> rain
    // on the far ridge differs). Documented in README / INBOX.
    assert_ne!(partial, full, "expected the documented convergence gap to manifest");
    // a full rescan (old = None) is deterministic and is the reference
    let mut full2 = vec![0i8; n];
    climate::sweep_line(&elev2, &sea, None, &mut full2, &wind);
    assert_eq!(full2, full);
    // full rescan on unchanged input is idempotent
    let mut again = vec![0i8; n];
    climate::sweep_line(&elev, &sea, None, &mut again, &wind);
    assert_eq!(again, sh);
}

// 19. coast / water biome rules hold on generated map.
#[test]
fn t19_coast_biome_consistency() {
    let wm = make_world(512, Style::Continent, 135, 1);
    let w = wm.w as usize;
    let h = wm.h as usize;
    let is_sea = |i: usize| wm.water[i] > 0 && wm.flags[i] & (FLAG_FRESH | FLAG_BRACKISH) == 0;
    let mut checked = 0;
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let b = wm.biome[i];
            if b == biomes::DEEP_SEA {
                assert!(wm.water[i] >= 40);
                assert!(is_sea(i));
                checked += 1;
            } else if b == biomes::SHALLOW_SEA {
                // sea + brackish river mouths (estuary -> ShallowSea + BRACKISH)
                assert!(wm.water[i] > 0 && wm.flags[i] & FLAG_FRESH == 0);
                checked += 1;
            } else if b == biomes::REEF {
                // rule uses jittered temp (|jitter| <= 3 °C)
                assert!(is_sea(i) && wm.water[i] <= 12 && wm.temp[i] >= 19);
                checked += 1;
            } else if b == biomes::BEACH {
                // either a real beach candidate (land, rock <= 8, adjacent sea,
                // jittered temp >= 4) or a transition-borrowed neighbour of one
                let mut adj_sea = false;
                let mut adj_beach = false;
                for (dx, dy) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx >= 0 && ny >= 0 && nx < w as i32 && ny < h as i32 {
                        let ni = ny as usize * w + nx as usize;
                        if is_sea(ni) {
                            adj_sea = true;
                        }
                        if wm.biome[ni] == biomes::BEACH {
                            adj_beach = true;
                        }
                    }
                }
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;
                        if nx >= 0 && ny >= 0 && nx < w as i32 && ny < h as i32 {
                            let ni = ny as usize * w + nx as usize;
                            if wm.biome[ni] == biomes::BEACH {
                                adj_beach = true;
                            }
                        }
                    }
                }
                let direct = wm.water[i] == 0 && wm.rock[i] <= 8 && wm.temp[i] >= 1 && adj_sea;
                assert!(direct || adj_beach, "beach i=({x},{y}) rock={} temp={} adj_sea={adj_sea} adj_beach={adj_beach}", wm.rock[i], wm.temp[i]);
                checked += 1;
            }
        }
    }
    assert!(checked > 100, "expected many coast cells, got {checked}");
}

// 20. rehydro_full: dam a Trunk+ river -> more water/lakes; restore -> byte-equal.
#[test]
fn t20_rehydro_dam_and_restore() {
    let base = make_world(1024, Style::Watershed, 3271, 1);
    let w = base.w as usize;
    let h = base.h as usize;
    let mut chosen: Option<(usize, Vec<usize>)> = None;
    let mut wm = base.clone();
    for i in 0..base.n() {
        if !(base.water[i] > 0
            && base.flags[i] & FLAG_FRESH != 0
            && river_class(base.flow_dir[i], base.gen_t) >= RiverClass::Trunk)
        {
            continue;
        }
        let (dx, dy) = DIR8[(base.flow_dir[i] >> 5) as usize];
        let (px, py) = (-dy, dx);
        let x = (i % w) as i32;
        let y = (i / w) as i32;
        let mut cells = vec![i];
        for k in [-1i32, 1] {
            let nx = x + px * k;
            let ny = y + py * k;
            if nx >= 0 && ny >= 0 && nx < w as i32 && ny < h as i32 {
                cells.push(ny as usize * w + nx as usize);
            }
        }
        if cells.len() < 3 {
            continue;
        }
        wm = base.clone();
        for &c in &cells {
            wm.rock[c] += 80; // +8 m cross-section dam
        }
        let _ = rehydro_full(&mut wm, 1);
        let grew = wm.stats.fresh_cells > base.stats.fresh_cells
            || wm.stats.lake_cells > base.stats.lake_cells
            || wm.stats.pond_cells > base.stats.pond_cells;
        if grew {
            chosen = Some((i, cells));
            break;
        }
    }
    let (dam, cells) = chosen.expect("no dam site formed pond/lake");
    let _ = dam;
    let rep = validate::check(&wm);
    assert!(rep.ok(), "rehydro world violates invariants: {:?}", rep.checks);
    // restore rock -> rehydro must reproduce the original world byte-for-byte
    for &c in &cells {
        wm.rock[c] -= 80;
    }
    let _ = rehydro_full(&mut wm, 1);
    assert_eq!(wm.water, base.water);
    assert_eq!(wm.flow_dir, base.flow_dir);
    assert_eq!(wm.flags, base.flags);
    assert_eq!(wm.elev, base.elev);
    assert_eq!(wm.biome, base.biome);
    assert_eq!(wm.header.content_hash, base.header.content_hash);
}

// 21. content_hash / world_hash stability (golden value for 512² Continent seed 135).
#[test]
fn t21_hash_golden_and_stability() {
    let wm = make_world(512, Style::Continent, 135, 1);
    let h = hex16(&wm.header.content_hash);
    let w = hex16(&wm.world_hash);
    // Golden values captured from the reference build (gen_version=1, std-only prototype).
    assert_eq!(h, "cc465ccd88bad27c119013de7df02a89", "content_hash changed");
    assert_eq!(w, "8e210f8bf30e3da30dd3fa8d69c95601", "world_hash changed");
    // determinism across a second run
    let wm2 = make_world(512, Style::Continent, 135, 1);
    assert_eq!(hex16(&wm2.header.content_hash), h);
    // content_hash != world_hash (different domain tags), both non-zero
    assert_ne!(wm.header.content_hash, wm.world_hash);
    assert_ne!(wm.header.content_hash, [0u8; 16]);
    // header.content_hash matches recomputation from columns
    let mut hh = crate::hash::Hasher128::new();
    hh.write_u32(1); // GEN_VERSION
    hh.write_u32(wm.gen_t);
    hh.write_u8(wm.header.wind_dir);
    hh.write_u8(wm.header.style);
    hh.write_u32(wm.header.reject_attempt);
    hh.write_u32(wm.header.size);
    hh.write_u32(wm.header.land_permille as u32);
    hash_columns(&mut hh, &wm);
    assert_eq!(hh.finish(), wm.header.content_hash);
}

// 22. small boundary sizes run and satisfy invariants.
#[test]
fn t22_boundary_small_sizes() {
    for &size in &[64u32, 128, 256] {
        for &style in &[Style::Continent, Style::Atoll] {
            let wm = make_world(size, style, 7, 1);
            assert_eq!(wm.n(), (size * size) as usize);
            let rep = validate::check(&wm);
            assert!(rep.ok(), "size {size} {style:?}: {:?}", rep.checks);
            assert_eq!(wm.stats.biome_cells.iter().sum::<u32>() as usize, wm.n());
        }
    }
    // non-multiple-of-8 size must be rejected by step 0
    let r = std::panic::catch_unwind(|| {
        make_world(100, Style::Continent, 1, 1);
    });
    assert!(r.is_err(), "size not multiple of 8 must panic in validate");
}

// 23. memory: hot layer is exactly 16 B/cell (4/16/64 MiB for 512/1024/2048).
#[test]
fn t23_memory_hot_bytes_exact() {
    assert_eq!(512u64 * 512 * 16, 4 * 1024 * 1024);
    assert_eq!(1024u64 * 1024 * 16, 16 * 1024 * 1024);
    assert_eq!(2048u64 * 2048 * 16, 64 * 1024 * 1024);
    let wm = make_world(512, Style::Continent, 135, 1);
    assert_eq!(wm.hot_bytes(), 4 * 1024 * 1024);
    assert_eq!(wm.stats.hot_bytes, 4 * 1024 * 1024);
    // generation temp peak should stay within the 20 B/cell budget
    assert!(wm.stats.temp_peak_bytes <= wm.n() * 20, "temp peak {} > 20 B/cell", wm.stats.temp_peak_bytes);
    // climate grid size: 128² for 512², 256² for 1024²
    assert_eq!(wm.climate.c, 128);
    assert_eq!(wm.climate.cell_shift, 4);
    let wm2 = make_world(1024, Style::Watershed, 3271, 1);
    assert_eq!(wm2.climate.c, 256);
    assert_eq!(wm2.climate.cell_shift, 4);
}

// 24. region naming + sites determinism.
#[test]
fn t24_sites_and_regions() {
    let wm = make_world(512, Style::Continent, 135, 1);
    assert_eq!(wm.regions.len(), 8 * 8);
    assert_eq!(wm.regions[0].name, crate::steps_final::region_name(StageSeeds::derive(135).get(StageSlot::Sites), 0));
    assert!(!wm.regions[0].name.is_empty());
    assert_eq!(wm.sites.len(), SITE_TOP_K);
    for s in &wm.sites {
        assert_eq!(wm.water[s.cell as usize], 0, "site must be on land");
        assert!(s.biome <= 25);
    }
    for w in wm.sites.windows(2) {
        assert!(w[0].score >= w[1].score);
    }
}

// 25. optional steps: disabling sites/prewarm only changes their outputs, not terrain hash.
#[test]
fn t25_optional_steps_and_hash_scope() {
    let a = make_world(512, Style::Continent, 135, 1);
    let b = run_pipeline(&GenParams {
        size: 512,
        seed: 135,
        style: Style::Continent,
        threads: 1,
        enable_sites: false,
        enable_prewarm: false,
        ..GenParams::default()
    });
    assert!(b.sites.is_empty());
    assert!(b.regions.is_empty());
    assert_eq!(a.stats.hot_bytes, b.stats.hot_bytes);
    // prewarm modifies veg, so with prewarm off the hash differs only via veg; water/biome identical
    assert_eq!(a.biome, b.biome);
    assert_eq!(a.water, b.water);
    assert_eq!(a.flow_dir, b.flow_dir);
    assert_eq!(a.header.content_hash == b.header.content_hash, a.veg == b.veg);
}

// 26. stage seeds: each step's sub-seed is independent; GEN_VERSION/header fields enter hash.
#[test]
fn t26_header_and_stage_slots() {
    let wm = make_world(512, Style::Continent, 135, 1);
    assert_eq!(wm.header.gen_version, 1);
    assert_eq!(wm.header.size, 512);
    assert_eq!(wm.header.style, Style::Continent.id());
    assert_eq!(wm.header.land_permille, 520);
    assert_eq!(wm.header.seed, 135);
    assert_ne!(wm.header.data_hash, 0);
    assert_eq!(wm.gen_t, (wm.stats.land_surface_cells / 300).clamp(64, 4096));
    // 1024² watershed: T = clamp(land/300, 64, 4096)
    let wm2 = make_world(1024, Style::Watershed, 3271, 1);
    assert_eq!(wm2.gen_t, (wm2.stats.land_surface_cells / 300).clamp(64, 4096));
    assert!(wm2.gen_t > 1000 && wm2.gen_t < 4096);
}
