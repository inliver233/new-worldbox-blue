//! 索引构建与规则匹配烟测：
//! - 标签倒排 tag_index（subject/target 两侧）
//! - 事件倒排 ev_index（按 priority 降序、rule_id 升序冻结）
//! - 周期规则分桶 periodic（Tick(every:N) 不进 ev_index，按哈希错峰）
//! - 每规则 need_subject / need_target 位集（u128，≤128 个标签）

use crate::loader::RuleEntry;
use crate::model::*;
use std::collections::{BTreeMap, HashMap};

pub const MAX_TAGS: usize = 128;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TagMask(pub u128);

impl TagMask {
    #[inline]
    pub fn contains_all(self, need: TagMask) -> bool {
        (self.0 & need.0) == need.0
    }
    #[inline]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
    #[inline]
    pub fn bits(self) -> u32 {
        self.0.count_ones()
    }
}

pub fn mix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// 确定性 0..4096 掷骰（草案 02 §5.1 的 stream(seed, SystemId::Rule, subject, tick, salt) 的精简版）。
#[inline]
pub fn roll_q12(rule_idx: u32, subject_id: u32, tick: u32, salt: u64) -> i32 {
    let h = mix64(salt ^ ((rule_idx as u64) << 32) ^ subject_id as u64 ^ ((tick as u64) << 17));
    (h % 4096) as i32
}

#[inline]
pub fn hash_offset(id: u32) -> u32 {
    (mix64(id as u64 ^ 0x5EED_0001) & 0xFFFF_FFFF) as u32
}

pub fn trigger_key(t: &Trigger) -> String {
    match t {
        Trigger::Tick { .. } => "tick".to_string(),
        Trigger::Event(e) => format!("event:{e}"),
        Trigger::Enter(z) => format!("enter:{z}"),
        Trigger::Leave(z) => format!("leave:{z}"),
        Trigger::Contact => "contact".to_string(),
        Trigger::Death => "death".to_string(),
        Trigger::Timer(n) => format!("timer:{n}"),
        Trigger::Zone(z) => format!("zone:{z}"),
        Trigger::StateEnter(s) => format!("state_enter:{s}"),
    }
}

fn collect_need(c: &Condition, subj: &mut TagMask, targ: &mut TagMask, idx: &RegIdx) {
    match c {
        Condition::Tag(t) => {
            if let Some(b) = idx.tag_bit(t) {
                subj.0 |= b;
            }
        }
        Condition::TagOf(Role::Other, t) | Condition::HasTag(Role::Other, t) => {
            if let Some(b) = idx.tag_bit(t) {
                targ.0 |= b;
            }
        }
        Condition::All(list) => {
            for x in list {
                collect_need(x, subj, targ, idx);
            }
        }
        _ => {}
    }
}

pub struct Index {
    /// 每规则位集掩码（与 rules 同下标）
    pub need_subject: Vec<TagMask>,
    pub need_target: Vec<TagMask>,
    pub priority: Vec<i32>,
    pub weight: Vec<Q12>,
    /// ev_index: trigger key → 规则下标（已按 priority DESC, rule_id ASC 排序）
    pub ev_index: HashMap<String, Vec<u32>>,
    /// periodic: (every, 规则下标) 按 every 升序
    pub periodic: Vec<(u32, Vec<u32>)>,
    /// 标签倒排：tag_idx → 规则下标（subject 侧 / target 侧）
    pub tag_index_subject: Vec<Vec<u32>>,
    pub tag_index_target: Vec<Vec<u32>>,
    pub n_event_rules: usize,
    pub n_tick_rules: usize,
    pub n_other_rules: usize,
    pub n_pair_postings: usize,
}

impl Index {
    pub fn build(rules: &[RuleEntry], idx: &RegIdx) -> Index {
        let n = rules.len();
        let mut need_subject = Vec::with_capacity(n);
        let mut need_target = Vec::with_capacity(n);
        let mut priority = Vec::with_capacity(n);
        let mut weight = Vec::with_capacity(n);
        let mut ev: HashMap<String, Vec<u32>> = HashMap::new();
        let mut periodic: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        let mut tag_s: Vec<Vec<u32>> = vec![Vec::new(); idx.tags.len()];
        let mut tag_t: Vec<Vec<u32>> = vec![Vec::new(); idx.tags.len()];
        let mut n_event = 0;
        let mut n_tick = 0;
        let mut n_other = 0;

        for (i, entry) in rules.iter().enumerate() {
            let r = &entry.rule;
            let mut s = TagMask::default();
            let mut t = TagMask::default();
            collect_need(&r.when, &mut s, &mut t, idx);
            need_subject.push(s);
            need_target.push(t);
            priority.push(r.priority);
            weight.push(r.weight);
            // 标签倒排 postings（规则关心哪些标签；供“watch_tags”与按标签查询）
            for tag_i in tags_of_mask(s) {
                tag_s[tag_i as usize].push(i as u32);
            }
            for tag_i in tags_of_mask(t) {
                tag_t[tag_i as usize].push(i as u32);
            }
            match &r.on {
                Trigger::Tick { every } => {
                    periodic.entry(*every).or_default().push(i as u32);
                    n_tick += 1;
                }
                _ => {
                    ev.entry(trigger_key(&r.on)).or_default().push(i as u32);
                    n_event += 1;
                }
            }
        }

        // 冻结排序：同事件内 priority 降序、rule_id 升序（§3.2 求值语义）
        let cmp = |a: &u32, b: &u32| -> std::cmp::Ordering {
            priority[*b as usize]
                .cmp(&priority[*a as usize])
                .then_with(|| rules[*a as usize].rule.id.cmp(&rules[*b as usize].rule.id))
        };
        for list in ev.values_mut() {
            list.sort_by(cmp);
        }
        let mut periodic_vec: Vec<(u32, Vec<u32>)> = periodic.into_iter().collect();
        for (_, list) in periodic_vec.iter_mut() {
            list.sort_by(cmp);
        }
        let mut n_post = 0usize;
        for list in tag_s.iter_mut().chain(tag_t.iter_mut()) {
            list.sort_by(cmp);
            n_post += list.len();
        }
        // 统计“计时/进入/死亡”等非事件类触发器也归入 ev_index（同一张表的不同 key）
        n_other = n_event - ev.keys().filter(|k| k.starts_with("event:")).map(|k| ev[k.as_str()].len()).sum::<usize>();
        n_event = ev.keys().filter(|k| k.starts_with("event:")).map(|k| ev[k.as_str()].len()).sum::<usize>();

        Index {
            need_subject,
            need_target,
            priority,
            weight,
            ev_index: ev,
            periodic: periodic_vec,
            tag_index_subject: tag_s,
            tag_index_target: tag_t,
            n_event_rules: n_event,
            n_tick_rules: n_tick,
            n_other_rules: n_other,
            n_pair_postings: n_post,
        }
    }

    pub fn event_keys(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self.ev_index.keys().map(|s| s.as_str()).collect();
        v.sort();
        v
    }
}

fn tags_of_mask(m: TagMask) -> Vec<u16> {
    let mut v = Vec::new();
    let mut x = m.0;
    while x != 0 {
        let b = x.trailing_zeros();
        v.push(b as u16);
        x &= x - 1;
    }
    v
}

// ───────────────────────────── 查询上下文与求值 ─────────────────────────────

#[derive(Clone, Debug)]
pub struct EntityCtx {
    pub def_id: String,
    pub runtime_id: u32,
    pub tags: Vec<String>,
    pub tag_bits: TagMask,
    pub effects: Vec<String>,
    pub traits: Vec<String>,
    pub immune: Vec<String>,
    pub hunger: Q12,
    pub energy: Q12,
    pub health_pct: Q12,
    pub age: Q12,
    pub pack_size: u16,
    pub wounded: bool,
    pub armed: bool,
    pub on_fire: bool,
    pub in_water: bool,
    pub domesticated: bool,
    pub is_sapient: bool,
    pub is_mythic: bool,
    /// [bash, pierce, cut, fire, ice, poison, magic, holy]（-100..=100）
    pub armor: [i16; 8],
    pub layer: Layer,
}

impl EntityCtx {
    pub fn has_tag(&self, idx: &RegIdx, tag: &str) -> bool {
        match idx.tag_bit(tag) {
            Some(b) => (self.tag_bits.0 & b) != 0,
            None => self.tags.iter().any(|t| t == tag),
        }
    }
    pub fn armor_of(&self, d: DmgType) -> i16 {
        match d {
            DmgType::Bash => self.armor[0],
            DmgType::Pierce => self.armor[1],
            DmgType::Cut => self.armor[2],
            DmgType::Fire => self.armor[3],
            DmgType::Ice => self.armor[4],
            DmgType::Poison => self.armor[5],
            DmgType::Magic => self.armor[6],
            DmgType::Holy => self.armor[7],
            DmgType::Lightning | DmgType::Water => 0,
        }
    }
}

/// 规则匹配的烟雾上下文（只读快照；生产里由世界状态投影而来）。
#[derive(Clone, Debug)]
pub struct QueryCtx {
    /// ev_index 的 key，如 "event:damaged" / "contact" / "enter:territory"
    pub trigger_key: String,
    pub tick: u32,
    pub subject: EntityCtx,
    pub target: Option<EntityCtx>,
    pub biome: String,
    pub weather: String,
    pub season: Season,
    pub time: TimeOfDay,
    pub altitude: i32,
    pub depth: i32,
    pub dist: Q12,
    pub sense_range: Q12,
    pub reach_range: Q12,
    pub contact_range: Q12,
    pub has_los: bool,
    pub zone_dists: Vec<(String, Q12)>,
    pub sensed_targets: Vec<String>,
    pub event_arg: Option<String>,
    pub damage_type: Option<DmgType>,
    pub roll: Q12,
}

fn armor_q12(v: i16) -> Q12 {
    Q12(((v as i32) * 4096 + 50) / 100)
}

fn entity<'a>(q: &'a QueryCtx, role: &Role) -> Option<&'a EntityCtx> {
    match role {
        Role::SelfRole => Some(&q.subject),
        Role::Other | Role::Target => q.target.as_ref(),
        Role::Parent | Role::Child | Role::Killer | Role::Zone(_) | Role::NoneRole => None,
    }
}

fn dist_to(q: &QueryCtx, role: &Role) -> Option<Q12> {
    match role {
        Role::SelfRole => Some(Q12(0)),
        Role::Other | Role::Target => q.target.as_ref().map(|_| q.dist),
        Role::Zone(z) => q.zone_dists.iter().find(|(n, _)| n == z).map(|(_, d)| *d),
        _ => None,
    }
}

fn selector_exists(sel: &Selector, q: &QueryCtx, reg: &RegIdx) -> bool {
    match sel {
        Selector::SelfRole => true,
        Selector::Other | Selector::Target => q.target.is_some(),
        Selector::Nearest(tag, radius) => q.target.as_ref().map_or(false, |t| t.has_tag(reg, tag) && q.dist <= Q12(*radius as i32 * 4096)),
        Selector::AllIn(radius, cond) => q.target.is_some() && q.dist <= Q12(*radius as i32 * 4096) && eval_cond(cond, q, reg),
        Selector::Allies(radius) | Selector::Enemies(radius) | Selector::Prey(radius) => q.target.is_some() && q.dist <= Q12(*radius as i32 * 4096),
        Selector::Killer | Selector::Parent | Selector::Child => false,
    }
}

pub fn eval_cond(c: &Condition, q: &QueryCtx, reg: &RegIdx) -> bool {
    match c {
        Condition::True => true,
        Condition::False => false,
        Condition::All(list) => list.iter().all(|x| eval_cond(x, q, reg)),
        Condition::Any(list) => list.iter().any(|x| eval_cond(x, q, reg)),
        Condition::Not(x) => !eval_cond(x, q, reg),
        Condition::Tag(t) => q.subject.has_tag(reg, t),
        Condition::TagOf(role, t) | Condition::HasTag(role, t) => entity(q, role).map_or(false, |e| e.has_tag(reg, t)),
        Condition::Trait(t) => q.subject.traits.iter().any(|x| x == t),
        Condition::Hunger(cmp) => cmp.test(q.subject.hunger),
        Condition::HungerOf(role, cmp) => entity(q, role).map_or(false, |e| cmp.test(e.hunger)),
        Condition::Energy(cmp) => cmp.test(q.subject.energy),
        Condition::HealthPct(cmp) => cmp.test(q.subject.health_pct),
        Condition::Age(cmp) => cmp.test(q.subject.age),
        Condition::Altitude(a, b) => q.altitude >= *a && q.altitude <= *b,
        Condition::Depth(cmp) => cmp.test(Q12(q.depth.max(0) * 4096)),
        Condition::InBiome(b) | Condition::Biome(b) => q.biome == *b,
        Condition::Layer(l) => q.subject.layer == *l,
        Condition::Dist(role, cmp) => dist_to(q, role).map_or(false, |d| cmp.test(d)),
        Condition::CanSense(role) => entity(q, role).is_some() && q.dist <= q.sense_range,
        Condition::CanReach(role) => entity(q, role).is_some() && q.dist <= q.reach_range,
        Condition::CanContact(role) => entity(q, role).is_some() && q.dist <= q.contact_range,
        Condition::CanSenseZone(z, radius) => q.zone_dists.iter().any(|(n, d)| n == z && *d <= Q12(*radius as i32 * 4096)),
        Condition::CanSenseTarget(t) => q.sensed_targets.iter().any(|x| x == t),
        Condition::LineOfSight(role) => entity(q, role).is_some() && q.has_los && q.dist <= q.sense_range,
        Condition::SameSpecies(role) => entity(q, role).map_or(false, |e| e.def_id == q.subject.def_id),
        Condition::HasEffect(s) => q.subject.effects.iter().any(|x| x == s),
        Condition::HasEffectOf(role, s) => entity(q, role).map_or(false, |e| e.effects.iter().any(|x| x == s)),
        Condition::Immune(d) => q.subject.immune.iter().any(|x| x == d.as_str()),
        Condition::Resist(d, cmp) => cmp.test(armor_q12(q.subject.armor_of(*d))),
        Condition::ResistOf(role, d, cmp) => entity(q, role).map_or(false, |e| cmp.test(armor_q12(e.armor_of(*d)))),
        Condition::DamageType(d) => q.damage_type == Some(*d),
        Condition::Time(t) => q.time == *t,
        Condition::Season(list) => list.contains(&q.season),
        Condition::Weather(w) => q.weather == *w,
        Condition::PackSize(cmp) => pack_cmp(cmp, q.subject.pack_size),
        Condition::Chance(p) => q.roll < *p,
        Condition::Exists(sel) => selector_exists(sel, q, reg),
        Condition::First(sel, sub) | Condition::Count(sel, sub) => selector_exists(sel, q, reg) && eval_cond(sub, q, reg),
        Condition::EventArg(a) => q.event_arg.as_deref() == Some(a.as_str()),
        Condition::OnFire => q.subject.on_fire,
        Condition::InWater => q.subject.in_water,
        Condition::Night => q.time == TimeOfDay::Night,
        Condition::Day => q.time == TimeOfDay::Day,
        Condition::Wounded => q.subject.wounded,
        Condition::Armed => q.subject.armed,
        Condition::Domesticated => q.subject.domesticated,
        Condition::TamedBy(role) => entity(q, role).is_some() && q.subject.domesticated,
        Condition::IsSapient => q.subject.is_sapient,
        Condition::IsMythic => q.subject.is_mythic,
    }
}

/// PackSize 的阈值按“个体数”解释：Cmp 里的 Q12 值 × 100 取整（Ge(2) = 至少 2 只）。
#[inline]
fn pack_cmp(cmp: &Cmp, pack: u16) -> bool {
    let threshold = (cmp.value().0 as i64 * 100) / 4096;
    match cmp {
        Cmp::Lt(_) => (pack as i64) < threshold,
        Cmp::Le(_) => (pack as i64) <= threshold,
        Cmp::Eq(_) => (pack as i64) == threshold,
        Cmp::Ge(_) => (pack as i64) >= threshold,
        Cmp::Gt(_) => (pack as i64) > threshold,
    }
}

#[derive(Clone, Debug, Default)]
pub struct QueryStats {
    pub ev_candidates: usize,
    pub tick_candidates: usize,
    pub after_bitset: usize,
    pub after_when: usize,
    pub after_weight: usize,
    pub matched_before_topk: usize,
}

/// 匹配一次事件上下文，返回按 (priority DESC, rule_id ASC) 排序的前 K 条规则下标与统计。
pub fn match_event(index: &Index, rules: &[RuleEntry], q: &QueryCtx, reg: &RegIdx, k: usize, salt: u64) -> (Vec<u32>, QueryStats) {
    let mut st = QueryStats::default();
    let mut matched: Vec<u32> = Vec::new();
    let subj_bits = q.subject.tag_bits;
    let targ_bits = q.target.as_ref().map(|t| t.tag_bits).unwrap_or_default();
    let has_target = q.target.is_some();

    let mut try_rule = |rid: u32, matched: &mut Vec<u32>, st: &mut QueryStats| {
        let i = rid as usize;
        let ns = index.need_subject[i];
        if !subj_bits.contains_all(ns) {
            return;
        }
        let nt = index.need_target[i];
        if !nt.is_empty() && (!has_target || !targ_bits.contains_all(nt)) {
            return;
        }
        st.after_bitset += 1;
        if !eval_cond(&rules[i].rule.when, q, reg) {
            return;
        }
        st.after_when += 1;
        let w = index.weight[i].0;
        if w < 4096 {
            let r = roll_q12(rid, q.subject.runtime_id, q.tick, salt);
            if r >= w {
                return;
            }
        }
        st.after_weight += 1;
        matched.push(rid);
    };

    if let Some(list) = index.ev_index.get(&q.trigger_key) {
        st.ev_candidates = list.len();
        for &rid in list {
            try_rule(rid, &mut matched, &mut st);
        }
    }
    if !index.periodic.is_empty() {
        for (every, list) in &index.periodic {
            if *every == 0 {
                continue;
            }
            if hash_offset(q.subject.runtime_id) % *every == q.tick % *every {
                st.tick_candidates += list.len();
                for &rid in list {
                    try_rule(rid, &mut matched, &mut st);
                }
            }
        }
    }
    st.matched_before_topk = matched.len();
    matched.sort_by(|a, b| {
        index.priority[*b as usize]
            .cmp(&index.priority[*a as usize])
            .then_with(|| rules[*a as usize].rule.id.cmp(&rules[*b as usize].rule.id))
    });
    matched.truncate(k);
    (matched, st)
}
