//! 基准：解析（IO / RON）/ 合并展开 / 校验 / 建索引 / 规则匹配（100 次查询取中位数）+ 堆内存计量。

use crate::alloc;
use crate::generator::{self, GenOutput};
use crate::index::{match_event, EntityCtx, QueryCtx};
use crate::loader::{read_ron_dir, Diag, Level};
use crate::model::*;
use crate::pipeline::{self, Loaded};
use std::fs;
use std::path::Path;
use std::time::Instant;

fn mk_rng(seed: u64) -> impl FnMut() -> u64 {
    let mut s = seed ^ 0xDEAD_BEEF_CAFE_0001;
    move || {
        s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

fn below(r: &mut impl FnMut() -> u64, n: u32) -> u32 {
    (r() % n as u64) as u32
}

fn q12(r: &mut impl FnMut() -> u64, lo_milli: i64, hi_milli: i64) -> Q12 {
    let v = lo_milli + (r() % (hi_milli - lo_milli + 1) as u64) as i64;
    Q12((v as i32 * 4096) / 1000)
}

fn rand_entity(r: &mut impl FnMut() -> u64, loaded: &Loaded, runtime_id: u32) -> EntityCtx {
    let n = loaded.creatures.concrete.len();
    let def = &loaded.creatures.concrete[below(r, n as u32) as usize];
    let mut e = crate::smoke::entity_from(def, runtime_id, &loaded.reg_idx);
    e.hunger = q12(r, 0, 1000);
    e.energy = q12(r, 0, 1000);
    e.health_pct = q12(r, 100, 1000);
    e.age = q12(r, 0, 1000);
    e.pack_size = (1 + below(r, 10)) as u16;
    let n_eff = below(r, 3);
    for _ in 0..n_eff {
        let s = &loaded.reg.status_effects[below(r, loaded.reg.status_effects.len() as u32) as usize];
        e.effects.push(s.clone());
    }
    if below(r, 5) == 0 {
        let t = &loaded.reg.traits[below(r, loaded.reg.traits.len() as u32) as usize];
        e.traits.push(t.clone());
    }
    e.wounded = below(r, 4) == 0;
    e.armed = below(r, 3) == 0;
    e.on_fire = below(r, 8) == 0;
    e.in_water = below(r, 5) == 0;
    e.domesticated = below(r, 6) == 0;
    e
}

pub fn make_queries(loaded: &Loaded, n: usize, seed: u64) -> Vec<QueryCtx> {
    let mut r = mk_rng(seed);
    let triggers = [
        "event:damaged",
        "event:sense",
        "event:damage_calc",
        "contact",
        "event:season_changed",
        "event:fed_by",
        "event:ability:fire_breath",
        "event:witnessed:mythic",
        "event:killed_by_tag:undead",
        "enter:territory",
        "state_enter:low_fly",
        "death",
    ];
    let dmgs = [
        DmgType::Bash,
        DmgType::Pierce,
        DmgType::Cut,
        DmgType::Fire,
        DmgType::Ice,
        DmgType::Poison,
        DmgType::Magic,
        DmgType::Holy,
        DmgType::Lightning,
        DmgType::Water,
    ];
    let seasons = [Season::Spring, Season::Summer, Season::Autumn, Season::Winter];
    let times = [TimeOfDay::Dawn, TimeOfDay::Day, TimeOfDay::Dusk, TimeOfDay::Night];
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let rid = (i as u32).wrapping_mul(2654435761).wrapping_add(below(&mut r, 100_000));
        let subject = rand_entity(&mut r, loaded, rid);
        let has_target = below(&mut r, 10) < 8;
        let target = if has_target { Some(rand_entity(&mut r, loaded, rid.wrapping_add(7))) } else { None };
        let season = seasons[below(&mut r, 4) as usize];
        let time = times[below(&mut r, 4) as usize];
        let biome = loaded.reg.biomes[below(&mut r, loaded.reg.biomes.len() as u32) as usize].clone();
        let weather = loaded.reg.weather[below(&mut r, loaded.reg.weather.len() as u32) as usize].clone();
        let trigger_key = triggers[below(&mut r, triggers.len() as u32) as usize].to_string();
        let dist = Q12((below(&mut r, 16) as i32) * 4096 + below(&mut r, 4096) as i32);
        let mut zone_dists = Vec::new();
        if below(&mut r, 2) == 0 {
            zone_dists.push(("fire".to_string(), Q12((below(&mut r, 13) as i32) * 4096)));
        }
        let mut sensed_targets = Vec::new();
        if below(&mut r, 3) == 0 {
            sensed_targets.push("vessel".to_string());
        }
        let damage_type = if below(&mut r, 10) < 5 { Some(dmgs[below(&mut r, dmgs.len() as u32) as usize]) } else { None };
        out.push(QueryCtx {
            trigger_key,
            tick: below(&mut r, 100_000),
            subject,
            target,
            biome,
            weather,
            season,
            time,
            altitude: below(&mut r, 141) as i32,
            depth: below(&mut r, 13) as i32,
            dist,
            sense_range: Q12(9 * 4096),
            reach_range: Q12(2 * 4096),
            contact_range: Q12(1536),
            has_los: below(&mut r, 10) < 7,
            zone_dists,
            sensed_targets,
            event_arg: None,
            damage_type,
            roll: Q12(below(&mut r, 4096) as i32),
        });
    }
    out
}

pub struct RunResult {
    pub scale_creatures: usize,
    pub scale_rules: usize,
    pub n_creature_files: usize,
    pub n_rule_files: usize,
    pub disk_bytes: u64,
    pub io_ms: f64,
    pub parse_ms: f64,
    pub parse_peak_bytes: usize,
    pub resolve_ms: f64,
    pub validate_ms: f64,
    pub index_ms: f64,
    pub total_load_ms: f64,
    pub diag_errors: usize,
    pub diag_warnings: usize,
    pub n_defs: usize,
    pub n_concrete: usize,
    pub n_rules: usize,
    pub n_queries: usize,
    pub query_median_us: f64,
    pub query_mean_us: f64,
    pub query_p95_us: f64,
    pub query_max_us: f64,
    pub query_total_ms: f64,
    pub avg_ev_candidates: f64,
    pub avg_tick_candidates: f64,
    pub avg_after_bitset: f64,
    pub avg_after_when: f64,
    pub avg_matched: f64,
    pub live_bytes: usize,
    pub peak_bytes: usize,
    pub leak_bytes: usize,
    pub n_event_rules: usize,
    pub n_tick_rules: usize,
    pub n_other_rules: usize,
    pub ev_keys: usize,
    pub ev_index_total: usize,
    pub ev_index_max: usize,
    pub periodic_buckets: usize,
    pub periodic_total: usize,
    pub tag_postings: usize,
    pub idx_struct_est_bytes: usize,
    pub top_label: String,
    pub top5: Vec<String>,
}

/// 把生成的数据集写到磁盘（每个生物一个文件，规则每 200 条一个文件）。
pub fn materialize(dir: &Path, reg: &Registry, n_creatures: usize, n_rules: usize, seed: u64) -> std::io::Result<(GenOutput, u64)> {
    let out = generator::generate(reg, n_creatures, n_rules, seed);
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    fs::create_dir_all(dir.join("creatures"))?;
    fs::create_dir_all(dir.join("rules"))?;
    let mut bytes = 0u64;
    let reg_text = generator::serialize_ron(reg);
    bytes += reg_text.len() as u64;
    fs::write(dir.join("registry.ron"), reg_text)?;
    for (name, text) in &out.creature_files {
        bytes += text.len() as u64;
        fs::write(dir.join("creatures").join(name), text)?;
    }
    for (name, text) in &out.rule_files {
        bytes += text.len() as u64;
        fs::write(dir.join("rules").join(name), text)?;
    }
    Ok((out, bytes))
}

fn count_levels(diags: &[Diag]) -> (usize, usize) {
    let mut e = 0;
    let mut w = 0;
    for d in diags {
        match d.level {
            Level::Error => e += 1,
            Level::Warning => w += 1,
        }
    }
    (e, w)
}

/// 一次完整管线运行（读盘一次 + 100 次查询取中位数）。
pub fn run_once(dir: &Path, n_queries: usize, seed: u64) -> std::io::Result<RunResult> {
    let base_live = alloc::live();
    alloc::reset_peak();

    let t_io = Instant::now();
    let reg_text = fs::read_to_string(dir.join("registry.ron"))?;
    let c_texts = read_ron_dir(&dir.join("creatures"))?;
    let r_texts = read_ron_dir(&dir.join("rules"))?;
    let io_time = t_io.elapsed();
    let n_creature_files = c_texts.len();
    let n_rule_files = r_texts.len();
    let disk_bytes = (reg_text.len() + c_texts.iter().map(|(_, t)| t.len()).sum::<usize>() + r_texts.iter().map(|(_, t)| t.len()).sum::<usize>()) as u64;

    let p = pipeline::parse_texts(("registry.ron", &reg_text), &c_texts, &r_texts);
    let parse_ms = p.parse_time.as_secs_f64() * 1e3;
    let parse_peak_bytes = alloc::peak().saturating_sub(base_live);
    drop(c_texts);
    drop(r_texts);
    drop(reg_text);

    let loaded: Loaded = pipeline::finish(p);
    let live_bytes = alloc::live().saturating_sub(base_live);
    let peak_bytes = alloc::peak().saturating_sub(base_live);

    let (diag_errors, diag_warnings) = count_levels(&loaded.diags);
    let idx = &loaded.index;
    let ev_index_total: usize = idx.ev_index.values().map(|v| v.len()).sum();
    let ev_index_max: usize = idx.ev_index.values().map(|v| v.len()).max().unwrap_or(0);
    let periodic_total: usize = idx.periodic.iter().map(|(_, v)| v.len()).sum();
    let idx_struct_est_bytes = loaded.rules.len() * (16 + 16 + 4 + 4) + (ev_index_total + periodic_total + idx.n_pair_postings) * 4;

    // 查询：前 10 个热身，后 n_queries 个计时
    let warm = 10usize;
    let queries = make_queries(&loaded, n_queries + warm, seed);
    for q in queries.iter().take(warm) {
        let _ = match_event(idx, &loaded.rules, q, &loaded.reg_idx, 5, 0x5EED);
    }
    let mut times_us: Vec<f64> = Vec::with_capacity(n_queries);
    let mut ev_c = 0usize;
    let mut tick_c = 0usize;
    let mut after_bitset = 0usize;
    let mut after_when = 0usize;
    let mut after_weight = 0usize;
    let mut top_label = String::new();
    let mut top5 = Vec::new();
    let t_all = Instant::now();
    for (qi, q) in queries.iter().skip(warm).enumerate() {
        let t = Instant::now();
        let (top, st) = match_event(idx, &loaded.rules, q, &loaded.reg_idx, 5, 0xABCD_0000 + qi as u64);
        let dt = t.elapsed().as_secs_f64() * 1e6;
        times_us.push(dt);
        ev_c += st.ev_candidates;
        tick_c += st.tick_candidates;
        after_bitset += st.after_bitset;
        after_when += st.after_when;
        after_weight += st.after_weight;
        if qi == 0 || qi == 50 {
            let ids: Vec<String> = top.iter().map(|&rid| {
                let r = &loaded.rules[rid as usize].rule;
                format!("{} (prio {}, w {}, {:?})", r.id, r.priority, r.weight, crate::smoke::source_tag(&r.source))
            }).collect();
            if qi == 0 {
                top_label = format!("query#0 trigger={} subj={} target={} → matched_before_topk={} top5={:?}", q.trigger_key, q.subject.def_id, q.target.as_ref().map(|t| t.def_id.clone()).unwrap_or_else(|| "-".into()), st.matched_before_topk, ids);
                top5 = ids;
            }
        }
    }
    let query_total_ms = t_all.elapsed().as_secs_f64() * 1e3;
    let mut sorted = times_us.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = sorted.len().max(1);
    let query_median_us = sorted[n / 2];
    let query_p95_us = sorted[(n * 95 / 100).min(n - 1)];
    let query_max_us = sorted[n - 1];
    let query_mean_us = times_us.iter().sum::<f64>() / n as f64;

    drop(queries);
    let n_defs = loaded.creatures.defs.len();
    let n_concrete = loaded.creatures.concrete.len();
    let n_rules = loaded.rules.len();
    let (n_event_rules, n_tick_rules, n_other_rules) = (idx.n_event_rules, idx.n_tick_rules, idx.n_other_rules);
    let ev_keys = idx.ev_index.len();
    let periodic_buckets = idx.periodic.len();
    let tag_postings = idx.n_pair_postings;
    let (io_ms, resolve_ms, validate_ms, index_ms) = (
        io_time.as_secs_f64() * 1e3,
        loaded.resolve_time.as_secs_f64() * 1e3,
        loaded.validate_time.as_secs_f64() * 1e3,
        loaded.index_time.as_secs_f64() * 1e3,
    );
    let total_load_ms = io_ms + parse_ms + resolve_ms + validate_ms + index_ms;
    drop(loaded);
    let leak_bytes = alloc::live().saturating_sub(base_live);

    Ok(RunResult {
        scale_creatures: 0,
        scale_rules: 0,
        n_creature_files,
        n_rule_files,
        disk_bytes,
        io_ms,
        parse_ms,
        parse_peak_bytes,
        resolve_ms,
        validate_ms,
        index_ms,
        total_load_ms,
        diag_errors,
        diag_warnings,
        n_defs,
        n_concrete,
        n_rules,
        n_queries,
        query_median_us,
        query_mean_us,
        query_p95_us,
        query_max_us,
        query_total_ms,
        avg_ev_candidates: ev_c as f64 / n as f64,
        avg_tick_candidates: tick_c as f64 / n as f64,
        avg_after_bitset: after_bitset as f64 / n as f64,
        avg_after_when: after_when as f64 / n as f64,
        avg_matched: after_weight as f64 / n as f64,
        live_bytes,
        peak_bytes,
        leak_bytes,
        n_event_rules,
        n_tick_rules,
        n_other_rules,
        ev_keys,
        ev_index_total,
        ev_index_max,
        periodic_buckets,
        periodic_total,
        tag_postings,
        idx_struct_est_bytes,
        top_label,
        top5,
    })
}

pub fn median(v: &[f64]) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = s.len();
    if n == 0 {
        0.0
    } else if n % 2 == 1 {
        s[n / 2]
    } else {
        (s[n / 2 - 1] + s[n / 2]) / 2.0
    }
}

pub fn kb(b: usize) -> f64 {
    b as f64 / 1024.0
}
pub fn mb(b: usize) -> f64 {
    b as f64 / (1024.0 * 1024.0)
}

pub fn med_f64(v: &[f64]) -> f64 {
    median(v)
}
