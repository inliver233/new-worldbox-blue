//! 数据驱动内容表（内置结构，零依赖）：群系、物种与决策规则。
//!
//! 设计参考：`research-content-creature-rules.md` §2.2/§3.1（CreatureDef 子集、RuleDef 五元组）；
//! `research-worldgen-climate-gridphysics.md` §3.5（有序群系规则表）。
//! 原型不引入 RON/serde，规则以静态结构表内置；字段与语义按契约子集冻结，便于后续迁移。

use crate::cell::*;

#[derive(Clone, Copy, Debug)]
pub struct BiomeDef {
    pub id: u8,
    pub name: &'static str,
    pub grass_cap: u8,  // veg 上限（0=非陆地）
    pub tree_cap: u8,   // tree 上限（米）
    pub walk_cost: u16, // 4 邻域单步代价；0=不可通行
}

/// 群系表（13 个演示群系；v0.1 共 26 个，ID 为演示内部子集映射）。
pub const BIOMES: [BiomeDef; 13] = [
    BiomeDef {
        id: B_DEEP_SEA,
        name: "deep_sea",
        grass_cap: 0,
        tree_cap: 0,
        walk_cost: 0,
    },
    BiomeDef {
        id: B_SHALLOW_SEA,
        name: "shallow_sea",
        grass_cap: 0,
        tree_cap: 0,
        walk_cost: 0,
    },
    BiomeDef {
        id: B_LAKE,
        name: "lake",
        grass_cap: 0,
        tree_cap: 0,
        walk_cost: 0,
    },
    BiomeDef {
        id: B_BEACH,
        name: "beach",
        grass_cap: 30,
        tree_cap: 0,
        walk_cost: 11,
    },
    BiomeDef {
        id: B_GRASSLAND,
        name: "grassland",
        grass_cap: 180,
        tree_cap: 1,
        walk_cost: 10,
    },
    BiomeDef {
        id: B_SAVANNA,
        name: "savanna",
        grass_cap: 130,
        tree_cap: 1,
        walk_cost: 10,
    },
    BiomeDef {
        id: B_DESERT,
        name: "desert",
        grass_cap: 12,
        tree_cap: 0,
        walk_cost: 12,
    },
    BiomeDef {
        id: B_FOREST,
        name: "forest",
        grass_cap: 220,
        tree_cap: 12,
        walk_cost: 12,
    },
    BiomeDef {
        id: B_PINE_FOREST,
        name: "pine_forest",
        grass_cap: 170,
        tree_cap: 12,
        walk_cost: 11,
    },
    BiomeDef {
        id: B_SWAMP,
        name: "swamp",
        grass_cap: 160,
        tree_cap: 6,
        walk_cost: 15,
    },
    BiomeDef {
        id: B_TUNDRA,
        name: "tundra",
        grass_cap: 50,
        tree_cap: 1,
        walk_cost: 11,
    },
    BiomeDef {
        id: B_MOUNTAIN,
        name: "mountain",
        grass_cap: 40,
        tree_cap: 0,
        walk_cost: 18,
    },
    BiomeDef {
        id: B_ALPINE,
        name: "alpine",
        grass_cap: 12,
        tree_cap: 0,
        walk_cost: 22,
    },
];

#[inline]
pub fn biome_def(biome: u8) -> &'static BiomeDef {
    &BIOMES[biome as usize]
}

#[inline]
pub fn walk_cost(biome: u8) -> u16 {
    BIOMES[biome as usize].walk_cost
}

/// 世界生成群系表：有序阈值规则（对应 research-worldgen §3.5 的“有序规则表”；演示只保留 9 条陆地规则）。
/// 输入 `elev` 分米、`temp` °C、`moist` 0..255；返回陆地 BiomeId。第一条命中即停。
pub fn classify_land(elev: i16, temp: i8, moist: u8) -> u8 {
    if elev > 2600 && temp < 3 {
        B_ALPINE
    } else if elev > 2000 {
        B_MOUNTAIN
    } else if temp <= -3 {
        B_TUNDRA
    } else if elev <= 65 && temp >= 8 {
        B_BEACH
    } else if moist >= 178 && temp >= 8 {
        if elev < 350 { B_SWAMP } else { B_FOREST }
    } else if temp < 8 {
        if moist >= 70 { B_PINE_FOREST } else { B_TUNDRA }
    } else if moist >= 132 {
        B_FOREST
    } else if moist < 55 {
        if temp >= 12 { B_DESERT } else { B_TUNDRA }
    } else if temp >= 21 && moist < 112 {
        B_SAVANNA
    } else if moist >= 88 {
        B_GRASSLAND
    } else {
        B_SAVANNA
    }
}

// ---------------------------------------------------------------------------
// 物种定义（CreatureDef 子集）
// ---------------------------------------------------------------------------

pub const SP_DEER: usize = 0;
pub const SP_WOLF: usize = 1;
pub const SP_HUMAN: usize = 2;
pub const SPECIES_COUNT: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diet {
    Herbivore,
    Carnivore,
    Omnivore,
}

#[derive(Clone, Copy, Debug)]
pub struct SpeciesDef {
    pub id: &'static str,
    pub name: &'static str,
    pub diet: Diet,
    pub max_hp: i32,
    pub attack: i32,
    pub attack_cd: u16,
    pub hunger_rate: u16, // Q12/tick，0..4096 饥饿度
    pub energy_rate: u16, // Q12/tick
    pub energy_rest: u16, // 休息每 tick 恢复
    pub move_energy: u16, // 每次移动消耗
    pub attack_energy_gain: u16,
    pub graze_veg_take: u8, // 一次采食最多吃掉的 veg
    pub graze_hunger_gain_per_veg: u16,
    pub meat_hunger_gain: u16,
    pub stock_meal_hunger_gain: u16,
    pub think_variant: u8, // PERCEPTION/PLANNING FreqSpec variant（period 2/3/4）
    pub sight: u8,         // 感知半径（格）
    pub forage_radius: u8, // 草食动物找草半径（格）
    pub flee_radius: u8,   // 捕食者进入该半径触发逃跑
    pub adult_age: u32,    // tick
    pub lifespan: u32,     // tick（原型未启用自然老死）
    pub birth_cd: u16,     // 产后冷却 tick
    pub birth_chance_pm: u32, // 千分比（每次 ECOLOGY 到期检查）
    pub birth_energy_min: u16,
    pub birth_hunger_max: u16,
    pub birth_energy_cost: u16,
    pub pop_cap: u32,
    pub prey_mask: u8, // 本物种捕食的物种位掩码
    pub is_predator: bool,
    pub is_human: bool,
    pub is_herbivore: bool,
}

pub const SPECIES: [SpeciesDef; SPECIES_COUNT] = [
    SpeciesDef {
        id: "deer",
        name: "鹿",
        diet: Diet::Herbivore,
        max_hp: 80,
        attack: 0,
        attack_cd: 0,
        hunger_rate: 2,
        energy_rate: 1,
        energy_rest: 6,
        move_energy: 1,
        attack_energy_gain: 0,
        graze_veg_take: 110,
        graze_hunger_gain_per_veg: 10,
        meat_hunger_gain: 0,
        stock_meal_hunger_gain: 0,
        think_variant: 1, // period 3
        sight: 6,
        forage_radius: 4,
        flee_radius: 7,
        adult_age: 200,
        lifespan: 6000,
        birth_cd: 240,
        birth_chance_pm: 95,
        birth_energy_min: 1850,
        birth_hunger_max: 1500,
        birth_energy_cost: 450,
        pop_cap: 420,
        prey_mask: 0,
        is_predator: false,
        is_human: false,
        is_herbivore: true,
    },
    SpeciesDef {
        id: "wolf",
        name: "狼",
        diet: Diet::Carnivore,
        max_hp: 95,
        attack: 34,
        attack_cd: 5,
        hunger_rate: 3,
        energy_rate: 1,
        energy_rest: 7,
        move_energy: 1,
        attack_energy_gain: 150,
        graze_veg_take: 0,
        graze_hunger_gain_per_veg: 0,
        meat_hunger_gain: 1450,
        stock_meal_hunger_gain: 0,
        think_variant: 0, // period 2
        sight: 9,
        forage_radius: 0,
        flee_radius: 0,
        adult_age: 220,
        lifespan: 6000,
        birth_cd: 320,
        birth_chance_pm: 42,
        birth_energy_min: 1950,
        birth_hunger_max: 1350,
        birth_energy_cost: 550,
        pop_cap: 72,
        prey_mask: 1 << SP_DEER,
        is_predator: true,
        is_human: false,
        is_herbivore: false,
    },
    SpeciesDef {
        id: "human",
        name: "人类",
        diet: Diet::Omnivore,
        max_hp: 65,
        attack: 0,
        attack_cd: 0,
        hunger_rate: 2,
        energy_rate: 1,
        energy_rest: 6,
        move_energy: 1,
        attack_energy_gain: 0,
        graze_veg_take: 0,
        graze_hunger_gain_per_veg: 0,
        meat_hunger_gain: 0,
        stock_meal_hunger_gain: 1200,
        think_variant: 0, // period 2
        sight: 7,
        forage_radius: 0,
        flee_radius: 0,
        adult_age: 260,
        lifespan: 7000,
        birth_cd: 420,
        birth_chance_pm: 24,
        birth_energy_min: 1950,
        birth_hunger_max: 1150,
        birth_energy_cost: 450,
        pop_cap: 200,
        prey_mask: 0,
        is_predator: false,
        is_human: true,
        is_herbivore: false,
    },
];

// ---------------------------------------------------------------------------
// 决策规则表（RuleDef 的只读条件 + 效用打分简化版）
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Intent {
    None = 0,
    Rest = 1,
    Wander = 2,
    Graze = 3,
    Flee = 4,
    Hunt = 5,
    EatStock = 6,
    Work = 7,
}

impl Intent {
    pub fn from_u8(v: u8) -> Intent {
        match v {
            1 => Intent::Rest,
            2 => Intent::Wander,
            3 => Intent::Graze,
            4 => Intent::Flee,
            5 => Intent::Hunt,
            6 => Intent::EatStock,
            7 => Intent::Work,
            _ => Intent::None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Intent::None => "none",
            Intent::Rest => "rest",
            Intent::Wander => "wander",
            Intent::Graze => "graze",
            Intent::Flee => "flee",
            Intent::Hunt => "hunt",
            Intent::EatStock => "eat_stock",
            Intent::Work => "work",
        }
    }

    pub const fn priority(self) -> u8 {
        match self {
            Intent::Flee => 200,
            Intent::Hunt => 150,
            Intent::Work => 100,
            Intent::EatStock => 100,
            Intent::Graze => 60,
            Intent::Rest => 80,
            Intent::Wander => 10,
            Intent::None => 0,
        }
    }
}

/// 决策规则：`when` 条件（阈值/线索/Job）全满足才可参选；得分 = base + 权重×需求压力/64；最高分胜出。
#[derive(Clone, Copy, Debug)]
pub struct DecisionRule {
    pub id: &'static str,
    pub species: u8,
    pub intent: Intent,
    pub priority: u16,
    pub base: i32,
    pub hunger_w: i32,
    pub energy_w: i32,
    pub min_hunger: u16, // 0=不要求；否则 hunger >= min_hunger
    pub max_energy: u16, // 0=不要求；否则 energy <= max_energy
    pub need_predator: bool,
    pub need_prey: bool,
    pub need_food_cell: bool,
    pub need_job: bool,
    pub need_home_food: bool,
}

pub const RULES: &[DecisionRule] = &[
    // 鹿（食草）
    DecisionRule {
        id: "deer_flee",
        species: SP_DEER as u8,
        intent: Intent::Flee,
        priority: 200,
        base: 5000,
        hunger_w: 0,
        energy_w: 0,
        min_hunger: 0,
        max_energy: 0,
        need_predator: true,
        need_prey: false,
        need_food_cell: false,
        need_job: false,
        need_home_food: false,
    },
    DecisionRule {
        id: "deer_rest",
        species: SP_DEER as u8,
        intent: Intent::Rest,
        priority: 80,
        base: 400,
        hunger_w: 0,
        energy_w: 3,
        min_hunger: 0,
        max_energy: 700,
        need_predator: false,
        need_prey: false,
        need_food_cell: false,
        need_job: false,
        need_home_food: false,
    },
    DecisionRule {
        id: "deer_graze",
        species: SP_DEER as u8,
        intent: Intent::Graze,
        priority: 120,
        base: 100,
        hunger_w: 4,
        energy_w: 0,
        min_hunger: 450,
        max_energy: 0,
        need_predator: false,
        need_prey: false,
        need_food_cell: true,
        need_job: false,
        need_home_food: false,
    },
    DecisionRule {
        id: "deer_wander",
        species: SP_DEER as u8,
        intent: Intent::Wander,
        priority: 10,
        base: 50,
        hunger_w: 0,
        energy_w: 0,
        min_hunger: 0,
        max_energy: 0,
        need_predator: false,
        need_prey: false,
        need_food_cell: false,
        need_job: false,
        need_home_food: false,
    },
    // 狼（食肉）
    DecisionRule {
        id: "wolf_hunt",
        species: SP_WOLF as u8,
        intent: Intent::Hunt,
        priority: 150,
        base: 200,
        hunger_w: 4,
        energy_w: 0,
        min_hunger: 500,
        max_energy: 0,
        need_predator: false,
        need_prey: true,
        need_food_cell: false,
        need_job: false,
        need_home_food: false,
    },
    DecisionRule {
        id: "wolf_rest",
        species: SP_WOLF as u8,
        intent: Intent::Rest,
        priority: 80,
        base: 400,
        hunger_w: 0,
        energy_w: 3,
        min_hunger: 0,
        max_energy: 600,
        need_predator: false,
        need_prey: false,
        need_food_cell: false,
        need_job: false,
        need_home_food: false,
    },
    DecisionRule {
        id: "wolf_wander",
        species: SP_WOLF as u8,
        intent: Intent::Wander,
        priority: 10,
        base: 40,
        hunger_w: 0,
        energy_w: 0,
        min_hunger: 0,
        max_energy: 0,
        need_predator: false,
        need_prey: false,
        need_food_cell: false,
        need_job: false,
        need_home_food: false,
    },
    // 人类（部落）
    DecisionRule {
        id: "human_eat_stock",
        species: SP_HUMAN as u8,
        intent: Intent::EatStock,
        priority: 180,
        base: 300,
        hunger_w: 4,
        energy_w: 0,
        min_hunger: 800,
        max_energy: 0,
        need_predator: false,
        need_prey: false,
        need_food_cell: false,
        need_job: false,
        need_home_food: true,
    },
    DecisionRule {
        id: "human_rest",
        species: SP_HUMAN as u8,
        intent: Intent::Rest,
        priority: 90,
        base: 360,
        hunger_w: 0,
        energy_w: 3,
        min_hunger: 0,
        max_energy: 450,
        need_predator: false,
        need_prey: false,
        need_food_cell: false,
        need_job: false,
        need_home_food: false,
    },
    DecisionRule {
        id: "human_work",
        species: SP_HUMAN as u8,
        intent: Intent::Work,
        priority: 130,
        base: 420,
        hunger_w: 0,
        energy_w: 0,
        min_hunger: 0,
        max_energy: 0,
        need_predator: false,
        need_prey: false,
        need_food_cell: false,
        need_job: true,
        need_home_food: false,
    },
    DecisionRule {
        id: "human_wander",
        species: SP_HUMAN as u8,
        intent: Intent::Wander,
        priority: 10,
        base: 40,
        hunger_w: 0,
        energy_w: 0,
        min_hunger: 0,
        max_energy: 0,
        need_predator: false,
        need_prey: false,
        need_food_cell: false,
        need_job: false,
        need_home_food: false,
    },
];

// ---------------------------------------------------------------------------
// 行为/生态/火/水常量（全部整数；概率用千分比）
// ---------------------------------------------------------------------------

pub const Q12_FULL: u16 = 4096;

pub const EAT_RADIUS: i32 = 4; // 人类在聚落中心 4 格内可进食
pub const HUMAN_INITIAL_FOOD: u32 = 40;
pub const HUMAN_INITIAL_WOOD: u32 = 14;
pub const SETTLEMENT_TARGET_FOOD_BASE: u32 = 24;
pub const SETTLEMENT_TARGET_FOOD_PER_POP_DIV: u32 = 4;
pub const SETTLEMENT_TARGET_WOOD: u32 = 30;
pub const MAX_OPEN_FORAGE_JOBS: u32 = 3;
pub const MAX_OPEN_CHOP_JOBS: u32 = 2;
pub const FORAGE_WORK_TICKS: u16 = 14;
pub const FORAGE_YIELD_FOOD: u32 = 6;
pub const FORAGE_VEG_COST: u8 = 45;
pub const FORAGE_MIN_VEG: u8 = 55;
pub const CHOP_WORK_TICKS: u16 = 18;
pub const CHOP_YIELD_WOOD: u32 = 5;
pub const CHOP_TREE_COST: u8 = 5;
pub const CHOP_MIN_TREE: u8 = 4;
pub const BIRTH_FOOD_COST: u32 = 4;
pub const JOB_CLAIM_MAX_PER_TICK: usize = 8;
pub const JOB_OPEN_TIMEOUT: u64 = 240;
pub const JOB_CLAIM_TIMEOUT: u64 = 160;
pub const JOB_MAX_ATTEMPTS: u8 = 2;

pub const FIRE_TTL: u16 = 32; // 单格火寿命上限（tick）
pub const FIRE_VEG_BURN_PER_TICK: u8 = 2;
pub const FIRE_TREE_BURN_INTERVAL: u16 = 4;
pub const FIRE_SPREAD_BASE_PM: i32 = 13;
pub const FIRE_SPREAD_MAX_PM: i32 = 38;
pub const FIRE_SPREAD_MIN_PM: i32 = 3;
pub const FIRE_WAKE_TICKS: u64 = 2;

pub const TREE_GROW_MIN_VEG: u8 = 70;
pub const SCORCH_RECOVER_ONE_IN: u32 = 32; // 1/32 每次 VEGETATION pass

pub const WATER_FLOW_PERMILLE: u32 = 50; // A-03：2 m/s → p=1/20
pub const WATER_MIN_DEPTH_SOURCE: u8 = 4;
pub const WATER_HEAD_DM: i32 = 15;

pub const MAX_WATER_CHUNKS: usize = 24;

/// 物种数量分配：鹿 5/8、狼 1/8、人类 1/4（总数为 8 的倍数时精确；否则人类吸收余数）。
pub fn initial_counts(total: usize) -> [usize; SPECIES_COUNT] {
    let deer = total * 5 / 8;
    let wolf = total / 8;
    let human = total.saturating_sub(deer + wolf);
    [deer, wolf, human]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_counts_sum_to_total() {
        for total in [0usize, 1, 7, 200, 320, 512, 513] {
            let c = initial_counts(total);
            assert_eq!(c.iter().sum::<usize>(), total);
        }
        assert_eq!(initial_counts(512), [320, 64, 128]);
        assert_eq!(initial_counts(320), [200, 40, 80]);
    }

    #[test]
    fn biome_ids_match_index() {
        for (i, b) in BIOMES.iter().enumerate() {
            assert_eq!(b.id as usize, i);
            assert!(b.id < BIOME_COUNT);
        }
    }

    #[test]
    fn rules_cover_every_species_and_some_rule_matches() {
        assert_eq!(SPECIES.len(), SPECIES_COUNT);
        for sp in 0..SPECIES_COUNT {
            assert!(RULES.iter().any(|r| r.species as usize == sp));
        }
    }
}
