//! abilities-effects-verify —— 只读校验器（`content-abilities-effects-fix` 交付物）。
//!
//! 目的：证明 `synthesis/blueprint/data/abilities_effects.sample.ron` 能被 `wb_data` 的**真实** DSL 原子类型
//! 解析（`Effect` / `Condition` / `DmgType` / `Dice` / `Q12` / `Role` / `Selector` / `Cmp`），并通过
//! `wb_data::validate::{validate_effect, validate_condition}` 的逐原子校验（注册表引用、Log 作用域、
//! Spread 通道白名单、Heal/Damage 区间、Spawn/Summon 数量、Dice 区间、Selector 半径等）。
//!
//! 说明（诚实口径）：
//! - `wb_data`（main）**尚无** `StatusEffectDef` / `AbilityDef` / `SpellDef` / `DiseaseDef` / `SpreadDef`
//!   类型（仅 `CreatureDef` / `RuleDef` / `BiomeDef` / `PowerDef` / `Reaction` / `GoodDef` / `RecipeDef` /
//!   `SpeciesPrototype`）。本文件顶部的四类 Def + `SpreadDef` 是文档 §2.7 的「拟议 schema（R0 v0.4 候选）」
//!   的**逐字段镜像**（`deny_unknown_fields`），其 `effects/conditions/remove_conditions/...` 全部直接使用
//!   `wb_data` 的真实类型；`DmgType` / `Dice` / `Q12` 亦复用 `wb_data` 真实类型。
//! - 因此本工具的「解析通过」= RON 语法 + 拟议字段表 + 真实 DSL 原子全部反序列化成功；
//!   「校验通过」= 用 `wb_data::validate` 真实校验函数逐原子跑 0 error（注册表 = wb_data 原型 registry
//!   ∪ content-batch2 registry ∪ 文档 §8.7 增补清单）。
//!
//! 用法（在 docs 仓根目录）：
//! ```text
//! CARGO_TARGET_DIR=E:/rust/target/ae-verify cargo run --offline \
//!   --manifest-path synthesis/qa/abilities_effects_verify/Cargo.toml
//! ```
//! 可选参数 1：样例 RON 路径（默认 `synthesis/blueprint/data/abilities_effects.sample.ron`）。

#![allow(dead_code)]

use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use wb_data::dsl::{Condition, Effect};
use wb_data::schema::content::{RegIdx, Registry};
use wb_data::schema::creature::{Dice, DmgType};
use wb_data::validate::{count, validate_condition, validate_effect, CheckCtx, ContentDiagnostic};
use wb_data::Q12;

// ───────────────────────────── 拟议 schema（R0 v0.4 候选，文档 §2.7 镜像） ─────────────────────────────

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AbilitiesEffectsSample {
    schema_version: u32,
    #[serde(default)]
    content_hash_note: String,
    status_effects: Vec<StatusEffectDef>,
    abilities: Vec<AbilityDef>,
    spells: Vec<SpellDef>,
    diseases: Vec<DiseaseDef>,
    #[serde(default)]
    spread_defs: Vec<SpreadDef>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct StatusEffectDef {
    id: String,
    #[serde(default)]
    loc: Option<String>,
    category: EffectCategory,
    stacking: Stacking,
    max_stacks: u8,
    duration_ticks: u32,
    #[serde(default)]
    period_ticks: Option<u16>,
    #[serde(default)]
    modifiers: Vec<Modifier>,
    #[serde(default)]
    on_apply: Vec<Effect>,
    #[serde(default)]
    tick_effect: Vec<Effect>,
    #[serde(default)]
    on_expire: Vec<Effect>,
    #[serde(default)]
    remove_conditions: Vec<Condition>,
    #[serde(default)]
    remove_events: Vec<String>,
    #[serde(default)]
    immunity_tags: Vec<String>,
    #[serde(default)]
    conflicts_with: Vec<String>,
    #[serde(default)]
    resist_channel: Option<DmgType>,
    #[serde(default)]
    contagion: Option<String>,
    #[serde(default)]
    dispel_by: Vec<DispelTag>,
    #[serde(default)]
    source_tags: Vec<String>,
    #[serde(default)]
    icon_id: Option<String>,
    #[serde(default)]
    lod_min: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
enum EffectCategory {
    Physical,
    Mental,
    Disease,
    Elemental,
    Blessing,
    Curse,
    Environment,
    Social,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
enum Stacking {
    Refresh,
    Stack,
    Unique,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Modifier {
    stat: String,
    op: ModOp,
    value: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
enum ModOp {
    Add,
    Mul,
    Set,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
enum DispelTag {
    Cleanse,
    Purify,
    Antidote,
    Bandage,
    Warm,
    Dry,
    Extinguish,
    Calm,
    Curse,
    Rest,
    PlagueDoctor,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AbilityDef {
    id: String,
    #[serde(default)]
    loc: Option<String>,
    kind: AbilityKind,
    cooldown: u16,
    #[serde(default)]
    cost: Option<Cost>,
    target: TargetKind,
    shape: Shape,
    range_cells: u8,
    effects: Vec<Effect>,
    #[serde(default)]
    conditions: Vec<Condition>,
    #[serde(default)]
    trigger_events: Vec<String>,
    animation_event: String,
    sfx_cue: String,
    #[serde(default)]
    tags: Vec<String>,
    lod_note: String,
    #[serde(default)]
    icon_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
enum AbilityKind {
    Active,
    Passive,
    Reaction,
    Aura,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
enum Cost {
    Stamina(u16),
    Mana(u16),
    Energy(u16),
    Hp(u16),
    Items(Vec<(String, u16)>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
enum TargetKind {
    #[serde(rename = "Self")]
    SelfTarget,
    Ally,
    Enemy,
    Ground,
    Corpse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
enum Shape {
    Single,
    Melee { reach: u8 },
    Line,
    Cone { deg: u16 },
    Circle { radius: u8 },
    Aura { radius: u8 },
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SpellDef {
    id: String,
    #[serde(default)]
    loc: Option<String>,
    kind: SpellKind,
    school: SpellSchool,
    caster: Caster,
    cost: Cost,
    cast_time: u16,
    range_cells: u8,
    shape: Shape,
    effects: Vec<Effect>,
    cooldown: u16,
    #[serde(default)]
    conditions: Vec<Condition>,
    animation_event: String,
    sfx_cue: String,
    boundary_note: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    icon_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
enum SpellKind {
    Spell,
    Ritual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
enum SpellSchool {
    Light,
    Life,
    Death,
    Fire,
    Frost,
    Storm,
    Nature,
    Harvest,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
enum Caster {
    Creature(String),
    Job(String),
    Building(String),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DiseaseDef {
    id: String,
    #[serde(default)]
    loc: Option<String>,
    strain: PlagueStrain,
    channels: Vec<Channel>,
    incubation_ticks: u16,
    course_ticks: u32,
    lethality_permille: u16,
    immunity_ticks: u32,
    symptoms: Vec<(u32, String, Q12)>,
    spread_ids: Vec<String>,
    #[serde(default)]
    on_recover: Vec<Effect>,
    #[serde(default)]
    on_death: Vec<Effect>,
    #[serde(default)]
    icon_id: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlagueStrain {
    id: String,
    name: String,
    lethality: u16,
    infectivity: u16,
    distant_infectivity: u16,
    base_lethality_speed: u16,
    limit_ticks: u32,
    immunity_ticks: u32,
    icon: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
enum Channel {
    Contact,
    Air { radius: u8 },
    Water,
    Soil,
    Food,
    Vector(String),
    Caravan,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SpreadDef {
    id: String,
    channel: SpreadChannel,
    carriers: Vec<Condition>,
    susceptibles: Vec<Condition>,
    process: SpreadProcess,
    radius: u8,
    rate_per_tick: Q12,
    triggers: Vec<SpreadTrigger>,
    resist_channel: Option<DmgType>,
    resist_reduces: bool,
    on_infect: Vec<Effect>,
    on_recover: Vec<Effect>,
    max_infected: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
enum SpreadChannel {
    Disease,
    Fire,
    Culture,
    Corruption,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
enum SpreadProcess {
    Contact,
    Air { radius: u8 },
    Water,
    Soil,
    Event,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
enum SpreadTrigger {
    Contact,
    Attack(String),
    Event(String),
}

// ───────────────────────────── 文档 §8.7 registry 增补清单（与文档逐项一致） ─────────────────────────────

const ADD_STATUS_CANONICAL: &[&str] = &[
    // Physical 16
    "exhausted", "last_stand", "necrosis", "parasites", "parasitized", "rot", "sated", "slowed",
    "stunned", "trampled", "weakened", "bleeding", "fractured", "dazed", "crippled", "suffocating",
    // Mental 17
    "agitated", "berserk", "blinded", "calm", "contested", "feared", "intimidated", "panicked",
    "surprised", "terrified_myth", "wary", "confident", "demoralized", "awestruck", "confused",
    "enraged", "frenzied",
    // Disease 10
    "carrier_plague", "plagued", "poisoned", "sickened", "fever", "nauseated", "coughing",
    "wasting", "infected_wound", "insomnia",
    // Elemental 13
    "buffeted", "burning", "chilled", "heatstroke", "quenched", "scalded", "smoldering_light",
    "wet", "freezing", "overheated", "electrified", "soot_covered", "frostbite",
    // Blessing 8
    "blessed_land", "rebirth_flame", "regrowing", "blessed", "fertile_ground", "hearth_warmth",
    "guardian_ward", "swift_wind",
    // Curse 9
    "blighted", "corroded", "corrupted", "cursed", "smitten", "doomed_mark", "blood_debt",
    "shattered_faith", "gravecall",
    // Environment 9
    "revealed", "stealthed", "torpor", "travel_worn", "fogbound", "quagmired", "sandblasted",
    "buried", "sunlit",
    // Social 10
    "pack_fervor", "rally", "stampede", "swarmed", "inspired", "loyal", "mutinous", "renowned",
    "soothed", "marked",
];

/// 已废弃别名（迁移期登记，避免 `rules.sample.ron` R-36/R-49 旧写法触发 `E-REF-STATUS`）。
const ADD_STATUS_ALIASES: &[&str] = &["trample", "surprise"];

const ADD_TAGS: &[&str] = &[
    "war_beast", "ambush", "constrictor", "spider", "vector", "rebirth", "corrupted", "beast",
    "pack_animal", "engineer", "standard_bearer", "egg", "mimic", "crop", "corpse", "humanoid",
    "venom_resist", "nest_guard", "sentinel", "herd_defender", "regenerator", "hibernator",
    "summoner", "angel", "qilin", "unicorn", "hostile", "shapeshifter", "fear_immune",
    "stun_immune", "construct", "cold_immune", "water_immune", "poison_immune",
];

const ADD_INTENTS: &[&str] = &["stunned", "staggered", "immobilized", "track"];

const ADD_STATES: &[&str] = &["hibernate", "burrowed", "disguised"];

const ADD_EVENTS: &[&str] = &[
    "healed", "attack", "cleaned", "freed", "damaged_fire", "dug_out", "swarm_dispersed",
    "doom_averted", "left_settlement", "effect_conflict", "would_die", "dig", "forage",
    "qilin_blessing", "lich_summon", "track", "migration_call",
];

const ADD_EVENT_KINDS: &[&str] = &["ability", "witnessed", "killed_by_tag"];

/// 文档 §2.3 `Modifier.stat` 闭集（与文档同步维护）。
const MOD_STATS: &[&str] = &[
    "speed_mul", "attack_mul", "attack_add", "defense_mul", "armor_add", "accuracy_add",
    "dodge_add", "sight_mul", "hearing_mul", "stealth_add", "morale_add", "courage_mul",
    "luck_permille", "health_regen_per_40t", "hunger_rate_mul", "thirst_rate_mul",
    "energy_regen_mul", "work_speed_mul", "trade_mul", "growth_mul", "fertility_mul",
    "fire_resist_add", "cold_resist_add", "poison_resist_add", "disease_resist_add",
    "holy_resist_add", "dmg_taken_mul",
];

const SET_STATS: &[&str] = &["speed_mul", "hunger_rate_mul", "thirst_rate_mul"];

/// 内容包（content-batch2 jobs.ron 12 + 总表已有职业）与建筑（content-batch2 12 + 总表 8 待落盘）。
const KNOWN_JOBS: &[&str] = &[
    "forager", "farmer", "lumberjack", "miner", "smelter", "blacksmith", "baker", "weaver",
    "scholar", "priest", "builder", "hauler", "healer", "alchemist", "scribe", "teacher",
    "shaman", "lorekeeper", "bard", "campfire_keeper", "caretaker",
];
const KNOWN_BUILDINGS: &[&str] = &[
    "campfire", "house_small", "granary", "forge", "mill", "bakery", "sawmill", "farm_plot",
    "stone_wall", "academy", "hearth_shrine", "dock", "sun_altar", "tide_shrine", "grove_shrine",
    "dragon_shrine", "stone_ring", "deep_pit", "cemetery", "rift_stone",
];

// ───────────────────────────── 工具函数 ─────────────────────────────

fn read_text(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("读取 {} 失败: {e}", path.display()))
}

fn dedup_extend(dst: &mut Vec<String>, src: &[String]) {
    let mut seen: BTreeSet<String> = dst.iter().cloned().collect();
    for s in src {
        if seen.insert(s.clone()) {
            dst.push(s.clone());
        }
    }
}

fn dedup_const(dst: &mut Vec<String>, src: &[&str]) {
    let mut seen: BTreeSet<String> = dst.iter().cloned().collect();
    for s in src {
        if seen.insert((*s).to_string()) {
            dst.push((*s).to_string());
        }
    }
}

fn valid_id(s: &str, max_len: usize) -> bool {
    let bytes = s.as_bytes();
    if bytes.is_empty() || bytes.len() > max_len {
        return false;
    }
    if !bytes[0].is_ascii_lowercase() {
        return false;
    }
    bytes[1..]
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_')
}

fn valid_anim(s: &str) -> bool {
    if s == "none" {
        return true;
    }
    let Some((anim, frame)) = s.split_once('@') else {
        return false;
    };
    !anim.is_empty()
        && anim
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b == b'_')
        && !frame.is_empty()
        && frame.bytes().all(|b| b.is_ascii_digit())
}

/// 从 `CreatureDef(` 之后的第一个 `id: "..."` 提取物种 id（content-batch2 生物文件 / 蓝图 creatures.sample.ron 通用）。
fn extract_creature_ids(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;
    let needle = b"CreatureDef(";
    while i + needle.len() <= bytes.len() {
        if &bytes[i..i + needle.len()] == needle {
            // 在后续 400 字节内找 `id: "`
            let end = (i + 600).min(bytes.len());
            let mut j = i + needle.len();
            while j + 5 < end {
                if &bytes[j..j + 5] == b"id: \"" {
                    let start = j + 5;
                    if let Some(rel_end) = text[start..end].find('"') {
                        let id = &text[start..start + rel_end];
                        if valid_id(id, 48) {
                            out.push(id.to_string());
                        }
                    }
                    break;
                }
                j += 1;
            }
        }
        i += 1;
    }
    out
}

/// 提取 content-batch2 生物文件里的 `tags: ["a", "b"]`（CreatureDef 首段）。
fn extract_creature_tags(text: &str) -> Vec<String> {
    let Some(pos) = text.find("tags: [") else {
        return Vec::new();
    };
    let rest = &text[pos + 7..];
    let Some(end) = rest.find(']') else {
        return Vec::new();
    };
    rest[..end]
        .split(',')
        .filter_map(|s| {
            let t = s.trim().trim_matches('"');
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        })
        .collect()
}

fn walk_ron_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for ent in rd.flatten() {
        let p = ent.path();
        if p.is_dir() {
            walk_ron_files(&p, out);
        } else if p.extension().and_then(|e| e.to_str()) == Some("ron") {
            out.push(p);
        }
    }
}

// ───────────────────────────── 主流程 ─────────────────────────────

fn main() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .join("..")
        .join("..")
        .join("..")
        .join("..")
        .canonicalize()
        .unwrap_or_else(|_| manifest_dir.join("..").join("..").join("..").join(".."));
    let sample_path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| manifest_dir.join("..").join("..").join("blueprint").join("data").join("abilities_effects.sample.ron"));
    let audio_plan_path = manifest_dir.join("..").join("..").join("blueprint").join("AUDIO_PLAN.md");
    let blueprint_creatures = manifest_dir.join("..").join("..").join("blueprint").join("data").join("creatures.sample.ron");
    let wb_registry_path = repo_root.join("game").join("crates").join("wb_data").join("data").join("registry.ron");
    let content_root = repo_root.join("game-worktrees").join("content-batch2").join("content");
    let content_registry_path = content_root.join("registry.ron");

    let mut fatal = false;
    let mut notes: Vec<String> = Vec::new();

    // 1) 样例 RON
    let sample_text = match read_text(&sample_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("FATAL: {e}");
            std::process::exit(2);
        }
    };
    let parsed: Result<AbilitiesEffectsSample, _> =
        wb_data::load::ron_options().from_str::<AbilitiesEffectsSample>(&sample_text);
    let sample = match parsed {
        Ok(s) => s,
        Err(e) => {
            eprintln!("FATAL: RON 解析失败: {e}");
            std::process::exit(1);
        }
    };

    // 2) 注册表合并：wb_data 原型 ∪ content-batch2 ∪ §8.7 增补清单
    let mut reg = Registry::default();
    let wb_counts;
    match read_text(&wb_registry_path)
        .and_then(|t| wb_data::load::ron_options().from_str::<Registry>(&t).map_err(|e| format!("{e}")))
    {
        Ok(r) => {
            wb_counts = (r.tags.len(), r.status_effects.len(), r.events.len(), r.items.len(), r.weather.len());
            reg.tags.extend(r.tags);
            reg.biomes.extend(r.biomes);
            reg.damage_types.extend(r.damage_types);
            reg.status_effects.extend(r.status_effects);
            reg.traits.extend(r.traits);
            reg.events.extend(r.events);
            reg.items.extend(r.items);
            reg.weather.extend(r.weather);
            reg.intents.extend(r.intents);
            reg.state_tables.extend(r.state_tables);
            reg.states.extend(r.states);
            reg.zones.extend(r.zones);
            reg.targets.extend(r.targets);
            reg.forage.extend(r.forage);
            reg.event_kinds.extend(r.event_kinds);
        }
        Err(e) => {
            eprintln!("FATAL: 读取 wb_data registry 失败: {e}");
            std::process::exit(2);
        }
    }
    let mut content_loaded = false;
    let mut content_counts = (0usize, 0usize, 0usize, 0usize, 0usize);
    // 基线快照（content-batch2 @ feat/content-batch2 的 registry.ron，确定性；避免 live worktree 并发修改影响结果）
    let snapshot_path = manifest_dir.join("content_registry_snapshot.ron");
    if let Ok(t) = read_text(&snapshot_path) {
        match wb_data::load::ron_options().from_str::<Registry>(&t) {
            Ok(r) => {
                content_loaded = true;
                content_counts = (r.tags.len(), r.status_effects.len(), r.events.len(), r.items.len(), r.weather.len());
                dedup_extend(&mut reg.tags, &r.tags);
                dedup_extend(&mut reg.biomes, &r.biomes);
                dedup_extend(&mut reg.damage_types, &r.damage_types);
                dedup_extend(&mut reg.status_effects, &r.status_effects);
                dedup_extend(&mut reg.traits, &r.traits);
                dedup_extend(&mut reg.events, &r.events);
                dedup_extend(&mut reg.items, &r.items);
                dedup_extend(&mut reg.weather, &r.weather);
                dedup_extend(&mut reg.intents, &r.intents);
                dedup_extend(&mut reg.state_tables, &r.state_tables);
                dedup_extend(&mut reg.states, &r.states);
                dedup_extend(&mut reg.zones, &r.zones);
                dedup_extend(&mut reg.targets, &r.targets);
                dedup_extend(&mut reg.forage, &r.forage);
                dedup_extend(&mut reg.event_kinds, &r.event_kinds);
            }
            Err(e) => notes.push(format!("WARN: content registry 快照解析失败: {e}")),
        }
    }
    // live worktree registry（可选并集；若 content-batch2-fix 正在改且字段领先于 wb_data::Registry，则仅告警跳过）
    match read_text(&content_registry_path)
        .and_then(|t| wb_data::load::ron_options().from_str::<Registry>(&t).map_err(|e| format!("{e}")))
    {
        Ok(r) => {
            dedup_extend(&mut reg.tags, &r.tags);
            dedup_extend(&mut reg.biomes, &r.biomes);
            dedup_extend(&mut reg.damage_types, &r.damage_types);
            dedup_extend(&mut reg.status_effects, &r.status_effects);
            dedup_extend(&mut reg.traits, &r.traits);
            dedup_extend(&mut reg.events, &r.events);
            dedup_extend(&mut reg.items, &r.items);
            dedup_extend(&mut reg.weather, &r.weather);
            dedup_extend(&mut reg.intents, &r.intents);
            dedup_extend(&mut reg.state_tables, &r.state_tables);
            dedup_extend(&mut reg.states, &r.states);
            dedup_extend(&mut reg.zones, &r.zones);
            dedup_extend(&mut reg.targets, &r.targets);
            dedup_extend(&mut reg.forage, &r.forage);
            dedup_extend(&mut reg.event_kinds, &r.event_kinds);
        }
        Err(e) => {
            notes.push(format!("NOTE: live content-batch2 registry 跳过（wb_data::Registry 尚不识别新字段或正在修改）: {e}"));
        }
    }
    // 增补清单
    let content_status_set: BTreeSet<String> = if content_loaded {
        reg.status_effects.iter().cloned().collect()
    } else {
        BTreeSet::new()
    };
    dedup_const(&mut reg.status_effects, ADD_STATUS_CANONICAL);
    dedup_const(&mut reg.status_effects, ADD_STATUS_ALIASES);
    dedup_const(&mut reg.tags, ADD_TAGS);
    dedup_const(&mut reg.intents, ADD_INTENTS);
    dedup_const(&mut reg.states, ADD_STATES);
    dedup_const(&mut reg.events, ADD_EVENTS);
    dedup_const(&mut reg.event_kinds, ADD_EVENT_KINDS);
    // 去重（保持顺序）
    for list in [
        &mut reg.tags,
        &mut reg.biomes,
        &mut reg.damage_types,
        &mut reg.status_effects,
        &mut reg.traits,
        &mut reg.events,
        &mut reg.items,
        &mut reg.weather,
        &mut reg.intents,
        &mut reg.state_tables,
        &mut reg.states,
        &mut reg.zones,
        &mut reg.targets,
        &mut reg.forage,
        &mut reg.event_kinds,
    ] {
        let mut seen = BTreeSet::new();
        list.retain(|s| seen.insert(s.clone()));
    }
    let idx = RegIdx::build(&reg);

    // 3) 物种集合（content-batch2 生物文件 + 蓝图 creatures.sample.ron）
    let mut species: BTreeMap<String, usize> = BTreeMap::new();
    let mut species_tags: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut ron_files = Vec::new();
    walk_ron_files(&content_root.join("creatures"), &mut ron_files);
    for f in &ron_files {
        if let Ok(t) = read_text(f) {
            for id in extract_creature_ids(&t) {
                let n = species.len();
                species.entry(id.clone()).or_insert(n);
                let tags = extract_creature_tags(&t);
                if !tags.is_empty() {
                    species_tags.entry(id).or_insert(tags);
                }
            }
        }
    }
    if let Ok(t) = read_text(&blueprint_creatures) {
        for id in extract_creature_ids(&t) {
            let n = species.len();
            species.entry(id).or_insert(n);
        }
    }
    let all_creatures = species.clone();

    let ctx = CheckCtx {
        reg: &reg,
        idx: &idx,
        species: &species,
        all_creatures: &all_creatures,
    };

    // 4) 解析结果统计
    let n_status = sample.status_effects.len();
    let n_ability = sample.abilities.len();
    let n_spell = sample.spells.len();
    let n_disease = sample.diseases.len();
    let n_spread = sample.spread_defs.len();
    let total = n_status + n_ability + n_spell + n_disease + n_spread;

    let file = "abilities_effects.sample.ron";
    let mut diags: Vec<ContentDiagnostic> = Vec::new();
    let mut schema_errs: Vec<String> = Vec::new();
    let mut schema_warns: Vec<String> = Vec::new();
    macro_rules! serr {
        ($($arg:tt)*) => { schema_errs.push(format!($($arg)*)) };
    }
    macro_rules! swarn {
        ($($arg:tt)*) => { schema_warns.push(format!($($arg)*)) };
    }

    let audio_text = read_text(&audio_plan_path).unwrap_or_default();
    let canonical_status: BTreeSet<&str> = ADD_STATUS_CANONICAL.iter().copied().collect();
    let canonical_status_all: BTreeSet<String> = ADD_STATUS_CANONICAL
        .iter()
        .chain(ADD_STATUS_ALIASES.iter())
        .map(|s| s.to_string())
        .collect();
    let spread_ids: BTreeSet<String> = sample.spread_defs.iter().map(|s| s.id.clone()).collect();

    // 唯一 id
    let mut seen_ids: BTreeSet<String> = BTreeSet::new();
    let mut all_ids: Vec<(&str, &str)> = Vec::new();

    // 5) 逐条校验
    // ── 5.1 StatusEffectDef ──
    let mut cat_counts: BTreeMap<String, usize> = BTreeMap::new();
    for s in &sample.status_effects {
        let id = s.id.as_str();
        all_ids.push(("status", id));
        if !seen_ids.insert(id.to_string()) {
            serr!("重复 id `{id}`");
        }
        if !valid_id(id, 32) {
            serr!("[{id}] id 不匹配 ^[a-z][a-z0-9_]{{1,31}}$");
        }
        *cat_counts.entry(format!("{:?}", s.category)).or_default() += 1;
        if s.loc.is_some() && s.loc.as_deref() != Some(format!("status.{id}").as_str()) {
            serr!("[{id}] loc 应为 `status.{id}` 或缺省");
        }
        if let Some(icon) = &s.icon_id {
            if icon != &format!("icon_status_{id}") {
                serr!("[{id}] icon_id `{icon}` 应为 `icon_status_{id}`");
            }
        }
        if !(1..=9).contains(&s.max_stacks) {
            serr!("[{id}] max_stacks {} 超出 1..=9", s.max_stacks);
        }
        if matches!(s.stacking, Stacking::Refresh | Stacking::Unique) && s.max_stacks != 1 {
            serr!("[{id}] Refresh/Unique 要求 max_stacks == 1");
        }
        if s.duration_ticks > 9600 {
            serr!("[{id}] duration_ticks {} > 9600", s.duration_ticks);
        }
        if let Some(p) = s.period_ticks {
            if !matches!(p, 10 | 20 | 40) {
                serr!("[{id}] period_ticks Some({p}) 不在 {{10, 20, 40}}");
            }
        }
        if s.duration_ticks == 0
            && s.remove_conditions.is_empty()
            && s.remove_events.is_empty()
            && s.dispel_by.is_empty()
        {
            serr!("[{id}] duration_ticks == 0 需要非空 remove_conditions/remove_events/dispel_by");
        }
        if !s.tick_effect.is_empty() && s.period_ticks.is_none() {
            serr!("[{id}] tick_effect 非空必须设置 period_ticks（Some(10|20|40)）");
        }
        for m in &s.modifiers {
            if !MOD_STATS.contains(&m.stat.as_str()) {
                serr!("[{id}] Modifier.stat `{}` 不在 §2.3 闭集", m.stat);
            }
            match m.op {
                ModOp::Mul => {
                    if !(0..=8192).contains(&m.value) {
                        serr!("[{id}] Modifier({}, Mul, {}) 超出 [0, 8192]（Q12 raw bits）", m.stat, m.value);
                    }
                }
                ModOp::Set => {
                    if !SET_STATS.contains(&m.stat.as_str()) {
                        serr!("[{id}] Modifier({}, Set) 仅允许 speed_mul/hunger_rate_mul/thirst_rate_mul", m.stat);
                    }
                }
                ModOp::Add => {}
            }
        }
        if s.lod_min > 3 {
            serr!("[{id}] lod_min {} > 3", s.lod_min);
        }
        for ev in &s.remove_events {
            if !idx.events.contains_key(ev) {
                serr!("[{id}] remove_events `{ev}` 不在 registry.events");
            }
        }
        for t in &s.immunity_tags {
            if !idx.tags.contains_key(t) {
                serr!("[{id}] immunity_tags `{t}` 不在 registry.tags");
            }
        }
        for c in &s.conflicts_with {
            if !canonical_status_all.contains(c) {
                serr!("[{id}] conflicts_with `{c}` 不在 §3 状态表");
            }
            if c == id {
                serr!("[{id}] conflicts_with 自引用");
            }
        }
        if let Some(c) = &s.contagion {
            if !spread_ids.contains(c) {
                serr!("[{id}] contagion `{c}` 不在 spread_defs");
            }
        }
        // wb_data 真实校验
        let p = format!("status_effects[{id}]");
        for (i, ef) in s.on_apply.iter().enumerate() {
            validate_effect(ef, &format!("{p}.on_apply[{i}]"), &ctx, file, id, &mut diags);
        }
        for (i, ef) in s.tick_effect.iter().enumerate() {
            validate_effect(ef, &format!("{p}.tick_effect[{i}]"), &ctx, file, id, &mut diags);
        }
        for (i, ef) in s.on_expire.iter().enumerate() {
            validate_effect(ef, &format!("{p}.on_expire[{i}]"), &ctx, file, id, &mut diags);
        }
        for (i, c) in s.remove_conditions.iter().enumerate() {
            validate_condition(c, &format!("{p}.remove_conditions[{i}]"), &ctx, file, id, &mut diags);
        }
        // 交叉引用：effects 中的状态 id 必须在 §3 表
        let mut refs = Vec::new();
        for ef in s.on_apply.iter().chain(s.tick_effect.iter()).chain(s.on_expire.iter()) {
            collect_status_refs(ef, &mut refs);
        }
        for r in refs {
            if !canonical_status_all.contains(&r) {
                serr!("[{id}] 引用的状态 `{r}` 不在 §3 状态表");
            }
        }
    }

    // ── 5.2 AbilityDef ──
    let mut kind_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut anim_counts: BTreeMap<String, usize> = BTreeMap::new();
    for a in &sample.abilities {
        let id = a.id.as_str();
        all_ids.push(("ability", id));
        if !seen_ids.insert(id.to_string()) {
            serr!("重复 id `{id}`");
        }
        if !valid_id(id, 32) {
            serr!("[{id}] id 不匹配 ^[a-z][a-z0-9_]{{1,31}}$");
        }
        *kind_counts.entry(format!("{:?}", a.kind)).or_default() += 1;
        *anim_counts.entry(a.animation_event.clone()).or_default() += 1;
        if a.loc.is_some() && a.loc.as_deref() != Some(format!("ability.{id}").as_str()) {
            serr!("[{id}] loc 应为 `ability.{id}` 或缺省");
        }
        if let Some(icon) = &a.icon_id {
            if icon != &format!("icon_ability_{id}") {
                serr!("[{id}] icon_id `{icon}` 应为 `icon_ability_{id}`");
            }
        }
        if a.cooldown > 4000 {
            serr!("[{id}] cooldown {} > 4000", a.cooldown);
        }
        if a.range_cells > 20 {
            serr!("[{id}] range_cells {} > 20", a.range_cells);
        }
        match a.shape {
            Shape::Cone { deg } => {
                if !(15..=180).contains(&deg) {
                    serr!("[{id}] Cone.deg {deg} 超出 [15, 180]");
                }
            }
            Shape::Circle { radius } => {
                if !(1..=8).contains(&radius) {
                    serr!("[{id}] Circle.radius {radius} 超出 [1, 8]");
                }
            }
            Shape::Aura { radius } => {
                if !(1..=20).contains(&radius) {
                    serr!("[{id}] Aura.radius {radius} 超出 [1, 20]");
                }
            }
            Shape::Melee { reach } => {
                if !(1..=2).contains(&reach) {
                    serr!("[{id}] Melee.reach {reach} 超出 [1, 2]");
                }
            }
            Shape::Single | Shape::Line => {}
        }
        if a.kind == AbilityKind::Aura && a.target != TargetKind::SelfTarget {
            serr!("[{id}] Aura 能力 target 必须为 Self");
        }
        if matches!(a.kind, AbilityKind::Passive | AbilityKind::Reaction) {
            if let Some(c) = &a.cost {
                if !matches!(c, Cost::Hp(_)) {
                    serr!("[{id}] Passive/Reaction cost 只能为 None 或 Hp");
                }
            }
        }
        if !valid_anim(&a.animation_event) {
            serr!("[{id}] animation_event `{}` 不匹配 `^(none|[a-z_]+@[0-9]+)$`", a.animation_event);
        }
        if !["cr_", "hum_", "pwr_", "wx_", "stg_"].iter().any(|p| a.sfx_cue.starts_with(p)) {
            serr!("[{id}] sfx_cue `{}` 前缀不在 cr_/hum_/pwr_/wx_/stg_", a.sfx_cue);
        }
        if !audio_text.is_empty() && !audio_text.contains(&a.sfx_cue) {
            serr!("[{id}] sfx_cue `{}` 不在 AUDIO_PLAN.md", a.sfx_cue);
        }
        if a.lod_note.trim().is_empty() {
            serr!("[{id}] lod_note 不能为空");
        }
        if a.tags.is_empty() {
            serr!("[{id}] tags 不能为空");
        }
        if let Some(cost) = &a.cost {
            check_cost(cost, id, &idx, &mut schema_errs);
        }
        for ev in &a.trigger_events {
            if !idx.events.contains_key(ev) {
                serr!("[{id}] trigger_events `{ev}` 不在 registry.events");
            }
        }
        // Spawn/Summon count ≤ 4（AB-V09）
        let mut spawns = Vec::new();
        for ef in &a.effects {
            collect_spawns(ef, &mut spawns);
        }
        for (sp, cnt) in &spawns {
            if *cnt > 4 {
                serr!("[{id}] Spawn/Summon `{sp}` count {cnt} > 4（AB-V09）");
            }
        }
        let p = format!("abilities[{id}]");
        for (i, ef) in a.effects.iter().enumerate() {
            validate_effect(ef, &format!("{p}.effects[{i}]"), &ctx, file, id, &mut diags);
        }
        for (i, c) in a.conditions.iter().enumerate() {
            validate_condition(c, &format!("{p}.conditions[{i}]"), &ctx, file, id, &mut diags);
        }
        let mut refs = Vec::new();
        for ef in &a.effects {
            collect_status_refs(ef, &mut refs);
        }
        for c in &a.conditions {
            collect_status_refs_cond(c, &mut refs);
        }
        for r in refs {
            if !canonical_status_all.contains(&r) {
                serr!("[{id}] 引用的状态 `{r}` 不在 §3 状态表");
            }
        }
    }

    // ── 5.3 SpellDef ──
    let mut school_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut spell_kind_counts: BTreeMap<String, usize> = BTreeMap::new();
    for sp in &sample.spells {
        let id = sp.id.as_str();
        all_ids.push(("spell", id));
        if !seen_ids.insert(id.to_string()) {
            serr!("重复 id `{id}`");
        }
        if !valid_id(id, 40) {
            serr!("[{id}] id 不匹配 ^[a-z][a-z0-9_]{{1,39}}$");
        }
        *school_counts.entry(format!("{:?}", sp.school)).or_default() += 1;
        *spell_kind_counts.entry(format!("{:?}", sp.kind)).or_default() += 1;
        if sp.loc.is_some() && sp.loc.as_deref() != Some(format!("spell.{id}").as_str()) {
            serr!("[{id}] loc 应为 `spell.{id}` 或缺省");
        }
        if let Some(icon) = &sp.icon_id {
            if icon != &format!("icon_{id}") {
                serr!("[{id}] icon_id `{icon}` 应为 `icon_{id}`（SP-V01）");
            }
        }
        if !valid_id(id, 40) || !(id.starts_with("spell_") || id.starts_with("ritual_")) {
            serr!("[{id}] 前缀必须为 spell_ 或 ritual_");
        }
        if !(1..=400).contains(&sp.cast_time) {
            serr!("[{id}] cast_time {} 超出 1..=400", sp.cast_time);
        }
        if sp.cooldown > 1600 {
            serr!("[{id}] cooldown {} > 1600", sp.cooldown);
        }
        if sp.range_cells > 8 {
            serr!("[{id}] range_cells {} > 8", sp.range_cells);
        }
        let max_radius = if sp.kind == SpellKind::Ritual { 4 } else { 3 };
        match sp.shape {
            Shape::Circle { radius } | Shape::Aura { radius } => {
                if radius > max_radius {
                    serr!("[{id}] radius {radius} > {max_radius}（{:?}）", sp.kind);
                }
            }
            _ => {}
        }
        match sp.kind {
            SpellKind::Ritual => {
                if !matches!(sp.caster, Caster::Building(_)) {
                    serr!("[{id}] Ritual 必须 caster: Building");
                }
                if sp.cast_time < 100 {
                    serr!("[{id}] Ritual cast_time {} < 100", sp.cast_time);
                }
                if !matches!(sp.cost, Cost::Items(_)) {
                    serr!("[{id}] Ritual 必须 cost: Items");
                }
            }
            SpellKind::Spell => {
                if !matches!(sp.caster, Caster::Creature(_) | Caster::Job(_)) {
                    serr!("[{id}] Spell caster 必须为 Creature 或 Job");
                }
            }
        }
        match &sp.caster {
            Caster::Job(j) => {
                if !KNOWN_JOBS.contains(&j.as_str()) {
                    serr!("[{id}] caster Job `{j}` 不存在（content-batch2/总表）");
                }
            }
            Caster::Building(b) => {
                if !KNOWN_BUILDINGS.contains(&b.as_str()) {
                    serr!("[{id}] caster Building `{b}` 不存在（content-batch2/总表）");
                }
            }
            Caster::Creature(c) => {
                if !species.contains_key(c.as_str()) {
                    serr!("[{id}] caster Creature `{c}` 不存在（content-batch2/creatures.sample）");
                }
            }
        }
        check_cost(&sp.cost, id, &idx, &mut schema_errs);
        if sp.boundary_note.trim().is_empty()
            || !["PlagueRun", "PowerOp", "BlessingDef", "Doom"]
                .iter()
                .any(|k| sp.boundary_note.contains(k))
        {
            serr!("[{id}] boundary_note 必须提及 21 章边界关键词（PlagueRun/PowerOp/BlessingDef/Doom）");
        }
        if !valid_anim(&sp.animation_event) {
            serr!("[{id}] animation_event `{}` 非法", sp.animation_event);
        }
        if !["cr_", "hum_", "pwr_", "wx_", "stg_"].iter().any(|p| sp.sfx_cue.starts_with(p)) {
            serr!("[{id}] sfx_cue `{}` 前缀非法", sp.sfx_cue);
        }
        if !audio_text.is_empty() && !audio_text.contains(&sp.sfx_cue) {
            serr!("[{id}] sfx_cue `{}` 不在 AUDIO_PLAN.md", sp.sfx_cue);
        }
        let mut spawns = Vec::new();
        for ef in &sp.effects {
            collect_spawns(ef, &mut spawns);
        }
        for (s, cnt) in &spawns {
            if *cnt > 4 {
                serr!("[{id}] Spawn/Summon `{s}` count {cnt} > 4（SP-V06）");
            }
        }
        let p = format!("spells[{id}]");
        for (i, ef) in sp.effects.iter().enumerate() {
            validate_effect(ef, &format!("{p}.effects[{i}]"), &ctx, file, id, &mut diags);
        }
        for (i, c) in sp.conditions.iter().enumerate() {
            validate_condition(c, &format!("{p}.conditions[{i}]"), &ctx, file, id, &mut diags);
        }
        let mut refs = Vec::new();
        for ef in &sp.effects {
            collect_status_refs(ef, &mut refs);
        }
        for r in refs {
            if !canonical_status_all.contains(&r) {
                serr!("[{id}] 引用的状态 `{r}` 不在 §3 状态表");
            }
        }
    }

    // ── 5.4 DiseaseDef ──
    let symptom_whitelist: BTreeSet<&str> = ["chilled", "bleeding", "necrosis", "exhausted", "insomnia"]
        .into_iter()
        .collect();
    for d in &sample.diseases {
        let id = d.id.as_str();
        all_ids.push(("disease", id));
        if !seen_ids.insert(id.to_string()) {
            serr!("重复 id `{id}`");
        }
        if !valid_id(id, 32) {
            serr!("[{id}] id 不匹配 ^[a-z][a-z0-9_]{{1,31}}$");
        }
        if d.loc.is_some() && d.loc.as_deref() != Some(format!("disease.{id}").as_str()) {
            serr!("[{id}] loc 应为 `disease.{id}` 或缺省");
        }
        let st = &d.strain;
        if st.id != id {
            serr!("[{id}] strain.id `{}` != id", st.id);
        }
        let expected_icon = format!("icon_plague_{id}");
        if st.icon != expected_icon {
            serr!("[{id}] strain.icon `{}` != `{expected_icon}`", st.icon);
        }
        if let Some(icon) = &d.icon_id {
            if icon != &expected_icon {
                serr!("[{id}] icon_id `{icon}` != `{expected_icon}`");
            }
        }
        if st.lethality > 1000 || st.infectivity > 1000 || st.distant_infectivity > 1000 {
            serr!("[{id}] strain lethality/infectivity/distant_infectivity 超出 0..=1000‰");
        }
        if d.lethality_permille != st.lethality {
            serr!("[{id}] lethality_permille {} != strain.lethality {}", d.lethality_permille, st.lethality);
        }
        if d.immunity_ticks != st.immunity_ticks {
            serr!("[{id}] immunity_ticks {} != strain.immunity_ticks {}", d.immunity_ticks, st.immunity_ticks);
        }
        if d.course_ticks != st.limit_ticks {
            serr!("[{id}] course_ticks {} != strain.limit_ticks {}", d.course_ticks, st.limit_ticks);
        }
        if st.limit_ticks == 0 || st.limit_ticks > 9600 {
            serr!("[{id}] strain.limit_ticks {} 超出 1..=9600", st.limit_ticks);
        }
        if st.base_lethality_speed > 200 {
            serr!("[{id}] base_lethality_speed {} > 200（≤20%/季）", st.base_lethality_speed);
        }
        if d.incubation_ticks as u32 >= d.course_ticks {
            serr!("[{id}] incubation_ticks {} >= course_ticks {}", d.incubation_ticks, d.course_ticks);
        }
        if d.channels.is_empty() {
            serr!("[{id}] channels 不能为空");
        }
        let mut has_caravan = false;
        let mut has_air = false;
        let mut has_water = false;
        let mut has_soil = false;
        let mut has_food = false;
        let mut has_vector = false;
        let mut has_contact = false;
        for ch in &d.channels {
            match ch {
                Channel::Contact => has_contact = true,
                Channel::Air { radius } => {
                    has_air = true;
                    if !(1..=4).contains(radius) {
                        serr!("[{id}] Air.radius {radius} 超出 [1, 4]");
                    }
                }
                Channel::Vector(sp) => {
                    has_vector = true;
                    if !species.contains_key(sp.as_str()) {
                        serr!("[{id}] Vector 物种 `{sp}` 不存在");
                    } else if !species_tags.get(sp.as_str()).map(|t| t.iter().any(|x| x == "vector")).unwrap_or(false) {
                        swarn!("[{id}] Vector 物种 `{sp}` 存在但 content-batch2 尚未打 `vector` 标签（待 content 侧补）");
                    }
                }
                Channel::Caravan => has_caravan = true,
                Channel::Water => has_water = true,
                Channel::Soil => has_soil = true,
                Channel::Food => has_food = true,
            }
        }
        if has_caravan && st.distant_infectivity == 0 {
            serr!("[{id}] Caravan 通道要求 distant_infectivity > 0");
        }
        if d.spread_ids.is_empty() {
            serr!("[{id}] spread_ids 不能为空");
        }
        for sid in &d.spread_ids {
            if !spread_ids.contains(sid) {
                serr!("[{id}] spread_ids `{sid}` 不在 spread_defs");
            }
        }
        let expect_spread = |need: bool, sid: &str, errs: &mut Vec<String>, tag: &str| {
            if need && !d.spread_ids.iter().any(|x| x == sid) {
                errs.push(format!("[{tag}] 通道缺少对应 spread_id `{sid}`"));
            }
        };
        expect_spread(has_contact, "plague_contact", &mut schema_errs, id);
        expect_spread(has_air, "plague_air", &mut schema_errs, id);
        expect_spread(has_water, "plague_water", &mut schema_errs, id);
        expect_spread(has_soil, "plague_soil", &mut schema_errs, id);
        expect_spread(has_food, "plague_food", &mut schema_errs, id);
        expect_spread(has_vector, "plague_vector", &mut schema_errs, id);
        expect_spread(has_caravan, "plague_caravan", &mut schema_errs, id);
        // symptoms
        let mut prev: Option<u32> = None;
        for (i, (tick, st_id, prob)) in d.symptoms.iter().enumerate() {
            if let Some(pv) = prev {
                if *tick <= pv {
                    serr!("[{id}] symptoms[{i}] 起始 tick {tick} 未严格递增（前值 {pv}）");
                }
            }
            prev = Some(*tick);
            if *tick >= d.course_ticks {
                serr!("[{id}] symptoms[{i}] 起始 tick {tick} >= course_ticks {}", d.course_ticks);
            }
            if !canonical_status.contains(st_id.as_str()) {
                serr!("[{id}] symptoms[{i}] 状态 `{st_id}` 不在 §3 状态表");
            }
            if !(prob.0 > 0 && prob.0 <= 4096) {
                serr!("[{id}] symptoms[{i}] 概率 {prob} 超出 (0, 1]");
            }
            let cat = sample
                .status_effects
                .iter()
                .find(|s| s.id == *st_id)
                .map(|s| s.category);
            if let Some(c) = cat {
                let ok = matches!(c, EffectCategory::Disease | EffectCategory::Physical | EffectCategory::Mental)
                    || symptom_whitelist.contains(st_id.as_str());
                if !ok {
                    serr!("[{id}] symptoms[{i}] 状态 `{st_id}` 类别 {:?} 不在 DI-V06 白名单", c);
                }
            }
        }
        if d.symptoms.is_empty() {
            serr!("[{id}] 至少 1 个症状");
        } else {
            let first = d.symptoms[0].1.as_str();
            if !matches!(first, "plagued" | "sickened" | "coughing" | "fever" | "poisoned" | "chilled") {
                serr!("[{id}] 首个症状应为 plagued/sickened/coughing/fever/poisoned/chilled，实为 `{first}`");
            }
        }
        let p = format!("diseases[{id}]");
        for (i, ef) in d.on_recover.iter().enumerate() {
            validate_effect(ef, &format!("{p}.on_recover[{i}]"), &ctx, file, id, &mut diags);
        }
        for (i, ef) in d.on_death.iter().enumerate() {
            validate_effect(ef, &format!("{p}.on_death[{i}]"), &ctx, file, id, &mut diags);
            if has_forbidden_death_atom(ef) {
                serr!("[{id}] on_death 不得含 Spawn/Summon/SpawnCorpseVariant（DI-V07）");
            }
        }
        let mut refs = Vec::new();
        for (_, sid, _) in &d.symptoms {
            refs.push(sid.clone());
        }
        for ef in d.on_recover.iter().chain(d.on_death.iter()) {
            collect_status_refs(ef, &mut refs);
        }
        for r in refs {
            if !canonical_status_all.contains(&r) {
                serr!("[{id}] 引用的状态 `{r}` 不在 §3 状态表");
            }
        }
    }

    // ── 5.5 SpreadDef ──
    for s in &sample.spread_defs {
        let id = s.id.as_str();
        all_ids.push(("spread", id));
        if !seen_ids.insert(id.to_string()) {
            serr!("重复 id `{id}`");
        }
        if !valid_id(id, 32) {
            serr!("[{id}] id 不匹配 ^[a-z][a-z0-9_]{{1,31}}$");
        }
        if s.channel != SpreadChannel::Disease {
            swarn!("[{id}] channel {:?}（本稿 7 条基础传播均为 Disease）", s.channel);
        }
        if s.max_infected == 0 {
            serr!("[{id}] max_infected 必须 > 0");
        }
        if !(0..=4096).contains(&s.rate_per_tick.0) {
            serr!("[{id}] rate_per_tick {} 超出 [0, 1]", s.rate_per_tick);
        }
        if let SpreadProcess::Air { radius } = s.process {
            if !(1..=4).contains(&radius) {
                serr!("[{id}] process Air.radius {radius} 超出 [1, 4]");
            }
        }
        for tr in &s.triggers {
            if let SpreadTrigger::Event(ev) = tr {
                if !idx.events.contains_key(ev) {
                    serr!("[{id}] trigger Event(`{ev}`) 不在 registry.events");
                }
            }
        }
        let p = format!("spread_defs[{id}]");
        for (i, c) in s.carriers.iter().enumerate() {
            validate_condition(c, &format!("{p}.carriers[{i}]"), &ctx, file, id, &mut diags);
        }
        for (i, c) in s.susceptibles.iter().enumerate() {
            validate_condition(c, &format!("{p}.susceptibles[{i}]"), &ctx, file, id, &mut diags);
        }
        for (i, ef) in s.on_infect.iter().enumerate() {
            validate_effect(ef, &format!("{p}.on_infect[{i}]"), &ctx, file, id, &mut diags);
        }
        for (i, ef) in s.on_recover.iter().enumerate() {
            validate_effect(ef, &format!("{p}.on_recover[{i}]"), &ctx, file, id, &mut diags);
        }
        let mut refs = Vec::new();
        for c in s.carriers.iter().chain(s.susceptibles.iter()) {
            collect_status_refs_cond(c, &mut refs);
        }
        for ef in s.on_infect.iter().chain(s.on_recover.iter()) {
            collect_status_refs(ef, &mut refs);
        }
        for r in refs {
            if !canonical_status_all.contains(&r) {
                serr!("[{id}] 引用的状态 `{r}` 不在 §3 状态表");
            }
        }
    }

    // 6) 输出
    let stats = count(&diags);
    println!("=== abilities_effects_verify（只读校验，wb_data 真实 DSL 原子 + 拟议 R0 v0.4 内容 schema） ===");
    println!("sample: {}", sample_path.display());
    println!(
        "registry merged: wb_data(tags={}, status={}, events={}, items={}, weather={}) + content-batch2(tags={}, status={}, events={}, items={}, weather={}) + addendum(status={}, tags={}, intents={}, states={}, events={}) -> merged(tags={}, status={}, events={}, items={}, weather={}, intents={}, states={}, biomes={})",
        wb_counts.0, wb_counts.1, wb_counts.2, wb_counts.3, wb_counts.4,
        content_counts.0, content_counts.1, content_counts.2, content_counts.3, content_counts.4,
        ADD_STATUS_CANONICAL.len(), ADD_TAGS.len(), ADD_INTENTS.len(), ADD_STATES.len(), ADD_EVENTS.len(),
        reg.tags.len(), reg.status_effects.len(), reg.events.len(), reg.items.len(), reg.weather.len(), reg.intents.len(), reg.states.len(), reg.biomes.len(),
    );
    println!("content-batch2 registry loaded: {content_loaded}");
    println!("species: {}（content-batch2 creatures + creatures.sample.ron）", species.len());
    println!(
        "parse: OK  StatusEffectDef={n_status} AbilityDef={n_ability} SpellDef={n_spell} DiseaseDef={n_disease} SpreadDef={n_spread} total={total}"
    );
    println!("status categories: {:?}", cat_counts);
    println!("ability kinds: {:?}", kind_counts);
    println!("ability animations: {:?}", anim_counts);
    println!("spell kinds: {:?} schools: {:?}", spell_kind_counts, school_counts);
    println!("--- schema checks: errors={} warnings={}", schema_errs.len(), schema_warns.len());
    for e in &schema_errs {
        println!("  ERROR {e}");
    }
    for w in &schema_warns {
        println!("  WARN  {w}");
    }
    println!("--- wb_data validate_effect/validate_condition: errors={} warnings={}", stats.errors, stats.warnings);
    for d in &diags {
        if d.is_error() {
            println!("  {}", d.render());
        }
    }
    for d in &diags {
        if !d.is_error() {
            println!("  {}", d.render());
        }
    }
    for n in &notes {
        println!("  {n}");
    }
    // content-batch2 状态覆盖统计（文档 P0-2 复核）
    let content_status: Vec<String> = if content_loaded {
        let mut v: Vec<String> = content_status_set.iter().cloned().collect();
        v.sort();
        v
    } else {
        Vec::new()
    };
    if !content_status.is_empty() {
        let missing: Vec<&String> = content_status
            .iter()
            .filter(|s| !canonical_status_all.contains(*s))
            .collect();
        println!(
            "content-batch2 status_effects: {} 项，未覆盖（不在 §3 92 表）: {}",
            content_status.len(),
            if missing.is_empty() {
                "0".to_string()
            } else {
                missing.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")
            }
        );
        let add_n: Vec<&str> = ADD_STATUS_CANONICAL
            .iter()
            .copied()
            .filter(|s| !content_status_set.contains(*s))
            .collect();
        println!("§3 92 表中 content-batch2 registry 尚未登记的: {} 项（见文档 §8.7 增补清单）", add_n.len());
    }
    let total_errors = stats.errors + schema_errs.len();
    let total_warnings = stats.warnings + schema_warns.len();
    println!("--- TOTAL: errors={total_errors} warnings={total_warnings}");
    if total_errors == 0 {
        println!("RESULT: PASS {total}/{total} parsed; 0 error（{n_status} status + {n_ability} ability + {n_spell} spell + {n_disease} disease + {n_spread} spread）");
    } else {
        println!("RESULT: FAIL ({total_errors} error)");
        fatal = true;
    }
    if fatal {
        std::process::exit(1);
    }
}

fn check_cost(cost: &Cost, id: &str, idx: &RegIdx, errs: &mut Vec<String>) {
    if let Cost::Items(items) = cost {
        if items.is_empty() {
            errs.push(format!("[{id}] cost: Items 不能为空"));
        }
        for (item, qty) in items {
            if !idx.items.contains_key(item) {
                errs.push(format!("[{id}] cost Items `{item}` 不在 registry.items"));
            }
            if *qty == 0 || *qty > 10 {
                errs.push(format!("[{id}] cost Items `{item}` 数量 {qty} 超出 1..=10"));
            }
        }
    }
}

// ───────────────────────────── AST 遍历辅助 ─────────────────────────────

fn collect_status_refs(ef: &Effect, out: &mut Vec<String>) {
    match ef {
        Effect::ApplyEffect(id, _, _)
        | Effect::RemoveEffect(id) => out.push(id.clone()),
        Effect::ApplyEffectTo(_, id, _, _) | Effect::RemoveEffectFrom(_, id) => out.push(id.clone()),
        Effect::Chain(v) | Effect::Choose(v) => {
            for e in v {
                collect_status_refs(e, out);
            }
        }
        Effect::Chance(_, e) | Effect::ForEach(_, e) | Effect::Once(_, e) | Effect::WithCooldown(_, _, e) => {
            collect_status_refs(e, out)
        }
        Effect::If(c, a, b) => {
            collect_status_refs_cond(c, out);
            collect_status_refs(a, out);
            collect_status_refs(b, out);
        }
        Effect::PickNeighbor { require, effect, .. } => {
            for c in require {
                collect_status_refs_cond(c, out);
            }
            collect_status_refs(effect, out);
        }
        _ => {}
    }
}

fn collect_status_refs_cond(c: &Condition, out: &mut Vec<String>) {
    match c {
        Condition::HasEffect(id) | Condition::HasEffectOf(_, id) => out.push(id.clone()),
        Condition::All(v) | Condition::Any(v) => {
            for x in v {
                collect_status_refs_cond(x, out);
            }
        }
        Condition::Not(x) => collect_status_refs_cond(x, out),
        Condition::Exists(sel) => collect_selector_status_refs(sel, out),
        Condition::First(sel, sub) | Condition::Count(sel, sub) => {
            collect_selector_status_refs(sel, out);
            collect_status_refs_cond(sub, out);
        }
        _ => {}
    }
}

fn collect_selector_status_refs(sel: &wb_data::dsl::Selector, out: &mut Vec<String>) {
    match sel {
        wb_data::dsl::Selector::AllIn(_, c) => collect_status_refs_cond(c, out),
        _ => {}
    }
}

fn collect_spawns(ef: &Effect, out: &mut Vec<(String, u8)>) {
    match ef {
        Effect::Spawn(sp, cnt, _) | Effect::Summon(sp, cnt) => out.push((sp.clone(), *cnt)),
        Effect::Chain(v) | Effect::Choose(v) => {
            for e in v {
                collect_spawns(e, out);
            }
        }
        Effect::Chance(_, e) | Effect::ForEach(_, e) | Effect::Once(_, e) | Effect::WithCooldown(_, _, e) => {
            collect_spawns(e, out)
        }
        Effect::If(_, a, b) => {
            collect_spawns(a, out);
            collect_spawns(b, out);
        }
        Effect::PickNeighbor { effect, .. } => collect_spawns(effect, out),
        _ => {}
    }
}

fn has_forbidden_death_atom(ef: &Effect) -> bool {
    match ef {
        Effect::Spawn(..) | Effect::Summon(..) | Effect::SpawnCorpseVariant(..) => true,
        Effect::Chain(v) | Effect::Choose(v) => v.iter().any(has_forbidden_death_atom),
        Effect::Chance(_, e) | Effect::ForEach(_, e) | Effect::Once(_, e) | Effect::WithCooldown(_, _, e) => {
            has_forbidden_death_atom(e)
        }
        Effect::If(_, a, b) => has_forbidden_death_atom(a) || has_forbidden_death_atom(b),
        Effect::PickNeighbor { effect, .. } => has_forbidden_death_atom(effect),
        _ => false,
    }
}

// 保留 Dice 引用（拟议 schema 通过 wb_data::schema::creature::Dice 反序列化 DamageDice 的骰子参数）。
#[allow(dead_code)]
fn _dice_type_anchor(_d: Dice) {}
