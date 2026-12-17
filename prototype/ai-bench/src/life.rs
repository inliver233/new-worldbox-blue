//! 宏观 LifeEvent 加权抽样 + 具名个体人生事件微基准（06 §5.3–5.4；CONTRACTS-R0 SYS-0073 LIFE_EVENT）。
//!
//! 宏观层：20,000 个统计群体单位（GroupAgent 聚合账本），每 tick 抽 E ∈ {100, 250, 500} 个事件：
//!   权重 = 整数（每组的 birth/death/migrate 权重 u16），Fenwick 树维护前缀和，
//!   整数加权抽样：r = stream(seed, LIFE_EVENT, 0, tick, SALT) 取 [0,total) → Fenwick lower_bound O(log n)
//!   → 组内按 (w_birth, w_death, w_migrate) 选类型 → 应用简单效果（出生/死亡/迁移计数，迁移为内部转移守恒）。
//! 对照：全量扫描 20,000 组 × 3 类事件概率判定/tick。
//! 具名层：2,000 具名个体按 `hash(seed, LIFE_EVENT, person_id) % 100` 错峰（≈20 人/tick），
//!   每人评估 24 个 LifeEventDef：硬守卫（年龄/状态/冷却/互斥）→ 5 个考虑项（Q12，0 否决 / <0 不适用）
//!   → p = (base + Σc)/(1+#pos)（06 §5.3 算术平均）→ p ≥ 2048 入候选 → 整数加权抽 1 → 效果 + 冷却。

use std::hint::black_box;
use std::time::Instant;

use crate::rng::{Hasher, Rng, WorldSeed, derive_seed, splitmix64};
use crate::util::stats_full;

pub const SYS_LIFE_EVENT: u16 = 0x0073;
const SALT_MACRO: u64 = 0x4C49_4645_4D41_0001;
const SALT_NAMED_PHASE: u64 = 0x4C49_4645_5048_0002;
const SALT_NAMED_RNG: u64 = 0x4C49_4645_524E_0003;

// ---------------------------------------------------------------------------
// Fenwick 树（整数前缀和 + 加权抽样 lower_bound）
// ---------------------------------------------------------------------------

pub struct Fenwick {
    n: usize,
    t: Vec<i64>,
}

impl Fenwick {
    pub fn build(weights: &[i64]) -> Self {
        let n = weights.len();
        let mut t = vec![0i64; n + 1];
        t[1..].copy_from_slice(weights);
        for i in 1..=n {
            let j = i + (i & i.wrapping_neg());
            if j <= n {
                t[j] += t[i];
            }
        }
        Fenwick { n, t }
    }

    #[inline]
    pub fn add(&mut self, i: usize, delta: i64) {
        let mut x = i + 1;
        while x <= self.n {
            self.t[x] += delta;
            x += x & x.wrapping_neg();
        }
    }

    #[inline]
    pub fn prefix(&self, i: usize) -> i64 {
        let mut s = 0i64;
        let mut x = i;
        while x > 0 {
            s += self.t[x];
            x -= x & x.wrapping_neg();
        }
        s
    }

    #[inline]
    pub fn total(&self) -> i64 {
        self.prefix(self.n)
    }

    /// 最小 0-based 下标 idx，使 prefix(idx+1) > r（要求 0 <= r < total）。
    #[inline]
    pub fn lower_bound(&self, r: i64) -> usize {
        let mut idx = 0usize;
        let mut bit = 1usize << (usize::BITS - 1 - self.n.leading_zeros());
        let mut rem = r;
        while bit > 0 {
            let next = idx + bit;
            if next <= self.n && self.t[next] <= rem {
                idx = next;
                rem -= self.t[next];
            }
            bit >>= 1;
        }
        idx
    }
}

// ---------------------------------------------------------------------------
// 宏观层：20,000 统计群体单位
// ---------------------------------------------------------------------------

pub const MACRO_GROUPS: usize = 20_000;
pub const EV_BIRTH: u8 = 0;
pub const EV_DEATH: u8 = 1;
pub const EV_MIGRATE: u8 = 2;

#[derive(Clone, Debug)]
pub struct Group {
    pub count: u32,
    pub settlement: u16,
    pub comp: [u16; 4],  // 幼/青/壮/老 份额（‰）
    pub needs: [u16; 4], // Q12 聚合（hunger/energy/health/social）
    pub w: [u16; 3],     // 整数权重：birth / death / migrate
}

#[inline]
fn wsum(w: &[u16; 3]) -> i64 {
    w[0] as i64 + w[1] as i64 + w[2] as i64
}

pub struct MacroLife {
    pub groups: Vec<Group>,
    pub fen: Fenwick,
    pub pop0: u64,
    pub births: u64,
    pub deaths: u64,
    pub migrations: u64,
    pub events: u64,
}

impl MacroLife {
    pub fn new(n: usize, seed: WorldSeed) -> Self {
        let mut groups = Vec::with_capacity(n);
        let mut weights = Vec::with_capacity(n);
        let mut pop0 = 0u64;
        for i in 0..n {
            let h = splitmix64(seed.0 ^ (i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let count = 1 + (h % 6) as u32;
            pop0 += count as u64;
            let w = [
                (8 + (h >> 8) % 24) as u16,
                (6 + (h >> 16) % 20) as u16,
                (4 + (h >> 24) % 16) as u16,
            ];
            weights.push(wsum(&w));
            groups.push(Group {
                count,
                settlement: (i / 40) as u16,
                comp: [
                    (100 + (h >> 32) % 300) as u16,
                    (200 + (h >> 40) % 300) as u16,
                    (200 + (h >> 48) % 300) as u16,
                    (100 + (h >> 56) % 200) as u16,
                ],
                needs: [
                    ((h >> 4) % 4097) as u16,
                    ((h >> 14) % 4097) as u16,
                    ((h >> 26) % 4097) as u16,
                    ((h >> 38) % 4097) as u16,
                ],
                w,
            });
        }
        let fen = Fenwick::build(&weights);
        MacroLife {
            groups,
            fen,
            pop0,
            births: 0,
            deaths: 0,
            migrations: 0,
            events: 0,
        }
    }

    pub fn population(&self) -> u64 {
        self.groups.iter().map(|g| g.count as u64).sum()
    }

    /// 每 tick 抽 `e` 个事件并应用简单效果。
    pub fn step(&mut self, tick: u64, e: usize, seed: WorldSeed) {
        let mut rng = Rng::new(seed, SYS_LIFE_EVENT, 0, tick, SALT_MACRO);
        let n = self.groups.len();
        for _ in 0..e {
            let total = self.fen.total();
            if total <= 0 {
                break;
            }
            let r = rng.below(total as u64) as i64;
            let g = self.fen.lower_bound(r);
            let off = r - self.fen.prefix(g);
            let w0 = self.groups[g].w[0] as i64;
            let w1 = self.groups[g].w[1] as i64;
            let old_sum = wsum(&self.groups[g].w);
            if off < w0 {
                // 出生
                let grp = &mut self.groups[g];
                grp.count += 1;
                grp.w[0] = grp.w[0].saturating_sub(1).max(4);
                grp.w[1] = (grp.w[1] + 1).min(64);
                let new_sum = wsum(&grp.w);
                self.births += 1;
                self.fen.add(g, new_sum - old_sum);
            } else if off < w0 + w1 {
                // 死亡（组至少保留 1 人，避免群体消失）
                if self.groups[g].count > 1 {
                    let grp = &mut self.groups[g];
                    grp.count -= 1;
                    grp.w[1] = grp.w[1].saturating_sub(1).max(2);
                    grp.w[0] = (grp.w[0] + 1).min(64);
                    let new_sum = wsum(&grp.w);
                    self.deaths += 1;
                    self.fen.add(g, new_sum - old_sum);
                }
            } else {
                // 迁移：源组 −1、目标组 +1（内部转移，总人口守恒）
                if self.groups[g].count > 1 {
                    self.groups[g].count -= 1;
                    self.migrations += 1;
                    let dst = (g + 1 + rng.below(31) as usize) % n;
                    let d_old = wsum(&self.groups[dst].w);
                    let d = &mut self.groups[dst];
                    d.count += 1;
                    d.w[0] = (d.w[0] + 1).min(64);
                    let d_new = wsum(&d.w);
                    self.fen.add(dst, d_new - d_old);
                }
            }
            self.events += 1;
        }
    }

    pub fn state_hash(&self) -> u64 {
        let mut h = Hasher::new();
        h.write_u64(self.births);
        h.write_u64(self.deaths);
        h.write_u64(self.migrations);
        h.write_u64(self.events);
        for g in &self.groups {
            h.write_u32(g.count);
            h.write_u16(g.w[0]);
            h.write_u16(g.w[1]);
            h.write_u16(g.w[2]);
        }
        h.finish()
    }
}

/// 全量扫描基线：20,000 组 × 3 类事件概率判定/tick（千分比整数门）。
pub fn macro_fullscan_baseline(
    groups: &mut [Group],
    tick: u64,
    seed: WorldSeed,
) -> (u64, u64, u64) {
    let mut births = 0u64;
    let mut deaths = 0u64;
    let mut migrations = 0u64;
    let n = groups.len();
    for i in 0..n {
        let h = splitmix64(
            seed.0
                ^ tick.wrapping_mul(0xBF58_476D_1CE4_E5B9)
                ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15),
        );
        if h % 1000 < 5 {
            groups[i].count += 1;
            births += 1;
        } else if (h >> 16) % 1000 < 4 && groups[i].count > 1 {
            groups[i].count -= 1;
            deaths += 1;
        } else if (h >> 32) % 1000 < 3 && groups[i].count > 1 {
            groups[i].count -= 1;
            let dst = (i + 1 + ((h >> 48) as usize % 31)) % n;
            groups[dst].count += 1;
            migrations += 1;
        }
    }
    (births, deaths, migrations)
}

// ---------------------------------------------------------------------------
// 具名层：2,000 具名个体 × 24 LifeEventDef（季/年 cadence，错峰 1/100）
// ---------------------------------------------------------------------------

#[derive(Copy, Clone)]
pub struct LifeDef {
    pub id: u8,
    pub name: &'static str,
    pub cadence: u16, // 100 季 / 400 年
    pub age_lo: u16,
    pub age_hi: u16,
    pub req_status: u8, // 0 any, 1 single, 2 married, 3 employed
    pub cooldown: u16,
    pub mutex_bit: u8, // 0 = 无互斥
    pub base_q12: i16,
    pub importance: u8,
    pub cons: [u8; 5],
}

impl LifeDef {
    #[allow(clippy::too_many_arguments)]
    const fn new(
        id: u8,
        name: &'static str,
        cadence: u16,
        age_lo: u16,
        age_hi: u16,
        req_status: u8,
        cooldown: u16,
        mutex_bit: u8,
        base_q12: i16,
        importance: u8,
        cons: [u8; 5],
    ) -> Self {
        LifeDef {
            id,
            name,
            cadence,
            age_lo,
            age_hi,
            req_status,
            cooldown,
            mutex_bit,
            base_q12,
            importance,
            cons,
        }
    }
}

pub const LIFE_DEFS: [LifeDef; 24] = [
    LifeDef::new(
        0,
        "court",
        100,
        16,
        60,
        1,
        1600,
        1,
        614,
        35,
        [0, 1, 2, 3, 4],
    ),
    LifeDef::new(
        1,
        "marry",
        100,
        16,
        60,
        1,
        1600,
        2,
        614,
        70,
        [0, 1, 2, 3, 4],
    ),
    LifeDef::new(
        2,
        "divorce",
        100,
        16,
        80,
        2,
        1200,
        0,
        400,
        60,
        [5, 6, 3, 4, 1],
    ),
    LifeDef::new(
        3,
        "have_child",
        40,
        16,
        50,
        2,
        400,
        0,
        700,
        60,
        [7, 8, 3, 2, 1],
    ),
    LifeDef::new(
        4,
        "apprentice",
        100,
        12,
        19,
        1,
        800,
        0,
        600,
        45,
        [9, 3, 2, 4, 1],
    ),
    LifeDef::new(
        5,
        "graduate",
        100,
        12,
        25,
        1,
        400,
        0,
        800,
        40,
        [9, 10, 3, 2, 1],
    ),
    LifeDef::new(
        6,
        "start_job",
        100,
        16,
        65,
        0,
        400,
        0,
        700,
        30,
        [11, 12, 3, 2, 1],
    ),
    LifeDef::new(
        7,
        "promote",
        400,
        18,
        65,
        3,
        400,
        0,
        600,
        45,
        [9, 13, 3, 4, 1],
    ),
    LifeDef::new(
        8,
        "quit_job",
        100,
        16,
        65,
        3,
        400,
        0,
        400,
        30,
        [14, 15, 3, 2, 1],
    ),
    LifeDef::new(
        9,
        "retire",
        400,
        55,
        100,
        0,
        800,
        0,
        800,
        35,
        [16, 17, 3, 2, 1],
    ),
    LifeDef::new(
        10,
        "inherit",
        100,
        16,
        80,
        0,
        0,
        0,
        900,
        55,
        [18, 3, 2, 4, 1],
    ),
    LifeDef::new(
        11,
        "move_out",
        100,
        16,
        40,
        1,
        400,
        0,
        600,
        45,
        [19, 3, 2, 4, 1],
    ),
    LifeDef::new(
        12,
        "migrate",
        100,
        16,
        70,
        0,
        800,
        0,
        500,
        60,
        [20, 8, 3, 2, 1],
    ),
    LifeDef::new(
        13,
        "scout",
        100,
        18,
        55,
        0,
        400,
        0,
        400,
        25,
        [9, 21, 3, 2, 1],
    ),
    LifeDef::new(
        14,
        "found_settlement",
        100,
        20,
        60,
        0,
        1600,
        0,
        800,
        70,
        [22, 9, 3, 4, 1],
    ),
    LifeDef::new(
        15,
        "convert_faith",
        100,
        16,
        80,
        0,
        800,
        0,
        400,
        45,
        [23, 1, 3, 2, 4],
    ),
    LifeDef::new(
        16,
        "pilgrimage",
        400,
        16,
        80,
        0,
        400,
        0,
        400,
        30,
        [23, 16, 3, 2, 1],
    ),
    LifeDef::new(
        17,
        "join_army",
        100,
        16,
        45,
        0,
        400,
        0,
        500,
        35,
        [9, 21, 3, 2, 1],
    ),
    LifeDef::new(
        18,
        "befriend",
        100,
        16,
        80,
        0,
        400,
        0,
        600,
        30,
        [24, 1, 3, 2, 4],
    ),
    LifeDef::new(
        19,
        "feud",
        400,
        16,
        80,
        0,
        400,
        0,
        500,
        50,
        [25, 15, 3, 2, 1],
    ),
    LifeDef::new(
        20,
        "guild_join",
        400,
        16,
        60,
        0,
        400,
        0,
        500,
        30,
        [9, 26, 3, 2, 1],
    ),
    LifeDef::new(
        21,
        "office_appoint",
        400,
        25,
        70,
        0,
        800,
        0,
        600,
        65,
        [27, 13, 3, 4, 1],
    ),
    LifeDef::new(
        22,
        "be_routed",
        100,
        16,
        60,
        0,
        200,
        0,
        300,
        40,
        [21, 28, 3, 2, 1],
    ),
    LifeDef::new(
        23,
        "build_home",
        100,
        18,
        60,
        1,
        400,
        0,
        600,
        45,
        [12, 2, 3, 4, 1],
    ),
];

#[derive(Clone, Debug)]
pub struct Person {
    pub age: u16,
    pub sex: u8,
    pub married: bool,
    pub employed: bool,
    pub has_faith: bool,
    pub has_enemy: bool,
    pub health: u16,
    pub social: u16,
    pub wealth: u16,
    pub skill: u16,
    pub courage: u16,
    pub piety: u16,
    pub last_event_tick: u32,
    pub mutex_mask: u16,
    pub mutex_until: u32,
    pub children: u8,
}

/// 考虑项求值：返回 0 = 硬否决；<0 = 不适用（忽略）；>0 = Q12 分值。
#[inline]
fn cons_eval(kind: u8, p: &Person, h: u64) -> i32 {
    match kind {
        0 => 2800 + (h % 1200) as i32,              // not_kin
        1 => (p.social as i32 * 4).min(4096),       // social_norm
        2 => (p.wealth as i32 * 3 + 800).min(4096), // wealth_fit
        3 => 1800 + ((h >> 8) % 2000) as i32,       // agree_fit
        4 => 2000 + ((h >> 16) % 1800) as i32,      // approval
        5 => {
            if p.married {
                1200 + ((h >> 4) % 1500) as i32
            } else {
                -1
            }
        }
        6 => 2500 + ((h >> 12) % 1400) as i32, // trust
        7 => {
            if p.health < 250 {
                0
            } else {
                (p.health as i32 * 4).min(4096)
            }
        }
        8 => 1500 + ((h >> 20) % 2000) as i32,       // food
        9 => (p.skill as i32 * 4).min(4096),         // skill
        10 => 2000 + ((h >> 24) % 1800) as i32,      // mentor
        11 => 1800 + (p.skill as i32 * 2).min(2000), // job_fit
        12 => 1500 + ((h >> 28) % 2000) as i32,      // dist
        13 => 2200 + ((h >> 32) % 1600) as i32,      // loyalty
        14 => {
            if p.social < 200 {
                0
            } else {
                2500 + ((h >> 36) % 1200) as i32
            }
        }
        15 => (p.wealth as i32 * 2 + 1000).min(4096), // wage
        16 => {
            if p.age < 55 {
                -1
            } else {
                1500 + ((p.age as i32 - 55) * 100).min(2400)
            }
        }
        17 => {
            if p.health < 300 {
                0
            } else {
                (p.health as i32 * 4).min(4096)
            }
        }
        18 => 2400 + ((h >> 40) % 1500) as i32, // heir
        19 => 2000 + ((h >> 44) % 1800) as i32, // capacity
        20 => {
            if p.wealth < 250 {
                0
            } else {
                2000 + ((h >> 48) % 1800) as i32
            }
        }
        21 => (p.courage as i32 * 4).min(4096), // risk
        22 => 2000 + ((h >> 52) % 1900) as i32, // colony
        23 => {
            if !p.has_faith {
                0
            } else {
                (p.piety as i32 * 4).min(4096)
            }
        }
        24 => 1800 + ((h >> 56) % 2000) as i32, // contact
        25 => {
            if !p.has_enemy {
                -1
            } else {
                2200 + ((h >> 60) % 1700) as i32
            }
        }
        26 => 1600 + ((h >> 2) % 2000) as i32,  // guild
        27 => 2000 + ((h >> 6) % 1900) as i32,  // office
        28 => 1200 + ((h >> 10) % 1500) as i32, // morale
        _ => 2000,
    }
}

pub struct NamedLife {
    pub persons: Vec<Person>,
    pub last_def: Vec<[u32; 24]>,
    pub phase: Vec<u16>,
    pub hits: [u64; 24],
    pub total_events: u64,
    pub blocked: u64,
    pub candidates_seen: u64,
}

impl NamedLife {
    pub fn new(n: usize, seed: WorldSeed) -> Self {
        let mut persons = Vec::with_capacity(n);
        let mut phase = Vec::with_capacity(n);
        for i in 0..n {
            let h = splitmix64(seed.0 ^ (i as u64 + 5).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let age = (16 + (h % 50)) as u16;
            persons.push(Person {
                age,
                sex: ((h >> 8) & 1) as u8,
                married: (h >> 9) & 3 == 0,
                employed: (h >> 11) & 1 == 0,
                has_faith: (h >> 12) & 3 != 0,
                has_enemy: (h >> 14) & 7 == 0,
                health: (400 + (h >> 16) % 601) as u16,
                social: ((h >> 26) % 1001) as u16,
                wealth: ((h >> 36) % 1001) as u16,
                skill: ((h >> 46) % 1001) as u16,
                courage: ((h >> 56) % 1001) as u16,
                piety: ((h >> 6) % 1001) as u16,
                last_event_tick: u32::MAX,
                mutex_mask: 0,
                mutex_until: 0,
                children: ((h >> 18) % 4) as u8,
            });
            phase.push(
                (derive_seed(seed, SYS_LIFE_EVENT, i as u64, 0, SALT_NAMED_PHASE) % 100) as u16,
            );
        }
        NamedLife {
            last_def: vec![[u32::MAX; 24]; n],
            persons,
            phase,
            hits: [0; 24],
            total_events: 0,
            blocked: 0,
            candidates_seen: 0,
        }
    }

    /// 对一个到期个体评估 24 个 def（错相 1/100）。
    pub fn evaluate_person(&mut self, pid: usize, tick: u32, seed: WorldSeed) {
        let p = self.persons[pid].clone();
        // 每季（100 tick）至多 1 个 LifeEvent
        if p.last_event_tick != u32::MAX && tick.wrapping_sub(p.last_event_tick) < 100 {
            return;
        }
        let hbase = splitmix64(
            seed.0 ^ (pid as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x4C49_4645_0000_0000,
        );
        let mut cand_ids = [0u8; 24];
        let mut cand_p = [0i32; 24];
        let mut ncand = 0usize;
        for (di, def) in LIFE_DEFS.iter().enumerate() {
            // 1) 硬守卫
            if p.age < def.age_lo || p.age > def.age_hi {
                continue;
            }
            let status_ok = match def.req_status {
                1 => !p.married,
                2 => p.married,
                3 => p.employed,
                _ => true,
            };
            if !status_ok {
                continue;
            }
            let last_di = self.last_def[pid][di];
            if last_di != u32::MAX && tick.wrapping_sub(last_di) < def.cooldown as u32 {
                continue;
            }
            if def.mutex_bit != 0
                && p.mutex_until > tick
                && (p.mutex_mask & (1 << def.mutex_bit)) != 0
            {
                continue;
            }
            // 2) 考虑项：带否决的算术平均（base 计 1 项）
            let h = splitmix64(hbase ^ (def.id as u64 + 1).wrapping_mul(0x94D0_49BB_1331_11EB));
            let mut sum = def.base_q12 as i32;
            let mut cnt = 1i32;
            let mut veto = false;
            for &ck in def.cons.iter() {
                let c = cons_eval(ck, &p, h);
                if c == 0 {
                    veto = true;
                    break;
                }
                if c > 0 {
                    sum += c;
                    cnt += 1;
                }
            }
            if veto {
                continue;
            }
            let pq = sum / cnt;
            if pq >= 2048 {
                cand_ids[ncand] = di as u8;
                cand_p[ncand] = pq;
                ncand += 1;
            }
        }
        if ncand == 0 {
            self.blocked += 1;
            return;
        }
        self.candidates_seen += ncand as u64;
        // 3) 整数加权抽 1
        let mut total = 0i32;
        for k in 0..ncand {
            total += cand_p[k];
        }
        let mut rng = Rng::new(
            seed,
            SYS_LIFE_EVENT,
            pid as u64,
            tick as u64,
            SALT_NAMED_RNG,
        );
        let r = rng.below(total as u64) as i32;
        let mut acc = 0i32;
        let mut chosen = ncand - 1;
        for k in 0..ncand {
            acc += cand_p[k];
            if r < acc {
                chosen = k;
                break;
            }
        }
        let di = cand_ids[chosen] as usize;
        self.hits[di] += 1;
        self.total_events += 1;
        self.last_def[pid][di] = tick;
        let def = LIFE_DEFS[di];
        let per = &mut self.persons[pid];
        per.last_event_tick = tick;
        if def.mutex_bit != 0 {
            per.mutex_mask = 1 << def.mutex_bit;
            per.mutex_until = tick + 200;
        }
        // 4) 简单效果（只改内存标量；真实实现走 transfer/DeferredOps）
        match def.name {
            "marry" => per.married = true,
            "divorce" => per.married = false,
            "have_child" => {
                per.children = per.children.saturating_add(1);
                per.wealth = per.wealth.saturating_sub(50);
            }
            "apprentice" | "graduate" => per.skill = (per.skill + 40).min(1000),
            "start_job" | "promote" | "guild_join" | "office_appoint" => per.employed = true,
            "quit_job" | "retire" => per.employed = false,
            "convert_faith" | "pilgrimage" => per.has_faith = true,
            "befriend" => per.social = (per.social + 30).min(1000),
            "feud" => per.has_enemy = true,
            "migrate" | "move_out" | "found_settlement" => {
                per.wealth = per.wealth.saturating_sub(20)
            }
            _ => {}
        }
    }

    pub fn state_hash(&self) -> u64 {
        let mut h = Hasher::new();
        h.write_u64(self.total_events);
        h.write_u64(self.blocked);
        for p in &self.persons {
            h.write_u16(p.age);
            h.write_u16(p.health);
            h.write_u16(p.social);
            h.write_u16(p.wealth);
            h.write_u16(p.skill);
            h.write_u32(p.last_event_tick);
            h.write_u8(p.married as u8);
            h.write_u8(p.employed as u8);
            h.write_u8(p.children);
        }
        h.finish()
    }
}

pub fn run() {
    let seed = WorldSeed(0x5EED_A1BE_0000_0005);
    println!(
        "## life：宏观 LifeEvent 加权抽样（20,000 统计群体）+ 具名个体 LifeEvent（2,000 人 × 24 def）"
    );

    // --- 宏观：E = 100 / 250 / 500 ---
    let mut macro100_median = 1.0f64;
    for &e in &[100usize, 250, 500] {
        let mut life = MacroLife::new(MACRO_GROUPS, seed);
        let ticks = 2000u32;
        let warm = 100u32;
        let mut samples = Vec::with_capacity(ticks as usize);
        for t in 0..(warm + ticks) {
            let start = Instant::now();
            life.step(t as u64, e, seed);
            let dt = start.elapsed().as_nanos() as f64;
            if t >= warm {
                samples.push(dt);
            }
        }
        let st = stats_full(&samples);
        if e == 100 {
            macro100_median = st.median;
        }
        let pop = life.population();
        let conserved = pop as i64 == life.pop0 as i64 + life.births as i64 - life.deaths as i64;
        println!(
            "[life] macro E={e}/tick (groups={MACRO_GROUPS}): tick median={:.2} µs p95={:.2} µs p99={:.2} µs max={:.2} µs | {:.1} ns/event | vs 06 share 0.10ms: {:.1}% · BUD-CYC 0.30ms: {:.1}% | births={} deaths={} migrations={} pop={} 守恒={}",
            st.median / 1e3,
            st.p95 / 1e3,
            st.p99 / 1e3,
            st.max / 1e3,
            st.median / e as f64,
            st.median / 100_000.0 * 100.0,
            st.median / 300_000.0 * 100.0,
            life.births,
            life.deaths,
            life.migrations,
            pop,
            conserved
        );
    }

    // --- 宏观：全量扫描基线 ---
    let mut life = MacroLife::new(MACRO_GROUPS, seed);
    let ticks = 300u32;
    let warm = 20u32;
    let mut samples = Vec::with_capacity(ticks as usize);
    let mut b0 = 0u64;
    let mut d0 = 0u64;
    let mut m0 = 0u64;
    for t in 0..(warm + ticks) {
        let start = Instant::now();
        let (b, d, m) = macro_fullscan_baseline(&mut life.groups, t as u64, seed);
        let dt = start.elapsed().as_nanos() as f64;
        b0 += b;
        d0 += d;
        m0 += m;
        if t >= warm {
            samples.push(dt);
        }
    }
    let st = stats_full(&samples);
    println!(
        "[life] macro 全量扫描对照（{MACRO_GROUPS} 组 × 3 类事件判定/tick）: median={:.2} ms/tick p95={:.2} ms | 每 tick 判定 {:.0} 次 | 较 E=100 抽样慢 {:.0}x | births={b0} deaths={d0} migrations={m0}",
        st.median / 1e6,
        st.p95 / 1e6,
        MACRO_GROUPS as f64 * 3.0,
        st.median / macro100_median.max(1.0)
    );

    // --- 具名个体 LifeEvent ---
    let n_named = 2000usize;
    let mut named = NamedLife::new(n_named, seed);
    let ticks = 4000u32;
    let warm = 200u32;
    let mut samples = Vec::with_capacity(ticks as usize);
    let mut evals_total = 0u64;
    let mut due_total = 0u64;
    let mut max_per_tick = 0u64;
    for t in 0..(warm + ticks) {
        let phase = (t % 100) as u16;
        let start = Instant::now();
        let mut evals = 0u64;
        for pid in 0..n_named {
            if named.phase[pid] == phase {
                named.evaluate_person(pid, t, seed);
                evals += 1;
            }
        }
        let dt = start.elapsed().as_nanos() as f64;
        if t >= warm {
            samples.push(dt);
            evals_total += evals;
            due_total += 1;
            max_per_tick = max_per_tick.max(evals);
            black_box(evals);
        }
    }
    let st = stats_full(&samples);
    let avg_evals = evals_total as f64 / due_total as f64;
    println!(
        "[life] named LifeEvent（{n_named} 人错峰 1/100 → 均值 {:.1} 人/tick，最大 {}；24 def × 5 考虑项）: tick median={:.2} µs p95={:.2} µs p99={:.2} µs | {:.1} ns/人 | {:.1} ns/def 评估 | 命中={} 无候选={} 候选均值={:.2}/人 | vs 06 份额 0.10ms: {:.1}%",
        avg_evals,
        max_per_tick,
        st.median / 1e3,
        st.p95 / 1e3,
        st.p99 / 1e3,
        st.median / avg_evals.max(1.0),
        st.median / (avg_evals * 24.0).max(1.0),
        named.total_events,
        named.blocked,
        named.candidates_seen as f64 / (avg_evals * due_total as f64).max(1.0),
        st.median / 100_000.0 * 100.0
    );
    let top: Vec<(&str, u64)> = LIFE_DEFS
        .iter()
        .enumerate()
        .map(|(i, d)| (d.name, named.hits[i]))
        .filter(|(_, c)| *c > 0)
        .collect();
    println!(
        "[life] named 命中分布（前 12）: {:?}",
        &top[..top.len().min(12)]
    );
}
