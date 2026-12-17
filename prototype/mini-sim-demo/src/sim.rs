//! 集成模拟核心数据结构与装配：8 阶段 tick 入口、初始化场景、预算统计。
//! 各阶段实现分文件：sim_ai.rs（Cmd/Perception/AI）、sim_move.rs（Job/Move/Path）、sim_eco.rs（CA/Climate-Eco/Stats-Hash）。

use std::collections::BTreeSet;
use std::time::Instant;

use crate::ca::CaCounters;
use crate::cell::*;
use crate::content::*;
use crate::entities::{Entities, SpatialCsr};
use crate::path::{AStar, PathQueue};
use crate::rng::{Pcg32, Tick, WorldSeed, derive_seed, salt, stream};
use crate::schedule::*;
use crate::world::{GenStats, World};

pub const JOB_OPEN: u8 = 0;
pub const JOB_CLAIMED: u8 = 1;
pub const JOB_DONE: u8 = 2;
pub const JOB_CANCELLED: u8 = 3;

pub const JOB_FORAGE: u8 = 0;
pub const JOB_CHOP: u8 = 1;

pub const CAUSE_STARVATION: u8 = 1;
pub const CAUSE_PREDATION: u8 = 2;

#[derive(Clone, Debug)]
pub struct Settlement {
    pub id: u64,
    pub name_idx: u8,
    pub x: i16,
    pub y: i16,
    pub stock_food: u32,
    pub stock_wood: u32,
    pub pop: u32,
    pub wealth: u32,
    pub periods: u32,
    pub ledger_food_gathered: u32,
    pub ledger_wood_gathered: u32,
    pub ledger_food_eaten: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Job {
    pub id: u64,
    pub settlement: u64,
    pub kind: u8,
    pub x: i16,
    pub y: i16,
    pub priority: u8,
    pub status: u8,
    pub worker: u32, // 槽位；NONE_U32 = 无
    pub work_done: u16,
    pub work_need: u16,
    pub created_tick: u64,
    pub claimed_tick: u64,
    pub attempts: u8,
    pub yield_qty: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct KillOp {
    pub slot: u32,
    pub cause: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct BirthOp {
    pub parent_slot: u32,
    pub species: u8,
    pub home: u64,
}

#[derive(Default)]
pub struct DeferredOps {
    pub kills: Vec<KillOp>,
    pub births: Vec<BirthOp>,
}

#[derive(Clone, Debug)]
pub struct ScriptedCommand {
    pub tick: u64,
    pub seq: u64,
    pub kind: CmdKind,
}

#[derive(Clone, Copy, Debug)]
pub enum CmdKind {
    Ignite { x: i16, y: i16 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HashEntry {
    pub tick: u64,
    pub hash: u64,
}

#[derive(Clone, Debug, Default)]
pub struct SimStats {
    pub births_total: u64,
    pub births_by_species: [u32; SPECIES_COUNT],
    pub deaths_total: u64,
    pub deaths_starvation: [u32; SPECIES_COUNT],
    pub deaths_predation: [u32; SPECIES_COUNT],
    pub jobs_completed: u64,
    pub food_eaten: u64,
    pub graze_events: u64,
    pub attacks: u64,
    pub commands_applied: u64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TickCounters {
    pub commands_due: u32,
    pub commands_applied: u32,
    pub commands_ignored: u32,
    pub perception_csr_entities: u32,
    pub perception_due: u32,
    pub perception_queries: u32,
    pub perception_deferred: u32,
    pub perception_candidates: u32,
    pub perception_food_scans: u32,
    pub ai_needs_updated: u32,
    pub ai_due: u32,
    pub ai_decisions: u32,
    pub ai_deferred: u32,
    pub job_claims: u32,
    pub job_claim_deferred: u32,
    pub actions_processed: u32,
    pub actions_deferred: u32,
    pub moves: u32,
    pub graze_events: u32,
    pub attacks: u32,
    pub kills_predation: u32,
    pub kills_starvation: u32,
    pub eat_events: u32,
    pub job_work_ticks: u32,
    pub deaths_applied: u32,
    pub path_processed: u32,
    pub path_enqueued: u32,
    pub path_found: u32,
    pub path_failed: u32,
    pub path_budget_failed: u32,
    pub path_stale: u32,
    pub path_expansions: u32,
    pub path_dropped_full: u32,
    pub path_pending_end: u32,
    pub active_chunks: u32,
    pub burns_active: u32,
    pub ca: CaCounters,
    pub eco_due: u32,
    pub births_queued: u32,
    pub births_applied: u32,
    pub births_failed: u32,
    pub season_changes: u32,
    pub jobs_posted: u32,
    pub jobs_completed: u32,
    pub jobs_cancelled: u32,
    pub jobs_reopened: u32,
    pub jobs_timed_out: u32,
    pub jobs_scanned: u32,
    pub economy_cycles: u32,
    pub stats_alive: u32,
    pub hash_computed: u32,
    pub hash_cells: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct TickReport {
    pub tick: u64,
    pub stage_ns: [u64; STAGE_COUNT],
    pub total_ns: u64,
    pub counters: TickCounters,
}

pub struct Sim {
    pub seed: u64,
    pub width: usize,
    pub height: usize,
    pub target_entities: usize,
    pub tick: u64,
    pub world: World,
    pub gen_stats: GenStats,
    pub ents: Entities,
    pub spatial: SpatialCsr,
    pub occ: Vec<i32>, // 槽位+1 占用；0=空；出生/放置时 -1=已预留
    pub astar: AStar,
    pub queue: PathQueue,
    pub settlements: Vec<Settlement>,
    pub jobs: Vec<Job>,
    pub next_job_id: u64,
    pub deferred: DeferredOps,
    pub scripted: Vec<ScriptedCommand>,
    pub scripted_idx: usize,
    pub seen_seqs: BTreeSet<u64>,
    pub epoch: u32,
    pub hash_log: Vec<HashEntry>,
    pub stats: SimStats,
    pub last_counters: TickCounters,
    pub budget_stats: [BudgetStat; STAGE_COUNT],
    pub clusters: Vec<(i16, i16)>,
}

impl Sim {
    pub fn new(
        seed: u64,
        width: usize,
        height: usize,
        target_entities: usize,
        enable_script: bool,
    ) -> Self {
        let (world, gen_stats) = World::generate(WorldSeed(seed), width, height);
        let spatial = SpatialCsr::new(width, height);
        let occ = vec![0i32; width * height];
        let astar = AStar::new(width, height);
        let mut sim = Sim {
            seed,
            width,
            height,
            target_entities,
            tick: 0,
            world,
            gen_stats,
            ents: Entities::new(),
            spatial,
            occ,
            astar,
            queue: PathQueue::new(PATH_MAX_PENDING),
            settlements: Vec::new(),
            jobs: Vec::new(),
            next_job_id: 1,
            deferred: DeferredOps::default(),
            scripted: Vec::new(),
            scripted_idx: 0,
            seen_seqs: BTreeSet::new(),
            epoch: 1,
            hash_log: Vec::new(),
            stats: SimStats::default(),
            last_counters: TickCounters::default(),
            budget_stats: [BudgetStat::default(); STAGE_COUNT],
            clusters: Vec::new(),
        };
        sim.setup(target_entities, enable_script);
        let h0 = sim.state_hash(0);
        sim.hash_log.push(HashEntry { tick: 0, hash: h0 });
        sim
    }

    // -----------------------------------------------------------------------
    // 初始化场景
    // -----------------------------------------------------------------------

    fn setup(&mut self, target_entities: usize, enable_script: bool) {
        let counts = initial_counts(target_entities);
        let site = self.world.find_settlement_site();
        if counts[SP_HUMAN] > 0 {
            if let Some((sx, sy)) = site {
                self.settlements.push(Settlement {
                    id: 1,
                    name_idx: 0,
                    x: sx,
                    y: sy,
                    stock_food: HUMAN_INITIAL_FOOD,
                    stock_wood: HUMAN_INITIAL_WOOD,
                    pop: 0,
                    wealth: 0,
                    periods: 0,
                    ledger_food_gathered: 0,
                    ledger_wood_gathered: 0,
                    ledger_food_eaten: 0,
                });
            }
        }

        // 找鹿群中心：草原/森林/稀树草原，避开聚落与彼此
        let cluster_need = if counts[SP_DEER] > 0 {
            if counts[SP_HUMAN] > 0 && self.width >= 160 && self.height >= 120 {
                3
            } else {
                2
            }
        } else {
            0
        };
        let mut rng = Pcg32::from_seed(derive_seed(
            WorldSeed(self.seed),
            SystemId::WORLDGEN,
            0x5000,
            Tick(0),
            salt::SPAWN,
        ));
        let span_x = self.width.saturating_sub(16).max(1) as u32;
        let span_y = self.height.saturating_sub(16).max(1) as u32;
        let mut clusters: Vec<(i16, i16)> = Vec::new();
        // 两遍：先优先开阔群系（草地/稀树草原），不足再接受森林/松林/海滩
        'passes: for pass in 0..2 {
            for _ in 0..4000 {
                if clusters.len() >= cluster_need {
                    break 'passes;
                }
                let x = (8 + rng.below(span_x) as i32).min(self.width as i32 - 1) as i16;
                let y = (8 + rng.below(span_y) as i32).min(self.height as i32 - 1) as i16;
                let c = *self.world.cell(x, y);
                if c.water > 0 {
                    continue;
                }
                let open_ok = matches!(c.biome, B_GRASSLAND | B_SAVANNA);
                let any_ok = matches!(
                    c.biome,
                    B_GRASSLAND | B_FOREST | B_SAVANNA | B_PINE_FOREST | B_BEACH
                );
                if (pass == 0 && !open_ok) || (pass == 1 && !any_ok) {
                    continue;
                }
                if let Some((sx, sy)) = site {
                    if (x as i32 - sx as i32).abs() + (y as i32 - sy as i32).abs() < 14 {
                        continue;
                    }
                }
                if clusters.iter().any(|&(cx, cy)| {
                    (cx as i32 - x as i32).abs() + (cy as i32 - y as i32).abs() < 28
                }) {
                    continue;
                }
                clusters.push((x, y));
            }
        }
        if clusters.is_empty() {
            if let Some(s) = site {
                clusters.push(s);
            } else {
                'find: for y in 0..self.height as i16 {
                    for x in 0..self.width as i16 {
                        if self.world.is_land(x, y) {
                            clusters.push((x, y));
                            break 'find;
                        }
                    }
                }
            }
        }
        self.clusters = clusters.clone();

        let mut token = 0u64;
        // 鹿：按群中心分配
        if counts[SP_DEER] > 0 && !self.clusters.is_empty() {
            let mut positions: Vec<(i16, i16)> = Vec::with_capacity(counts[SP_DEER]);
            let mut left = counts[SP_DEER];
            let nc = self.clusters.len();
            for (ci, &(cx, cy)) in self.clusters.iter().enumerate() {
                let groups_left = nc - ci;
                let take = left.div_ceil(groups_left);
                let mut tmp = Vec::new();
                reserve_positions(&self.world, &mut self.occ, cx, cy, 1, 24, take, &mut tmp);
                left -= tmp.len();
                positions.extend_from_slice(&tmp);
                if positions.len() >= counts[SP_DEER] || left == 0 {
                    break;
                }
            }
            if positions.len() < counts[SP_DEER] {
                let mut tmp = Vec::new();
                reserve_positions(
                    &self.world,
                    &mut self.occ,
                    self.clusters[0].0,
                    self.clusters[0].1,
                    1,
                    64,
                    counts[SP_DEER] - positions.len(),
                    &mut tmp,
                );
                positions.extend_from_slice(&tmp);
            }
            self.spawn_initial(SP_DEER, &positions, 0, &mut token);
        }
        // 狼：靠近第一个鹿群
        if counts[SP_WOLF] > 0 && !self.clusters.is_empty() {
            let mut positions = Vec::new();
            reserve_positions(
                &self.world,
                &mut self.occ,
                self.clusters[0].0,
                self.clusters[0].1,
                2,
                28,
                counts[SP_WOLF],
                &mut positions,
            );
            self.spawn_initial(SP_WOLF, &positions, 0, &mut token);
        }
        // 人类：聚落中心周围
        if counts[SP_HUMAN] > 0 && !self.settlements.is_empty() {
            let s = self.settlements[0].clone();
            let mut positions = Vec::new();
            reserve_positions(
                &self.world,
                &mut self.occ,
                s.x,
                s.y,
                0,
                14,
                counts[SP_HUMAN],
                &mut positions,
            );
            self.spawn_initial(SP_HUMAN, &positions, s.id, &mut token);
            self.settlements[0].pop = positions.len() as u32;
        }

        // 脚本命令：两处点火（演示输入/命令与火 CA）
        if enable_script && !self.clusters.is_empty() {
            let site_xy = self.settlements.first().map(|s| (s.x, s.y));
            let c0 = self.clusters[0];
            if let Some(f1) = find_fire_site(&self.world, c0.0, c0.1, site_xy) {
                self.scripted.push(ScriptedCommand {
                    tick: 180,
                    seq: 1,
                    kind: CmdKind::Ignite { x: f1.0, y: f1.1 },
                });
            }
            let c1 = if self.clusters.len() > 1 {
                self.clusters[1]
            } else {
                c0
            };
            if let Some(f2) = find_fire_site(&self.world, c1.0, c1.1, site_xy) {
                let dup = self
                    .scripted
                    .iter()
                    .any(|c| matches!(c.kind, CmdKind::Ignite { x, y } if x == f2.0 && y == f2.1));
                if !dup {
                    self.scripted.push(ScriptedCommand {
                        tick: 520,
                        seq: 2,
                        kind: CmdKind::Ignite { x: f2.0, y: f2.1 },
                    });
                }
            }
        }
        self.scripted.sort_by_key(|c| (c.tick, c.seq));
    }

    fn spawn_initial(
        &mut self,
        species_idx: usize,
        positions: &[(i16, i16)],
        home: u64,
        token: &mut u64,
    ) {
        let sp = SPECIES[species_idx];
        for &(x, y) in positions {
            *token += 1;
            let mut rng = stream(
                WorldSeed(self.seed),
                SystemId::WORLDGEN,
                *token,
                Tick(0),
                salt::SPAWN,
            );
            let (hunger, energy, age, birth_cd) = match species_idx {
                SP_DEER => (
                    500 + rng.below(900) as u16,
                    2000 + rng.below(1000) as u16,
                    sp.adult_age + rng.below(300),
                    rng.below(160) as u16,
                ),
                SP_WOLF => (
                    900 + rng.below(900) as u16,
                    2000 + rng.below(1000) as u16,
                    sp.adult_age + rng.below(300),
                    100 + rng.below(200) as u16,
                ),
                _ => (
                    700 + rng.below(700) as u16,
                    2200 + rng.below(800) as u16,
                    sp.adult_age + rng.below(240),
                    100 + rng.below(220) as u16,
                ),
            };
            let idx = y as usize * self.width + x as usize;
            debug_assert_eq!(self.occ[idx], -1, "预留占位应为 -1");
            let slot = self.ents.push_entity(
                species_idx as u8,
                x,
                y,
                sp.max_hp,
                hunger,
                energy,
                age,
                home,
                birth_cd,
            );
            self.occ[idx] = slot as i32 + 1;
        }
    }

    // -----------------------------------------------------------------------
    // 8 阶段 tick
    // -----------------------------------------------------------------------

    pub fn step(&mut self, tick: u64) -> TickReport {
        self.tick = tick;
        let mut c = TickCounters::default();
        let mut stage_ns = [0u64; STAGE_COUNT];

        let t = Instant::now();
        let b = self.stage_command(tick, &mut c);
        self.observe_budget(Stage::InputCmd, &b);
        stage_ns[Stage::InputCmd as usize] = t.elapsed().as_nanos() as u64;

        let t = Instant::now();
        let b = self.stage_perception(tick, &mut c);
        self.observe_budget(Stage::Perception, &b);
        stage_ns[Stage::Perception as usize] = t.elapsed().as_nanos() as u64;

        let t = Instant::now();
        let b = self.stage_ai(tick, &mut c);
        self.observe_budget(Stage::Ai, &b);
        stage_ns[Stage::Ai as usize] = t.elapsed().as_nanos() as u64;

        let t = Instant::now();
        let b = self.stage_job_move(tick, &mut c);
        self.observe_budget(Stage::JobMove, &b);
        stage_ns[Stage::JobMove as usize] = t.elapsed().as_nanos() as u64;

        let t = Instant::now();
        let b = self.stage_path(tick, &mut c);
        self.observe_budget(Stage::Path, &b);
        stage_ns[Stage::Path as usize] = t.elapsed().as_nanos() as u64;

        let t = Instant::now();
        let b = self.stage_world_ca(tick, &mut c);
        self.observe_budget(Stage::WorldCa, &b);
        stage_ns[Stage::WorldCa as usize] = t.elapsed().as_nanos() as u64;

        let t = Instant::now();
        let b = self.stage_climate_eco(tick, &mut c);
        self.observe_budget(Stage::ClimateEco, &b);
        stage_ns[Stage::ClimateEco as usize] = t.elapsed().as_nanos() as u64;

        let t = Instant::now();
        let b = self.stage_stats_hash(tick, &mut c);
        self.observe_budget(Stage::StatsHash, &b);
        stage_ns[Stage::StatsHash as usize] = t.elapsed().as_nanos() as u64;

        let total_ns = stage_ns.iter().sum();
        self.last_counters = c;
        self.tick = tick;
        TickReport {
            tick,
            stage_ns,
            total_ns,
            counters: c,
        }
    }

    fn observe_budget(&mut self, stage: Stage, b: &CountBudget) {
        let exhausted = b.hits > 0 || b.used >= b.limit;
        self.budget_stats[stage as usize].observe(b.limit, b.used, exhausted);
    }

    // -----------------------------------------------------------------------
    // 公共小工具
    // -----------------------------------------------------------------------

    #[inline]
    pub(crate) fn settlement_index(&self, id: u64) -> Option<usize> {
        if id == 0 {
            None
        } else {
            self.settlements.iter().position(|s| s.id == id)
        }
    }

    /// 清空当前动作与路径（意图置 None），递增路径 token 以作废旧请求。
    pub(crate) fn finish_action(&mut self, slot: usize) {
        self.ents.intent[slot] = Intent::None as u8;
        self.ents.has_target[slot] = false;
        self.ents.path_token[slot] = self.ents.path_token[slot].wrapping_add(1);
        self.ents.path_wait[slot] = 0;
        self.ents.path_idx[slot] = 0;
        self.ents.paths[slot].clear();
    }

    pub(crate) fn queue_kill(&mut self, slot: u32, cause: u8) {
        let s = slot as usize;
        if s < self.ents.len() && self.ents.alive[s] {
            self.deferred.kills.push(KillOp { slot, cause });
        }
    }
}

/// 环扫描预留空陆地格：从 (cx,cy) 半径 r_start..=r_max，按固定环序；不足则全图行主序兜底。
/// 找到的格在 `occ` 中标记为 -1（预留），随后由 `spawn_initial` 写入真实占用。
fn reserve_positions(
    world: &World,
    occ: &mut [i32],
    cx: i16,
    cy: i16,
    r_start: i32,
    r_max: i32,
    need: usize,
    out: &mut Vec<(i16, i16)>,
) {
    out.clear();
    if need == 0 {
        return;
    }
    'rings: for r in r_start..=r_max {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r {
                    continue;
                }
                let nx = cx as i32 + dx;
                let ny = cy as i32 + dy;
                if !world.in_bounds(nx, ny) {
                    continue;
                }
                let x = nx as i16;
                let y = ny as i16;
                let idx = ny as usize * world.width + nx as usize;
                if occ[idx] == 0 && world.is_land(x, y) {
                    occ[idx] = -1;
                    out.push((x, y));
                    if out.len() >= need {
                        break 'rings;
                    }
                }
            }
        }
    }
    if out.len() < need {
        'global: for y in 0..world.height as i16 {
            for x in 0..world.width as i16 {
                let idx = y as usize * world.width + x as usize;
                if occ[idx] != 0 || !world.is_land(x, y) {
                    continue;
                }
                occ[idx] = -1;
                out.push((x, y));
                if out.len() >= need {
                    break 'global;
                }
            }
        }
    }
}

fn find_fire_site(world: &World, cx: i16, cy: i16, site: Option<(i16, i16)>) -> Option<(i16, i16)> {
    // 三遍：0) 开阔群系且 6 格内有高燃料林缘（中尺度火线，能烧进林带）；
    //       1) 任意草地/稀树草原；2) 任意有燃料陆地。
    for pass in 0..3 {
        for r in 4..=28i32 {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dy.abs()) != r {
                        continue;
                    }
                    let nx = cx as i32 + dx;
                    let ny = cy as i32 + dy;
                    if !world.in_bounds(nx, ny) {
                        continue;
                    }
                    let x = nx as i16;
                    let y = ny as i16;
                    if let Some((sx, sy)) = site {
                        if (x as i32 - sx as i32).abs() + (y as i32 - sy as i32).abs() < 10 {
                            continue;
                        }
                    }
                    let c = *world.cell(x, y);
                    if c.water > 0 || c.fire() != 0 || c.temp < 8 || c.veg < 45 {
                        continue;
                    }
                    let fuel = crate::ca::fire_fuel(c.veg, c.tree);
                    let open_ok = matches!(c.biome, B_GRASSLAND | B_SAVANNA);
                    match pass {
                        0 => {
                            if !open_ok || fuel < 10 {
                                continue;
                            }
                            // 林缘判定：±6 格内存在高燃料格（树多）
                            let mut near_forest = false;
                            'nf: for fy in -6..=6i32 {
                                for fx in -6..=6i32 {
                                    let tx = x as i32 + fx;
                                    let ty = y as i32 + fy;
                                    if !world.in_bounds(tx, ty) {
                                        continue;
                                    }
                                    let tc = world.cell(tx as i16, ty as i16);
                                    if tc.water == 0 && crate::ca::fire_fuel(tc.veg, tc.tree) >= 24
                                    {
                                        near_forest = true;
                                        break 'nf;
                                    }
                                }
                            }
                            if near_forest {
                                return Some((x, y));
                            }
                        }
                        1 => {
                            if open_ok && fuel >= 8 {
                                return Some((x, y));
                            }
                        }
                        _ => {
                            if fuel >= 12 {
                                return Some((x, y));
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_run_is_deterministic_and_respects_count_budgets() {
        let mut a = Sim::new(135, 128, 96, 120, true);
        let mut b = Sim::new(135, 128, 96, 120, true);
        assert_eq!(a.ents.alive_count(), 120);
        for t in 1..=150u64 {
            let ra = a.step(t);
            let rb = b.step(t);
            assert_eq!(
                ra.counters.stats_alive, rb.counters.stats_alive,
                "tick {t} alive 不一致"
            );
            assert_eq!(ra.counters.hash_computed, rb.counters.hash_computed);
        }
        assert_eq!(
            a.hash_log, b.hash_log,
            "同种子同输入 StateHash 序列必须一致"
        );
        assert_eq!(a.hash_log.len(), 4, "tick 0/50/100/150 共 4 个哈希");
        assert_eq!(a.stats.births_total, b.stats.births_total);
        assert_eq!(a.stats.deaths_total, b.stats.deaths_total);
        assert_eq!(a.stats.jobs_completed, b.stats.jobs_completed);
        assert!(a.ents.alive_count() > 0);
        for i in 0..STAGE_COUNT {
            let bs = a.budget_stats[i];
            assert!(
                bs.max_used <= bs.limit,
                "阶段 {i} 预算 max_used {} > limit {}",
                bs.max_used,
                bs.limit
            );
            assert_eq!(bs.ticks, 150);
        }
        // 不同种子应产生不同初始/最终哈希
        let mut c = Sim::new(136, 128, 96, 120, true);
        for t in 1..=150u64 {
            let _ = c.step(t);
        }
        assert_ne!(a.hash_log[0].hash, c.hash_log[0].hash);
        assert_ne!(
            a.hash_log.last().unwrap().hash,
            c.hash_log.last().unwrap().hash
        );
    }
}
