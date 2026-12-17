//! 内容数据模型：CreatureDef（12 组字段的精简可校验子集）+ 规则 DSL（RuleDef / Trigger / Condition / Effect）
//! + 注册表 Registry。依据：synthesis/blueprint/research-content-creature-rules.md §2.2、§3.1–3.2。
//!
//! 与草案 DSL 的差异（为让 serde+RON 能直接反序列化而做的语法收紧，详见 README「DSL 必须修改之处」）：
//! - 比较运算 `Hunger(> 0.30)` 不是合法 RON → 改为闭合枚举 `Hunger(Gt(0.30))`（Lt/Le/Eq/Ge/Gt）。
//! - 草案里未加引号的枚举参数（`Replace(palette, "white")`、`Damage("holy", 4)`）→ 用命名参数或枚举变体。
//! - `Exists(Nearest(Tag("prey"), 9), CanSense(Other))` → `Exists(Nearest("prey", 9))`（选择器只带标签名+半径）。
//! - `If(cond, then, else)` 三参；无 else 用 `NoOp`；`PickNeighbor` 用命名参数。

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::HashMap;
use std::fmt;

// ───────────────────────────── Q12 定点 ─────────────────────────────

/// Q12 定点（1.0 = 4096）。RON 里写十进制小数（如 `0.03`），反序列化时一次性四舍五入为整数，
/// 之后校验/索引/求值全程整数，符合蓝图 02 §5 的定点铁律（CR-05）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Q12(pub i32);

impl Q12 {
    pub const ONE: Q12 = Q12(4096);
    pub fn from_f64(v: f64) -> Option<Q12> {
        if !v.is_finite() {
            return None;
        }
        let scaled = (v * 4096.0).round();
        if !(-2147483648.0..=2147483647.0).contains(&scaled) {
            return None;
        }
        Some(Q12(scaled as i32))
    }
    pub fn as_f64(self) -> f64 {
        self.0 as f64 / 4096.0
    }
    pub fn in_01(self) -> bool {
        (0..=4096).contains(&self.0)
    }
}

impl fmt::Display for Q12 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.4}", self.as_f64())
    }
}

impl<'de> Deserialize<'de> for Q12 {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Q12;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a number (Q12 fixed-point; 1.0 = 4096)")
            }
            fn visit_i64<E: de::Error>(self, v: i64) -> Result<Q12, E> {
                let scaled = v as f64 * 4096.0;
                if !(-2147483648.0..=2147483647.0).contains(&scaled) {
                    return Err(E::custom(format!("Q12 overflow: {v}")));
                }
                Ok(Q12(scaled.round() as i32))
            }
            fn visit_u64<E: de::Error>(self, v: u64) -> Result<Q12, E> {
                if v > i32::MAX as u64 {
                    return Err(E::custom(format!("Q12 overflow: {v}")));
                }
                self.visit_i64(v as i64)
            }
            fn visit_f64<E: de::Error>(self, v: f64) -> Result<Q12, E> {
                Q12::from_f64(v).ok_or_else(|| E::custom(format!("invalid Q12 number: {v}")))
            }
        }
        d.deserialize_any(V)
    }
}

impl Serialize for Q12 {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let v = self.as_f64();
        let rounded = (v * 10000.0).round() / 10000.0;
        s.serialize_f64(rounded)
    }
}

// ───────────────────────────── 注册表 ─────────────────────────────

/// data/registry.ron：所有可被引用的内容 ID 的唯一权威表（原型用扁平列表；生产可换 BTreeSet/位图）。
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Registry {
    pub tags: Vec<String>,
    pub biomes: Vec<String>,
    pub damage_types: Vec<String>,
    pub status_effects: Vec<String>,
    pub traits: Vec<String>,
    pub events: Vec<String>,
    pub items: Vec<String>,
    pub weather: Vec<String>,
    pub intents: Vec<String>,
    pub state_tables: Vec<String>,
    pub states: Vec<String>,
    pub zones: Vec<String>,
    pub targets: Vec<String>,
    pub forage: Vec<String>,
}

/// 注册表 + 名字→下标的哈希索引（校验与标签位集都走它）。
#[derive(Clone, Debug, Default)]
pub struct RegIdx {
    pub tags: HashMap<String, u16>,
    pub biomes: HashMap<String, u16>,
    pub damage_types: HashMap<String, u16>,
    pub status_effects: HashMap<String, u16>,
    pub traits: HashMap<String, u16>,
    pub events: HashMap<String, u16>,
    pub items: HashMap<String, u16>,
    pub weather: HashMap<String, u16>,
    pub intents: HashMap<String, u16>,
    pub state_tables: HashMap<String, u16>,
    pub states: HashMap<String, u16>,
    pub zones: HashMap<String, u16>,
    pub targets: HashMap<String, u16>,
    pub forage: HashMap<String, u16>,
}

fn map_of(v: &[String]) -> HashMap<String, u16> {
    v.iter().enumerate().map(|(i, s)| (s.clone(), i as u16)).collect()
}

impl RegIdx {
    pub fn build(r: &Registry) -> Self {
        RegIdx {
            tags: map_of(&r.tags),
            biomes: map_of(&r.biomes),
            damage_types: map_of(&r.damage_types),
            status_effects: map_of(&r.status_effects),
            traits: map_of(&r.traits),
            events: map_of(&r.events),
            items: map_of(&r.items),
            weather: map_of(&r.weather),
            intents: map_of(&r.intents),
            state_tables: map_of(&r.state_tables),
            states: map_of(&r.states),
            zones: map_of(&r.zones),
            targets: map_of(&r.targets),
            forage: map_of(&r.forage),
        }
    }
    pub fn tag_bit(&self, tag: &str) -> Option<u128> {
        self.tags.get(tag).map(|&i| 1u128 << (i & 127))
    }
}

// ───────────────────────────── 枚举 ─────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Niche {
    Grazer,
    Browser,
    Predator,
    Apex,
    Scavenger,
    Parasite,
    Symbiont,
    Omnivore,
    FilterFeeder,
    Sapient,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum BodyClass {
    Tiny,
    Small,
    Medium,
    Large,
    Huge,
    Colossal,
}

impl BodyClass {
    pub fn as_str(self) -> &'static str {
        match self {
            BodyClass::Tiny => "tiny",
            BodyClass::Small => "small",
            BodyClass::Medium => "medium",
            BodyClass::Large => "large",
            BodyClass::Huge => "huge",
            BodyClass::Colossal => "colossal",
        }
    }
    pub fn from_str(s: &str) -> Option<BodyClass> {
        Some(match s {
            "tiny" => BodyClass::Tiny,
            "small" => BodyClass::Small,
            "medium" => BodyClass::Medium,
            "large" => BodyClass::Large,
            "huge" => BodyClass::Huge,
            "colossal" => BodyClass::Colossal,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sapience {
    Instinct,
    Smart,
    Sapient,
    Divine,
}

impl Sapience {
    pub fn from_str(s: &str) -> Option<Sapience> {
        Some(match s {
            "Instinct" => Sapience::Instinct,
            "Smart" => Sapience::Smart,
            "Sapient" => Sapience::Sapient,
            "Divine" => Sapience::Divine,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FactionKind {
    Wild,
    Neutral,
    Hostile,
    Player,
    Undead,
    Demon,
    Divine,
    Tribe,
}

impl FactionKind {
    pub fn from_str(s: &str) -> Option<FactionKind> {
        Some(match s {
            "Wild" => FactionKind::Wild,
            "Neutral" => FactionKind::Neutral,
            "Hostile" => FactionKind::Hostile,
            "Player" => FactionKind::Player,
            "Undead" => FactionKind::Undead,
            "Demon" => FactionKind::Demon,
            "Divine" => FactionKind::Divine,
            "Tribe" => FactionKind::Tribe,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LodClass {
    Stat,
    Herd,
    Individual,
    Hero,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DmgType {
    Bash,
    Pierce,
    Cut,
    Fire,
    Ice,
    Poison,
    Magic,
    Holy,
    Lightning,
    Water,
}

impl DmgType {
    pub fn as_str(self) -> &'static str {
        match self {
            DmgType::Bash => "bash",
            DmgType::Pierce => "pierce",
            DmgType::Cut => "cut",
            DmgType::Fire => "fire",
            DmgType::Ice => "ice",
            DmgType::Poison => "poison",
            DmgType::Magic => "magic",
            DmgType::Holy => "holy",
            DmgType::Lightning => "lightning",
            DmgType::Water => "water",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layer {
    Ground,
    Water,
    Bed,
    Air,
    Cave,
    Sky,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeOfDay {
    Dawn,
    Day,
    Dusk,
    Night,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NeedKind {
    Hunger,
    Energy,
    Safety,
    Social,
    Sleep,
    Reproduction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BrainModel {
    Utility,
    Fsm,
    StateTable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GroupKind {
    Solitary,
    Pair,
    Pack,
    Herd,
    Flock,
    Swarm,
    /// 草案 GroupKind 仅 5 种；智慧种族需要族群，原型补的这一变体。
    Tribe,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReproMode {
    #[serde(rename = "none")]
    None,
    Sexual,
    Asexual,
    Spores,
}

// ───────────────────────────── 生物定义 ─────────────────────────────

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Armor {
    #[serde(default)]
    pub bash: i16,
    #[serde(default)]
    pub pierce: i16,
    #[serde(default)]
    pub cut: i16,
    #[serde(default)]
    pub fire: i16,
    #[serde(default)]
    pub ice: i16,
    #[serde(default)]
    pub poison: i16,
    #[serde(default)]
    pub magic: i16,
    #[serde(default)]
    pub holy: i16,
}

impl Armor {
    pub fn channel_mut(&mut self, ch: &str) -> Option<&mut i16> {
        Some(match ch {
            "bash" => &mut self.bash,
            "pierce" => &mut self.pierce,
            "cut" => &mut self.cut,
            "fire" => &mut self.fire,
            "ice" => &mut self.ice,
            "poison" => &mut self.poison,
            "magic" => &mut self.magic,
            "holy" => &mut self.holy,
            _ => return None,
        })
    }
    pub fn channels(&self) -> [i16; 8] {
        [
            self.bash, self.pierce, self.cut, self.fire, self.ice, self.poison, self.magic, self.holy,
        ]
    }
}

/// 骰子 `Dice(n, sides, bonus)`，如 `Dice(2, 6, 3)` = 2d6+3。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dice(pub u8, pub u8, pub i16);

impl Dice {
    pub fn avg(self) -> f64 {
        self.0 as f64 * (self.1 as f64 + 1.0) / 2.0 + self.2 as f64
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum AttackEffect {
    ApplyEffect(String, Q12, u32),
    Knockdown(u8),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttackDef {
    pub id: String,
    pub dmg: Dice,
    pub reach: u8,
    pub cooldown: u16,
    pub accuracy: Q12,
    #[serde(default)]
    pub effects: Vec<AttackEffect>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Taxonomy {
    pub niche: Niche,
    pub body_class: BodyClass,
    pub sapience: Sapience,
    pub faction_kind: FactionKind,
    pub myth_tier: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Thermo {
    pub min_c: i16,
    pub max_c: i16,
    pub comfort: (i16, i16),
    pub endotherm: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reproduce {
    pub gestation: u32,
    pub litter: (u8, u8),
    pub season: Season,
    pub density_cap: u16,
    pub herd_min: u8,
    pub mode: ReproMode,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Diet {
    Plant(String),
    Seeds,
    Fruit,
    Fish,
    Prey(String),
    Carrion,
    Detritus,
    Plankton,
    Blood,
    Mana,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capacity {
    pub per_cell: Q12,
    pub global_cap: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brain {
    pub model: BrainModel,
    pub think_period: u16,
    pub base_state: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fsm: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NeedDef {
    pub kind: NeedKind,
    pub rate: Q12,
    pub enter: Q12,
    pub exit: Q12,
    pub weight: Q12,
}

/// 真实使用的运动字段（layers 为变长列表）。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocomotionDef {
    pub layers: Vec<Layer>,
    pub walk: Q12,
    pub run: Q12,
    pub swim: Q12,
    pub fly: Q12,
    pub climb: Q12,
    pub max_turn_deg: u16,
    pub stride_m: Q12,
    pub altitude_max: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Social {
    pub group: GroupKind,
    pub group_size: (u8, u8),
    pub cohesion: i32,
    pub separation: i32,
    pub alignment: i32,
    pub territorial: bool,
    pub fear_range: u8,
    pub leader: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Migration {
    pub season: Season,
    pub target_biome: String,
    pub radius: u16,
    pub group_min: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Perception {
    pub sight_cells: u16,
    pub hearing_cells: u16,
    pub night_sight: Q12,
    pub smell: Q12,
    pub stealth: Q12,
    pub eye_height: Q12,
    pub senses_layers: Vec<Layer>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Temperament {
    pub aggression: i8,
    pub morale: i8,
    pub courage: Q12,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Myth {
    pub altitude: (u16, u16),
    #[serde(default)]
    pub immune: Vec<DmgType>,
    pub phases: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_table: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aura: Option<String>,
    pub wound_rest: u8,
    pub wound_death: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drops {
    #[serde(default)]
    pub meat: u16,
    #[serde(default)]
    pub hide: u16,
    #[serde(default)]
    pub bones: u16,
    #[serde(default)]
    pub rare: Vec<(String, Q12)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tame {
    pub item: String,
    pub chance: Q12,
    pub min_age: u16,
    pub becomes_tag: String,
    pub rideable: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variant {
    pub name: String,
    pub weight: Q12,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub biome: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub patch: Vec<PatchOp>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub id: String,
    pub age: (Q12, Q12),
    pub scale: Q12,
    #[serde(default)]
    pub patch: Vec<PatchOp>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum PatchOp {
    ReplaceNum { path: String, value: i64 },
    ReplaceStr { path: String, value: String },
    Relative { path: String, delta: i64 },
    Proportional { path: String, factor: Q12 },
    Append { path: String, value: String },
    Delete { path: String, value: String },
}

/// 补丁可寻址的数值路径（校验器据此报错并给建议）。
pub const PATCH_NUM_PATHS: &[&str] = &[
    "hp",
    "armor.bash",
    "armor.pierce",
    "armor.cut",
    "armor.fire",
    "armor.ice",
    "armor.poison",
    "armor.magic",
    "armor.holy",
    "locomotion.walk",
    "locomotion.run",
    "locomotion.swim",
    "locomotion.fly",
    "locomotion.climb",
    "attack[0].damage_bonus",
    "attack[0].cooldown",
    "attack[1].damage_bonus",
    "attack[1].cooldown",
    "reproduce.gestation",
    "reproduce.litter.0",
    "reproduce.litter.1",
    "capacity.global_cap",
    "perception.sight_cells",
    "perception.smell",
    "social.group_size.0",
    "social.group_size.1",
    "social.fear_range",
    "temperament.aggression",
    "temperament.courage",
];
pub const PATCH_STR_PATHS: &[&str] = &[
    "palette",
    "sprite",
    "faction",
    "taxonomy.body_class",
    "taxonomy.niche",
    "taxonomy.sapience",
    "taxonomy.faction_kind",
    "brain.base_state",
];
pub const PATCH_LIST_PATHS: &[&str] = &["tags", "habitat", "prey_of"];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreatureDef {
    pub id: String,
    #[serde(rename = "abstract", default, skip_serializing_if = "std::ops::Not::not")]
    pub is_abstract: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extends: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub patch: Vec<PatchOp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variants: Option<Vec<Variant>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lod_class: Option<LodClass>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loc: Option<String>,

    // A 身份
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taxonomy: Option<Taxonomy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub palette: Option<String>,

    // B 基础属性
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hp: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub armor: Option<Armor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack: Option<Vec<AttackDef>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xp: Option<u16>,

    // C 生理
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hunger_rate: Option<Q12>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thirst_rate: Option<Q12>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy_rate: Option<Q12>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hunger_start: Option<Q12>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lifespan_days: Option<(u16, u16)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mature_days: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thermo: Option<Thermo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reproduce: Option<Reproduce>,

    // D 生态
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diet: Option<Vec<Diet>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub habitat: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<Capacity>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prey_of: Option<Vec<String>>,

    // E 行为
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brain: Option<Brain>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs: Option<Vec<NeedDef>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locomotion: Option<LocomotionDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub social: Option<Social>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migration: Option<Migration>,

    // F 感知
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perception: Option<Perception>,

    // G 社会/阵营
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub faction: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperament: Option<Temperament>,

    // H 神话能力
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub myth: Option<Myth>,

    // I 掉落
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drops: Option<Drops>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tame: Option<Tame>,

    // J 变体/成长
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stages: Option<Vec<Stage>>,

    // L 出处
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// 合并后的生物定义：`def` 中已填入继承结果与补丁结果；`variant_of` 非空表示这是变体展开实例。
#[derive(Clone, Debug)]
pub struct Resolved {
    pub id: String,
    pub origin: String,
    pub is_abstract: bool,
    pub variant_of: Option<String>,
    pub def: CreatureDef,
}

// ───────────────────────────── 规则 DSL ─────────────────────────────

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleFile {
    pub rules: Vec<RuleDef>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleDef {
    pub id: String,
    pub on: Trigger,
    pub when: Condition,
    #[serde(rename = "then")]
    pub then: Vec<Effect>,
    pub priority: i32,
    pub weight: Q12,
    pub cooldown: u16,
    #[serde(default)]
    pub tags: Vec<String>,
    pub source: Source,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Trigger {
    Tick { every: u32 },
    Event(String),
    Enter(String),
    Leave(String),
    Contact,
    Death,
    Timer(u32),
    Zone(String),
    StateEnter(String),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Source {
    Handwritten,
    Template,
    Derived { from: String },
    Variant { def: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    #[serde(rename = "Self")]
    SelfRole,
    Other,
    Target,
    Parent,
    Child,
    Killer,
    Zone(String),
    #[serde(rename = "None")]
    NoneRole,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Selector {
    #[serde(rename = "Self")]
    SelfRole,
    Other,
    Target,
    Nearest(String, u8),
    AllIn(u8, Box<Condition>),
    Allies(u8),
    Enemies(u8),
    Prey(u8),
    Killer,
    Parent,
    Child,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cmp {
    Lt(Q12),
    Le(Q12),
    Eq(Q12),
    Ge(Q12),
    Gt(Q12),
}

impl Cmp {
    pub fn test(self, v: Q12) -> bool {
        match self {
            Cmp::Lt(x) => v < x,
            Cmp::Le(x) => v <= x,
            Cmp::Eq(x) => v == x,
            Cmp::Ge(x) => v >= x,
            Cmp::Gt(x) => v > x,
        }
    }
    pub fn value(self) -> Q12 {
        match self {
            Cmp::Lt(x) | Cmp::Le(x) | Cmp::Eq(x) | Cmp::Ge(x) | Cmp::Gt(x) => x,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Condition {
    True,
    False,
    All(Vec<Condition>),
    Any(Vec<Condition>),
    Not(Box<Condition>),
    Tag(String),
    TagOf(Role, String),
    HasTag(Role, String),
    Trait(String),
    Hunger(Cmp),
    HungerOf(Role, Cmp),
    Energy(Cmp),
    HealthPct(Cmp),
    Age(Cmp),
    Altitude(i32, i32),
    Depth(Cmp),
    InBiome(String),
    Biome(String),
    Layer(Layer),
    Dist(Role, Cmp),
    CanSense(Role),
    CanReach(Role),
    CanContact(Role),
    CanSenseZone(String, u8),
    CanSenseTarget(String),
    LineOfSight(Role),
    SameSpecies(Role),
    HasEffect(String),
    HasEffectOf(Role, String),
    Immune(DmgType),
    Resist(DmgType, Cmp),
    ResistOf(Role, DmgType, Cmp),
    DamageType(DmgType),
    Time(TimeOfDay),
    Season(Vec<Season>),
    Weather(String),
    PackSize(Cmp),
    Chance(Q12),
    Exists(Selector),
    First(Selector, Box<Condition>),
    Count(Selector, Box<Condition>),
    EventArg(String),
    OnFire,
    InWater,
    Night,
    Day,
    Wounded,
    Armed,
    Domesticated,
    TamedBy(Role),
    IsSapient,
    IsMythic,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Effect {
    Damage(DmgType, i32),
    Heal(Role, i32),
    Kill(String),
    ScaleDamage(Q12),
    ApplyEffect(String, Q12, u32),
    ApplyEffectTo(Role, String, Q12, u32),
    RemoveEffect(String),
    RemoveEffectFrom(Role, String),
    AddTrait(String),
    RemoveTrait(String),
    SetIntent(String),
    PushIntent(String, Role, u32),
    ClearIntent,
    MoveTo(Selector),
    Flee(Role, u32),
    Teleport(Role, u8),
    Spawn(String, u8, u8),
    Summon(String, u8),
    Transform(String),
    Polymorph(String),
    Grow(String),
    SpawnCorpseVariant(String, Role),
    Ignite(Role, Q12),
    Extinguish(Role),
    Spread(String, u8, Q12),
    Emit(String),
    Log(String, String),
    Consume(String, u16),
    Produce(String, u16),
    GiveBelief(Role, Role, u32),
    AddMorale(i32),
    SetFlag(String),
    ClearFlag(String),
    SetState(String),
    SetGoal(String, String),
    MultiplySpeed(Q12),
    ChangeSize(Q12),
    DisableIntent,
    DisableReproduce,
    SteerAway(Role, Q12),
    Chain(Vec<Effect>),
    Choose(Vec<Effect>),
    Chance(Q12, Box<Effect>),
    If(Box<Condition>, Box<Effect>, Box<Effect>),
    ForEach(Selector, Box<Effect>),
    Once(String, Box<Effect>),
    WithCooldown(String, u32, Box<Effect>),
    PickNeighbor {
        radius: u8,
        candidates: u8,
        require: Vec<Condition>,
        effect: Box<Effect>,
    },
    NoOp,
}

// ───────────────────────────── 小型通用工具 ─────────────────────────────

/// Levenshtein 距离（用于“你是不是想写 X”建议；输入很短，O(nm) 足够）。
pub fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0usize; b.len() + 1];
    for i in 1..=a.len() {
        cur[0] = i;
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

/// 在候选集合里找最接近的名字（距离 ≤ max(2, len/2) 才给建议）。
pub fn nearest<'a>(input: &str, candidates: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let limit = (input.chars().count() / 2).max(2);
    let mut best: Option<(usize, &str)> = None;
    for c in candidates {
        let d = edit_distance(input, c);
        if d <= limit && best.map_or(true, |(bd, _)| d < bd) {
            best = Some((d, c));
        }
    }
    best.map(|(_, s)| s.to_string())
}
