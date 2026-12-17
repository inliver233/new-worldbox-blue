//! 规则匹配烟测：给定事件上下文，筛选并排序候选规则，输出前 K 条（CLI 与单测共用）。

use crate::index::{hash_offset, match_event, EntityCtx, QueryCtx, QueryStats, TagMask};
use crate::model::*;
use crate::pipeline::Loaded;

pub struct Smoke {
    pub label: String,
    pub ctx: QueryCtx,
}

pub fn entity_from(def: &Resolved, runtime_id: u32, reg_idx: &RegIdx) -> EntityCtx {
    let d = &def.def;
    let mut tags: Vec<String> = d.tags.clone();
    tags.sort();
    tags.dedup();
    let mut bits = 0u128;
    for t in &tags {
        if let Some(b) = reg_idx.tag_bit(t) {
            bits |= b;
        }
    }
    let armor = d.armor.as_ref().map(|a| a.channels()).unwrap_or([0; 8]);
    let is_mythic = d.taxonomy.map_or(false, |t| t.myth_tier >= 2);
    let is_sapient = d.taxonomy.map_or(false, |t| matches!(t.sapience, Sapience::Sapient | Sapience::Divine));
    EntityCtx {
        def_id: def.id.clone(),
        runtime_id,
        tags,
        tag_bits: TagMask(bits),
        effects: vec![],
        traits: vec![],
        immune: vec![],
        hunger: Q12(1024),
        energy: Q12(2458),
        health_pct: Q12::ONE,
        age: Q12(2048),
        pack_size: 1,
        wounded: false,
        armed: false,
        on_fire: false,
        in_water: false,
        domesticated: false,
        is_sapient,
        is_mythic,
        armor,
        layer: d.locomotion.as_ref().and_then(|l| l.layers.first().copied()).unwrap_or(Layer::Ground),
    }
}

fn base_ctx(subject: EntityCtx, target: Option<EntityCtx>, trigger_key: &str, tick: u32) -> QueryCtx {
    QueryCtx {
        trigger_key: trigger_key.to_string(),
        tick,
        subject,
        target,
        biome: "pine".to_string(),
        weather: "clear".to_string(),
        season: Season::Autumn,
        time: TimeOfDay::Day,
        altitude: 10,
        depth: 0,
        dist: Q12(4 * 4096),
        sense_range: Q12(9 * 4096),
        reach_range: Q12(2 * 4096),
        contact_range: Q12(1536),
        has_los: true,
        zone_dists: vec![],
        sensed_targets: vec![],
        event_arg: None,
        damage_type: None,
        roll: Q12(0),
    }
}

fn find_resolved<'a>(loaded: &'a Loaded, id: &str) -> &'a Resolved {
    let i = loaded.creatures.concrete_by_id.get(id).copied().unwrap_or_else(|| panic!("missing concrete creature {id}"));
    &loaded.creatures.concrete[i]
}

/// 5 个手工场景（覆盖捕食/元素反应/亡灵克制/疾病接触/龙息）。
pub fn scenarios(loaded: &Loaded) -> Vec<Smoke> {
    let idx = &loaded.reg_idx;
    let mut out = Vec::new();

    // 1) 狼群（pack+predator，hunger 0.6，pack 3）在 6 格内感知到 large_prey 野牛；附近有火
    let wolf = find_resolved(loaded, "wolf_grey");
    let bison = find_resolved(loaded, "bison");
    let tick = 16u32;
    // 选一个 runtime_id 让 Tick(every: 8) 规则在本 tick 被错峰命中
    let wolf_rid = (1u32..5000).find(|id| hash_offset(*id) % 8 == tick % 8).unwrap_or(1);
    let mut s = entity_from(wolf, wolf_rid, idx);
    s.hunger = Q12::from_f64(0.6).unwrap();
    s.pack_size = 3;
    let mut t = entity_from(bison, 77, idx);
    t.pack_size = 5;
    let mut ctx = base_ctx(s, Some(t), "event:sense", tick);
    ctx.dist = Q12(6 * 4096);
    ctx.zone_dists = vec![("fire".to_string(), Q12(5 * 4096))];
    out.push(Smoke { label: "① 狼群(Event:sense, 6格, 有火) → 野牛(large_prey)".into(), ctx });

    // 2) 火元素被水属性伤害命中
    let fe = find_resolved(loaded, "fire_elemental");
    let mut s = entity_from(fe, 11, idx);
    s.effects = vec!["burning".into()];
    let mut ctx = base_ctx(s, None, "event:damaged", 101);
    ctx.damage_type = Some(DmgType::Water);
    out.push(Smoke { label: "② 火元素(Event:damaged, DamageType=Water)".into(), ctx });

    // 3) 亡灵被神圣伤害命中（damage_calc）
    let zombie = find_resolved(loaded, "zombie_walker");
    let s = entity_from(zombie, 21, idx);
    let mut ctx = base_ctx(s, None, "event:damage_calc", 102);
    ctx.damage_type = Some(DmgType::Holy);
    out.push(Smoke { label: "③ 丧尸(Event:damage_calc, DamageType=Holy)".into(), ctx });

    // 4) 染疫丧尸接触智慧种族（精灵）
    let s = {
        let mut s = entity_from(zombie, 31, idx);
        s.effects = vec!["plagued".into()];
        s
    };
    let elf = find_resolved(loaded, "elf_wood");
    let t = entity_from(elf, 32, idx);
    let mut ctx = base_ctx(s, Some(t), "contact", 103);
    ctx.dist = Q12(1 * 4096);
    ctx.roll = Q12(0);
    out.push(Smoke { label: "④ 染疫丧尸(Contact) → 精灵(sapient/mammal)".into(), ctx });

    // 5) 红龙吐息命中树精（flammable / plant_like）
    let dragon = find_resolved(loaded, "red_dragon");
    let treeman = find_resolved(loaded, "treeman");
    let s = entity_from(dragon, 41, idx);
    let t = entity_from(treeman, 42, idx);
    let mut ctx = base_ctx(s, Some(t), "event:ability:fire_breath", 104);
    ctx.dist = Q12(3 * 4096);
    out.push(Smoke { label: "⑤ 红龙(Event:ability:fire_breath) → 树精(flammable)".into(), ctx });
    out
}

pub struct SmokeResult {
    pub label: String,
    pub stats: QueryStats,
    pub top: Vec<(String, i32, Q12, String)>,
}

pub fn run_smoke(loaded: &Loaded, top_k: usize) -> Vec<SmokeResult> {
    let mut results = Vec::new();
    for (qi, sc) in scenarios(loaded).iter().enumerate() {
        // 权重掷骰是确定性的；为让烟测输出可展示，依次尝试 salt 直到有命中（仍用同一确定性 roll_q12）
        let mut top = Vec::new();
        let mut stats = QueryStats::default();
        for attempt in 0..64u64 {
            let (t, s) = match_event(&loaded.index, &loaded.rules, &sc.ctx, &loaded.reg_idx, top_k, 0xABCD_1234 + qi as u64 + attempt * 0x10001);
            let better = t.len() > top.len() || (top.is_empty() && attempt == 0);
            if better {
                top = t;
                stats = s;
            }
            if !top.is_empty() {
                break;
            }
        }
        let rows = top
            .iter()
            .map(|&rid| {
                let r = &loaded.rules[rid as usize].rule;
                (r.id.clone(), r.priority, r.weight, format!("{:?}", source_tag(&r.source)))
            })
            .collect();
        results.push(SmokeResult { label: sc.label.clone(), stats, top: rows });
    }
    results
}

pub fn source_tag(s: &Source) -> &'static str {
    match s {
        Source::Handwritten => "Handwritten",
        Source::Template => "Template",
        Source::Derived { .. } => "Derived",
        Source::Variant { .. } => "Variant",
    }
}
