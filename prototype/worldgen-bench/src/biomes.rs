//! 26 biome rules (16 land + 10 water/ice/wetland), "later wins" semantics
//! (priority ascending, no early break; priority=0 `rocky_wasteland` fallback first).
//! Owner: draft 03 §4.10 / D-07 / M-02; prototype mirrors the table 1:1.
#![forbid(unsafe_code)]

use crate::hot::BIOME_COUNT;

// BiomeId = priority / 10 (0..=25)
pub const ROCKY_WASTELAND: u8 = 0;
pub const MEADOW: u8 = 1;
pub const GRASSLAND: u8 = 2;
pub const SAVANNA: u8 = 3;
pub const BADLANDS: u8 = 4;
pub const DESERT: u8 = 5;
pub const GROVE: u8 = 6;
pub const FOREST: u8 = 7;
pub const RAINFOREST: u8 = 8;
pub const PINE: u8 = 9;
pub const TUNDRA: u8 = 10;
pub const BEACH: u8 = 11;
pub const PLATEAU: u8 = 12;
pub const MOUNTAIN: u8 = 13;
pub const ALPINE: u8 = 14;
pub const VOLCANO: u8 = 15;
pub const SHALLOW_SEA: u8 = 16;
pub const DEEP_SEA: u8 = 17;
pub const REEF: u8 = 18;
pub const STREAM: u8 = 19;
pub const RIVER: u8 = 20;
pub const FALLS: u8 = 21;
pub const POND: u8 = 22;
pub const LAKE: u8 = 23;
pub const ICE: u8 = 24;
pub const SWAMP: u8 = 25;

pub const BIOME_KEYS: [&str; BIOME_COUNT] = [
    "rocky_wasteland",
    "meadow",
    "grassland",
    "savanna",
    "badlands",
    "desert",
    "grove",
    "forest",
    "rainforest",
    "pine",
    "tundra",
    "beach",
    "plateau",
    "mountain",
    "alpine",
    "volcano",
    "shallow_sea",
    "deep_sea",
    "reef",
    "stream",
    "river",
    "falls",
    "pond",
    "lake",
    "ice",
    "swamp",
];

/// Rule metadata: priority = idx * 10, biome id = idx (26 rules, ascending priority).
pub const RULE_KEYS: [&str; BIOME_COUNT] = BIOME_KEYS;
pub const RULE_PRIORITIES: [u16; BIOME_COUNT] = [
    0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160, 170, 180, 190, 200,
    210, 220, 230, 240, 250,
];

/// 16 land rules (priority 0–150) + 10 water/ice/wetland rules (160–250).
pub const LAND_RULE_COUNT: usize = 16;

#[inline]
pub fn is_water_biome(b: u8) -> bool {
    (SHALLOW_SEA..=ICE).contains(&b)
}
#[inline]
pub fn is_land_biome(b: u8) -> bool {
    b <= VOLCANO || b == SWAMP
}

/// tree_density_permille (draft 03 §4.12) — 0 for water/ice.
pub const TREE_DENSITY_PERMILLE: [u16; BIOME_COUNT] = [
    10,  // rocky_wasteland
    50,  // meadow
    50,  // grassland
    70,  // savanna
    5,   // badlands
    5,   // desert
    220, // grove
    320, // forest
    450, // rainforest
    360, // pine
    30,  // tundra
    10,  // beach
    90,  // plateau
    20,  // mountain
    0,   // alpine
    0,   // volcano
    0,   // shallow_sea
    0,   // deep_sea
    0,   // reef
    0,   // stream
    0,   // river
    0,   // falls
    0,   // pond
    0,   // lake
    0,   // ice
    150, // swamp
];

/// `veg = clamp(moist*0.6 + veg_bonus, 0, 255)` (draft 03 §4.12).
pub const VEG_BONUS: [i32; BIOME_COUNT] = [
    0,   // rocky_wasteland
    40,  // meadow
    40,  // grassland
    20,  // savanna
    0,   // badlands
    0,   // desert
    30,  // grove
    40,  // forest
    60,  // rainforest
    30,  // pine
    10,  // tundra
    0,   // beach
    10,  // plateau
    0,   // mountain
    0,   // alpine
    0,   // volcano
    0,   // shallow_sea
    0,   // deep_sea
    0,   // reef
    0,   // stream
    0,   // river
    0,   // falls
    0,   // pond
    0,   // lake
    0,   // ice
    50,  // swamp
];

/// Derived soil/fertility bonus (prototype only; cold/derived cache, not in hot layer).
pub const SOIL_BONUS: [i32; BIOME_COUNT] = [
    5,  // rocky_wasteland
    35, // meadow
    30, // grassland
    15, // savanna
    5,  // badlands
    0,  // desert
    30, // grove
    40, // forest
    50, // rainforest
    30, // pine
    10, // tundra
    0,  // beach
    10, // plateau
    5,  // mountain
    0,  // alpine
    5,  // volcano
    0,  // shallow_sea
    0,  // deep_sea
    0,  // reef
    0,  // stream
    0,  // river
    0,  // falls
    0,  // pond
    0,  // lake
    0,  // ice
    45, // swamp
];

/// Habitability base for settlement site pre-scoring (step 16; prototype heuristic).
pub const HABITABILITY: [u16; BIOME_COUNT] = [
    10,  // rocky_wasteland
    70,  // meadow
    75,  // grassland
    55,  // savanna
    20,  // badlands
    5,   // desert
    55,  // grove
    60,  // forest
    40,  // rainforest
    40,  // pine
    15,  // tundra
    35,  // beach
    35,  // plateau
    20,  // mountain
    5,   // alpine
    5,   // volcano
    0,   // shallow_sea
    0,   // deep_sea
    0,   // reef
    0,   // stream
    0,   // river
    0,   // falls
    0,   // pond
    0,   // lake
    0,   // ice
    35,  // swamp
];

/// Cached per-cell feature bundle consumed by `classify_biome` (draft 03 §4.10).
#[derive(Clone, Copy, Debug, Default)]
pub struct CellFeatures {
    pub temp: i8,
    pub moist: u8,
    pub elev: i16,
    pub relief8: i16,
    pub water: u8,
    pub flags: u8,
    pub state: u8,
    pub tag: u8,
    pub is_land: bool,
    pub is_sea: bool,
    pub is_fresh: bool,
    pub is_brackish: bool,
    pub adj_land8: u8,
    pub adj_fresh8: u8,
    pub global_peak: bool,
}

/// Rule evaluation by priority index (0..25). Rule 0 is `Always`.
/// `priority` ascending, NO early break — later matches overwrite earlier ones.
#[inline]
pub fn eval_rule(idx: usize, f: &CellFeatures) -> bool {
    let land = f.is_land;
    let temp = f.temp as i32;
    let moist = f.moist as i32;
    let elev = f.elev as i32;
    let water = f.water as i32;
    let width = (f.tag >> 6) as u8;
    let lake_tag = f.tag & 0b0000_0001 != 0;
    let falls_tag = f.tag & 0b0000_0010 != 0;
    let beach_cand = f.tag & 0b0000_1000 != 0;
    let ice_present = ((f.state >> 2) & 0b11) >= 1;
    let fresh = f.is_fresh;
    match idx {
        0 => true, // rocky_wasteland: Always (unconditional fallback, priority 0)
        1 => land && temp >= -4 && moist >= 60,                     // meadow
        2 => land && (110..160).contains(&moist),                   // grassland
        3 => land && temp >= 20 && (60..110).contains(&moist),      // savanna
        4 => land && moist < 60 && (12..24).contains(&temp),        // badlands
        5 => land && moist < 40 && temp >= 24,                      // desert
        6 => land && temp >= 8 && (100..150).contains(&moist),      // grove
        7 => land && temp >= 8 && moist >= 150,                     // forest
        8 => land && temp >= 22 && moist >= 200,                    // rainforest
        9 => land && temp <= 6 && moist >= 140,                     // pine
        10 => land && temp <= -4,                                   // tundra
        11 => land && beach_cand && temp >= 4,                      // beach
        12 => land && elev >= 350 && (f.relief8 as i32) < 30,       // plateau
        13 => land && (elev >= 600 || (elev >= 350 && f.relief8 >= 60)), // mountain
        14 => land && (elev >= 1000 || (temp <= -8 && elev >= 700)),     // alpine
        15 => land && f.global_peak && elev >= 1000,                // volcano
        16 => water > 0 && !fresh,                                  // shallow_sea (sea + brackish)
        17 => f.is_sea && water >= 40,                              // deep_sea
        18 => f.is_sea && water <= 12 && temp >= 22 && f.adj_land8 >= 1, // reef
        19 => fresh && width == 1,                                  // stream
        20 => fresh && width >= 2,                                  // river
        21 => fresh && falls_tag,                                   // falls
        22 => {
            // pond: fresh, width 0, not lake, not falls
            fresh && water > 0 && width == 0 && !lake_tag && !falls_tag
        }
        23 => fresh && lake_tag,                                    // lake
        24 => water > 0 && ice_present,                             // ice
        25 => {
            // swamp
            land && f.adj_fresh8 >= 1 && temp >= 20 && moist >= 200 && elev <= 40
        }
        _ => false,
    }
}

/// `classify_biome`: priority ascending, hit writes and continues (later wins).
/// `rules[0]` must be the unconditional priority-0 fallback.
pub fn classify_biome(f: &CellFeatures) -> u8 {
    let mut out = 0u8;
    for i in 1..BIOME_COUNT {
        if eval_rule(i, f) {
            out = i as u8;
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct RuleValidation {
    pub ok: bool,
    pub errors: Vec<String>,
    pub land_rules: usize,
    pub water_rules: usize,
}

/// Static `biomes.ron` validation (prototype: compile-time rule table).
pub fn validate_rules() -> RuleValidation {
    let mut errors = Vec::new();
    let mut seen = [false; 256];
    let mut fallback_count = 0;
    for i in 0..BIOME_COUNT {
        let p = RULE_PRIORITIES[i];
        if p != (i as u16) * 10 {
            errors.push(format!("rule {i} priority {p} != {}", i * 10));
        }
        if p == 0 {
            fallback_count += 1;
            if !eval_rule(0, &CellFeatures::default()) {
                errors.push("priority=0 rule is not Always".into());
            }
        }
        if (i as u8) < 26 {
            seen[i] = true;
        }
    }
    if fallback_count != 1 {
        errors.push(format!("fallback count {fallback_count} != 1"));
    }
    if seen.iter().filter(|&&b| b).count() != BIOME_COUNT {
        errors.push("biome ids not 0..25".into());
    }
    let land_rules = RULE_PRIORITIES.iter().filter(|&&p| p < 160).count();
    let water_rules = RULE_PRIORITIES.iter().filter(|&&p| p >= 160).count();
    if land_rules != LAND_RULE_COUNT || water_rules != BIOME_COUNT - LAND_RULE_COUNT {
        errors.push(format!("land/water split {land_rules}/{water_rules}"));
    }
    RuleValidation {
        ok: errors.is_empty(),
        errors,
        land_rules,
        water_rules,
    }
}
