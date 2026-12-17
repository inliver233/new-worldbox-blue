//! 物种目录与表型：`SpeciesPrototype`（20 章 `CreatureDef` 的生态投影，04 §8.5 / D-07 第①层）。
//! 32 个基础物种：4 个植被功能型（PFT）+ 4 个分解者 + 12 个食草 + 7 个捕食 + 5 个杂食。
//! 前 24 个（按本文件顺序）覆盖全部 5 个 guild，供基准的「物种 24」档；32 个为默认档；>32 由变体克隆扩展到 64。

use crate::rng::Rng;
use crate::world::{
    B_BEACH, B_DESERT, B_FOREST, B_GRASSLAND, B_MOUNTAIN, B_PINE, B_SAVANNA, B_TUNDRA, B_WETLAND,
    N_BIOMES,
};

pub const PFT_GRASS: usize = 0;
pub const PFT_SHRUB: usize = 1;
pub const PFT_FOREST: usize = 2;
pub const PFT_WETLAND: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Guild {
    PlantPft,
    Decomposer,
    Herbivore,
    Predator,
    Omnivore,
}

impl Guild {
    pub fn name(self) -> &'static str {
        match self {
            Guild::PlantPft => "pft",
            Guild::Decomposer => "decomposer",
            Guild::Herbivore => "herbivore",
            Guild::Predator => "predator",
            Guild::Omnivore => "omnivore",
        }
    }
    #[inline]
    pub fn is_animal(self) -> bool {
        !matches!(self, Guild::PlantPft)
    }
    /// 是否参与「植物采食」分配（食草 + 杂食）。
    #[inline]
    pub fn eats_plants(self) -> bool {
        matches!(self, Guild::Herbivore | Guild::Omnivore)
    }
    /// 是否参与「捕食」分配（捕食 + 杂食）。
    #[inline]
    pub fn eats_prey(self) -> bool {
        matches!(self, Guild::Predator | Guild::Omnivore)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NicheTag {
    PlantGrass,
    PlantShrub,
    PlantForest,
    PlantWetland,
    SoilMicrobe,
    Saprotroph,
    Detritivore,
    Grazer,
    Browser,
    MixedFeeder,
    PackHunter,
    AmbushPredator,
    AerialPredator,
    RootingOmnivore,
    ApexOmnivore,
    ScavengerOmnivore,
}

impl NicheTag {
    pub fn name(self) -> &'static str {
        match self {
            NicheTag::PlantGrass => "plant_grass",
            NicheTag::PlantShrub => "plant_shrub",
            NicheTag::PlantForest => "plant_forest",
            NicheTag::PlantWetland => "plant_wetland",
            NicheTag::SoilMicrobe => "soil_microbe",
            NicheTag::Saprotroph => "saprotroph",
            NicheTag::Detritivore => "detritivore",
            NicheTag::Grazer => "grazer",
            NicheTag::Browser => "browser",
            NicheTag::MixedFeeder => "mixed_feeder",
            NicheTag::PackHunter => "pack_hunter",
            NicheTag::AmbushPredator => "ambush_predator",
            NicheTag::AerialPredator => "aerial_predator",
            NicheTag::RootingOmnivore => "rooting_omnivore",
            NicheTag::ApexOmnivore => "apex_omnivore",
            NicheTag::ScavengerOmnivore => "scavenger_omnivore",
        }
    }
}

/// 04 §8.5 `GenomeLite`：12 个连续位点（累计偏移，i8）+ 16 位离散特性。
/// 本原型中 `cont` 记录 Auto-Evo 相对基类的累计偏移（只作谱系记录与 clamp 基准），
/// 表型字段（temp_tol 等）为当前值；变异直接施加于表型并在基因带内 clamp。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct GenomeLite {
    pub cont: [i8; 12],
    pub bits: u16,
}

/// 位点索引（与 `mutate_species` 对应）。
pub const LOCUS_BODY: usize = 0;
pub const LOCUS_REPRO: usize = 1;
pub const LOCUS_TEMP_LO: usize = 2;
pub const LOCUS_TEMP_HI: usize = 3;
pub const LOCUS_MOIST_LO: usize = 4;
pub const LOCUS_MOIST_HI: usize = 5;
pub const LOCUS_PREDATION: usize = 6;
pub const LOCUS_DEFENSE: usize = 7;
pub const LOCUS_MOBILITY: usize = 8;
pub const LOCUS_INTAKE: usize = 9;
pub const LOCUS_SENESCENCE: usize = 10;
pub const LOCUS_MAINT: usize = 11;

/// 物种原型（目录 + 当前表型）。食性/生境/体型/繁殖/寿命/移动/耐温/耐旱/掠食/防御/生态位标签齐备。
#[derive(Clone, Debug)]
pub struct SpeciesPrototype {
    pub id: u16,
    pub key: String,
    pub name: String,
    pub guild: Guild,
    pub niche: NicheTag,
    /// 相对体型（1..200；同时决定死亡→碎屑的生物量权重）。
    pub body_size: u16,
    /// 每个 ECOLOGY 步（4 tick）的最大出生率（Q10，1024 = 100%）。
    pub repro_rate_q10: u16,
    /// 寿命（tick；仅档案/派生衰老率，衰老率由 `senescence_q10` 直接驱动）。
    pub lifespan_ticks: u32,
    /// 植物采食中「草/湿生」占比（Q10）；其余为「木本/灌木」采食。
    pub graze_q10: u16,
    /// 食谱中植物份额（Q10；食草=1024，纯捕食=0，杂食介于两者）。
    pub plant_share_q10: u16,
    /// 捕食：`(prey_idx, preference 0..255)`，按物种下标升序。
    pub prey: Vec<(u16, u8)>,
    /// 移动力（Q10；迁移/再定居速率）。
    pub mobility_q10: u16,
    /// 耐温区间（°C，闭区间）。
    pub temp_tol: (i8, i8),
    /// 耐湿区间（0..255）。
    pub moist_tol: (u8, u8),
    /// 耐旱（0..255；= 255 − moist_tol.0 的派生）。
    pub drought_tol: u8,
    /// 捕食需求：每捕食者每步可捕杀的猎物个体数（Q10；Holling II 饱和上限）。
    pub predation_q10: u16,
    /// 搜索/攻击系数（Q10）：`enc = attack × Σ(猎物 × 偏好)`；`sat = enc / (enc + demand)`。
    pub attack_q10: u16,
    /// 防御（Q10；降低被捕获概率）。
    pub defense_q10: u16,
    /// 适生群系位图。
    pub habitat_mask: u16,
    /// 每陆格最大密度（Q8 个体/格，suit=1024 时）。
    pub max_density_q8: u16,
    /// 植物采食需求（Q8 食料单位/个体/步）。
    pub intake_q8: u32,
    /// 分解者摄食率（Q10 质量单位/个体/步）。
    pub decomp_q10: u16,
    /// 维持饱腹阈值（Q10；低于此值负增长）。
    pub maint_q10: u16,
    /// 每步基础衰老死亡率（Q10）。
    pub senescence_q10: u16,
    pub genome: GenomeLite,
    pub generation: u16,
    /// 父物种下标；基础物种为 −1。
    pub parent: i16,
    pub alive: bool,
    /// 是否植被功能型（PFT 不进动物种群数组）。
    pub is_pft: bool,
}

impl SpeciesPrototype {
    #[inline]
    pub fn is_animal(&self) -> bool {
        self.guild.is_animal()
    }
}

const fn m(biomes: &[u8]) -> u16 {
    let mut mask = 0u16;
    let mut i = 0;
    while i < biomes.len() {
        mask |= 1 << biomes[i];
        i += 1;
    }
    mask
}

pub const MASK_ALL_LAND: u16 = m(&[
    B_BEACH, B_DESERT, B_GRASSLAND, B_SAVANNA, B_FOREST, B_PINE, B_TUNDRA, B_WETLAND, B_MOUNTAIN,
]);
pub const MASK_OPEN: u16 = m(&[B_GRASSLAND, B_SAVANNA, B_BEACH]);
pub const MASK_DRY: u16 = m(&[B_DESERT, B_SAVANNA, B_BEACH]);
pub const MASK_WOOD: u16 = m(&[B_FOREST, B_PINE, B_GRASSLAND, B_WETLAND]);
pub const MASK_ALPINE: u16 = m(&[B_MOUNTAIN, B_TUNDRA, B_PINE]);
pub const MASK_WET: u16 = m(&[B_WETLAND, B_FOREST]);

struct Spec {
    key: &'static str,
    name: &'static str,
    guild: Guild,
    niche: NicheTag,
    body_size: u16,
    repro_rate_q10: u16,
    lifespan_ticks: u32,
    graze_q10: u16,
    plant_share_q10: u16,
    prey_keys: &'static [(&'static str, u8)],
    mobility_q10: u16,
    temp_tol: (i8, i8),
    moist_tol: (u8, u8),
    predation_q10: u16,
    attack_q10: u16,
    defense_q10: u16,
    habitat_mask: u16,
    max_density_q8: u16,
    intake_q8: u32,
    decomp_q10: u16,
    maint_q10: u16,
    senescence_q10: u16,
}

const fn pft_spec(
    key: &'static str,
    name: &'static str,
    niche: NicheTag,
    temp_tol: (i8, i8),
    moist_tol: (u8, u8),
    habitat_mask: u16,
    intake_q8: u32,
) -> Spec {
    Spec {
        key,
        name,
        guild: Guild::PlantPft,
        niche,
        body_size: 1,
        repro_rate_q10: 0,
        lifespan_ticks: 0,
        graze_q10: 0,
        plant_share_q10: 0,
        prey_keys: &[],
        mobility_q10: 0,
        temp_tol,
        moist_tol,
        predation_q10: 0,
        attack_q10: 0,
        defense_q10: 0,
        habitat_mask,
        max_density_q8: 0,
        intake_q8,
        decomp_q10: 0,
        maint_q10: 0,
        senescence_q10: 0,
    }
}

/// 基础物种表（顺序即优先级：前 24 个覆盖全部 guild）。
fn base_specs() -> Vec<Spec> {
    vec![
        // ---------- 4 个植被功能型（PFT；对应 pft_mix 的 4 分量） ----------
        pft_spec(
            "pft_grass",
            "草甸禾草",
            NicheTag::PlantGrass,
            (-5, 38),
            (50, 255),
            MASK_ALL_LAND,
            0,
        ),
        pft_spec(
            "pft_shrub",
            "耐旱灌丛",
            NicheTag::PlantShrub,
            (-8, 40),
            (20, 220),
            MASK_ALL_LAND,
            0,
        ),
        pft_spec(
            "pft_forest",
            "乔木林",
            NicheTag::PlantForest,
            (2, 32),
            (110, 255),
            MASK_ALL_LAND,
            0,
        ),
        pft_spec(
            "pft_wetland",
            "湿地植被",
            NicheTag::PlantWetland,
            (2, 36),
            (160, 255),
            MASK_ALL_LAND,
            0,
        ),
        // ---------- 分解者（3 个进前 24，第 4 个在后 8） ----------
        Spec {
            key: "dec_bacteria",
            name: "土壤细菌",
            guild: Guild::Decomposer,
            niche: NicheTag::SoilMicrobe,
            body_size: 1,
            repro_rate_q10: 24,
            lifespan_ticks: 200,
            graze_q10: 0,
            plant_share_q10: 0,
            prey_keys: &[],
            mobility_q10: 20,
            temp_tol: (-5, 40),
            moist_tol: (30, 255),
            predation_q10: 0,
            attack_q10: 0,
            defense_q10: 0,
            habitat_mask: MASK_ALL_LAND,
            max_density_q8: 1200,
            intake_q8: 0,
            decomp_q10: 256,
            maint_q10: 300,
            senescence_q10: 4,
        },
        Spec {
            key: "dec_fungi",
            name: "腐生真菌",
            guild: Guild::Decomposer,
            niche: NicheTag::Saprotroph,
            body_size: 2,
            repro_rate_q10: 16,
            lifespan_ticks: 600,
            graze_q10: 0,
            plant_share_q10: 0,
            prey_keys: &[],
            mobility_q10: 10,
            temp_tol: (0, 32),
            moist_tol: (90, 255),
            predation_q10: 0,
            attack_q10: 0,
            defense_q10: 0,
            habitat_mask: MASK_ALL_LAND,
            max_density_q8: 900,
            intake_q8: 0,
            decomp_q10: 224,
            maint_q10: 300,
            senescence_q10: 3,
        },
        Spec {
            key: "dec_earthworm",
            name: "蚯蚓",
            guild: Guild::Decomposer,
            niche: NicheTag::Detritivore,
            body_size: 3,
            repro_rate_q10: 10,
            lifespan_ticks: 1200,
            graze_q10: 0,
            plant_share_q10: 0,
            prey_keys: &[],
            mobility_q10: 60,
            temp_tol: (4, 30),
            moist_tol: (80, 255),
            predation_q10: 0,
            attack_q10: 0,
            defense_q10: 40,
            habitat_mask: MASK_ALL_LAND,
            max_density_q8: 600,
            intake_q8: 0,
            decomp_q10: 300,
            maint_q10: 320,
            senescence_q10: 2,
        },
        // ---------- 食草（8 个进前 24） ----------
        Spec {
            key: "herb_vole",
            name: "田鼠",
            guild: Guild::Herbivore,
            niche: NicheTag::Grazer,
            body_size: 2,
            repro_rate_q10: 24,
            lifespan_ticks: 800,
            graze_q10: 1024,
            plant_share_q10: 1024,
            prey_keys: &[],
            mobility_q10: 300,
            temp_tol: (-5, 32),
            moist_tol: (60, 255),
            predation_q10: 0,
            attack_q10: 0,
            defense_q10: 50,
            habitat_mask: m(&[B_GRASSLAND, B_SAVANNA, B_FOREST, B_WETLAND, B_BEACH]),
            max_density_q8: 140,
            intake_q8: 200,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 3,
        },
        Spec {
            key: "herb_hare",
            name: "野兔",
            guild: Guild::Herbivore,
            niche: NicheTag::Grazer,
            body_size: 5,
            repro_rate_q10: 18,
            lifespan_ticks: 1200,
            graze_q10: 1024,
            plant_share_q10: 1024,
            prey_keys: &[],
            mobility_q10: 500,
            temp_tol: (-8, 34),
            moist_tol: (40, 255),
            predation_q10: 0,
            attack_q10: 0,
            defense_q10: 100,
            habitat_mask: m(&[B_GRASSLAND, B_SAVANNA, B_BEACH, B_FOREST]),
            max_density_q8: 90,
            intake_q8: 420,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 2,
        },
        Spec {
            key: "herb_jerboa",
            name: "跳鼠",
            guild: Guild::Herbivore,
            niche: NicheTag::Grazer,
            body_size: 2,
            repro_rate_q10: 20,
            lifespan_ticks: 900,
            graze_q10: 1024,
            plant_share_q10: 1024,
            prey_keys: &[],
            mobility_q10: 400,
            temp_tol: (8, 42),
            moist_tol: (0, 100),
            predation_q10: 0,
            attack_q10: 0,
            defense_q10: 40,
            habitat_mask: m(&[B_DESERT, B_BEACH, B_SAVANNA]),
            max_density_q8: 90,
            intake_q8: 200,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 3,
        },
        Spec {
            key: "herb_marmot",
            name: "旱獭",
            guild: Guild::Herbivore,
            niche: NicheTag::Grazer,
            body_size: 8,
            repro_rate_q10: 12,
            lifespan_ticks: 2400,
            graze_q10: 1024,
            plant_share_q10: 1024,
            prey_keys: &[],
            mobility_q10: 200,
            temp_tol: (-6, 22),
            moist_tol: (50, 200),
            predation_q10: 0,
            attack_q10: 0,
            defense_q10: 120,
            habitat_mask: m(&[B_GRASSLAND, B_MOUNTAIN, B_TUNDRA, B_PINE]),
            max_density_q8: 48,
            intake_q8: 600,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 2,
        },
        Spec {
            key: "herb_deer",
            name: "斑鹿",
            guild: Guild::Herbivore,
            niche: NicheTag::MixedFeeder,
            body_size: 22,
            repro_rate_q10: 9,
            lifespan_ticks: 3600,
            graze_q10: 820,
            plant_share_q10: 1024,
            prey_keys: &[],
            mobility_q10: 450,
            temp_tol: (-4, 30),
            moist_tol: (60, 255),
            predation_q10: 0,
            attack_q10: 0,
            defense_q10: 200,
            habitat_mask: m(&[B_FOREST, B_GRASSLAND, B_SAVANNA, B_PINE, B_WETLAND]),
            max_density_q8: 40,
            intake_q8: 1500,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 1,
        },
        Spec {
            key: "herb_sheep",
            name: "绵羊",
            guild: Guild::Herbivore,
            niche: NicheTag::Grazer,
            body_size: 14,
            repro_rate_q10: 11,
            lifespan_ticks: 2800,
            graze_q10: 900,
            plant_share_q10: 1024,
            prey_keys: &[],
            mobility_q10: 250,
            temp_tol: (-2, 30),
            moist_tol: (50, 220),
            predation_q10: 0,
            attack_q10: 0,
            defense_q10: 150,
            habitat_mask: m(&[B_GRASSLAND, B_SAVANNA, B_MOUNTAIN]),
            max_density_q8: 54,
            intake_q8: 900,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 1,
        },
        Spec {
            key: "herb_ibex",
            name: "岩羊",
            guild: Guild::Herbivore,
            niche: NicheTag::Browser,
            body_size: 16,
            repro_rate_q10: 8,
            lifespan_ticks: 3000,
            graze_q10: 820,
            plant_share_q10: 1024,
            prey_keys: &[],
            mobility_q10: 300,
            temp_tol: (-10, 22),
            moist_tol: (30, 180),
            predation_q10: 0,
            attack_q10: 0,
            defense_q10: 220,
            habitat_mask: m(&[B_MOUNTAIN, B_PINE, B_TUNDRA]),
            max_density_q8: 40,
            intake_q8: 1000,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 1,
        },
        Spec {
            key: "herb_bison",
            name: "野牛",
            guild: Guild::Herbivore,
            niche: NicheTag::Grazer,
            body_size: 40,
            repro_rate_q10: 6,
            lifespan_ticks: 4800,
            graze_q10: 1024,
            plant_share_q10: 1024,
            prey_keys: &[],
            mobility_q10: 300,
            temp_tol: (-8, 28),
            moist_tol: (50, 200),
            predation_q10: 0,
            attack_q10: 0,
            defense_q10: 400,
            habitat_mask: m(&[B_GRASSLAND, B_SAVANNA]),
            max_density_q8: 20,
            intake_q8: 2600,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 1,
        },
        // ---------- 捕食（6 个进前 24） ----------
        Spec {
            key: "pred_wolf",
            name: "灰狼",
            guild: Guild::Predator,
            niche: NicheTag::PackHunter,
            body_size: 18,
            repro_rate_q10: 10,
            lifespan_ticks: 3200,
            graze_q10: 0,
            plant_share_q10: 0,
            prey_keys: &[
                ("herb_deer", 200),
                ("herb_sheep", 160),
                ("herb_hare", 120),
                ("herb_bison", 80),
                ("herb_elk", 140),
                ("omni_boar", 100),
            ],
            mobility_q10: 600,
            temp_tol: (-12, 28),
            moist_tol: (40, 230),
            predation_q10: 110,
            attack_q10: 18,
            defense_q10: 0,
            habitat_mask: m(&[
                B_FOREST,
                B_PINE,
                B_TUNDRA,
                B_GRASSLAND,
                B_SAVANNA,
                B_MOUNTAIN,
            ]),
            max_density_q8: 40,
            intake_q8: 0,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 2,
        },
        Spec {
            key: "pred_lynx",
            name: "猞猁",
            guild: Guild::Predator,
            niche: NicheTag::AmbushPredator,
            body_size: 10,
            repro_rate_q10: 10,
            lifespan_ticks: 2800,
            graze_q10: 0,
            plant_share_q10: 0,
            prey_keys: &[
                ("herb_hare", 220),
                ("herb_vole", 160),
                ("herb_marmot", 120),
                ("herb_deer", 60),
            ],
            mobility_q10: 500,
            temp_tol: (-10, 26),
            moist_tol: (50, 230),
            predation_q10: 140,
            attack_q10: 38,
            defense_q10: 0,
            habitat_mask: m(&[B_FOREST, B_PINE, B_TUNDRA, B_MOUNTAIN]),
            max_density_q8: 36,
            intake_q8: 0,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 2,
        },
        Spec {
            key: "pred_fox",
            name: "赤狐",
            guild: Guild::Predator,
            niche: NicheTag::AmbushPredator,
            body_size: 6,
            repro_rate_q10: 14,
            lifespan_ticks: 2000,
            graze_q10: 0,
            plant_share_q10: 0,
            prey_keys: &[
                ("herb_vole", 200),
                ("herb_hare", 140),
                ("herb_jerboa", 120),
                ("herb_marmot", 60),
            ],
            mobility_q10: 550,
            temp_tol: (-10, 34),
            moist_tol: (20, 230),
            predation_q10: 150,
            attack_q10: 42,
            defense_q10: 0,
            habitat_mask: MASK_ALL_LAND,
            max_density_q8: 60,
            intake_q8: 0,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 3,
        },
        Spec {
            key: "pred_eagle",
            name: "金雕",
            guild: Guild::Predator,
            niche: NicheTag::AerialPredator,
            body_size: 5,
            repro_rate_q10: 8,
            lifespan_ticks: 3600,
            graze_q10: 0,
            plant_share_q10: 0,
            prey_keys: &[
                ("herb_hare", 180),
                ("herb_marmot", 160),
                ("herb_vole", 120),
                ("herb_jerboa", 120),
                ("herb_gazelle", 40),
            ],
            mobility_q10: 900,
            temp_tol: (-8, 34),
            moist_tol: (20, 220),
            predation_q10: 110,
            attack_q10: 32,
            defense_q10: 0,
            habitat_mask: m(&[
                B_MOUNTAIN,
                B_GRASSLAND,
                B_SAVANNA,
                B_TUNDRA,
                B_PINE,
                B_DESERT,
            ]),
            max_density_q8: 30,
            intake_q8: 0,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 2,
        },
        Spec {
            key: "pred_snake",
            name: "沙蛇",
            guild: Guild::Predator,
            niche: NicheTag::AmbushPredator,
            body_size: 3,
            repro_rate_q10: 10,
            lifespan_ticks: 2200,
            graze_q10: 0,
            plant_share_q10: 0,
            prey_keys: &[
                ("herb_jerboa", 220),
                ("herb_vole", 160),
                ("herb_hare", 60),
            ],
            mobility_q10: 200,
            temp_tol: (10, 40),
            moist_tol: (0, 160),
            predation_q10: 130,
            attack_q10: 36,
            defense_q10: 0,
            habitat_mask: m(&[B_DESERT, B_SAVANNA, B_GRASSLAND, B_BEACH]),
            max_density_q8: 60,
            intake_q8: 0,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 3,
        },
        Spec {
            key: "pred_weasel",
            name: "鼬",
            guild: Guild::Predator,
            niche: NicheTag::AmbushPredator,
            body_size: 2,
            repro_rate_q10: 16,
            lifespan_ticks: 1400,
            graze_q10: 0,
            plant_share_q10: 0,
            prey_keys: &[
                ("herb_vole", 240),
                ("herb_jerboa", 100),
                ("herb_hare", 60),
            ],
            mobility_q10: 450,
            temp_tol: (-6, 30),
            moist_tol: (40, 255),
            predation_q10: 150,
            attack_q10: 42,
            defense_q10: 0,
            habitat_mask: m(&[
                B_GRASSLAND,
                B_FOREST,
                B_WETLAND,
                B_BEACH,
                B_SAVANNA,
                B_PINE,
            ]),
            max_density_q8: 80,
            intake_q8: 0,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 4,
        },
        // ---------- 杂食（3 个进前 24） ----------
        Spec {
            key: "omni_boar",
            name: "野猪",
            guild: Guild::Omnivore,
            niche: NicheTag::RootingOmnivore,
            body_size: 20,
            repro_rate_q10: 10,
            lifespan_ticks: 3000,
            graze_q10: 820,
            plant_share_q10: 600,
            prey_keys: &[
                ("herb_vole", 120),
                ("herb_hare", 60),
                ("dec_earthworm", 100),
            ],
            mobility_q10: 350,
            temp_tol: (-4, 32),
            moist_tol: (60, 255),
            predation_q10: 90,
            attack_q10: 26,
            defense_q10: 250,
            habitat_mask: m(&[B_FOREST, B_WETLAND, B_GRASSLAND, B_SAVANNA, B_PINE]),
            max_density_q8: 20,
            intake_q8: 900,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 2,
        },
        Spec {
            key: "omni_bear",
            name: "棕熊",
            guild: Guild::Omnivore,
            niche: NicheTag::ApexOmnivore,
            body_size: 55,
            repro_rate_q10: 5,
            lifespan_ticks: 6000,
            graze_q10: 800,
            plant_share_q10: 450,
            prey_keys: &[
                ("herb_deer", 150),
                ("herb_sheep", 120),
                ("omni_boar", 100),
                ("herb_elk", 120),
            ],
            mobility_q10: 350,
            temp_tol: (-12, 26),
            moist_tol: (60, 255),
            predation_q10: 70,
            attack_q10: 18,
            defense_q10: 500,
            habitat_mask: m(&[B_FOREST, B_PINE, B_MOUNTAIN, B_TUNDRA]),
            max_density_q8: 8,
            intake_q8: 1800,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 1,
        },
        Spec {
            key: "omni_badger",
            name: "獾",
            guild: Guild::Omnivore,
            niche: NicheTag::RootingOmnivore,
            body_size: 8,
            repro_rate_q10: 8,
            lifespan_ticks: 2600,
            graze_q10: 700,
            plant_share_q10: 500,
            prey_keys: &[
                ("herb_vole", 180),
                ("dec_earthworm", 80),
                ("herb_jerboa", 60),
            ],
            mobility_q10: 250,
            temp_tol: (-4, 32),
            moist_tol: (40, 230),
            predation_q10: 110,
            attack_q10: 30,
            defense_q10: 150,
            habitat_mask: m(&[B_FOREST, B_GRASSLAND, B_BEACH, B_SAVANNA]),
            max_density_q8: 12,
            intake_q8: 450,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 2,
        },
        // ---------- 后 8 个（24 → 32 档） ----------
        Spec {
            key: "dec_springtail",
            name: "跳虫",
            guild: Guild::Decomposer,
            niche: NicheTag::Detritivore,
            body_size: 1,
            repro_rate_q10: 20,
            lifespan_ticks: 500,
            graze_q10: 0,
            plant_share_q10: 0,
            prey_keys: &[],
            mobility_q10: 80,
            temp_tol: (-2, 34),
            moist_tol: (50, 255),
            predation_q10: 0,
            attack_q10: 0,
            defense_q10: 20,
            habitat_mask: MASK_ALL_LAND,
            max_density_q8: 1000,
            intake_q8: 0,
            decomp_q10: 240,
            maint_q10: 300,
            senescence_q10: 4,
        },
        Spec {
            key: "herb_reindeer",
            name: "驯鹿",
            guild: Guild::Herbivore,
            niche: NicheTag::Browser,
            body_size: 24,
            repro_rate_q10: 7,
            lifespan_ticks: 4000,
            graze_q10: 820,
            plant_share_q10: 1024,
            prey_keys: &[],
            mobility_q10: 450,
            temp_tol: (-18, 14),
            moist_tol: (40, 220),
            predation_q10: 0,
            attack_q10: 0,
            defense_q10: 250,
            habitat_mask: m(&[B_TUNDRA, B_PINE]),
            max_density_q8: 28,
            intake_q8: 1500,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 1,
        },
        Spec {
            key: "herb_tapir",
            name: "貘",
            guild: Guild::Herbivore,
            niche: NicheTag::Browser,
            body_size: 30,
            repro_rate_q10: 6,
            lifespan_ticks: 4400,
            graze_q10: 820,
            plant_share_q10: 1024,
            prey_keys: &[],
            mobility_q10: 300,
            temp_tol: (12, 34),
            moist_tol: (150, 255),
            predation_q10: 0,
            attack_q10: 0,
            defense_q10: 300,
            habitat_mask: m(&[B_WETLAND, B_FOREST]),
            max_density_q8: 22,
            intake_q8: 1600,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 1,
        },
        Spec {
            key: "herb_gazelle",
            name: "瞪羚",
            guild: Guild::Herbivore,
            niche: NicheTag::Grazer,
            body_size: 10,
            repro_rate_q10: 14,
            lifespan_ticks: 2200,
            graze_q10: 950,
            plant_share_q10: 1024,
            prey_keys: &[],
            mobility_q10: 600,
            temp_tol: (10, 38),
            moist_tol: (30, 160),
            predation_q10: 0,
            attack_q10: 0,
            defense_q10: 100,
            habitat_mask: m(&[B_SAVANNA, B_GRASSLAND, B_DESERT]),
            max_density_q8: 66,
            intake_q8: 700,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 2,
        },
        Spec {
            key: "herb_elk",
            name: "马鹿",
            guild: Guild::Herbivore,
            niche: NicheTag::Browser,
            body_size: 28,
            repro_rate_q10: 7,
            lifespan_ticks: 4200,
            graze_q10: 820,
            plant_share_q10: 1024,
            prey_keys: &[],
            mobility_q10: 400,
            temp_tol: (-8, 24),
            moist_tol: (80, 255),
            predation_q10: 0,
            attack_q10: 0,
            defense_q10: 280,
            habitat_mask: m(&[B_FOREST, B_PINE, B_MOUNTAIN]),
            max_density_q8: 26,
            intake_q8: 1800,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 1,
        },
        Spec {
            key: "pred_owl",
            name: "雕鸮",
            guild: Guild::Predator,
            niche: NicheTag::AerialPredator,
            body_size: 4,
            repro_rate_q10: 8,
            lifespan_ticks: 3000,
            graze_q10: 0,
            plant_share_q10: 0,
            prey_keys: &[
                ("herb_vole", 200),
                ("herb_hare", 120),
                ("herb_marmot", 100),
                ("pred_weasel", 40),
            ],
            mobility_q10: 700,
            temp_tol: (-10, 30),
            moist_tol: (30, 230),
            predation_q10: 120,
            attack_q10: 34,
            defense_q10: 0,
            habitat_mask: m(&[B_FOREST, B_PINE, B_GRASSLAND, B_TUNDRA, B_MOUNTAIN]),
            max_density_q8: 36,
            intake_q8: 0,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 2,
        },
        Spec {
            key: "omni_raccoon",
            name: "浣熊",
            guild: Guild::Omnivore,
            niche: NicheTag::ScavengerOmnivore,
            body_size: 6,
            repro_rate_q10: 12,
            lifespan_ticks: 2200,
            graze_q10: 820,
            plant_share_q10: 550,
            prey_keys: &[
                ("herb_vole", 100),
                ("dec_earthworm", 80),
                ("dec_springtail", 60),
            ],
            mobility_q10: 400,
            temp_tol: (0, 34),
            moist_tol: (80, 255),
            predation_q10: 120,
            attack_q10: 34,
            defense_q10: 100,
            habitat_mask: m(&[B_FOREST, B_WETLAND, B_BEACH]),
            max_density_q8: 14,
            intake_q8: 350,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 3,
        },
        Spec {
            key: "omni_crow",
            name: "渡鸦",
            guild: Guild::Omnivore,
            niche: NicheTag::ScavengerOmnivore,
            body_size: 2,
            repro_rate_q10: 14,
            lifespan_ticks: 2400,
            graze_q10: 820,
            plant_share_q10: 400,
            prey_keys: &[
                ("herb_vole", 80),
                ("herb_jerboa", 80),
                ("dec_earthworm", 100),
                ("dec_springtail", 80),
            ],
            mobility_q10: 800,
            temp_tol: (-12, 36),
            moist_tol: (20, 230),
            predation_q10: 100,
            attack_q10: 32,
            defense_q10: 0,
            habitat_mask: MASK_ALL_LAND,
            max_density_q8: 16,
            intake_q8: 150,
            decomp_q10: 0,
            maint_q10: 350,
            senescence_q10: 3,
        },
    ]
}

fn spec_to_proto(spec: &Spec, id: u16, prey: Vec<(u16, u8)>) -> SpeciesPrototype {
    let drought_tol = 255u8.saturating_sub(spec.moist_tol.0);
    SpeciesPrototype {
        id,
        key: spec.key.to_string(),
        name: spec.name.to_string(),
        guild: spec.guild,
        niche: spec.niche,
        body_size: spec.body_size,
        repro_rate_q10: spec.repro_rate_q10,
        lifespan_ticks: spec.lifespan_ticks,
        graze_q10: spec.graze_q10,
        plant_share_q10: spec.plant_share_q10,
        prey,
        mobility_q10: spec.mobility_q10,
        temp_tol: spec.temp_tol,
        moist_tol: spec.moist_tol,
        drought_tol,
        predation_q10: spec.predation_q10,
        attack_q10: spec.attack_q10,
        defense_q10: spec.defense_q10,
        habitat_mask: spec.habitat_mask,
        max_density_q8: spec.max_density_q8,
        intake_q8: spec.intake_q8,
        decomp_q10: spec.decomp_q10,
        maint_q10: spec.maint_q10,
        senescence_q10: spec.senescence_q10,
        genome: GenomeLite::default(),
        generation: 0,
        parent: -1,
        alive: true,
        is_pft: matches!(spec.guild, Guild::PlantPft),
    }
}

/// 物种目录：基础物种 + 运行期 Auto-Evo 追加的新物种。
#[derive(Clone, Debug)]
pub struct Catalog {
    pub species: Vec<SpeciesPrototype>,
    /// 基础物种数（下标 0..n_base）。
    pub n_base: usize,
}

impl Catalog {
    /// 构造 `n` 个物种的目录：
    /// - `n ≤ 32`：取基础表前 n 个（前 24 个覆盖全部 guild）；
    /// - `n > 32`：追加变体克隆（体型/繁殖/耐温/捕食等按确定性参数偏移），最多 96。
    pub fn build(n: usize) -> Catalog {
        let specs = base_specs();
        let n_base = n.min(specs.len());
        let mut species: Vec<SpeciesPrototype> = Vec::with_capacity(n);
        let key_to_idx: Vec<(&'static str, u16)> = specs
            .iter()
            .enumerate()
            .take(n_base)
            .map(|(i, s)| (s.key, i as u16))
            .collect();
        for (i, spec) in specs.iter().take(n_base).enumerate() {
            let mut prey = Vec::new();
            for &(pk, pref) in spec.prey_keys {
                if let Some(&(_, idx)) = key_to_idx.iter().find(|&&(k, _)| k == pk) {
                    prey.push((idx, pref));
                }
            }
            prey.sort_unstable_by_key(|&(idx, _)| idx);
            species.push(spec_to_proto(spec, i as u16, prey));
        }
        let mut n_base_total = n_base;
        if n > n_base {
            let mut extra = n - n_base;
            let mut k = 0usize;
            let mut salt = 1u64;
            while extra > 0 {
                let src = k % n_base;
                let parent = species[src].clone();
                let idx = species.len() as u16;
                let mut v = clone_variant(&parent, idx, salt);
                v.key = format!("{}_{}", parent.key, salt);
                v.name = format!("{}·变种{}", parent.name, salt);
                species.push(v);
                // 变体间保持可追踪的谱系（父为 base 物种）
                species.last_mut().unwrap().parent = src as i16;
                n_base_total += 0;
                extra -= 1;
                k += 1;
                salt += 1;
            }
        }
        Catalog {
            species,
            n_base: n_base_total,
        }
    }

    pub fn standard() -> Catalog {
        Catalog::build(32)
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.species.len()
    }
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.species.is_empty()
    }
}

/// 变体克隆：按盐值对若干表型参数做 ±小偏移（保持 guild 与食性）。
pub fn clone_variant(parent: &SpeciesPrototype, id: u16, salt: u64) -> SpeciesPrototype {
    let mut v = parent.clone();
    v.id = id;
    v.generation = parent.generation.saturating_add(1);
    v.alive = true;
    let mut rng = Rng::new(crate::rng::hash(0xE0C0, 0x7E02, id as u64, 0, salt));
    if v.is_animal() {
        let d_temp = (rng.below(5) as i8) - 2;
        v.temp_tol = (
            (v.temp_tol.0 as i16 + d_temp as i16).clamp(-25, 30) as i8,
            (v.temp_tol.1 as i16 + d_temp as i16).clamp(-10, 44) as i8,
        );
        if v.temp_tol.1 <= v.temp_tol.0 + 4 {
            v.temp_tol.1 = (v.temp_tol.0 + 6).min(44);
        }
        let d_repro = (rng.below(9) as i16) - 4;
        v.repro_rate_q10 = (v.repro_rate_q10 as i16 + d_repro).clamp(4, 64) as u16;
        let d_body = (rng.below(7) as i16) - 3;
        v.body_size = (v.body_size as i16 + d_body).clamp(1, 200) as u16;
        let d_intake = (rng.below(9) as i32) - 4;
        v.intake_q8 = ((v.intake_q8 as i32) * (100 + d_intake) / 100).max(64) as u32;
        let d_pred = (rng.below(9) as i16) - 4;
        v.predation_q10 = ((v.predation_q10 as i16) * (100 + d_pred) / 100).clamp(32, 1024) as u16;
        let d_def = (rng.below(7) as i16) - 3;
        v.defense_q10 = ((v.defense_q10 as i16) * (100 + d_def) / 100).clamp(0, 1024) as u16;
    }
    v
}

/// Auto-Evo 小突变：对 1–3 个位点施加 ±1..2 的偏移并 clamp 在基因带内。
/// 返回是否发生了有效变化（表型至少一个字段改变）。
pub fn mutate_species(child: &mut SpeciesPrototype, rng: &mut Rng) -> bool {
    let n_loci = 1 + rng.below(3) as usize;
    let mut changed = false;
    for _ in 0..n_loci {
        let locus = rng.below(12) as usize;
        let sign: i64 = if rng.below(2) == 0 { 1 } else { -1 };
        let mag: i64 = 1 + rng.below(2) as i64;
        let d = sign * mag;
        let new_off = (child.genome.cont[locus] as i64 + d).clamp(-64, 64);
        if new_off == child.genome.cont[locus] as i64 {
            continue;
        }
        child.genome.cont[locus] = new_off as i8;
        match locus {
            LOCUS_BODY => {
                let v = (child.body_size as i64 + d).clamp(1, 200);
                changed |= v != child.body_size as i64;
                child.body_size = v as u16;
            }
            LOCUS_REPRO => {
                let v = (child.repro_rate_q10 as i64 + d).clamp(4, 64);
                changed |= v != child.repro_rate_q10 as i64;
                child.repro_rate_q10 = v as u16;
            }
            LOCUS_TEMP_LO => {
                let v = (child.temp_tol.0 as i64 + d).clamp(-30, 34);
                changed |= v != child.temp_tol.0 as i64;
                child.temp_tol.0 = v as i8;
                if child.temp_tol.1 <= child.temp_tol.0 + 4 {
                    child.temp_tol.1 = (child.temp_tol.0 + 6).min(44);
                }
            }
            LOCUS_TEMP_HI => {
                let v = (child.temp_tol.1 as i64 + d).clamp(-26, 44);
                changed |= v != child.temp_tol.1 as i64;
                child.temp_tol.1 = v as i8;
                if child.temp_tol.1 <= child.temp_tol.0 + 4 {
                    child.temp_tol.1 = (child.temp_tol.0 + 6).min(44);
                }
            }
            LOCUS_MOIST_LO => {
                let v = (child.moist_tol.0 as i64 + d * 4).clamp(0, 235);
                changed |= v != child.moist_tol.0 as i64;
                child.moist_tol.0 = v as u8;
                if child.moist_tol.1 <= child.moist_tol.0 + 20 {
                    child.moist_tol.1 = (child.moist_tol.0 + 24).min(255);
                }
                child.drought_tol = 255u8.saturating_sub(child.moist_tol.0);
            }
            LOCUS_MOIST_HI => {
                let v = (child.moist_tol.1 as i64 + d * 4).clamp(20, 255);
                changed |= v != child.moist_tol.1 as i64;
                child.moist_tol.1 = v as u8;
                if child.moist_tol.1 <= child.moist_tol.0 + 20 {
                    child.moist_tol.1 = (child.moist_tol.0 + 24).min(255);
                }
            }
            LOCUS_PREDATION => {
                let v = (child.predation_q10 as i64 + d * 16).clamp(32, 1024);
                changed |= v != child.predation_q10 as i64;
                child.predation_q10 = v as u16;
            }
            LOCUS_DEFENSE => {
                let v = (child.defense_q10 as i64 + d * 16).clamp(0, 1024);
                changed |= v != child.defense_q10 as i64;
                child.defense_q10 = v as u16;
            }
            LOCUS_MOBILITY => {
                let v = (child.mobility_q10 as i64 + d * 16).clamp(50, 1024);
                changed |= v != child.mobility_q10 as i64;
                child.mobility_q10 = v as u16;
            }
            LOCUS_INTAKE => {
                let v = (child.intake_q8 as i64 + d * 16).clamp(64, 6000);
                changed |= v != child.intake_q8 as i64;
                child.intake_q8 = v as u32;
            }
            LOCUS_SENESCENCE => {
                let v = (child.senescence_q10 as i64 + d).clamp(1, 40);
                changed |= v != child.senescence_q10 as i64;
                child.senescence_q10 = v as u16;
            }
            LOCUS_MAINT => {
                let v = (child.maint_q10 as i64 + d * 8).clamp(200, 600);
                changed |= v != child.maint_q10 as i64;
                child.maint_q10 = v as u16;
            }
            _ => {}
        }
    }
    changed
}

/// 生成某物种在某区域的栖息地适宜度（Q10 0..1024）；供世界月度重算与 Auto-Evo 候选评分共用。
#[inline]
pub fn suitability_q10(
    sp: &SpeciesPrototype,
    land_cells: u16,
    reg_temp_x10: i16,
    reg_moist: u16,
    biome_cnt: &[u16; N_BIOMES],
) -> u16 {
    if land_cells == 0 || sp.is_pft {
        return 0;
    }
    let mut biome_fit = 0u32;
    let mut mask = sp.habitat_mask;
    let mut b = 0usize;
    while mask != 0 && b < N_BIOMES {
        if mask & 1 != 0 {
            biome_fit += biome_cnt[b] as u32;
        }
        mask >>= 1;
        b += 1;
    }
    if biome_fit == 0 {
        return 0;
    }
    let temp_c = (reg_temp_x10 / 10 + 60).clamp(0, 120) as u16;
    let t_lo = (sp.temp_tol.0 as i16 + 60).clamp(0, 120) as u16;
    let t_hi = (sp.temp_tol.1 as i16 + 60).clamp(0, 120) as u16;
    let temp_fit = crate::world::range_fit_q10(temp_c, t_lo, t_hi).max(16);
    let moist_fit = crate::world::range_fit_q10(reg_moist, sp.moist_tol.0 as u16, sp.moist_tol.1 as u16).max(16);
    let land_frac = ((land_cells as u32) * 1024 / 256) as u16;
    let bf = ((biome_fit * 1024) / land_cells as u32).min(1024) as u16;
    let mut s = (land_frac as u32 * temp_fit as u32) >> 10;
    s = (s * moist_fit as u32) >> 10;
    s = (s * bf as u32) >> 10;
    if s < 24 { 0 } else { s as u16 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_standard_has_32_species_and_all_guilds() {
        let c = Catalog::standard();
        assert_eq!(c.len(), 32);
        let mut pft = 0;
        let mut dec = 0;
        let mut herb = 0;
        let mut pred = 0;
        let mut omni = 0;
        for s in &c.species {
            match s.guild {
                Guild::PlantPft => pft += 1,
                Guild::Decomposer => dec += 1,
                Guild::Herbivore => herb += 1,
                Guild::Predator => pred += 1,
                Guild::Omnivore => omni += 1,
            }
        }
        assert_eq!((pft, dec, herb, pred, omni), (4, 4, 12, 7, 5));
        // 每个物种都有食性/生境/耐温/耐旱/体型/寿命/繁殖/移动/掠食/防御/生态位标签
        for s in &c.species {
            assert!(s.body_size >= 1);
            if s.is_animal() {
                assert!(s.lifespan_ticks >= 200);
            }
            assert!(s.temp_tol.0 < s.temp_tol.1);
            assert!(s.moist_tol.0 < s.moist_tol.1);
            assert!(s.habitat_mask != 0);
            if s.guild == Guild::Herbivore {
                assert!(s.plant_share_q10 == 1024);
                assert!(s.intake_q8 > 0);
            }
            if s.guild == Guild::Predator {
                assert!(!s.prey.is_empty());
                assert_eq!(s.plant_share_q10, 0);
                assert!(s.predation_q10 > 0);
            }
            if s.guild == Guild::Decomposer {
                assert!(s.decomp_q10 > 0);
            }
        }
    }

    #[test]
    fn catalog_24_subset_keeps_all_guilds() {
        let c = Catalog::build(24);
        assert_eq!(c.len(), 24);
        for g in [
            Guild::PlantPft,
            Guild::Decomposer,
            Guild::Herbivore,
            Guild::Predator,
            Guild::Omnivore,
        ] {
            assert!(c.species.iter().any(|s| s.guild == g), "missing {g:?}");
        }
        // 捕食者猎物下标必须在目录内且升序
        for s in &c.species {
            let mut last = 0u16;
            for &(q, _) in &s.prey {
                assert!((q as usize) < c.len());
                assert!(q >= last);
                last = q;
            }
        }
    }

    #[test]
    fn catalog_64_extends_with_variants() {
        let c = Catalog::build(64);
        assert_eq!(c.len(), 64);
        let mut keys = std::collections::BTreeSet::new();
        for s in &c.species {
            assert!(keys.insert(s.key.clone()), "duplicate key {}", s.key);
            assert!((s.id as usize) < 64);
        }
        // 前 32 与标准一致
        let std = Catalog::standard();
        for i in 0..32 {
            assert_eq!(c.species[i].key, std.species[i].key);
        }
    }

    #[test]
    fn mutate_stays_within_bands_and_changes_genome() {
        let mut c = Catalog::build(24);
        let mut rng = Rng::new(12345);
        let mut any_changed = false;
        for _ in 0..200 {
            let mut child = c.species[8].clone(); // herb_vole
            if mutate_species(&mut child, &mut rng) {
                any_changed = true;
            }
            assert!(child.temp_tol.0 >= -30 && child.temp_tol.1 <= 44);
            assert!(child.temp_tol.1 > child.temp_tol.0 + 4);
            assert!(child.repro_rate_q10 >= 4 && child.repro_rate_q10 <= 64);
            assert!(child.body_size >= 1 && child.body_size <= 200);
            assert!(child.moist_tol.0 < child.moist_tol.1);
            assert_eq!(child.drought_tol, 255 - child.moist_tol.0);
            for v in child.genome.cont {
                assert!((-64..=64).contains(&v));
            }
        }
        assert!(any_changed);
        let _ = &mut c;
    }

    #[test]
    fn suitability_zero_for_water_or_wrong_biome() {
        let c = Catalog::standard();
        let vole = c.species.iter().find(|s| s.key == "herb_vole").unwrap();
        let mut cnt = [0u16; N_BIOMES];
        cnt[0] = 256; // all water
        assert_eq!(suitability_q10(vole, 0, 120, 120, &cnt), 0);
        let mut cnt2 = [0u16; N_BIOMES];
        cnt2[B_DESERT as usize] = 256;
        // 田鼠不耐沙漠生境 → 0
        assert_eq!(suitability_q10(vole, 256, 200, 120, &cnt2), 0);
        let mut cnt3 = [0u16; N_BIOMES];
        cnt3[B_GRASSLAND as usize] = 256;
        let s = suitability_q10(vole, 256, 150, 140, &cnt3);
        assert!(s > 900, "s={s}");
    }
}
