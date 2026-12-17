//! 阶段 6–8：World/CA、Climate/Eco（出生/聚落派单/工单巡检/经济记账/季节计数）、Stats/Hash。
//! 以及 StateHash（FNV-1a over 热层 + 已分配暖层 + Burns + 聚落/工单 + 实体权威列 + 累计统计）。

use crate::ca;
use crate::content::*;
use crate::entities::NONE_U32;
use crate::rng::{Fnv1a64, Tick, WorldSeed, salt, stream};
use crate::schedule::*;
use crate::sim::*;
use crate::world::World;

const DIRS8: [(i32, i32); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

impl Sim {
    // -----------------------------------------------------------------------
    // 阶段 6：World/CA（活跃集 + 火/植被/淡水 CA，全部计数预算）
    // -----------------------------------------------------------------------
    pub(crate) fn stage_world_ca(&mut self, tick: u64, c: &mut TickCounters) -> CountBudget {
        let mut budget = CountBudget::new(WORLD_CA_CELL_BUDGET);
        self.world.refresh_active(&self.ents, tick);
        c.active_chunks = self.world.active_count() as u32;
        let seed = WorldSeed(self.seed);
        ca::run_fire(&mut self.world, seed, tick, &mut budget, &mut c.ca);
        c.burns_active = self.world.burns.len() as u32;
        let active = std::mem::take(&mut self.world.active_list);
        ca::run_vegetation(&mut self.world, seed, tick, &active, &mut budget, &mut c.ca);
        ca::run_water(
            &mut self.world,
            seed,
            tick,
            &self.occ,
            &mut budget,
            &mut c.ca,
        );
        self.world.active_list = active;
        budget
    }

    // -----------------------------------------------------------------------
    // 阶段 7：Climate/Eco
    // -----------------------------------------------------------------------
    pub(crate) fn stage_climate_eco(&mut self, tick: u64, c: &mut TickCounters) -> CountBudget {
        let mut budget = CountBudget::new(CLIMATE_ECO_BUDGET);
        // SEASON：仅维护季节计数（未实现气候场/积雪/冰态，见 README 局限）
        if due_sys(SystemId::SEASON, 0, tick, 0, self.seed) {
            self.world.season = (self.world.season + 1) & 3;
            c.season_changes += 1;
        }

        // ECOLOGY：出生检查（每 4 tick 按 PermId 错峰）
        let counts = self.ents.alive_by_species();
        let mut queued = [0u32; SPECIES_COUNT];
        let n = self.ents.len();
        for slot in 0..n {
            if !self.ents.alive[slot] || self.ents.hp[slot] <= 0 {
                continue;
            }
            let pid = self.ents.perm_id[slot];
            if !due_sys(SystemId::ECOLOGY, 0, tick, pid, self.seed) {
                continue;
            }
            c.eco_due += 1;
            if !budget.take(1) {
                continue;
            }
            let sp_idx = self.ents.species[slot] as usize;
            let sp = SPECIES[sp_idx];
            if self.ents.age[slot] < sp.adult_age
                || self.ents.birth_cd[slot] > 0
                || self.ents.hunger[slot] > sp.birth_hunger_max
                || self.ents.energy[slot] < sp.birth_energy_min
            {
                continue;
            }
            if counts[sp_idx] + queued[sp_idx] >= sp.pop_cap {
                continue;
            }
            let home = self.ents.home[slot];
            if sp.is_human {
                let Some(si) = self.settlement_index(home) else {
                    continue;
                };
                if self.settlements[si].stock_food < BIRTH_FOOD_COST * 3 {
                    continue;
                }
            }
            let mut rng = stream(
                WorldSeed(self.seed),
                SystemId::ECOLOGY,
                pid,
                Tick(tick),
                salt::BIRTH,
            );
            if rng.below(1000) >= sp.birth_chance_pm {
                continue;
            }
            self.ents.energy[slot] = self.ents.energy[slot].saturating_sub(sp.birth_energy_cost);
            self.ents.hunger[slot] = (self.ents.hunger[slot] + 200).min(Q12_FULL);
            self.ents.birth_cd[slot] = sp.birth_cd;
            if sp.is_human {
                if let Some(si) = self.settlement_index(home) {
                    self.settlements[si].stock_food -= BIRTH_FOOD_COST;
                }
            }
            self.deferred.births.push(BirthOp {
                parent_slot: slot as u32,
                species: sp_idx as u8,
                home,
            });
            queued[sp_idx] += 1;
            c.births_queued += 1;
        }

        // SETTLEMENT（16 tick，IdMod settlement_id）：库存盘点 + 派单
        for si in 0..self.settlements.len() {
            let sid = self.settlements[si].id;
            if !due_sys(SystemId::SETTLEMENT, 0, tick, sid, self.seed) {
                continue;
            }
            if budget.take(1) {
                self.post_jobs(si, tick, c);
            }
        }
        // JOB_CYCLE（16 tick，IdMod settlement_id）：超时/预留回收
        for si in 0..self.settlements.len() {
            let sid = self.settlements[si].id;
            if !due_sys(SystemId::JOB_CYCLE, 0, tick, sid, self.seed) {
                continue;
            }
            if budget.take(1) {
                self.job_cycle_tick(si, tick, &mut budget, c);
            }
        }
        // ECONOMY（40 tick，IdMod settlement_id）：T0 库存记账快照
        for si in 0..self.settlements.len() {
            let sid = self.settlements[si].id;
            if !due_sys(SystemId::ECONOMY, 0, tick, sid, self.seed) {
                continue;
            }
            if budget.take(1) {
                self.economy_tick(si, c);
            }
        }
        budget
    }

    fn post_jobs(&mut self, si: usize, tick: u64, c: &mut TickCounters) {
        let sid = self.settlements[si].id;
        let sx = self.settlements[si].x;
        let sy = self.settlements[si].y;
        let mut pop = 0u32;
        for slot in 0..self.ents.len() {
            if self.ents.alive[slot]
                && self.ents.species[slot] as usize == SP_HUMAN
                && self.ents.home[slot] == sid
            {
                pop += 1;
            }
        }
        self.settlements[si].pop = pop;
        let stock_food = self.settlements[si].stock_food;
        let stock_wood = self.settlements[si].stock_wood;
        let target_food = SETTLEMENT_TARGET_FOOD_BASE + pop / SETTLEMENT_TARGET_FOOD_PER_POP_DIV;
        let open_forage = self
            .jobs
            .iter()
            .filter(|j| {
                j.settlement == sid
                    && j.kind == JOB_FORAGE
                    && (j.status == JOB_OPEN || j.status == JOB_CLAIMED)
            })
            .count() as u32;
        let open_chop = self
            .jobs
            .iter()
            .filter(|j| {
                j.settlement == sid
                    && j.kind == JOB_CHOP
                    && (j.status == JOB_OPEN || j.status == JOB_CLAIMED)
            })
            .count() as u32;
        let mut to_post: Vec<(u8, u8, u16, u16)> = Vec::new();
        if stock_food < target_food {
            let k = MAX_OPEN_FORAGE_JOBS.saturating_sub(open_forage);
            for _ in 0..k {
                to_post.push((JOB_FORAGE, 100, FORAGE_WORK_TICKS, FORAGE_YIELD_FOOD as u16));
            }
        }
        if stock_wood < SETTLEMENT_TARGET_WOOD {
            let k = MAX_OPEN_CHOP_JOBS.saturating_sub(open_chop);
            for _ in 0..k {
                to_post.push((JOB_CHOP, 80, CHOP_WORK_TICKS, CHOP_YIELD_WOOD as u16));
            }
        }
        for (kind, priority, work_need, yield_qty) in to_post {
            let site = if kind == JOB_FORAGE {
                self.find_job_site(sx, sy, 18, kind)
            } else {
                self.find_job_site(sx, sy, 24, kind)
            };
            let Some((jx, jy)) = site else {
                break;
            };
            let id = self.next_job_id;
            self.next_job_id += 1;
            self.jobs.push(Job {
                id,
                settlement: sid,
                kind,
                x: jx,
                y: jy,
                priority,
                status: JOB_OPEN,
                worker: NONE_U32,
                work_done: 0,
                work_need,
                created_tick: tick,
                claimed_tick: 0,
                attempts: 0,
                yield_qty,
            });
            c.jobs_posted += 1;
        }
    }

    fn find_job_site(&self, cx: i16, cy: i16, max_r: i32, kind: u8) -> Option<(i16, i16)> {
        for r in 1..=max_r {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dy.abs()) != r {
                        continue;
                    }
                    let nx = cx as i32 + dx;
                    let ny = cy as i32 + dy;
                    if !self.world.in_bounds(nx, ny) {
                        continue;
                    }
                    let x = nx as i16;
                    let y = ny as i16;
                    let occupied_site = self.jobs.iter().any(|j| {
                        (j.status == JOB_OPEN || j.status == JOB_CLAIMED) && j.x == x && j.y == y
                    });
                    if occupied_site {
                        continue;
                    }
                    let cell = *self.world.cell(x, y);
                    if cell.water > 0 || cell.fire() != 0 || walk_cost(cell.biome) == 0 {
                        continue;
                    }
                    if kind == JOB_FORAGE {
                        if cell.veg >= FORAGE_MIN_VEG {
                            return Some((x, y));
                        }
                    } else if cell.tree >= CHOP_MIN_TREE {
                        return Some((x, y));
                    }
                }
            }
        }
        None
    }

    fn job_cycle_tick(
        &mut self,
        si: usize,
        tick: u64,
        budget: &mut CountBudget,
        c: &mut TickCounters,
    ) {
        let sid = self.settlements[si].id;
        for ji in 0..self.jobs.len() {
            if self.jobs[ji].settlement != sid {
                continue;
            }
            if !budget.take(1) {
                break;
            }
            c.jobs_scanned += 1;
            let status = self.jobs[ji].status;
            match status {
                JOB_OPEN => {
                    if tick.saturating_sub(self.jobs[ji].created_tick) > JOB_OPEN_TIMEOUT {
                        self.jobs[ji].status = JOB_CANCELLED;
                        c.jobs_cancelled += 1;
                    }
                }
                JOB_CLAIMED => {
                    let w = self.jobs[ji].worker as usize;
                    let jid = self.jobs[ji].id;
                    let valid = w < self.ents.len()
                        && self.ents.alive[w]
                        && self.ents.hp[w] > 0
                        && self.ents.species[w] as usize == SP_HUMAN
                        && self.ents.job[w] == jid;
                    let timed_out =
                        tick.saturating_sub(self.jobs[ji].claimed_tick) > JOB_CLAIM_TIMEOUT;
                    if !valid || timed_out {
                        if valid {
                            self.ents.job[w] = 0;
                        }
                        if timed_out {
                            c.jobs_timed_out += 1;
                        }
                        let j = &mut self.jobs[ji];
                        j.worker = NONE_U32;
                        j.claimed_tick = 0;
                        j.attempts = j.attempts.saturating_add(1);
                        if j.attempts >= JOB_MAX_ATTEMPTS {
                            j.status = JOB_CANCELLED;
                            c.jobs_cancelled += 1;
                        } else {
                            j.status = JOB_OPEN;
                            c.jobs_reopened += 1;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn economy_tick(&mut self, si: usize, c: &mut TickCounters) {
        let s = &mut self.settlements[si];
        s.wealth = s
            .stock_food
            .saturating_mul(10)
            .saturating_add(s.stock_wood.saturating_mul(15));
        s.periods = s.periods.saturating_add(1);
        c.economy_cycles += 1;
    }

    // -----------------------------------------------------------------------
    // 阶段 8：Stats/Hash（出生落定、统计、每 50 tick StateHash）
    // -----------------------------------------------------------------------
    pub(crate) fn stage_stats_hash(&mut self, tick: u64, c: &mut TickCounters) -> CountBudget {
        let mut budget = CountBudget::new(STATS_HASH_BUDGET);
        let births = std::mem::take(&mut self.deferred.births);
        let mut requeue: Vec<BirthOp> = Vec::new();
        for (i, &b) in births.iter().enumerate() {
            if !budget.take(1) {
                requeue.extend_from_slice(&births[i..]);
                break;
            }
            self.apply_birth(b, tick, c);
        }
        if !requeue.is_empty() {
            requeue.extend_from_slice(&self.deferred.births);
            self.deferred.births = requeue;
        }
        // 兜底：若仍有未落定死亡（当前流程正常应为空）
        if !self.deferred.kills.is_empty() {
            self.apply_kills(tick, c);
        }
        let alive = self.ents.alive_count() as u32;
        let _ = budget.take(alive);
        c.stats_alive = alive;
        if due_sys(SystemId::HASH, 0, tick, 0, self.seed) {
            if budget.take(1) {
                let h = self.state_hash(tick);
                self.hash_log.push(HashEntry { tick, hash: h });
                c.hash_computed = 1;
                c.hash_cells = (self.width * self.height) as u32;
            }
        }
        budget
    }

    fn apply_birth(&mut self, b: BirthOp, _tick: u64, c: &mut TickCounters) {
        let parent = b.parent_slot as usize;
        if parent >= self.ents.len() || !self.ents.alive[parent] {
            c.births_failed += 1;
            return;
        }
        let sp_idx = b.species as usize;
        let sp = SPECIES[sp_idx];
        let px = self.ents.x[parent];
        let py = self.ents.y[parent];
        let Some((nx, ny)) = find_free_land_near(&self.world, &self.occ, px, py) else {
            c.births_failed += 1;
            return;
        };
        let idx = ny as usize * self.width + nx as usize;
        debug_assert_eq!(self.occ[idx], 0);
        let slot = self.ents.push_entity(
            sp_idx as u8,
            nx,
            ny,
            sp.max_hp,
            700,
            2000,
            0,
            b.home,
            sp.birth_cd / 2,
        );
        self.occ[idx] = slot as i32 + 1;
        self.stats.births_total += 1;
        self.stats.births_by_species[sp_idx] += 1;
        c.births_applied += 1;
    }

    // -----------------------------------------------------------------------
    // StateHash：FNV-1a over 权威状态（不含派生缓存/路径/线索/计时）
    // -----------------------------------------------------------------------
    pub(crate) fn state_hash(&self, tick: u64) -> u64 {
        let mut h = Fnv1a64::new();
        h.write_bytes(b"MINISIM-STATE-V1");
        h.write_u32(self.width as u32);
        h.write_u32(self.height as u32);
        h.write_u64(self.seed);
        h.write_u64(tick);
        h.write_u8(self.world.season);
        h.write_u32(self.world.water_cursor as u32);
        // 1) 热层 + 暖层（已分配才写入，C-01/INV-06）
        for ch in &self.world.chunks {
            for c in &ch.cells {
                h.write_u8(c.biome);
                h.write_u8(c.resource);
                h.write_i16(c.elev);
                h.write_u8(c.water);
                h.write_u8(c.moist);
                h.write_i8(c.temp);
                h.write_u8(c.veg);
                h.write_u8(c.tree);
                h.write_u8(c.flags);
                h.write_u8(c.flow_dir);
                h.write_u8(c.state);
                h.write_u32(c.owner);
            }
            match &ch.eco {
                Some(eco) => {
                    h.write_u8(1);
                    for &g in eco.grazed.iter() {
                        h.write_u8(g);
                    }
                    for &r in eco.recover.iter() {
                        h.write_u8(r);
                    }
                }
                None => h.write_u8(0),
            }
        }
        // 2) Burns 稀疏表（BTreeMap 全序）
        h.write_u32(self.world.burns.len() as u32);
        for (&k, b) in &self.world.burns {
            h.write_u32(k);
            h.write_u16(b.ttl);
            h.write_u16(b.fuel);
        }
        // 3) 聚落
        h.write_u32(self.settlements.len() as u32);
        for s in &self.settlements {
            h.write_u64(s.id);
            h.write_u8(s.name_idx);
            h.write_i16(s.x);
            h.write_i16(s.y);
            h.write_u32(s.stock_food);
            h.write_u32(s.stock_wood);
            h.write_u32(s.pop);
            h.write_u32(s.wealth);
            h.write_u32(s.periods);
            h.write_u32(s.ledger_food_gathered);
            h.write_u32(s.ledger_wood_gathered);
            h.write_u32(s.ledger_food_eaten);
        }
        // 4) 工单
        h.write_u32(self.jobs.len() as u32);
        for j in &self.jobs {
            h.write_u64(j.id);
            h.write_u64(j.settlement);
            h.write_u8(j.kind);
            h.write_i16(j.x);
            h.write_i16(j.y);
            h.write_u8(j.priority);
            h.write_u8(j.status);
            let worker_perm = if j.worker != NONE_U32 && (j.worker as usize) < self.ents.len() {
                self.ents.perm_id[j.worker as usize]
            } else {
                0
            };
            h.write_u64(worker_perm);
            h.write_u16(j.work_done);
            h.write_u16(j.work_need);
            h.write_u64(j.created_tick);
            h.write_u64(j.claimed_tick);
            h.write_u8(j.attempts);
            h.write_u16(j.yield_qty);
        }
        h.write_u64(self.next_job_id);
        // 5) 实体权威列（存活者，槽位升序 = PermId 升序；不含 path/cue 派生缓存）
        let alive_n = self.ents.alive.iter().filter(|&&a| a).count() as u32;
        h.write_u32(alive_n);
        h.write_u64(self.ents.next_perm_id);
        for slot in 0..self.ents.len() {
            if !self.ents.alive[slot] {
                continue;
            }
            h.write_u64(self.ents.perm_id[slot]);
            h.write_u8(self.ents.species[slot]);
            h.write_i16(self.ents.x[slot]);
            h.write_i16(self.ents.y[slot]);
            h.write_i32(self.ents.hp[slot]);
            h.write_u16(self.ents.hunger[slot]);
            h.write_u16(self.ents.energy[slot]);
            h.write_u32(self.ents.age[slot]);
            h.write_u8(self.ents.intent[slot]);
            h.write_i16(self.ents.target_x[slot]);
            h.write_i16(self.ents.target_y[slot]);
            h.write_u8(self.ents.has_target[slot] as u8);
            h.write_u64(self.ents.job[slot]);
            h.write_u64(self.ents.home[slot]);
            h.write_u16(self.ents.attack_cd[slot]);
            h.write_u16(self.ents.birth_cd[slot]);
        }
        // 6) 累计事实/统计
        let st = &self.stats;
        h.write_u64(st.births_total);
        h.write_u64(st.deaths_total);
        h.write_u64(st.jobs_completed);
        h.write_u64(st.food_eaten);
        h.write_u64(st.graze_events);
        h.write_u64(st.attacks);
        h.write_u64(st.commands_applied);
        for &v in &st.births_by_species {
            h.write_u32(v);
        }
        for &v in &st.deaths_starvation {
            h.write_u32(v);
        }
        for &v in &st.deaths_predation {
            h.write_u32(v);
        }
        h.finish()
    }
}

/// 出生落点：8 邻域优先，其次半径 2 环；必须陆地、无水、无人占用。
fn find_free_land_near(world: &World, occ: &[i32], px: i16, py: i16) -> Option<(i16, i16)> {
    for &(dx, dy) in &DIRS8 {
        let nx = px as i32 + dx;
        let ny = py as i32 + dy;
        if !world.in_bounds(nx, ny) {
            continue;
        }
        let idx = ny as usize * world.width + nx as usize;
        if occ[idx] == 0 && world.is_land(nx as i16, ny as i16) {
            return Some((nx as i16, ny as i16));
        }
    }
    for r in 2..=4i32 {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r {
                    continue;
                }
                let nx = px as i32 + dx;
                let ny = py as i32 + dy;
                if !world.in_bounds(nx, ny) {
                    continue;
                }
                let idx = ny as usize * world.width + nx as usize;
                if occ[idx] == 0 && world.is_land(nx as i16, ny as i16) {
                    return Some((nx as i16, ny as i16));
                }
            }
        }
    }
    None
}
