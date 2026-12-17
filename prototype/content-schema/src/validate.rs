//! 校验管线：L1 Schema（范围/枚举/必填/命名/继承后一致性）+ L2 引用完整性（species/tag/biome/status/trait/item/event/...）
//! + L2 规则健康（priority/weight/cooldown 范围、恒真恒假、双重否定、Derived 模板存在）。
//! 所有错误都带 文件 + 条目 id + 字段路径（解析/serde 错误另带 行:列），能给出建议时附 hint。

use crate::loader::{patch_path_str, patch_path_valid, union_tags, CreatureSet, Diag, Level, RuleEntry};
use crate::model::*;
use std::collections::{HashMap, HashSet};

pub struct CheckCtx<'a> {
    pub reg: &'a Registry,
    pub idx: &'a RegIdx,
    pub species: &'a HashMap<String, usize>,
    pub all_creatures: &'a HashMap<String, usize>,
}

pub struct Stats {
    pub errors: usize,
    pub warnings: usize,
}

pub fn count(diags: &[Diag]) -> Stats {
    let mut s = Stats { errors: 0, warnings: 0 };
    for d in diags {
        match d.level {
            Level::Error => s.errors += 1,
            Level::Warning => s.warnings += 1,
        }
    }
    s
}

impl<'a> CheckCtx<'a> {
    fn check_in(&self, diags: &mut Vec<Diag>, code: &'static str, file: &str, entry: &str, path: &str, what: &str, value: &str, table: &HashMap<String, u16>, reg_hint: &str) -> bool {
        if table.contains_key(value) {
            return true;
        }
        let keys: Vec<&str> = table.keys().map(|s| s.as_str()).collect();
        let mut d = Diag::error(code, file, Some(entry), path, format!("未知{what} `{value}`"));
        if let Some(n) = nearest(value, keys) {
            d = d.with_suggestion(format!("是否想写 `{n}`？"));
        } else {
            d = d.with_suggestion(reg_hint.to_string());
        }
        diags.push(d);
        false
    }
    pub fn tag(&self, d: &mut Vec<Diag>, f: &str, e: &str, p: &str, v: &str) -> bool {
        self.check_in(d, "E-REF-TAG", f, e, p, "标签 tag", v, &self.idx.tags, "在 data/registry.ron 的 tags 里登记，或修正拼写")
    }
    pub fn biome(&self, d: &mut Vec<Diag>, f: &str, e: &str, p: &str, v: &str) -> bool {
        self.check_in(d, "E-REF-BIOME", f, e, p, "群系 biome", v, &self.idx.biomes, "群系 ID 必须存在于 data/registry.ron 的 biomes（生产对应 biome.ron）")
    }
    pub fn status(&self, d: &mut Vec<Diag>, f: &str, e: &str, p: &str, v: &str) -> bool {
        self.check_in(d, "E-REF-STATUS", f, e, p, "状态效果 status_effect", v, &self.idx.status_effects, "在 data/registry.ron 的 status_effects 里登记")
    }
    pub fn trait_(&self, d: &mut Vec<Diag>, f: &str, e: &str, p: &str, v: &str) -> bool {
        self.check_in(d, "E-REF-TRAIT", f, e, p, "特质 trait", v, &self.idx.traits, "在 data/registry.ron 的 traits 里登记")
    }
    pub fn event(&self, d: &mut Vec<Diag>, f: &str, e: &str, p: &str, v: &str) -> bool {
        self.check_in(d, "E-REF-EVENT", f, e, p, "事件 event", v, &self.idx.events, "事件名必须在 data/registry.ron 的 events 注册表中")
    }
    pub fn item(&self, d: &mut Vec<Diag>, f: &str, e: &str, p: &str, v: &str) -> bool {
        self.check_in(d, "E-REF-ITEM", f, e, p, "物品 item", v, &self.idx.items, "在 data/registry.ron 的 items 里登记")
    }
    pub fn weather(&self, d: &mut Vec<Diag>, f: &str, e: &str, p: &str, v: &str) -> bool {
        self.check_in(d, "E-REF-WEATHER", f, e, p, "天气 weather", v, &self.idx.weather, "在 data/registry.ron 的 weather 里登记")
    }
    pub fn intent(&self, d: &mut Vec<Diag>, f: &str, e: &str, p: &str, v: &str) -> bool {
        self.check_in(d, "E-REF-INTENT", f, e, p, "意图 intent", v, &self.idx.intents, "在 data/registry.ron 的 intents 里登记")
    }
    pub fn state_table(&self, d: &mut Vec<Diag>, f: &str, e: &str, p: &str, v: &str) -> bool {
        self.check_in(d, "E-REF-STATE-TABLE", f, e, p, "状态表 state_table", v, &self.idx.state_tables, "在 data/registry.ron 的 state_tables 里登记")
    }
    pub fn state(&self, d: &mut Vec<Diag>, f: &str, e: &str, p: &str, v: &str) -> bool {
        self.check_in(d, "E-REF-STATE", f, e, p, "状态 state", v, &self.idx.states, "在 data/registry.ron 的 states 里登记")
    }
    pub fn zone(&self, d: &mut Vec<Diag>, f: &str, e: &str, p: &str, v: &str) -> bool {
        self.check_in(d, "E-REF-ZONE", f, e, p, "区域 zone", v, &self.idx.zones, "在 data/registry.ron 的 zones 里登记")
    }
    pub fn target(&self, d: &mut Vec<Diag>, f: &str, e: &str, p: &str, v: &str) -> bool {
        self.check_in(d, "E-REF-TARGET", f, e, p, "目标类型 target", v, &self.idx.targets, "在 data/registry.ron 的 targets 里登记")
    }
    pub fn forage(&self, d: &mut Vec<Diag>, f: &str, e: &str, p: &str, v: &str) -> bool {
        self.check_in(d, "E-REF-FORAGE", f, e, p, "觅食资源 forage", v, &self.idx.forage, "在 data/registry.ron 的 forage 里登记")
    }
    pub fn dmg(&self, d: &mut Vec<Diag>, f: &str, e: &str, p: &str, v: DmgType) -> bool {
        if self.idx.damage_types.contains_key(v.as_str()) {
            return true;
        }
        d.push(
            Diag::error("E-REF-DMG", f, Some(e), p, format!("伤害类型 `{}` 不在 registry.damage_types 中", v.as_str()))
                .with_suggestion("在 data/registry.ron 的 damage_types 里登记"),
        );
        false
    }
    pub fn species_ref(&self, d: &mut Vec<Diag>, f: &str, e: &str, p: &str, v: &str) -> bool {
        if self.species.contains_key(v) {
            return true;
        }
        let mut diag = Diag::error("E-REF-SPECIES", f, Some(e), p, format!("引用了不存在的生物 species `{v}`"));
        if self.all_creatures.contains_key(v) {
            diag = diag.with_suggestion(format!("`{v}` 是 abstract 模板，不能作为可生成实体被引用；请引用具体生物 id"));
        } else {
            let keys: Vec<&str> = self.species.keys().map(|s| s.as_str()).collect();
            if let Some(n) = nearest(v, keys) {
                diag = diag.with_suggestion(format!("是否想写 `{n}`？"));
            } else {
                diag = diag.with_suggestion("生物 id 必须是已定义的具体 CreatureDef（或变体展开 id `父id.变体名`）");
            }
        }
        d.push(diag);
        false
    }
}

fn default_hint(code: &str, path: &str) -> &'static str {
    if code == "E-RANGE" {
        if path.starts_with("attack") {
            return "attack: reach ∈ 1..=10、cooldown ≥ 1、accuracy ∈ [0,1]、Dice(n 1..=20, sides 1..=100, bonus -50..=200)";
        }
        if path.starts_with("thermo") {
            return "thermo 需满足 min_c ≤ comfort.0 ≤ comfort.1 ≤ max_c（°C）";
        }
        if path.starts_with("reproduce") {
            return "reproduce 需满足 gestation ≥ 1、1 ≤ litter.0 ≤ litter.1 ≤ 20、density_cap ≥ 1";
        }
        if path.starts_with("stages") {
            return "stages 必须无重叠、连续覆盖 [0,1]，scale ∈ [0.1, 3.0]";
        }
        if path.starts_with("locomotion") {
            return "速度 ∈ [0, 10] 格/tick，max_turn_deg ∈ 1..=360";
        }
        if path.starts_with("social") {
            return "group_size 满足 1 ≤ min ≤ max ≤ 64；cohesion/separation/alignment ∈ [0,1]；fear_range ≤ 64";
        }
        if path.starts_with("perception") {
            return "sight_cells/hearing_cells ∈ 1..=64；night_sight/smell/stealth ∈ [0,1]；eye_height ∈ [0,4]";
        }
        if path.starts_with("myth") {
            return "myth: altitude 下限 ≤ 上限、phases ∈ 1..=5、wound_rest < wound_death";
        }
        if path.starts_with("migration") {
            return "migration.radius ∈ 1..=256，target_biome 必须存在";
        }
        if path.starts_with("capacity") {
            return "capacity: per_cell ∈ [0,1]，global_cap ≥ 1";
        }
        return "对照 research-content-creature-rules.md §6.5 平衡区间与 model.rs 字段类型/范围";
    }
    "检查该字段取值是否合法；字段表见 model.rs 与 research-content-creature-rules.md §2.2/§3.2"
}

fn err(diags: &mut Vec<Diag>, code: &'static str, f: &str, e: &str, p: &str, msg: impl Into<String>, hint: Option<&str>) -> bool {
    let mut d = Diag::error(code, f, Some(e), p, msg);
    d.suggestion = Some(match hint {
        Some(h) => h.to_string(),
        None => default_hint(code, p).to_string(),
    });
    diags.push(d);
    false
}

fn warn(diags: &mut Vec<Diag>, code: &'static str, f: &str, e: &str, p: &str, msg: impl Into<String>, hint: Option<&str>) {
    let mut d = Diag::warning(code, f, Some(e), p, msg);
    if let Some(h) = hint {
        d = d.with_suggestion(h);
    }
    diags.push(d);
}

fn range_q01(diags: &mut Vec<Diag>, f: &str, e: &str, p: &str, q: Q12) -> bool {
    if q.in_01() {
        true
    } else {
        err(diags, "E-RANGE", f, e, p, format!("值 {} 超出 [0, 1] 合法区间", q), Some("概率/速率字段必须是 0..=1 的 Q12 小数（如 0.03）"))
    }
}

fn valid_ident(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() => {}
        _ => return false,
    }
    s.len() >= 2 && s.len() <= 48 && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

// ───────────────────────────── 生物校验 ─────────────────────────────

pub fn validate_creature(r: &Resolved, ctx: &CheckCtx, diags: &mut Vec<Diag>) {
    let f = r.origin.as_str();
    let e = r.id.as_str();
    let def = &r.def;

    if r.variant_of.is_none() && !valid_ident(e) {
        err(diags, "E-ID-FORMAT", f, e, "id", format!("id `{e}` 必须是 2–48 位小写 snake_case（a-z0-9_）"), Some("例：wolf_grey、red_dragon；存档与规则一律用 id 引用"));
    }

    if !r.is_abstract {
        for (field, ok) in [
            ("taxonomy", def.taxonomy.is_some()),
            ("hp", def.hp.is_some()),
            ("diet", def.diet.is_some()),
            ("habitat", def.habitat.is_some()),
            ("locomotion", def.locomotion.is_some()),
            ("perception", def.perception.is_some()),
            ("brain", def.brain.is_some()),
        ] {
            if !ok {
                err(diags, "E-REQUIRED", f, e, field, format!("具体生物缺少必填字段 `{field}`"), Some("在自身或父模板里提供该字段（abstract 模板只需供 extends 使用）"));
            }
        }
        if def.tags.is_empty() {
            err(diags, "E-REQUIRED", f, e, "tags", "具体生物的 tags 不能为空", Some("tags 是规则索引的主键，至少给一个生态/行为标签"));
        }
    }

    // tags
    let mut seen = HashSet::new();
    for (i, t) in def.tags.iter().enumerate() {
        ctx.tag(diags, f, e, &format!("tags[{i}]"), t);
        if !seen.insert(t.as_str()) {
            warn(diags, "W-DUP", f, e, &format!("tags[{i}]"), format!("tag `{t}` 重复（继承并集后去重）"), None);
        }
    }

    // loc
    if let Some(loc) = &def.loc {
        if !loc.starts_with("creature.") {
            err(diags, "E-LOC", f, e, "loc", format!("loc 前缀 `{loc}` 必须以 `creature.` 开头"), Some("约定：creature.<id>.name / .plural / .desc（§2.6）"));
        }
    }

    // taxonomy / lod
    if let Some(t) = &def.taxonomy {
        if t.myth_tier > 4 {
            err(diags, "E-RANGE", f, e, "taxonomy.myth_tier", format!("myth_tier={} 超出 0..=4", t.myth_tier), Some("0 普通 / 1 幻想 / 2 传说 / 3 神话 / 4 半神·神祇"));
        }
        if t.myth_tier >= 3 {
            if def.lod_class != Some(LodClass::Hero) {
                err(diags, "E-LINT-LOD", f, e, "lod_class", format!("myth_tier={} 的生物必须 lod_class: Hero（当前 {:?}）", t.myth_tier, def.lod_class), Some("神话生物 LOD3 永不降级（§1.2）"));
            }
            if def.reproduce.map_or(false, |r| r.mode != ReproMode::None) {
                err(diags, "E-LINT-MYTH-BREED", f, e, "reproduce.mode", "神话生物（myth_tier ≥ 3）不得繁殖（reproduce.mode 必须为 none）", Some("把 reproduce.mode 改为 none；数量由投放/事件控制"));
            }
        }
        if t.myth_tier == 4 && t.sapience != Sapience::Divine {
            warn(diags, "W-LINT-TIER4", f, e, "taxonomy.sapience", "myth_tier=4 的 sapience 通常应为 Divine", None);
        }
        if t.myth_tier <= 1 {
            if let Some(LodClass::Hero) = def.lod_class {
                if t.sapience != Sapience::Sapient && t.body_class != BodyClass::Colossal {
                    warn(diags, "W-LINT-LOD", f, e, "lod_class", "普通/幻想生物设为 Hero 档请确认（Hero 每 tick 必算、配额有限）", None);
                }
            }
        }
    }

    // hp
    if let Some(hp) = def.hp {
        if !(1..=20000).contains(&hp) {
            err(diags, "E-RANGE", f, e, "hp", format!("hp={hp} 超出 1..=20000"), Some("区间见 §6.5：小型猎物 4–25 … 半神 5000–20000"));
        } else if let Some(t) = &def.taxonomy {
            match t.myth_tier {
                0 if hp > 1200 => warn(diags, "W-LINT-HP", f, e, "hp", format!("普通生物 hp={hp} > 1200，接近巨兽量级"), Some("核对 §6.5 平衡区间")),
                3 if !(1500..=8000).contains(&hp) => warn(diags, "W-LINT-HP", f, e, "hp", format!("神话生物 hp={hp} 不在 1500–8000 设计带"), None),
                _ => {}
            }
        }
    }

    // armor
    if let Some(a) = &def.armor {
        let names = ["bash", "pierce", "cut", "fire", "ice", "poison", "magic", "holy"];
        for (ch, v) in names.iter().zip(a.channels()) {
            if !(-100..=100).contains(&v) {
                err(diags, "E-RANGE", f, e, &format!("armor.{ch}"), format!("{v} 超出 -100..=100"), Some("100 = 免疫，-20 = 易伤（§6.5）"));
            }
        }
    }

    // attack
    if let Some(attacks) = &def.attack {
        let mut ids = HashSet::new();
        let mut total_dps = 0.0f64;
        for (i, a) in attacks.iter().enumerate() {
            let p = format!("attack[{i}]");
            if a.id.is_empty() || !ids.insert(a.id.as_str()) {
                err(diags, "E-DUP", f, e, &format!("{p}.id"), format!("攻击 id `{}` 为空或重复", a.id), Some("同一生物内攻击 id 必须唯一"));
            }
            if !(1..=20).contains(&a.dmg.0) || !(1..=100).contains(&a.dmg.1) || !(-50..=200).contains(&a.dmg.2) {
                err(diags, "E-RANGE", f, e, &format!("{p}.dmg"), format!("Dice({}, {}, {}) 越界（n 1..=20, sides 1..=100, bonus -50..=200）", a.dmg.0, a.dmg.1, a.dmg.2), None);
            }
            if !(1..=10).contains(&a.reach) {
                err(diags, "E-RANGE", f, e, &format!("{p}.reach"), format!("reach={} 超出 1..=10", a.reach), None);
            }
            if a.cooldown == 0 {
                err(diags, "E-RANGE", f, e, &format!("{p}.cooldown"), "cooldown 必须 ≥ 1 tick", None);
            }
            range_q01(diags, f, e, &format!("{p}.accuracy"), a.accuracy);
            for (j, ef) in a.effects.iter().enumerate() {
                match ef {
                    AttackEffect::ApplyEffect(id, prob, dur) => {
                        ctx.status(diags, f, e, &format!("{p}.effects[{j}].ApplyEffect"), id);
                        range_q01(diags, f, e, &format!("{p}.effects[{j}].ApplyEffect.prob"), *prob);
                        if *dur > 60000 {
                            err(diags, "E-RANGE", f, e, &format!("{p}.effects[{j}].ApplyEffect.duration"), format!("duration={dur} 过大（≤ 60000 tick = 100 分钟）"), None);
                        }
                    }
                    AttackEffect::Knockdown(n) => {
                        if *n > 10 {
                            err(diags, "E-RANGE", f, e, &format!("{p}.effects[{j}].Knockdown"), format!("击退距离 {n} 过大（≤ 10）"), None);
                        }
                    }
                }
            }
            if a.cooldown > 0 {
                total_dps += a.dmg.avg() / a.cooldown as f64;
            }
        }
        let tier = def.taxonomy.map_or(0, |t| t.myth_tier);
        let cap = if tier >= 2 { 20.0 } else { 3.0 };
        if total_dps > cap {
            warn(diags, "W-LINT-DPS", f, e, "attack", format!("总 DPS={total_dps:.2} 超出 myth_tier={tier} 带宽（≤ {cap}）"), Some("§6.5 数值 lint：dmg_avg / cooldown"));
        }
    }

    // 生理
    for (name, v) in [("hunger_rate", def.hunger_rate), ("thirst_rate", def.thirst_rate), ("energy_rate", def.energy_rate), ("hunger_start", def.hunger_start)] {
        if let Some(q) = v {
            range_q01(diags, f, e, name, q);
        }
    }
    if let Some((a, b)) = def.lifespan_days {
        if (a, b) != (0, 0) && (a == 0 || a > b || b > 50000) {
            err(diags, "E-RANGE", f, e, "lifespan_days", format!("寿命区间 ({a}, {b}) 非法（0 表示不老，用 (0, 0)；否则 1 ≤ min ≤ max ≤ 50000）"), Some("神话/亡灵/元素用 (0, 0) 表示不老"));
        }
    }
    if let Some(t) = &def.thermo {
        if t.min_c > t.max_c {
            err(diags, "E-RANGE", f, e, "thermo", format!("min_c={} > max_c={}", t.min_c, t.max_c), None);
        }
        if t.comfort.0 > t.comfort.1 || t.comfort.0 < t.min_c || t.comfort.1 > t.max_c {
            err(diags, "E-RANGE", f, e, "thermo.comfort", format!("舒适区间 ({}, {}) 必须有序且落在耐受 [min_c, max_c] 内", t.comfort.0, t.comfort.1), None);
        }
    }
    if let Some(rp) = &def.reproduce {
        match rp.mode {
            ReproMode::None => {
                let faction_ok = def.taxonomy.map_or(false, |t| matches!(t.faction_kind, FactionKind::Undead | FactionKind::Divine | FactionKind::Demon));
                if def.taxonomy.map_or(false, |t| t.myth_tier < 2) && !faction_ok {
                    warn(diags, "W-LINT-REPRO", f, e, "reproduce.mode", "普通生物 mode: none（不繁殖）请确认是否为有意设计", Some("神话/亡灵/元素才默认不繁殖"));
                }
            }
            _ => {
                if rp.gestation == 0 {
                    err(diags, "E-RANGE", f, e, "reproduce.gestation", "gestation 必须 ≥ 1", None);
                }
                if rp.litter.0 == 0 || rp.litter.0 > rp.litter.1 || rp.litter.1 > 20 {
                    err(diags, "E-RANGE", f, e, "reproduce.litter", format!("litter=({}, {}) 非法（1 ≤ min ≤ max ≤ 20）", rp.litter.0, rp.litter.1), None);
                }
            }
        }
        if rp.density_cap == 0 {
            err(diags, "E-RANGE", f, e, "reproduce.density_cap", "density_cap 必须 ≥ 1", None);
        }
    }

    // 生态
    if let Some(diet) = &def.diet {
        for (i, d) in diet.iter().enumerate() {
            let p = format!("diet[{i}]");
            match d {
                Diet::Prey(sp) => {
                    ctx.species_ref(diags, f, e, &p, sp);
                }
                Diet::Plant(x) => {
                    ctx.forage(diags, f, e, &p, x);
                }
                _ => {}
            }
        }
    }
    if let Some(hab) = &def.habitat {
        let mut seen_b = HashSet::new();
        for (i, b) in hab.iter().enumerate() {
            ctx.biome(diags, f, e, &format!("habitat[{i}]"), b);
            if !seen_b.insert(b.as_str()) {
                warn(diags, "W-DUP", f, e, &format!("habitat[{i}]"), format!("群系 `{b}` 重复"), None);
            }
        }
    }
    if let Some(c) = &def.capacity {
        if c.per_cell.0 < 0 || c.per_cell.0 > 4096 {
            err(diags, "E-RANGE", f, e, "capacity.per_cell", format!("per_cell={} 超出 [0, 1]", c.per_cell), Some("每格承载量 Q12，如 0.004"));
        }
        if c.global_cap == 0 {
            err(diags, "E-RANGE", f, e, "capacity.global_cap", "global_cap 必须 ≥ 1", None);
        }
    }
    if let Some(po) = &def.prey_of {
        for (i, sp) in po.iter().enumerate() {
            ctx.species_ref(diags, f, e, &format!("prey_of[{i}]"), sp);
        }
    }

    // 行为
    if let Some(b) = &def.brain {
        if !(1..=1000).contains(&b.think_period) {
            err(diags, "E-RANGE", f, e, "brain.think_period", format!("think_period={} 超出 1..=1000", b.think_period), None);
        }
        if b.base_state.is_empty() {
            err(diags, "E-REQUIRED", f, e, "brain.base_state", "base_state 不能为空", None);
        }
        if b.model == BrainModel::StateTable {
            match def.myth.as_ref().and_then(|m| m.state_table.as_ref()) {
                Some(st) => {
                    ctx.state_table(diags, f, e, "myth.state_table", st);
                }
                None => {
                    err(diags, "E-LINT-STATE-TABLE", f, e, "brain.model", "brain.model: StateTable 但 myth.state_table 缺失", Some("给 myth 增加 state_table: Some(\"...\")，或在 registry.state_tables 登记"));
                }
            }
        }
    }
    if let Some(needs) = &def.needs {
        for (i, n) in needs.iter().enumerate() {
            let p = format!("needs[{i}]");
            let _ = range_q01(diags, f, e, &format!("{p}.rate"), n.rate);
            let _ = range_q01(diags, f, e, &format!("{p}.enter"), n.enter);
            let _ = range_q01(diags, f, e, &format!("{p}.exit"), n.exit);
            let _ = range_q01(diags, f, e, &format!("{p}.weight"), n.weight);
            if n.enter == n.exit {
                warn(diags, "W-LINT-HYSTERESIS", f, e, &format!("{p}"), "enter == exit，没有迟滞（可能每 tick 抖动）", Some("进入/退出阈值应不同（§3.2）"));
            }
        }
    }
    if let Some(l) = &def.locomotion {
        if l.layers.is_empty() {
            err(diags, "E-RANGE", f, e, "locomotion.layers", "layers 不能为空", Some("如 [Ground]、[Ground, Air]、[Water]"));
        }
        let mut seen_l = HashSet::new();
        for (i, ly) in l.layers.iter().enumerate() {
            if !seen_l.insert(format!("{ly:?}")) {
                warn(diags, "W-DUP", f, e, &format!("locomotion.layers[{i}]"), "层重复", None);
            }
        }
        for (name, v) in [("walk", l.walk), ("run", l.run), ("swim", l.swim), ("fly", l.fly), ("climb", l.climb)] {
            if v.0 < 0 || v.0 > 40960 {
                err(diags, "E-RANGE", f, e, &format!("locomotion.{name}"), format!("速度 {v} 超出 [0, 10] 格/tick"), Some("1 格 = 4 m（A-03）；速度上限 10 格/tick"));
            }
        }
        if l.layers.contains(&Layer::Air) && l.fly.0 == 0 {
            warn(diags, "W-LINT-LOCO", f, e, "locomotion.fly", "layers 含 Air 但 fly=0", None);
        }
        if l.run < l.walk {
            warn(diags, "W-LINT-LOCO", f, e, "locomotion.run", "run 速度小于 walk", None);
        }
        if l.max_turn_deg == 0 || l.max_turn_deg > 360 {
            err(diags, "E-RANGE", f, e, "locomotion.max_turn_deg", format!("max_turn_deg={} 超出 1..=360", l.max_turn_deg), None);
        }
    }
    if let Some(s) = &def.social {
        if s.group_size.0 == 0 || s.group_size.0 > s.group_size.1 || s.group_size.1 > 64 {
            err(diags, "E-RANGE", f, e, "social.group_size", format!("group_size=({}, {}) 非法（1 ≤ min ≤ max ≤ 64）", s.group_size.0, s.group_size.1), None);
        }
        for (name, v) in [("cohesion", s.cohesion), ("separation", s.separation), ("alignment", s.alignment)] {
            if !(0..=4096).contains(&v) {
                err(diags, "E-RANGE", f, e, &format!("social.{name}"), format!("{name}={v} 超出 0..=4096"), None);
            }
        }
        if s.fear_range > 64 {
            err(diags, "E-RANGE", f, e, "social.fear_range", format!("fear_range={} 超出 0..=64", s.fear_range), None);
        }
        if s.group != GroupKind::Solitary && s.group_size.1 < 2 {
            warn(diags, "W-LINT-GROUP", f, e, "social.group_size", format!("group={:?} 但 group_size 上限 < 2", s.group), None);
        }
    }
    if let Some(m) = &def.migration {
        ctx.biome(diags, f, e, "migration.target_biome", &m.target_biome);
        if m.radius == 0 || m.radius > 256 {
            err(diags, "E-RANGE", f, e, "migration.radius", format!("radius={} 超出 1..=256", m.radius), None);
        }
    }
    if let Some(p) = &def.perception {
        if !(1..=64).contains(&p.sight_cells) {
            err(diags, "E-RANGE", f, e, "perception.sight_cells", format!("sight_cells={} 超出 1..=64（§6.6 CR-06 要求 ≥ 1）", p.sight_cells), None);
        }
        if !(1..=64).contains(&p.hearing_cells) {
            err(diags, "E-RANGE", f, e, "perception.hearing_cells", format!("hearing_cells={} 超出 1..=64", p.hearing_cells), None);
        }
        for (name, v) in [("night_sight", p.night_sight), ("smell", p.smell), ("stealth", p.stealth)] {
            let _ = range_q01(diags, f, e, &format!("perception.{name}"), v);
        }
        if !(0..=16384).contains(&p.eye_height.0) {
            err(diags, "E-RANGE", f, e, "perception.eye_height", format!("eye_height={} 超出 [0, 4]", p.eye_height), None);
        }
        if p.senses_layers.is_empty() {
            err(diags, "E-RANGE", f, e, "perception.senses_layers", "senses_layers 不能为空", None);
        } else if let Some(l) = &def.locomotion {
            for ly in &p.senses_layers {
                if !l.layers.contains(ly) {
                    warn(diags, "W-LINT-SENSE", f, e, "perception.senses_layers", format!("感知层 {ly:?} 不在 locomotion.layers 中"), Some("感知层应与活动层一致或为其子集"));
                }
            }
        }
    }
    if let Some(fac) = &def.faction {
        if fac.is_empty() {
            err(diags, "E-REQUIRED", f, e, "faction", "faction 不能为空字符串", None);
        }
    }
    if let Some(t) = &def.temperament {
        let _ = range_q01(diags, f, e, "temperament.courage", t.courage);
    }

    // 神话
    if let Some(t) = &def.taxonomy {
        match (&def.myth, t.myth_tier) {
            (None, tier) if tier >= 3 => {
                err(diags, "E-REQUIRED", f, e, "myth", format!("myth_tier={tier} 必须提供 myth 段（immune/phases/state_table/altitude）"), Some("参照 §2.4 red_dragon 与 §6.5 神话行：immune ≥ 2 通道"));
            }
            (Some(_), tier) if tier < 2 => {
                warn(diags, "W-LINT-MYTH", f, e, "myth", format!("myth_tier={tier} 却带 myth 段，请确认"), None);
            }
            _ => {}
        }
    }
    if let Some(m) = &def.myth {
        if m.altitude.0 > m.altitude.1 {
            err(diags, "E-RANGE", f, e, "myth.altitude", format!("altitude=({}, {}) 下限大于上限", m.altitude.0, m.altitude.1), None);
        }
        if !(1..=5).contains(&m.phases) {
            err(diags, "E-RANGE", f, e, "myth.phases", format!("phases={} 超出 1..=5", m.phases), None);
        }
        if m.wound_rest >= m.wound_death {
            err(diags, "E-RANGE", f, e, "myth.wound_death", format!("wound_rest={} 必须小于 wound_death={}", m.wound_rest, m.wound_death), Some("草案 05 §6.1：伤口 ≥3 Rest、≥6 死亡"));
        }
        for (i, d) in m.immune.iter().enumerate() {
            ctx.dmg(diags, f, e, &format!("myth.immune[{i}]"), *d);
        }
        if def.taxonomy.map_or(false, |t| t.myth_tier >= 3) && m.immune.len() < 2 {
            warn(diags, "W-LINT-MYTH", f, e, "myth.immune", format!("神话生物 immune 只有 {} 个通道（§6.5 建议 ≥ 2）", m.immune.len()), None);
        }
        if let Some(st) = &m.state_table {
            ctx.state_table(diags, f, e, "myth.state_table", st);
        }
    }

    // 掉落 / 驯化
    if let Some(dr) = &def.drops {
        for (i, (item, prob)) in dr.rare.iter().enumerate() {
            ctx.item(diags, f, e, &format!("drops.rare[{i}].0"), item);
            let _ = range_q01(diags, f, e, &format!("drops.rare[{i}].1"), *prob);
        }
    }
    if let Some(tm) = &def.tame {
        ctx.item(diags, f, e, "tame.item", &tm.item);
        let _ = range_q01(diags, f, e, "tame.chance", tm.chance);
        ctx.tag(diags, f, e, "tame.becomes_tag", &tm.becomes_tag);
    }

    // 变体（只在父定义上检查声明；变体实例已展开为独立 Resolved，跳过这一段）
    if r.variant_of.is_none() {
        if let Some(variants) = &def.variants {
            let mut wsum = 0i64;
            for (i, v) in variants.iter().enumerate() {
                let p = format!("variants[{i}]");
                if !v.weight.in_01() {
                    err(diags, "E-RANGE", f, e, &format!("{p}.weight"), format!("变体权重 {} 超出 [0, 1]", v.weight), None);
                }
                wsum += v.weight.0 as i64;
                if let Some(b) = &v.biome {
                    ctx.biome(diags, f, e, &format!("{p}.biome"), b);
                }
                for (j, t) in v.tags.iter().enumerate() {
                    ctx.tag(diags, f, e, &format!("{p}.tags[{j}]"), t);
                }
                for (j, op) in v.patch.iter().enumerate() {
                    if !patch_path_valid(op) {
                        let mut d = Diag::error("E-PATCH-PATH", f, Some(e), &format!("{p}.patch[{j}]"), format!("未知补丁路径 `{}`", patch_path_str(op)));
                        let all: Vec<&str> = PATCH_NUM_PATHS.iter().chain(PATCH_STR_PATHS).chain(PATCH_LIST_PATHS).copied().collect();
                        if let Some(n) = nearest(patch_path_str(op), all) {
                            d = d.with_suggestion(format!("是否想写 `{n}`？（可寻址路径见 model.rs PATCH_*_PATHS）"));
                        } else {
                            d = d.with_suggestion("补丁只能寻址 model.rs PATCH_NUM_PATHS / PATCH_STR_PATHS / PATCH_LIST_PATHS 列出的路径");
                        }
                        diags.push(d);
                    }
                }
            }
            if wsum > 4096 {
                warn(diags, "W-LINT-VARIANT-WEIGHT", f, e, "variants", format!("变体权重之和 {} > 1.0（§6.6 建议 ≤ 1）", Q12(wsum as i32)), None);
            }
        }
        if let Some(stages) = &def.stages {
            if stages.is_empty() {
                err(diags, "E-RANGE", f, e, "stages", "stages 若存在则不能为空", Some("去掉 stages 字段，或给出至少一个阶段"));
            }
            let mut ids = HashSet::new();
            let mut ranges: Vec<(Q12, Q12, usize)> = Vec::new();
            for (i, st) in stages.iter().enumerate() {
                let p = format!("stages[{i}]");
                if st.id.is_empty() || !ids.insert(st.id.as_str()) {
                    err(diags, "E-DUP", f, e, &format!("{p}.id"), format!("阶段 id `{}` 为空或重复", st.id), None);
                }
                if !(0..=4096).contains(&st.age.0 .0) || !(0..=4096).contains(&st.age.1 .0) || st.age.0 >= st.age.1 {
                    err(diags, "E-RANGE", f, e, &format!("{p}.age"), format!("age=({}, {}) 必须满足 0 ≤ 起 < 止 ≤ 1", st.age.0, st.age.1), None);
                }
                if !(410..=12288).contains(&st.scale.0) {
                    err(diags, "E-RANGE", f, e, &format!("{p}.scale"), format!("scale={} 超出 [0.1, 3.0]", st.scale), None);
                }
                for (j, op) in st.patch.iter().enumerate() {
                    if !patch_path_valid(op) {
                        err(diags, "E-PATCH-PATH", f, e, &format!("{p}.patch[{j}]"), format!("未知补丁路径 `{}`", patch_path_str(op)), Some("可寻址路径见 model.rs PATCH_*_PATHS"));
                    }
                }
                ranges.push((st.age.0, st.age.1, i));
            }
            if !ranges.is_empty() && ranges.iter().all(|(a, b, _)| *a < *b) {
                ranges.sort_by_key(|(a, _, _)| *a);
                if ranges[0].0 != Q12(0) {
                    err(diags, "E-STAGE-COVER", f, e, "stages", format!("stages 未从 age 0 开始（首个起点 {}）", ranges[0].0), Some("阶段必须无重叠、连续覆盖 [0, 1]，如 (0,0.25) → (0.25,1)"));
                }
                if ranges[ranges.len() - 1].1 != Q12(4096) {
                    err(diags, "E-STAGE-COVER", f, e, "stages", format!("stages 未覆盖到 age 1.0（最后终点 {}）", ranges[ranges.len() - 1].1), Some("最后阶段 age 上限写 1.0"));
                }
                for w in ranges.windows(2) {
                    if w[0].1 != w[1].0 {
                        err(diags, "E-STAGE-COVER", f, e, &format!("stages[{}].age", w[1].2), format!("阶段不连续或有重叠：{} 之后是 {}", w[0].1, w[1].0), Some("阶段必须无重叠、连续覆盖 [0, 1]"));
                    }
                }
            }
        }
    }
}

// ───────────────────────────── 规则校验 ─────────────────────────────

fn cond_kind(c: &Condition) -> &'static str {
    match c {
        Condition::True => "True",
        Condition::False => "False",
        Condition::All(_) => "All",
        Condition::Any(_) => "Any",
        Condition::Not(_) => "Not",
        Condition::Tag(_) => "Tag",
        Condition::TagOf(..) => "TagOf",
        Condition::HasTag(..) => "HasTag",
        Condition::Trait(_) => "Trait",
        Condition::Hunger(_) => "Hunger",
        Condition::HungerOf(..) => "HungerOf",
        Condition::Energy(_) => "Energy",
        Condition::HealthPct(_) => "HealthPct",
        Condition::Age(_) => "Age",
        Condition::Altitude(..) => "Altitude",
        Condition::Depth(_) => "Depth",
        Condition::InBiome(_) => "InBiome",
        Condition::Biome(_) => "Biome",
        Condition::Layer(_) => "Layer",
        Condition::Dist(..) => "Dist",
        Condition::CanSense(_) => "CanSense",
        Condition::CanReach(_) => "CanReach",
        Condition::CanContact(_) => "CanContact",
        Condition::CanSenseZone(..) => "CanSenseZone",
        Condition::CanSenseTarget(_) => "CanSenseTarget",
        Condition::LineOfSight(_) => "LineOfSight",
        Condition::SameSpecies(_) => "SameSpecies",
        Condition::HasEffect(_) => "HasEffect",
        Condition::HasEffectOf(..) => "HasEffectOf",
        Condition::Immune(_) => "Immune",
        Condition::Resist(..) => "Resist",
        Condition::ResistOf(..) => "ResistOf",
        Condition::DamageType(_) => "DamageType",
        Condition::Time(_) => "Time",
        Condition::Season(_) => "Season",
        Condition::Weather(_) => "Weather",
        Condition::PackSize(_) => "PackSize",
        Condition::Chance(_) => "Chance",
        Condition::Exists(_) => "Exists",
        Condition::First(..) => "First",
        Condition::Count(..) => "Count",
        Condition::EventArg(_) => "EventArg",
        Condition::OnFire => "OnFire",
        Condition::InWater => "InWater",
        Condition::Night => "Night",
        Condition::Day => "Day",
        Condition::Wounded => "Wounded",
        Condition::Armed => "Armed",
        Condition::Domesticated => "Domesticated",
        Condition::TamedBy(_) => "TamedBy",
        Condition::IsSapient => "IsSapient",
        Condition::IsMythic => "IsMythic",
    }
}

fn effect_kind(e: &Effect) -> &'static str {
    match e {
        Effect::Damage(..) => "Damage",
        Effect::Heal(..) => "Heal",
        Effect::Kill(_) => "Kill",
        Effect::ScaleDamage(_) => "ScaleDamage",
        Effect::ApplyEffect(..) => "ApplyEffect",
        Effect::ApplyEffectTo(..) => "ApplyEffectTo",
        Effect::RemoveEffect(_) => "RemoveEffect",
        Effect::RemoveEffectFrom(..) => "RemoveEffectFrom",
        Effect::AddTrait(_) => "AddTrait",
        Effect::RemoveTrait(_) => "RemoveTrait",
        Effect::SetIntent(_) => "SetIntent",
        Effect::PushIntent(..) => "PushIntent",
        Effect::ClearIntent => "ClearIntent",
        Effect::MoveTo(_) => "MoveTo",
        Effect::Flee(..) => "Flee",
        Effect::Teleport(..) => "Teleport",
        Effect::Spawn(..) => "Spawn",
        Effect::Summon(..) => "Summon",
        Effect::Transform(_) => "Transform",
        Effect::Polymorph(_) => "Polymorph",
        Effect::Grow(_) => "Grow",
        Effect::SpawnCorpseVariant(..) => "SpawnCorpseVariant",
        Effect::Ignite(..) => "Ignite",
        Effect::Extinguish(_) => "Extinguish",
        Effect::Spread(..) => "Spread",
        Effect::Emit(_) => "Emit",
        Effect::Log(..) => "Log",
        Effect::Consume(..) => "Consume",
        Effect::Produce(..) => "Produce",
        Effect::GiveBelief(..) => "GiveBelief",
        Effect::AddMorale(_) => "AddMorale",
        Effect::SetFlag(_) => "SetFlag",
        Effect::ClearFlag(_) => "ClearFlag",
        Effect::SetState(_) => "SetState",
        Effect::SetGoal(..) => "SetGoal",
        Effect::MultiplySpeed(_) => "MultiplySpeed",
        Effect::ChangeSize(_) => "ChangeSize",
        Effect::DisableIntent => "DisableIntent",
        Effect::DisableReproduce => "DisableReproduce",
        Effect::SteerAway(..) => "SteerAway",
        Effect::Chain(_) => "Chain",
        Effect::Choose(_) => "Choose",
        Effect::Chance(..) => "Chance",
        Effect::If(..) => "If",
        Effect::ForEach(..) => "ForEach",
        Effect::Once(..) => "Once",
        Effect::WithCooldown(..) => "WithCooldown",
        Effect::PickNeighbor { .. } => "PickNeighbor",
        Effect::NoOp => "NoOp",
    }
}

fn validate_selector(sel: &Selector, path: &str, ctx: &CheckCtx, f: &str, e: &str, diags: &mut Vec<Diag>) {
    match sel {
        Selector::Nearest(tag, radius) => {
            ctx.tag(diags, f, e, &format!("{path}.Nearest.tag"), tag);
            if *radius == 0 || *radius > 64 {
                err(diags, "E-RANGE", f, e, &format!("{path}.Nearest.radius"), format!("搜索半径 {radius} 超出 1..=64"), None);
            }
        }
        Selector::AllIn(r, cond) => {
            if *r == 0 || *r > 64 {
                err(diags, "E-RANGE", f, e, &format!("{path}.AllIn.radius"), format!("半径 {r} 超出 1..=64"), None);
            }
            validate_condition(cond, &format!("{path}.AllIn"), ctx, f, e, diags);
        }
        _ => {}
    }
}

pub fn validate_condition(c: &Condition, path: &str, ctx: &CheckCtx, f: &str, e: &str, diags: &mut Vec<Diag>) {
    let k = cond_kind(c);
    let p = format!("{path}.{k}");
    match c {
        Condition::True | Condition::False => {}
        Condition::All(list) | Condition::Any(list) => {
            if list.is_empty() {
                err(diags, "E-RULE-EMPTY", f, e, &p, "空 All([])/Any([]) 没有意义（All([]) 恒真、Any([]) 恒假）", Some("删除该节点或补上子条件"));
            }
            for (i, sub) in list.iter().enumerate() {
                validate_condition(sub, &format!("{p}[{i}]"), ctx, f, e, diags);
            }
        }
        Condition::Not(inner) => {
            if matches!(inner.as_ref(), Condition::Not(_)) {
                err(diags, "E-RULE-DOUBLE-NEG", f, e, &p, "禁止 Not(Not(...)) 双重否定", Some("§3.6 静态校验：展开为肯定条件"));
            }
            if matches!(inner.as_ref(), Condition::True | Condition::False) {
                err(diags, "E-RULE-CONST", f, e, &p, "Not(True/False) 是恒假/恒真条件", Some("删掉恒真/恒假分支"));
            }
            validate_condition(inner, &p, ctx, f, e, diags);
        }
        Condition::Tag(t) => {
            ctx.tag(diags, f, e, &p, t);
        }
        Condition::TagOf(_, t) | Condition::HasTag(_, t) => {
            ctx.tag(diags, f, e, &p, t);
        }
        Condition::Trait(t) => {
            ctx.trait_(diags, f, e, &p, t);
        }
        Condition::Hunger(cmp) | Condition::HungerOf(_, cmp) | Condition::Energy(cmp) | Condition::HealthPct(cmp) | Condition::Age(cmp) => {
            if !cmp.value().in_01() {
                err(diags, "E-RANGE", f, e, &p, format!("比较阈值 {} 超出 [0, 1]（Q12 小数，如 0.30）", cmp.value()), Some("统计量统一用 0..=1 的小数"));
            }
        }
        Condition::Dist(_, cmp) => {
            let v = cmp.value();
            if v.0 < 0 || v.0 > 64 * 4096 {
                err(diags, "E-RANGE", f, e, &p, format!("距离阈值 {v} 超出 [0, 64] 格"), Some("距离以格为单位写小数，如 Dist(Other, Le(9.0))"));
            }
        }
        Condition::Depth(cmp) => {
            let v = cmp.value();
            if v.0 < 0 || v.0 > 1000 * 4096 {
                err(diags, "E-RANGE", f, e, &p, format!("深度阈值 {v} 超出 [0, 1000]"), Some("Depth(Ge(8.0)) 表示深度 ≥ 8"));
            }
        }
        Condition::PackSize(cmp) => {
            let v = cmp.value();
            if v.0 < 0 || v.0 > 100 * 4096 {
                err(diags, "E-RANGE", f, e, &p, format!("群规模阈值 {v} 超出 [0, 100] 只"), Some("数量直接写整数，如 PackSize(Ge(2)) = 至少 2 只"));
            }
        }
        Condition::Altitude(a, b) => {
            if a > b {
                err(diags, "E-RANGE", f, e, &p, format!("Altitude({a}, {b}) 下限大于上限"), None);
            }
        }
        Condition::InBiome(b) | Condition::Biome(b) => {
            ctx.biome(diags, f, e, &p, b);
        }
        Condition::Layer(_) => {}
        Condition::CanSense(_) | Condition::CanReach(_) | Condition::CanContact(_) | Condition::LineOfSight(_) | Condition::SameSpecies(_) | Condition::TamedBy(_) => {}
        Condition::CanSenseZone(z, r) => {
            ctx.zone(diags, f, e, &p, z);
            if *r == 0 || *r > 64 {
                err(diags, "E-RANGE", f, e, &p, format!("感知半径 {r} 超出 1..=64"), None);
            }
        }
        Condition::CanSenseTarget(t) => {
            ctx.target(diags, f, e, &p, t);
        }
        Condition::HasEffect(s) | Condition::HasEffectOf(_, s) => {
            ctx.status(diags, f, e, &p, s);
        }
        Condition::Immune(d) | Condition::DamageType(d) | Condition::Resist(d, _) | Condition::ResistOf(_, d, _) => {
            ctx.dmg(diags, f, e, &p, *d);
            if let Condition::Resist(_, cmp) | Condition::ResistOf(_, _, cmp) = c {
                if !cmp.value().in_01() {
                    err(diags, "E-RANGE", f, e, &p, format!("抗性阈值 {} 超出 [0, 1]", cmp.value()), None);
                }
            }
        }
        Condition::Season(list) => {
            if list.is_empty() {
                err(diags, "E-RULE-EMPTY", f, e, &p, "Season([]) 为空", Some("例：Season([Autumn, Spring])"));
            }
        }
        Condition::Weather(w) => {
            ctx.weather(diags, f, e, &p, w);
        }
        Condition::Chance(q) => {
            if !q.in_01() {
                err(diags, "E-RANGE", f, e, &p, format!("Chance({q}) 超出 [0, 1]"), None);
            }
        }
        Condition::Exists(sel) => validate_selector(sel, &p, ctx, f, e, diags),
        Condition::First(sel, sub) | Condition::Count(sel, sub) => {
            validate_selector(sel, &p, ctx, f, e, diags);
            validate_condition(sub, &p, ctx, f, e, diags);
        }
        Condition::EventArg(a) => {
            if a.is_empty() {
                err(diags, "E-RULE-EMPTY", f, e, &p, "EventArg 名称不能为空", None);
            }
        }
        Condition::Time(_) | Condition::OnFire | Condition::InWater | Condition::Night | Condition::Day | Condition::Wounded | Condition::Armed | Condition::Domesticated | Condition::IsSapient | Condition::IsMythic => {}
    }
}

pub fn validate_effect(ef: &Effect, path: &str, ctx: &CheckCtx, f: &str, e: &str, diags: &mut Vec<Diag>) {
    let k = effect_kind(ef);
    let p = format!("{path}.{k}");
    let prob = |diags: &mut Vec<Diag>, q: Q12, what: &str| {
        if !q.in_01() {
            err(diags, "E-RANGE", f, e, &p, format!("{what} 概率/倍率 {} 超出 [0, 1]", q), None);
        }
    };
    match ef {
        Effect::Damage(d, amt) => {
            ctx.dmg(diags, f, e, &p, *d);
            if *amt < 0 || *amt > 2000 {
                err(diags, "E-RANGE", f, e, &p, format!("伤害量 {amt} 超出 0..=2000"), None);
            }
        }
        Effect::Heal(_, amt) => {
            if *amt < 0 || *amt > 2000 {
                err(diags, "E-RANGE", f, e, &p, format!("治疗量 {amt} 超出 0..=2000"), None);
            }
        }
        Effect::Kill(cause) => {
            if cause.is_empty() {
                err(diags, "E-RULE-EMPTY", f, e, &p, "Kill 的 cause 不能为空", None);
            }
        }
        Effect::ScaleDamage(q) => {
            if q.0 <= 0 || q.0 > 16384 {
                err(diags, "E-RANGE", f, e, &p, format!("ScaleDamage({q}) 超出 (0, 4]"), None);
            }
        }
        Effect::ApplyEffect(id, q, dur) => {
            ctx.status(diags, f, e, &p, id);
            prob(diags, *q, "prob");
            if *dur > 60000 {
                err(diags, "E-RANGE", f, e, &p, format!("duration={dur} 过大（≤ 60000）"), None);
            }
        }
        Effect::ApplyEffectTo(_, id, q, dur) => {
            ctx.status(diags, f, e, &p, id);
            prob(diags, *q, "prob");
            if *dur > 60000 {
                err(diags, "E-RANGE", f, e, &p, format!("duration={dur} 过大（≤ 60000）"), None);
            }
        }
        Effect::RemoveEffect(id) => {
            ctx.status(diags, f, e, &p, id);
        }
        Effect::RemoveEffectFrom(_, id) => {
            ctx.status(diags, f, e, &p, id);
        }
        Effect::AddTrait(t) | Effect::RemoveTrait(t) => {
            ctx.trait_(diags, f, e, &p, t);
        }
        Effect::SetIntent(i) | Effect::PushIntent(i, _, _) => {
            ctx.intent(diags, f, e, &p, i);
        }
        Effect::MoveTo(sel) => validate_selector(sel, &p, ctx, f, e, diags),
        Effect::Flee(_, _) => {}
        Effect::Teleport(_, r) => {
            if *r > 32 {
                err(diags, "E-RANGE", f, e, &p, format!("Teleport 半径 {r} 超出 1..=32"), None);
            }
        }
        Effect::Spawn(sp, count, radius) => {
            ctx.species_ref(diags, f, e, &p, sp);
            if *count == 0 || *count > 64 {
                err(diags, "E-RANGE", f, e, &p, format!("Spawn 数量 {count} 超出 1..=64"), None);
            }
            if *radius > 16 {
                err(diags, "E-RANGE", f, e, &p, format!("Spawn 半径 {radius} 超出 0..=16"), None);
            }
        }
        Effect::SpawnCorpseVariant(tag, _) => {
            ctx.tag(diags, f, e, &p, tag);
        }
        Effect::Summon(sp, count) => {
            ctx.species_ref(diags, f, e, &p, sp);
            if *count == 0 || *count > 64 {
                err(diags, "E-RANGE", f, e, &p, format!("Summon 数量 {count} 超出 1..=64"), None);
            }
        }
        Effect::Transform(sp) | Effect::Polymorph(sp) => {
            ctx.species_ref(diags, f, e, &p, sp);
        }
        Effect::Grow(stage) => {
            if stage.is_empty() {
                err(diags, "E-RULE-EMPTY", f, e, &p, "Grow 的 stage 不能为空", None);
            }
        }
        Effect::Ignite(_, q) => prob(diags, *q, "prob"),
        Effect::Extinguish(_) => {}
        Effect::Spread(ch, radius, rate) => {
            if !["fire", "disease", "culture", "rumor"].contains(&ch.as_str()) {
                err(diags, "E-RANGE", f, e, &p, format!("Spread 通道 `{ch}` 不在 fire/disease/culture/rumor"), None);
            }
            if *radius == 0 || *radius > 32 {
                err(diags, "E-RANGE", f, e, &p, format!("Spread 半径 {radius} 超出 1..=32"), None);
            }
            prob(diags, *rate, "rate");
        }
        Effect::Emit(ev) => {
            ctx.event(diags, f, e, &p, ev);
        }
        Effect::Log(scope, key) => {
            if !["rule", "myth", "event", "disease"].contains(&scope.as_str()) {
                err(diags, "E-RANGE", f, e, &p, format!("Log 作用域 `{scope}` 不在 rule/myth/event/disease"), None);
            }
            if !key.contains('.') {
                err(diags, "E-RULE-LOC-KEY", f, e, &p, format!("本地化键 `{key}` 应带命名空间前缀（如 creature.reason.hunt）"), Some("§2.6：creature.<id>.name / event.* / disease.*"));
            }
        }
        Effect::Consume(item, count) | Effect::Produce(item, count) => {
            ctx.item(diags, f, e, &p, item);
            if *count == 0 {
                err(diags, "E-RANGE", f, e, &p, "物品数量不能为 0", None);
            }
        }
        Effect::SetFlag(fl) | Effect::ClearFlag(fl) => {
            if fl.is_empty() {
                err(diags, "E-RULE-EMPTY", f, e, &p, "flag 名不能为空", None);
            }
        }
        Effect::SetState(st) => {
            ctx.state(diags, f, e, &p, st);
        }
        Effect::SetGoal(g, biome) => {
            ctx.intent(diags, f, e, &p, g);
            ctx.biome(diags, f, e, &p, biome);
        }
        Effect::MultiplySpeed(q) => {
            if q.0 < 0 || q.0 > 8192 {
                err(diags, "E-RANGE", f, e, &p, format!("MultiplySpeed({q}) 超出 [0, 2]"), None);
            }
        }
        Effect::ChangeSize(q) => {
            if q.0 <= 0 || q.0 > 8192 {
                err(diags, "E-RANGE", f, e, &p, format!("ChangeSize({q}) 超出 (0, 2]"), None);
            }
        }
        Effect::DisableIntent | Effect::DisableReproduce | Effect::ClearIntent | Effect::NoOp => {}
        Effect::SteerAway(_, q) => prob(diags, *q, "weight"),
        Effect::Chain(list) | Effect::Choose(list) => {
            if list.is_empty() {
                err(diags, "E-RULE-EMPTY", f, e, &p, "Chain/Choose 列表为空", None);
            }
            for (i, sub) in list.iter().enumerate() {
                validate_effect(sub, &format!("{p}[{i}]"), ctx, f, e, diags);
            }
        }
        Effect::Chance(q, sub) => {
            prob(diags, *q, "prob");
            validate_effect(sub, &p, ctx, f, e, diags);
        }
        Effect::If(cond, a, b) => {
            validate_condition(cond, &p, ctx, f, e, diags);
            validate_effect(a, &format!("{p}.then"), ctx, f, e, diags);
            validate_effect(b, &format!("{p}.else"), ctx, f, e, diags);
        }
        Effect::ForEach(sel, sub) => {
            validate_selector(sel, &p, ctx, f, e, diags);
            validate_effect(sub, &p, ctx, f, e, diags);
        }
        Effect::Once(id, sub) | Effect::WithCooldown(id, _, sub) => {
            if id.is_empty() {
                err(diags, "E-RULE-EMPTY", f, e, &p, "Once/WithCooldown 的 id 不能为空", None);
            }
            validate_effect(sub, &p, ctx, f, e, diags);
        }
        Effect::PickNeighbor { radius, candidates, require, effect } => {
            if *radius == 0 || *radius > 8 {
                err(diags, "E-RANGE", f, e, &p, format!("PickNeighbor radius={radius} 超出 1..=8"), None);
            }
            if *candidates == 0 || *candidates > 16 {
                err(diags, "E-RANGE", f, e, &p, format!("PickNeighbor candidates={candidates} 超出 1..=16"), None);
            }
            for (i, c) in require.iter().enumerate() {
                validate_condition(c, &format!("{p}.require[{i}]"), ctx, f, e, diags);
            }
            validate_effect(effect, &p, ctx, f, e, diags);
        }
        Effect::GiveBelief(_, _, ttl) => {
            if *ttl == 0 || *ttl > 100000 {
                err(diags, "E-RANGE", f, e, &p, format!("GiveBelief ttl={ttl} 超出 1..=100000"), None);
            }
        }
        Effect::AddMorale(v) => {
            if !(-4096..=4096).contains(v) {
                err(diags, "E-RANGE", f, e, &p, format!("AddMorale({v}) 超出 ±1.0"), None);
            }
        }
    }
}

pub fn validate_rule(rule: &RuleEntry, ctx: &CheckCtx, rule_kinds: &HashMap<String, SourceKind>, diags: &mut Vec<Diag>) {
    let f = rule.file.as_str();
    let r = &rule.rule;
    let e = r.id.as_str();
    if !valid_ident(e) {
        err(diags, "E-ID-FORMAT", f, e, "id", format!("规则 id `{e}` 必须是 2–48 位小写 snake_case"), Some("例：r_predation_pursue、tpl_predation"));
    }
    if !(-1000..=1000).contains(&r.priority) {
        err(diags, "E-RANGE", f, e, "priority", format!("priority={} 超出 [-1000, 1000]", r.priority), Some("§3.6 静态校验范围"));
    }
    if !r.weight.in_01() {
        err(diags, "E-RANGE", f, e, "weight", format!("weight={} 超出 [0, 1]（Q12 0..=4096）", r.weight), Some("0 = 禁用，1.0 = 必然触发"));
    } else if r.weight.0 == 0 {
        warn(diags, "W-LINT-DISABLED", f, e, "weight", "weight=0：规则被禁用，不会进入匹配", None);
    }
    if r.cooldown > 60000 {
        err(diags, "E-RANGE", f, e, "cooldown", format!("cooldown={} > 60000 tick", r.cooldown), None);
    }

    // trigger
    match &r.on {
        Trigger::Tick { every } => {
            if *every == 0 || *every > 10000 {
                err(diags, "E-RANGE", f, e, "on.Tick.every", format!("Tick(every: {every}) 必须落在 1..=10000"), Some("每 tick 触发的规则不合法（性能）；周期规则不进 ev_index，按哈希错峰"));
            }
        }
        Trigger::Event(ev) => {
            ctx.event(diags, f, e, "on.Event", ev);
        }
        Trigger::Enter(z) | Trigger::Leave(z) | Trigger::Zone(z) => {
            ctx.zone(diags, f, e, "on.Zone", z);
        }
        Trigger::StateEnter(s) => {
            ctx.state(diags, f, e, "on.StateEnter", s);
        }
        Trigger::Timer(n) => {
            if *n == 0 || *n > 10000 {
                err(diags, "E-RANGE", f, e, "on.Timer", format!("Timer({n}) 必须落在 1..=10000"), None);
            }
        }
        Trigger::Contact | Trigger::Death => {}
    }

    // 恒真/恒假：只允许模板
    let is_template = matches!(r.source, Source::Template);
    if matches!(r.when, Condition::True | Condition::False) {
        if is_template {
            warn(diags, "W-RULE-CONST", f, e, "when", "模板规则使用恒真/恒假条件（仅测试模板允许）", None);
        } else {
            err(diags, "E-RULE-CONST", f, e, "when", "手写/派生规则禁止恒真/恒假条件（True/False 只允许出现在测试模板）", Some("写出真实的 when 条件，或用 Source::Template 标注为测试模板"));
        }
    }
    validate_condition(&r.when, "when", ctx, f, e, diags);
    if r.then.is_empty() {
        err(diags, "E-RULE-EMPTY", f, e, "then", "then 效果列表为空", Some("规则命中后至少要有一个 Effect"));
    }
    for (i, ef) in r.then.iter().enumerate() {
        validate_effect(ef, &format!("then[{i}]"), ctx, f, e, diags);
    }

    // source
    match &r.source {
        Source::Handwritten | Source::Template => {}
        Source::Derived { from } => match rule_kinds.get(from) {
            Some(SourceKind::Template) => {}
            Some(_) => {
                let hint = if let Some(n) = nearest(from, rule_kinds.iter().filter(|(_, k)| **k == SourceKind::Template).map(|(s, _)| s.as_str())) {
                    format!("`{from}` 不是 Template；是否想引用 `{n}`？")
                } else {
                    format!("`{from}` 是普通规则，不是 Source::Template 模板；Derived.from 必须指向模板规则")
                };
                diags.push(Diag::error("E-REF-RULE-TEMPLATE", f, Some(e), "source.Derived.from", format!("Derived.from `{from}` 不是模板规则")).with_suggestion(hint));
            }
            None => {
                let keys: Vec<&str> = rule_kinds.keys().map(|s| s.as_str()).collect();
                let mut d = Diag::error("E-REF-RULE-TEMPLATE", f, Some(e), "source.Derived.from", format!("Derived.from 引用了不存在的规则模板 `{from}`"));
                if let Some(n) = nearest(from, keys) {
                    d = d.with_suggestion(format!("是否想写 `{n}`？模板规则需写 source: Template"));
                } else {
                    d = d.with_suggestion("先定义 `id: \"tpl_...\"` 且 source: Template 的模板规则");
                }
                diags.push(d);
            }
        },
        Source::Variant { def } => {
            ctx.species_ref(diags, f, e, "source.Variant.def", def);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SourceKind {
    Handwritten,
    Template,
    Derived,
    Variant,
}

pub fn source_kind(s: &Source) -> SourceKind {
    match s {
        Source::Handwritten => SourceKind::Handwritten,
        Source::Template => SourceKind::Template,
        Source::Derived { .. } => SourceKind::Derived,
        Source::Variant { .. } => SourceKind::Variant,
    }
}

pub fn validate_all(set: &CreatureSet, rules: &[RuleEntry], reg: &Registry, idx: &RegIdx, diags: &mut Vec<Diag>) {
    let ctx = CheckCtx { reg, idx, species: &set.concrete_by_id, all_creatures: &set.by_id };
    // 生物：模板也检查“已写字段”的范围/引用；具体生物 + 变体实例检查完整
    for r in &set.defs {
        if r.is_abstract {
            validate_creature(r, &ctx, diags);
        }
    }
    for r in &set.concrete {
        validate_creature(r, &ctx, diags);
    }
    // 规则：先建 id→kind 表（检测重复 id），再逐条校验
    let mut rule_kinds: HashMap<String, SourceKind> = HashMap::new();
    for entry in rules {
        let r = &entry.rule;
        if let Some(_prev) = rule_kinds.get(&r.id) {
            diags.push(
                Diag::error("E-DUP-ID", &entry.file, Some(&r.id), "id", format!("规则 id `{}` 重复定义", r.id))
                    .with_suggestion("规则 id 必须全局唯一（事件/账本会写 rule_id 以便可解释）"),
            );
        } else {
            rule_kinds.insert(r.id.clone(), source_kind(&r.source));
        }
    }
    for entry in rules {
        validate_rule(entry, &ctx, &rule_kinds, diags);
    }
}

/// 供测试/演示：合并变体标签用（避免未使用告警）。
pub fn _touch_union(dst: &mut Vec<String>, src: &[String]) {
    union_tags(dst, src);
}
