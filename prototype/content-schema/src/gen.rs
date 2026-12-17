//! 压力数据集生成器（确定性，不依赖 rand crate）：生成 N 个生物 / M 条 trigger→when→then 规则，
//! 全部通过同一套校验管线。用于 `--gen N --rules M --out DIR` 与 `--bench`。
//!
//! 生物：约 10 个 abstract 模板 + 若干具体生物（约 70% extends 模板，其余独立），约 25% 带 1–2 个变体、约 10% 带成长阶段。
//! 规则：3 个 Template + 其余为 Handwritten / Derived / Variant 三种 source 混合，约 20% 为 Tick 周期规则。

use crate::index::mix64;
use crate::model::*;

#[derive(Clone, Copy, Debug)]
enum Arch {
    Grazer,
    Herd,
    Browser,
    Predator,
    PackPredator,
    Fantasy,
    Undead,
    Elemental,
    Giant,
    Myth,
    Demon,
    Sapient,
}

const ARCHS: [Arch; 12] = [
    Arch::Grazer,
    Arch::Herd,
    Arch::Browser,
    Arch::Predator,
    Arch::PackPredator,
    Arch::Fantasy,
    Arch::Undead,
    Arch::Elemental,
    Arch::Giant,
    Arch::Myth,
    Arch::Demon,
    Arch::Sapient,
];

impl Arch {
    fn name(self) -> &'static str {
        match self {
            Arch::Grazer => "grazer",
            Arch::Herd => "herd",
            Arch::Browser => "browser",
            Arch::Predator => "predator",
            Arch::PackPredator => "packpred",
            Arch::Fantasy => "fantasy",
            Arch::Undead => "undead",
            Arch::Elemental => "elemental",
            Arch::Giant => "giant",
            Arch::Myth => "myth",
            Arch::Demon => "demon",
            Arch::Sapient => "sapient",
        }
    }
    fn is_prey(self) -> bool {
        matches!(self, Arch::Grazer | Arch::Herd | Arch::Browser | Arch::Giant)
    }
    fn is_predator(self) -> bool {
        matches!(self, Arch::Predator | Arch::PackPredator | Arch::Myth | Arch::Demon)
    }
}

struct Rng(u64);
impl Rng {
    fn new(seed: u64) -> Self {
        Rng(mix64(seed ^ 0xC0FF_EE12_3456_789A))
    }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix64(self.0)
    }
    fn below(&mut self, n: u32) -> u32 {
        (self.next() % n as u64) as u32
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        let span = (hi - lo + 1).max(1) as u64;
        lo + (self.next() % span) as i64
    }
    fn chance(&mut self, num: u32, den: u32) -> bool {
        self.below(den) < num
    }
    fn pick<'a, T>(&mut self, s: &'a [T]) -> &'a T {
        &s[self.below(s.len() as u32) as usize]
    }
}

fn q(v: f64) -> Q12 {
    Q12::from_f64(v).expect("valid Q12")
}

fn qr(rng: &mut Rng, lo_milli: i64, hi_milli: i64) -> Q12 {
    Q12((rng.range(lo_milli, hi_milli) as i32 * 4096) / 1000)
}

pub struct GenOutput {
    pub creature_files: Vec<(String, String)>,
    pub rule_files: Vec<(String, String)>,
    pub n_creatures: usize, // 声明数（含 abstract 模板）
    pub n_templates: usize,
    pub n_rules: usize,
    pub seed: u64,
}

fn pretty() -> ron::ser::PrettyConfig {
    ron::ser::PrettyConfig::default()
        .extensions(ron::extensions::Extensions::IMPLICIT_SOME)
        .struct_names(false)
        .separate_tuple_members(false)
        .compact_arrays(true)
        .depth_limit(8)
}

fn ser<T: serde::Serialize>(v: &T) -> String {
    ron::ser::to_string_pretty(v, pretty()).expect("serialize")
}

/// 生成完整压力数据集（文本在内存中；写盘由调用方决定）。
pub fn generate(reg: &Registry, n_creatures: usize, n_rules: usize, seed: u64) -> GenOutput {
    let mut rng = Rng::new(seed);
    let n_templates = (n_creatures / 25).clamp(2, 12).min(n_creatures.saturating_sub(1).max(1));
    let n_concrete = n_creatures.saturating_sub(n_templates);

    // 1) 先给每个具体生物分配 id 与原型
    let mut concrete_ids: Vec<String> = Vec::with_capacity(n_concrete);
    let mut concrete_arch: Vec<Arch> = Vec::with_capacity(n_concrete);
    for i in 0..n_concrete {
        let arch = ARCHS[i % ARCHS.len()];
        concrete_ids.push(format!("gen_{}_{:04}", arch.name(), i));
        concrete_arch.push(arch);
    }
    let prey_ids: Vec<String> = concrete_ids
        .iter()
        .zip(concrete_arch.iter())
        .filter(|(_, a)| a.is_prey())
        .map(|(id, _)| id.clone())
        .take(256)
        .collect();
    let any_ids: Vec<String> = concrete_ids.iter().take(256).cloned().collect();
    let state_tables: Vec<&str> = reg.state_tables.iter().map(|s| s.as_str()).collect();
    let items: Vec<&str> = reg.items.iter().map(|s| s.as_str()).collect();
    let biomes: Vec<&str> = reg.biomes.iter().map(|s| s.as_str()).collect();
    let forage: Vec<&str> = reg.forage.iter().map(|s| s.as_str()).collect();
    let extra_tags: Vec<&str> = ["hunted", "nocturnal", "territorial", "migratory", "domesticable", "flammable", "venomous"]
        .into_iter()
        .filter(|t| reg.tags.iter().any(|x| x == t))
        .collect();

    let mut creature_files: Vec<(String, String)> = Vec::with_capacity(n_creatures);
    let mut tpl_ids: Vec<String> = Vec::new();

    // 2) 模板：每个原型取一个 seed 生成完整定义后标 abstract
    for (ti, arch) in ARCHS.iter().take(n_templates).enumerate() {
        let tpl_id = format!("gen_tpl_{ti:02}_{}", arch.name());
        let mut def = make_creature(arch, &tpl_id, &mut rng, &prey_ids, &state_tables, &items, &biomes, &forage, &extra_tags);
        def.is_abstract = true;
        def.variants = None;
        def.stages = None;
        def.extends.clear();
        tpl_ids.push(tpl_id.clone());
        creature_files.push((format!("c{:04}.ron", ti), ser(&def)));
    }

    // 3) 具体生物
    for i in 0..n_concrete {
        let arch = concrete_arch[i];
        let id = concrete_ids[i].clone();
        let mut def = make_creature(arch, &id, &mut rng, &prey_ids, &state_tables, &items, &biomes, &forage, &extra_tags);
        let tpl_idx = ARCHS.iter().position(|a| std::mem::discriminant(a) == std::mem::discriminant(&arch)).unwrap_or(0) % n_templates;
        let use_tpl = n_templates > 0 && (i % 5) != 0;
        if use_tpl {
            let tpl_id = tpl_ids[tpl_idx].clone();
            let mut tpl = make_creature(&ARCHS[tpl_idx], &tpl_id, &mut Rng::new(seed ^ (tpl_idx as u64 + 1) * 0xABCD), &prey_ids, &state_tables, &items, &biomes, &forage, &extra_tags);
            tpl.is_abstract = true;
            tpl.variants = None;
            tpl.stages = None;
            def.extends = vec![tpl_id];
            def.tags = def.tags.iter().filter(|t| !tpl.tags.contains(t)).cloned().collect();
            // 与模板相同的字段不重复写出（子定义只写差异）
            strip_same(&mut def, &tpl);
            // 子定义至少要保留差异化字段；若几乎全同，补一个 hp 覆盖
            if def.taxonomy.is_none() {
                def.hp = Some(200 + rng.below(400));
            }
            // 继承后 tags = 父 ∪ 子；随机附加标签放在子
            if !extra_tags.is_empty() && rng.chance(3, 10) {
                let t = extra_tags[rng.below(extra_tags.len() as u32) as usize].to_string();
                if !def.tags.contains(&t) {
                    def.tags.push(t);
                }
            }
        }
        creature_files.push((format!("c{:04}.ron", n_templates + i), ser(&def)));
    }

    // 4) 规则
    let mut rule_files: Vec<(String, String)> = Vec::new();
    let mut rule_ids: Vec<String> = Vec::with_capacity(n_rules);
    let n_tpl_rules = 3.min(n_rules);
    let tpl_rule_ids = ["tpl_gen_predation", "tpl_gen_fear", "tpl_gen_contagion"];
    let mut template_rules: Vec<RuleDef> = Vec::new();
    for k in 0..n_tpl_rules {
        let r = make_rule(
            &mut Rng::new(seed ^ (0x7001 + k as u64)),
            tpl_rule_ids[k],
            &any_ids,
            &prey_ids,
            reg,
            0,
        );
        let mut r = r;
        r.source = Source::Template;
        r.tags = vec!["gen".into(), "template".into()];
        rule_ids.push(r.id.clone());
        template_rules.push(r);
    }
    rule_files.push(("r000.ron".to_string(), ser(&RuleFile { rules: template_rules })));

    let n_gen_rules = n_rules.saturating_sub(n_tpl_rules);
    let per_file = 200usize;
    let mut file_idx = 1usize;
    let mut batch: Vec<RuleDef> = Vec::with_capacity(per_file);
    for i in 0..n_gen_rules {
        let arch = ARCHS[i % ARCHS.len()];
        let id = format!("gen_r_{}_{:05}", arch.name(), i);
        let mut r = make_rule(&mut rng, &id, &any_ids, &prey_ids, reg, i as u64);
        // source 混合
        let roll = rng.below(100);
        r.source = if roll < 50 {
            Source::Handwritten
        } else if roll < 80 && !tpl_rule_ids.is_empty() {
            Source::Derived { from: tpl_rule_ids[rng.below(n_tpl_rules as u32) as usize].to_string() }
        } else if roll < 95 && !tpl_rule_ids.is_empty() {
            Source::Derived { from: tpl_rule_ids[rng.below(n_tpl_rules as u32) as usize].to_string() }
        } else if !any_ids.is_empty() {
            Source::Variant { def: any_ids[rng.below(any_ids.len() as u32) as usize].clone() }
        } else {
            Source::Handwritten
        };
        rule_ids.push(r.id.clone());
        batch.push(r);
        if batch.len() == per_file {
            rule_files.push((format!("r{:03}.ron", file_idx), ser(&RuleFile { rules: std::mem::take(&mut batch) })));
            file_idx += 1;
        }
    }
    if !batch.is_empty() {
        rule_files.push((format!("r{:03}.ron", file_idx), ser(&RuleFile { rules: batch })));
    }

    GenOutput {
        creature_files,
        rule_files,
        n_creatures,
        n_templates,
        n_rules,
        seed,
    }
}

/// 从子定义里删掉与父模板完全相同的字段（让 RON 像手写内容一样“只写差异”）。
fn strip_same(child: &mut CreatureDef, parent: &CreatureDef) {
    macro_rules! strip {
        ($f:ident) => {
            if child.$f == parent.$f {
                child.$f = None;
            }
        };
    }
    strip!(lod_class);
    strip!(taxonomy);
    strip!(sprite);
    strip!(palette);
    strip!(hp);
    strip!(armor);
    strip!(attack);
    strip!(xp);
    strip!(hunger_rate);
    strip!(thirst_rate);
    strip!(energy_rate);
    strip!(hunger_start);
    strip!(lifespan_days);
    strip!(mature_days);
    strip!(thermo);
    strip!(reproduce);
    strip!(diet);
    strip!(habitat);
    strip!(capacity);
    strip!(prey_of);
    strip!(brain);
    strip!(needs);
    strip!(locomotion);
    strip!(social);
    strip!(migration);
    strip!(perception);
    strip!(faction);
    strip!(temperament);
    strip!(myth);
    strip!(drops);
    strip!(tame);
    strip!(stages);
    // 保留 variants（若有）
}

#[allow(clippy::too_many_arguments)]
fn make_creature(
    arch: &Arch,
    id: &str,
    rng: &mut Rng,
    prey_ids: &[String],
    state_tables: &[&str],
    items: &[&str],
    biomes: &[&str],
    forage: &[&str],
    extra_tags: &[&str],
) -> CreatureDef {
    let mut tags: Vec<String> = match arch {
        Arch::Grazer => vec!["mammal", "herbivore", "ground", "prey"],
        Arch::Herd => vec!["mammal", "herbivore", "ground", "herd", "prey"],
        Arch::Browser => vec!["mammal", "herbivore", "ground", "prey", "nocturnal"],
        Arch::Predator => vec!["mammal", "carnivore", "predator", "ground"],
        Arch::PackPredator => vec!["mammal", "carnivore", "predator", "ground", "pack"],
        Arch::Fantasy => vec!["fantasy", "rare"],
        Arch::Undead => vec!["undead"],
        Arch::Elemental => vec!["elemental", "fire", "fire_immune"],
        Arch::Giant => vec!["giant", "prey", "large_prey"],
        Arch::Myth => vec!["mythic", "boss", "apex", "dragon"],
        Arch::Demon => vec!["demon", "fire"],
        Arch::Sapient => vec!["sapient", "tribe", "mammal", "omnivore", "ground"],
    }
    .into_iter()
    .map(|s| s.to_string())
    .collect();
    if !extra_tags.is_empty() && rng.chance(3, 10) {
        let t = extra_tags[rng.below(extra_tags.len() as u32) as usize].to_string();
        if !tags.contains(&t) {
            tags.push(t);
        }
    }

    let tier = match arch {
        Arch::Myth => 3,
        Arch::Elemental | Arch::Giant | Arch::Demon => 2,
        Arch::Fantasy | Arch::Undead => 1,
        _ => 0,
    };
    let lod = match arch {
        Arch::Grazer | Arch::Browser => LodClass::Stat,
        Arch::Herd => LodClass::Herd,
        Arch::Myth => LodClass::Hero,
        _ => LodClass::Individual,
    };
    let (niche, body, sapience, faction) = match arch {
        Arch::Grazer | Arch::Herd => (Niche::Grazer, BodyClass::Medium, Sapience::Instinct, FactionKind::Wild),
        Arch::Browser => (Niche::Browser, BodyClass::Small, Sapience::Instinct, FactionKind::Wild),
        Arch::Predator | Arch::PackPredator => (Niche::Predator, BodyClass::Medium, Sapience::Instinct, FactionKind::Wild),
        Arch::Fantasy => (Niche::Omnivore, BodyClass::Medium, Sapience::Smart, FactionKind::Neutral),
        Arch::Undead => (Niche::Predator, BodyClass::Medium, Sapience::Instinct, FactionKind::Undead),
        Arch::Elemental => (Niche::Predator, BodyClass::Medium, Sapience::Instinct, FactionKind::Hostile),
        Arch::Giant => (Niche::Grazer, BodyClass::Huge, Sapience::Instinct, FactionKind::Wild),
        Arch::Myth => (Niche::Apex, BodyClass::Colossal, Sapience::Smart, FactionKind::Hostile),
        Arch::Demon => (Niche::Predator, BodyClass::Large, Sapience::Smart, FactionKind::Demon),
        Arch::Sapient => (Niche::Omnivore, BodyClass::Medium, Sapience::Sapient, FactionKind::Tribe),
    };
    let base_hp = match arch {
        Arch::Grazer | Arch::Browser => 15,
        Arch::Herd => 55,
        Arch::Predator => 55,
        Arch::PackPredator => 45,
        Arch::Fantasy => 120,
        Arch::Undead => 75,
        Arch::Elemental => 170,
        Arch::Giant => 900,
        Arch::Myth => 2200,
        Arch::Demon => 140,
        Arch::Sapient => 85,
    };
    let hp = (base_hp + rng.below(base_hp / 3 + 1)) as u32;

    let flying = matches!(arch, Arch::Fantasy) && rng.chance(1, 3);
    if flying {
        tags.push("flying".into());
    }
    let layers = if arch == &Arch::Elemental {
        vec![Layer::Ground, Layer::Air]
    } else if flying {
        vec![Layer::Ground, Layer::Air]
    } else {
        vec![Layer::Ground]
    };
    let fly = if layers.contains(&Layer::Air) { qr(rng, 2000, 3200) } else { q(0.0) };
    let walk = qr(rng, 900, 1400);
    let run = qr(rng, 2000, 3200);
    let walk = if run < walk { walk } else { walk };

    let attack_dmg = match arch {
        Arch::Myth => Dice(4, 10, 14),
        Arch::Giant => Dice(3, 10, 8),
        Arch::Elemental => Dice(2, 10, 6),
        _ => Dice(2, 6, 2 + (hp as i16 % 4)),
    };
    let attack_cd = if tier >= 2 { 30 } else { 12 };
    let atk_effects = if rng.chance(1, 2) {
        vec![AttackEffect::ApplyEffect("bleeding".into(), qr(rng, 200, 500), 3)]
    } else {
        vec![]
    };
    let attack = vec![AttackDef {
        id: "bite".into(),
        dmg: attack_dmg,
        reach: if matches!(arch, Arch::Myth | Arch::Giant) { 2 } else { 1 },
        cooldown: attack_cd,
        accuracy: qr(rng, 650, 850),
        effects: atk_effects,
    }];

    let mut diet: Vec<Diet> = Vec::new();
    let prey_pick = if prey_ids.is_empty() { None } else { Some(prey_ids[rng.below(prey_ids.len() as u32) as usize].clone()) };
    match arch {
        Arch::Grazer | Arch::Herd | Arch::Browser | Arch::Giant => {
            let a = forage[rng.below(forage.len() as u32) as usize];
            let b = forage[rng.below(forage.len() as u32) as usize];
            diet.push(Diet::Plant(a.to_string()));
            diet.push(Diet::Plant(b.to_string()));
        }
        Arch::Predator | Arch::PackPredator => {
            if let Some(p) = &prey_pick {
                diet.push(Diet::Prey(p.clone()));
            }
            diet.push(Diet::Carrion);
        }
        Arch::Fantasy => {
            diet.push(Diet::Plant(forage[rng.below(forage.len() as u32) as usize].to_string()));
            if let Some(p) = &prey_pick {
                diet.push(Diet::Prey(p.clone()));
            }
        }
        Arch::Undead => diet.push(Diet::Carrion),
        Arch::Elemental => diet.push(Diet::Mana),
        Arch::Myth | Arch::Demon => {
            if let Some(p) = &prey_pick {
                diet.push(Diet::Prey(p.clone()));
                if rng.chance(1, 2) {
                    diet.push(Diet::Prey(p.clone()));
                }
            }
            if arch == &Arch::Demon {
                diet.push(Diet::Blood);
            }
        }
        Arch::Sapient => {
            diet.push(Diet::Plant(forage[rng.below(forage.len() as u32) as usize].to_string()));
            if let Some(p) = &prey_pick {
                diet.push(Diet::Prey(p.clone()));
            }
        }
    }

    // 群系：随机 3 个（去重）
    let mut habitat: Vec<String> = Vec::new();
    while habitat.len() < 3 {
        let b = biomes[rng.below(biomes.len() as u32) as usize].to_string();
        if !habitat.contains(&b) {
            habitat.push(b);
        }
    }

    let (group, gsize, territorial) = match arch {
        Arch::Herd | Arch::Giant => (GroupKind::Herd, (3u8, 10u8), false),
        Arch::PackPredator => (GroupKind::Pack, (3, 7), true),
        Arch::Sapient => (GroupKind::Tribe, (8, 30), true),
        Arch::Predator | Arch::Myth | Arch::Demon => (GroupKind::Solitary, (1, 1), true),
        _ => (GroupKind::Solitary, (1, 1), false),
    };

    let no_breed = matches!(arch, Arch::Undead | Arch::Elemental | Arch::Myth);
    let reproduce = Reproduce {
        gestation: if no_breed { 0 } else { rng.range(20, 240) as u32 },
        litter: if no_breed { (0, 0) } else { (1, rng.range(1, 4) as u8) },
        season: match rng.below(4) {
            0 => Season::Spring,
            1 => Season::Summer,
            2 => Season::Autumn,
            _ => Season::Winter,
        },
        density_cap: if no_breed { 1 } else { rng.range(8, 48) as u16 },
        herd_min: if no_breed { 0 } else { 1 },
        mode: if no_breed { ReproMode::None } else { ReproMode::Sexual },
    };

    let (lifespan, mature) = if no_breed || arch == &Arch::Undead { ((0, 0), 0) } else { ((1200, 3200), 200) };

    let is_myth_or_state = arch == &Arch::Myth;
    let st = if is_myth_or_state && !state_tables.is_empty() {
        Some(state_tables[rng.below(state_tables.len() as u32) as usize].to_string())
    } else {
        None
    };
    let myth = if tier >= 3 {
        Some(Myth {
            altitude: (0, 120),
            immune: vec![DmgType::Fire, DmgType::Poison],
            phases: 2,
            state_table: st,
            aura: None,
            wound_rest: 3,
            wound_death: 6,
        })
    } else {
        None
    };
    let brain = Brain {
        model: if is_myth_or_state { BrainModel::StateTable } else { BrainModel::Utility },
        think_period: rng.range(4, 16) as u16,
        base_state: if is_myth_or_state { "roam".into() } else { "wander".into() },
        fsm: None,
    };

    let mut armor = Armor::default();
    match arch {
        Arch::Elemental => armor.fire = 100,
        Arch::Undead => {
            armor.holy = -20;
            armor.poison = 100;
        }
        Arch::Myth => {
            armor.fire = 80;
            armor.ice = -10;
            armor.bash = 10;
        }
        _ => {
            armor.bash = rng.below(3) as i16;
        }
    }

    let item = items[rng.below(items.len() as u32) as usize].to_string();
    let drops = Drops {
        meat: if matches!(arch, Arch::Elemental | Arch::Undead) { 0 } else { rng.range(2, 120) as u16 },
        hide: if matches!(arch, Arch::Elemental | Arch::Undead) { 0 } else { 1 },
        bones: rng.range(0, 8) as u16,
        rare: vec![(item, qr(rng, 100, 600))],
    };

    let tame = if matches!(arch, Arch::Grazer | Arch::Herd | Arch::Browser) && rng.chance(1, 2) {
        Some(Tame { item: "meat_raw".into(), chance: qr(rng, 100, 300), min_age: 1, becomes_tag: "pet".into(), rideable: false })
    } else {
        None
    };

    // 变体 / 阶段
    let mut variants = None;
    if rng.chance(1, 4) {
        let nv = rng.range(1, 2) as usize;
        let names = ["alpha", "pale", "dire", "elder", "giant"];
        let mut vs = Vec::new();
        for vi in 0..nv {
            let name = names[(vi + rng.below(5) as usize) % names.len()].to_string();
            if vs.iter().any(|v: &Variant| v.name == name) {
                continue;
            }
            let mut patch = vec![
                PatchOp::Relative { path: "hp".into(), delta: rng.range(5, 50) },
                PatchOp::ReplaceStr { path: "palette".into(), value: format!("pal_{name}") },
            ];
            if rng.chance(1, 2) {
                patch.push(PatchOp::Relative { path: "attack[0].damage_bonus".into(), delta: rng.range(1, 4) });
            }
            vs.push(Variant {
                name,
                weight: qr(rng, 10, 200),
                biome: if rng.chance(1, 3) { Some(biomes[rng.below(biomes.len() as u32) as usize].to_string()) } else { None },
                tags: if rng.chance(1, 2) { vec!["elite".into()] } else { vec![] },
                patch,
            });
        }
        if !vs.is_empty() {
            variants = Some(vs);
        }
    }
    let stages = if rng.chance(1, 10) && !no_breed {
        Some(vec![
            Stage { id: "young".into(), age: (q(0.0), q(0.3)), scale: q(0.5), patch: vec![PatchOp::ReplaceNum { path: "hp".into(), value: (hp / 3).max(1) as i64 }] },
            Stage { id: "adult".into(), age: (q(0.3), q(1.0)), scale: q(1.0), patch: vec![] },
        ])
    } else {
        None
    };

    CreatureDef {
        id: id.to_string(),
        is_abstract: false,
        extends: vec![],
        tags,
        patch: vec![],
        variants,
        stages,
        lod_class: Some(lod),
        loc: Some(format!("creature.{id}")),
        taxonomy: Some(Taxonomy { niche, body_class: body, sapience, faction_kind: faction, myth_tier: tier }),
        sprite: Some(arch.name().to_string()),
        palette: Some(format!("pal_{}", arch.name())),
        hp: Some(hp),
        armor: Some(armor),
        attack: Some(attack),
        xp: Some(if tier >= 2 { 100 } else { rng.range(1, 30) as u16 }),
        hunger_rate: Some(q(0.03)),
        thirst_rate: Some(q(0.02)),
        energy_rate: Some(q(0.01)),
        hunger_start: Some(q(0.25)),
        lifespan_days: Some(lifespan),
        mature_days: Some(mature),
        thermo: Some(Thermo { min_c: -30, max_c: 45, comfort: (-5, 28), endotherm: true }),
        reproduce: Some(reproduce),
        diet: Some(diet),
        habitat: Some(habitat),
        capacity: Some(Capacity { per_cell: q(0.002), global_cap: if tier >= 3 { 4 } else { 120 } }),
        prey_of: None,
        brain: Some(brain),
        needs: Some(vec![NeedDef { kind: NeedKind::Hunger, rate: q(0.03), enter: q(0.30), exit: q(0.20), weight: q(1.0) }]),
        locomotion: Some(LocomotionDef {
            layers: layers.clone(),
            walk,
            run,
            swim: q(0.3),
            fly,
            climb: q(0.1),
            max_turn_deg: 90,
            stride_m: q(0.5),
            altitude_max: if layers.contains(&Layer::Air) { 60 } else { 0 },
        }),
        social: Some(Social {
            group,
            group_size: gsize,
            cohesion: 1000,
            separation: 1600,
            alignment: 800,
            territorial,
            fear_range: 7,
            leader: gsize.1 > 1,
        }),
        migration: None,
        perception: Some(Perception {
            sight_cells: rng.range(6, 12) as u16,
            hearing_cells: rng.range(5, 10) as u16,
            night_sight: q(0.5),
            smell: q(0.3),
            stealth: q(0.1),
            eye_height: q(0.5),
            senses_layers: layers,
        }),
        faction: Some(match faction {
            FactionKind::Wild => "wild",
            FactionKind::Neutral => "neutral",
            FactionKind::Hostile => "hostile",
            FactionKind::Undead => "undead",
            FactionKind::Demon => "demon",
            FactionKind::Tribe => "tribe",
            FactionKind::Player => "player",
            FactionKind::Divine => "divine",
        }
        .to_string()),
        temperament: Some(Temperament { aggression: rng.range(0, 50) as i8, morale: rng.range(10, 60) as i8, courage: q(0.6) }),
        myth,
        drops: Some(drops),
        tame,
        source: Some("generated".into()),
    }
}

// ───────────────────────────── 规则生成 ─────────────────────────────

fn mk_cmp(rng: &mut Rng) -> Cmp {
    let v = qr(rng, 150, 850);
    match rng.below(5) {
        0 => Cmp::Lt(v),
        1 => Cmp::Le(v),
        2 => Cmp::Eq(v),
        3 => Cmp::Ge(v),
        _ => Cmp::Gt(v),
    }
}

fn mk_cond(rng: &mut Rng, reg: &Registry) -> Condition {
    let tags = &reg.tags;
    let tag = |rng: &mut Rng| tags[rng.below(tags.len() as u32) as usize].clone();
    match rng.below(14) {
        0 => Condition::Tag(tag(rng)),
        1 => Condition::TagOf(Role::Other, tag(rng)),
        2 => Condition::HasTag(Role::Other, tag(rng)),
        3 => Condition::Hunger(mk_cmp(rng)),
        4 => Condition::Energy(mk_cmp(rng)),
        5 => Condition::HealthPct(mk_cmp(rng)),
        6 => Condition::HasEffect(reg.status_effects[rng.below(reg.status_effects.len() as u32) as usize].clone()),
        7 => Condition::Not(Box::new(Condition::HasEffect(reg.status_effects[rng.below(reg.status_effects.len() as u32) as usize].clone()))),
        8 => Condition::Any(vec![Condition::Tag(tag(rng)), Condition::Tag(tag(rng))]),
        9 => Condition::Exists(Selector::Nearest(tag(rng), rng.range(3, 12) as u8)),
        10 => Condition::Dist(Role::Other, Cmp::Le(Q12(rng.range(1000, 12000) as i32))),
        11 => Condition::InBiome(reg.biomes[rng.below(reg.biomes.len() as u32) as usize].clone()),
        12 => Condition::Weather(reg.weather[rng.below(reg.weather.len() as u32) as usize].clone()),
        _ => Condition::Season(vec![Season::Spring, Season::Autumn]),
    }
}

fn mk_simple_condition(rng: &mut Rng, reg: &Registry) -> Condition {
    match rng.below(4) {
        0 => Condition::Tag(reg.tags[rng.below(reg.tags.len() as u32) as usize].clone()),
        1 => Condition::Hunger(mk_cmp(rng)),
        2 => Condition::Not(Box::new(Condition::HasEffect(reg.status_effects[rng.below(reg.status_effects.len() as u32) as usize].clone()))),
        _ => Condition::DamageType(match rng.below(6) {
            0 => DmgType::Fire,
            1 => DmgType::Ice,
            2 => DmgType::Poison,
            3 => DmgType::Magic,
            4 => DmgType::Holy,
            _ => DmgType::Lightning,
        }),
    }
}

fn pick_species(rng: &mut Rng, any_ids: &[String], prey_ids: &[String], prey: bool) -> String {
    if prey && !prey_ids.is_empty() {
        prey_ids[rng.below(prey_ids.len() as u32) as usize].clone()
    } else if !any_ids.is_empty() {
        any_ids[rng.below(any_ids.len() as u32) as usize].clone()
    } else {
        "hare".to_string()
    }
}

fn mk_effect(rng: &mut Rng, reg: &Registry, any_ids: &[String], prey_ids: &[String], depth: u8) -> Effect {
    let status = || reg.status_effects[0].clone();
    let pick_status = |rng: &mut Rng| reg.status_effects[rng.below(reg.status_effects.len() as u32) as usize].clone();
    let pick_trait = |rng: &mut Rng| reg.traits[rng.below(reg.traits.len() as u32) as usize].clone();
    let pick_intent = |rng: &mut Rng| reg.intents[rng.below(reg.intents.len() as u32) as usize].clone();
    let pick_event = |rng: &mut Rng| reg.events[rng.below(reg.events.len() as u32) as usize].clone();
    let pick_biome = |rng: &mut Rng| reg.biomes[rng.below(reg.biomes.len() as u32) as usize].clone();
    let pick_item = |rng: &mut Rng| reg.items[rng.below(reg.items.len() as u32) as usize].clone();
    let pick_tag = |rng: &mut Rng| reg.tags[rng.below(reg.tags.len() as u32) as usize].clone();
    let _ = status;
    match rng.below(if depth >= 1 { 18 } else { 24 }) {
        0 => Effect::PushIntent(pick_intent(rng), Role::Other, rng.range(20, 300) as u32),
        1 => Effect::ApplyEffect(pick_status(rng), qr(rng, 100, 1000), rng.range(10, 600) as u32),
        2 => Effect::ApplyEffectTo(Role::Other, pick_status(rng), qr(rng, 100, 1000), rng.range(10, 600) as u32),
        3 => Effect::Damage(
            match rng.below(6) {
                0 => DmgType::Fire,
                1 => DmgType::Ice,
                2 => DmgType::Poison,
                3 => DmgType::Magic,
                4 => DmgType::Holy,
                _ => DmgType::Bash,
            },
            rng.range(1, 40) as i32,
        ),
        4 => Effect::Heal(Role::SelfRole, rng.range(1, 30) as i32),
        5 => Effect::ScaleDamage(qr(rng, 500, 2000)),
        6 => Effect::AddTrait(pick_trait(rng)),
        7 => Effect::RemoveTrait(pick_trait(rng)),
        8 => Effect::Emit(pick_event(rng)),
        9 => Effect::Log("rule".into(), format!("gen.rule.{}", rng.below(1000))),
        10 => Effect::Ignite(Role::Other, qr(rng, 100, 900)),
        11 => Effect::Spawn(pick_species(rng, any_ids, prey_ids, true), rng.range(1, 5) as u8, 1),
        12 => Effect::Transform(pick_species(rng, any_ids, prey_ids, false)),
        13 => Effect::AddMorale(rng.range(-300, 300) as i32),
        14 => Effect::Spread("fire".into(), rng.range(1, 5) as u8, qr(rng, 50, 500)),
        15 => Effect::GiveBelief(Role::Other, Role::SelfRole, rng.range(60, 900) as u32),
        16 => Effect::SetFlag(format!("gen_flag_{}", rng.below(50))),
        17 => Effect::ClearFlag(format!("gen_flag_{}", rng.below(50))),
        18 => Effect::SetIntent(pick_intent(rng)),
        19 => Effect::Consume(pick_item(rng), rng.range(1, 3) as u16),
        20 => Effect::Produce(pick_item(rng), rng.range(1, 3) as u16),
        21 => Effect::Flee(Role::Other, rng.range(20, 120) as u32),
        22 => Effect::SetGoal(pick_intent(rng), pick_biome(rng)),
        _ => Effect::SetState(reg.states[rng.below(reg.states.len() as u32) as usize].clone()),
    }
    .tap_if_leaf(rng, reg, any_ids, prey_ids, depth, pick_status, pick_tag)
}

trait TapIfLeaf {
    fn tap_if_leaf(
        self,
        rng: &mut Rng,
        reg: &Registry,
        any_ids: &[String],
        prey_ids: &[String],
        depth: u8,
        pick_status: impl Fn(&mut Rng) -> String,
        pick_tag: impl Fn(&mut Rng) -> String,
    ) -> Effect;
}

impl TapIfLeaf for Effect {
    fn tap_if_leaf(
        self,
        rng: &mut Rng,
        reg: &Registry,
        any_ids: &[String],
        prey_ids: &[String],
        depth: u8,
        pick_status: impl Fn(&mut Rng) -> String,
        pick_tag: impl Fn(&mut Rng) -> String,
    ) -> Effect {
        if depth < 1 && rng.chance(1, 5) {
            // 在叶子外包一层组合子（If / Chain / ForEach / Chance），增加条件树/效果树的真实嵌套
            match rng.below(4) {
                0 => {
                    let cond = mk_simple_condition(rng, reg);
                    let b = mk_effect(rng, reg, any_ids, prey_ids, depth + 1);
                    Effect::If(Box::new(cond), Box::new(self), Box::new(b))
                }
                1 => {
                    let b = mk_effect(rng, reg, any_ids, prey_ids, depth + 1);
                    Effect::Chain(vec![self, b])
                }
                2 => {
                    let tag = pick_tag(rng);
                    let inner = Effect::PushIntent(reg.intents[rng.below(reg.intents.len() as u32) as usize].clone(), Role::SelfRole, 120);
                    let _ = (tag, inner);
                    Effect::ForEach(Selector::AllIn(rng.range(2, 10) as u8, Box::new(Condition::Tag(pick_tag(rng)))), Box::new(self))
                }
                _ => {
                    let _ = pick_status;
                    Effect::Chance(qr(rng, 200, 800), Box::new(self))
                }
            }
        } else {
            self
        }
    }
}

fn make_rule(rng: &mut Rng, id: &str, any_ids: &[String], prey_ids: &[String], reg: &Registry, seq: u64) -> RuleDef {
    // 触发器：约 20% 周期 Tick(every: N)，其余事件/接触/进入/状态进入
    let on = if rng.chance(1, 5) {
        Trigger::Tick { every: [2u32, 4, 6, 8, 10, 12, 16, 20][rng.below(8) as usize] }
    } else {
        match rng.below(6) {
            0 => Trigger::Event(reg.events[rng.below(reg.events.len() as u32) as usize].clone()),
            1 => Trigger::Event(reg.events[rng.below(reg.events.len() as u32) as usize].clone()),
            2 => Trigger::Contact,
            3 => Trigger::Death,
            4 => Trigger::Enter(reg.zones[rng.below(reg.zones.len() as u32) as usize].clone()),
            _ => Trigger::StateEnter(reg.states[rng.below(reg.states.len() as u32) as usize].clone()),
        }
    };
    let n_cond = rng.range(1, 4) as usize;
    let mut conds = Vec::with_capacity(n_cond);
    for _ in 0..n_cond {
        conds.push(mk_cond(rng, reg));
    }
    let when = Condition::All(conds);
    let n_eff = rng.range(1, 3) as usize;
    let mut then = Vec::with_capacity(n_eff);
    for _ in 0..n_eff {
        then.push(mk_effect(rng, reg, any_ids, prey_ids, 0));
    }
    let _ = seq;
    RuleDef {
        id: id.to_string(),
        on,
        when,
        then,
        priority: rng.range(-200, 600) as i32,
        weight: qr(rng, 100, 1000),
        cooldown: rng.range(0, 600) as u16,
        tags: vec!["gen".to_string()],
        source: Source::Handwritten,
    }
}
