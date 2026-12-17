//! 阶段 4–5：Job/Move（认领、动作执行、移动、战斗、死亡落定）与 Path（A* 预算服务）。

use crate::content::*;
use crate::entities::NONE_U32;
use crate::path::SearchStatus;
use crate::rng::{Tick, WorldSeed, salt, stream};
use crate::schedule::*;
use crate::sim::*;

impl Sim {
    // -----------------------------------------------------------------------
    // 阶段 4：Job/Move
    // -----------------------------------------------------------------------
    pub(crate) fn stage_job_move(&mut self, tick: u64, c: &mut TickCounters) -> CountBudget {
        let mut budget = CountBudget::new(JOB_MOVE_BUDGET);
        // 4a) JOB_CLAIM：每 4 tick 按聚落 IdMod 到期；有界贪心匹配（空闲人类 × 开放工单）
        if due_sys(SystemId::ADJUDICATE, 0, tick, 0, self.seed) {
            for si in 0..self.settlements.len() {
                let sid = self.settlements[si].id;
                if !due_sys(SystemId::JOB_CLAIM, 0, tick, sid, self.seed) {
                    continue;
                }
                if !budget.take(1) {
                    c.job_claim_deferred += 1;
                    continue;
                }
                self.job_claim(si, tick, c);
            }
        }
        // 4b) MOVE：每 tick 按槽位（=PermId 升序）执行实体动作
        if due_sys(SystemId::MOVE, 0, tick, 0, self.seed) {
            for slot in 0..self.ents.len() {
                if !self.ents.alive[slot] {
                    continue;
                }
                if !budget.take(1) {
                    c.actions_deferred += 1;
                    continue;
                }
                c.actions_processed += 1;
                self.act_entity(slot, tick, c);
            }
        }
        // 4c) 阶段末统一落定死亡（DeferredOps）
        self.apply_kills(tick, c);
        budget
    }

    fn job_claim(&mut self, si: usize, tick: u64, c: &mut TickCounters) {
        let sid = self.settlements[si].id;
        let mut open: Vec<usize> = self
            .jobs
            .iter()
            .enumerate()
            .filter(|(_, j)| j.settlement == sid && j.status == JOB_OPEN)
            .map(|(i, _)| i)
            .collect();
        open.sort_by(|&a, &b| {
            self.jobs[b]
                .priority
                .cmp(&self.jobs[a].priority)
                .then(self.jobs[a].id.cmp(&self.jobs[b].id))
        });
        let mut claimed = 0usize;
        for ji in open {
            if claimed >= JOB_CLAIM_MAX_PER_TICK {
                break;
            }
            let j = self.jobs[ji];
            // 最近空闲人类；平局取槽位小者（PermId 小者）
            let mut best: Option<(i32, usize)> = None;
            for slot in 0..self.ents.len() {
                if !self.ents.alive[slot] || self.ents.hp[slot] <= 0 {
                    continue;
                }
                if self.ents.species[slot] as usize != SP_HUMAN {
                    continue;
                }
                if self.ents.home[slot] != sid || self.ents.job[slot] != 0 {
                    continue;
                }
                let d = (self.ents.x[slot] as i32 - j.x as i32).abs()
                    + (self.ents.y[slot] as i32 - j.y as i32).abs();
                if best.map(|(bd, _)| d < bd).unwrap_or(true) {
                    best = Some((d, slot));
                }
            }
            let Some((_, slot)) = best else {
                break;
            };
            self.jobs[ji].status = JOB_CLAIMED;
            self.jobs[ji].worker = slot as u32;
            self.jobs[ji].claimed_tick = tick;
            self.ents.job[slot] = self.jobs[ji].id;
            claimed += 1;
            c.job_claims += 1;
        }
    }

    fn act_entity(&mut self, slot: usize, tick: u64, c: &mut TickCounters) {
        if !self.ents.alive[slot] || self.ents.hp[slot] <= 0 {
            self.finish_action_keep_dead(slot);
            return;
        }
        let species_idx = self.ents.species[slot] as usize;
        let sp = SPECIES[species_idx];
        let intent = Intent::from_u8(self.ents.intent[slot]);
        let x = self.ents.x[slot];
        let y = self.ents.y[slot];
        let tx = self.ents.target_x[slot];
        let ty = self.ents.target_y[slot];
        let has_target = self.ents.has_target[slot];
        let dist_to = |ax: i16, ay: i16, bx: i16, by: i16| {
            (ax as i32 - bx as i32).abs() + (ay as i32 - by as i32).abs()
        };

        match intent {
            Intent::None => {}
            Intent::Rest => {
                self.ents.energy[slot] = (self.ents.energy[slot] + sp.energy_rest).min(Q12_FULL);
            }
            Intent::Wander => {
                if !has_target || dist_to(x, y, tx, ty) <= 1 {
                    self.finish_action(slot);
                } else {
                    self.try_move_toward(slot, tx, ty, c);
                }
            }
            Intent::Graze => {
                if !has_target {
                    self.finish_action(slot);
                    return;
                }
                if dist_to(x, y, tx, ty) <= 1 {
                    let cell = *self.world.cell(tx, ty);
                    if cell.water == 0 && cell.fire() == 0 && cell.veg >= 15 {
                        let take = cell.veg.min(sp.graze_veg_take).max(1);
                        {
                            let cm = self.world.cell_mut(tx, ty);
                            cm.veg -= take;
                        }
                        let _ = self.world.add_grazed(tx, ty, 24);
                        let ci = self.world.chunk_index(tx, ty);
                        self.world.wake_chunk(ci, tick, FIRE_WAKE_TICKS);
                        let gain = take as u16 * sp.graze_hunger_gain_per_veg;
                        self.ents.hunger[slot] = self.ents.hunger[slot].saturating_sub(gain);
                        c.graze_events += 1;
                        self.stats.graze_events += 1;
                    }
                    self.finish_action(slot);
                } else {
                    self.try_move_toward(slot, tx, ty, c);
                }
            }
            Intent::Hunt => {
                let prey_slot = self.ents.cues[slot].prey;
                let valid = if prey_slot == NONE_U32 {
                    false
                } else {
                    let ps = prey_slot as usize;
                    ps < self.ents.len()
                        && self.ents.alive[ps]
                        && self.ents.hp[ps] > 0
                        && (sp.prey_mask & (1u8 << self.ents.species[ps])) != 0
                };
                if !valid {
                    self.finish_action(slot);
                    return;
                }
                let ps = prey_slot as usize;
                let px = self.ents.x[ps];
                let py = self.ents.y[ps];
                if dist_to(x, y, px, py) <= 1 {
                    if self.ents.attack_cd[slot] == 0 {
                        let mut rng = stream(
                            WorldSeed(self.seed),
                            SystemId::PLANNING,
                            self.ents.perm_id[slot],
                            Tick(tick),
                            salt::ATTACK,
                        );
                        let dmg = (sp.attack + rng.below(7) as i32 - 3).max(1);
                        self.ents.hp[ps] -= dmg;
                        self.ents.attack_cd[slot] = sp.attack_cd;
                        self.ents.energy[slot] =
                            (self.ents.energy[slot] + sp.attack_energy_gain).min(Q12_FULL);
                        c.attacks += 1;
                        self.stats.attacks += 1;
                        if self.ents.hp[ps] <= 0 {
                            self.queue_kill(ps as u32, CAUSE_PREDATION);
                            self.ents.hunger[slot] =
                                self.ents.hunger[slot].saturating_sub(sp.meat_hunger_gain);
                            c.kills_predation += 1;
                            self.finish_action(slot);
                        }
                    }
                    return;
                }
                // 追猎：目标更新为猎物当前位置；若猎物已移动则丢弃旧路径（仅当无等待中的请求）
                if self.ents.path_wait[slot] == 0
                    && (self.ents.target_x[slot] != px || self.ents.target_y[slot] != py)
                {
                    self.ents.target_x[slot] = px;
                    self.ents.target_y[slot] = py;
                    self.ents.paths[slot].clear();
                    self.ents.path_idx[slot] = 0;
                }
                self.try_move_toward(slot, px, py, c);
            }
            Intent::Flee => {
                if !has_target || dist_to(x, y, tx, ty) <= 1 {
                    self.finish_action(slot);
                } else {
                    self.try_move_toward(slot, tx, ty, c);
                }
            }
            Intent::EatStock => {
                let home = self.ents.home[slot];
                let Some(si) = self.settlement_index(home) else {
                    self.finish_action(slot);
                    return;
                };
                let (sx, sy) = (self.settlements[si].x, self.settlements[si].y);
                if dist_to(x, y, sx, sy) <= EAT_RADIUS {
                    if self.settlements[si].stock_food > 0 && self.ents.hunger[slot] >= 500 {
                        self.settlements[si].stock_food -= 1;
                        self.settlements[si].ledger_food_eaten += 1;
                        self.ents.hunger[slot] =
                            self.ents.hunger[slot].saturating_sub(sp.stock_meal_hunger_gain);
                        self.ents.energy[slot] = (self.ents.energy[slot] + 100).min(Q12_FULL);
                        c.eat_events += 1;
                        self.stats.food_eaten += 1;
                    }
                    self.finish_action(slot);
                } else {
                    self.try_move_toward(slot, sx, sy, c);
                }
            }
            Intent::Work => {
                let jid = self.ents.job[slot];
                let ji = if jid > 0 && (jid as usize) <= self.jobs.len() {
                    Some(jid as usize - 1)
                } else {
                    None
                };
                let ok = match ji {
                    Some(i) => {
                        self.jobs[i].worker == slot as u32 && self.jobs[i].status == JOB_CLAIMED
                    }
                    None => false,
                };
                if !ok {
                    self.ents.job[slot] = 0;
                    self.finish_action(slot);
                    return;
                }
                let ji = ji.unwrap();
                let (jx, jy) = (self.jobs[ji].x, self.jobs[ji].y);
                if dist_to(x, y, jx, jy) <= 1 {
                    self.jobs[ji].work_done = self.jobs[ji].work_done.saturating_add(1);
                    c.job_work_ticks += 1;
                    self.ents.energy[slot] = self.ents.energy[slot].saturating_sub(1);
                    if self.jobs[ji].work_done >= self.jobs[ji].work_need {
                        self.complete_job(ji, slot, tick, c);
                    }
                } else {
                    self.try_move_toward(slot, jx, jy, c);
                }
            }
        }
    }

    fn finish_action_keep_dead(&mut self, slot: usize) {
        // 已排队死亡的实体不再行动；不在此处改写死亡事务，仅清空派生路径
        self.ents.paths[slot].clear();
        self.ents.path_idx[slot] = 0;
        self.ents.path_wait[slot] = 0;
    }

    fn complete_job(&mut self, ji: usize, slot: usize, tick: u64, c: &mut TickCounters) {
        let j = self.jobs[ji];
        if let Some(si) = self.settlement_index(j.settlement) {
            match j.kind {
                JOB_FORAGE => {
                    let cell = *self.world.cell(j.x, j.y);
                    let take = FORAGE_VEG_COST.min(cell.veg);
                    {
                        let cm = self.world.cell_mut(j.x, j.y);
                        cm.veg -= take;
                    }
                    let _ = self.world.add_grazed(j.x, j.y, 40);
                    let ci = self.world.chunk_index(j.x, j.y);
                    self.world.wake_chunk(ci, tick, FIRE_WAKE_TICKS);
                    let s = &mut self.settlements[si];
                    s.stock_food += j.yield_qty as u32;
                    s.ledger_food_gathered += j.yield_qty as u32;
                }
                _ => {
                    let cell = *self.world.cell(j.x, j.y);
                    let take = CHOP_TREE_COST.min(cell.tree);
                    {
                        let cm = self.world.cell_mut(j.x, j.y);
                        cm.tree -= take;
                    }
                    let ci = self.world.chunk_index(j.x, j.y);
                    self.world.wake_chunk(ci, tick, FIRE_WAKE_TICKS);
                    let s = &mut self.settlements[si];
                    s.stock_wood += j.yield_qty as u32;
                    s.ledger_wood_gathered += j.yield_qty as u32;
                }
            }
        }
        self.jobs[ji].status = JOB_DONE;
        self.jobs[ji].worker = slot as u32;
        self.ents.job[slot] = 0;
        self.finish_action(slot);
        c.jobs_completed += 1;
        self.stats.jobs_completed += 1;
    }

    // -----------------------------------------------------------------------
    // 移动辅助
    // -----------------------------------------------------------------------

    fn try_step(&mut self, slot: usize, nx: i16, ny: i16, c: &mut TickCounters) -> bool {
        if !self.world.in_bounds(nx as i32, ny as i32) {
            return false;
        }
        let x = self.ents.x[slot];
        let y = self.ents.y[slot];
        if x == nx && y == ny {
            return false;
        }
        if !self.world.is_land(nx, ny) {
            return false;
        }
        let ni = ny as usize * self.width + nx as usize;
        if self.occ[ni] != 0 {
            return false;
        }
        let oi = y as usize * self.width + x as usize;
        if self.occ[oi] == slot as i32 + 1 {
            self.occ[oi] = 0;
        }
        self.occ[ni] = slot as i32 + 1;
        self.ents.x[slot] = nx;
        self.ents.y[slot] = ny;
        let e = SPECIES[self.ents.species[slot] as usize].move_energy;
        self.ents.energy[slot] = self.ents.energy[slot].saturating_sub(e);
        c.moves += 1;
        true
    }

    fn try_move_toward(&mut self, slot: usize, tx: i16, ty: i16, c: &mut TickCounters) -> bool {
        // 等待路径服务时不移动（避免 A* 结果与当前位置错位）
        if self.ents.path_wait[slot] != 0 {
            return false;
        }
        // 1) 沿 A* 路径走一步
        let idx = self.ents.path_idx[slot] as usize;
        let plen = self.ents.paths[slot].len();
        if idx < plen {
            let cell = self.ents.paths[slot][idx];
            let nx = (cell as usize % self.width) as i16;
            let ny = (cell as usize / self.width) as i16;
            let x = self.ents.x[slot];
            let y = self.ents.y[slot];
            let md = (x as i32 - nx as i32).abs() + (y as i32 - ny as i32).abs();
            if md == 1 {
                if self.try_step(slot, nx, ny, c) {
                    self.ents.path_idx[slot] += 1;
                    if self.ents.path_idx[slot] as usize >= plen {
                        self.ents.paths[slot].clear();
                        self.ents.path_idx[slot] = 0;
                    }
                    return true;
                }
                return false; // 被占用：原地等待
            }
            // 路径与当前位置脱节：丢弃，改贪心
            self.ents.paths[slot].clear();
            self.ents.path_idx[slot] = 0;
        } else if plen > 0 && idx >= plen {
            self.ents.paths[slot].clear();
            self.ents.path_idx[slot] = 0;
        }
        // 2) 贪心步（4 邻域；先长轴，后短轴）
        let x = self.ents.x[slot];
        let y = self.ents.y[slot];
        let dx = (tx as i32 - x as i32).signum();
        let dy = (ty as i32 - y as i32).signum();
        if dx == 0 && dy == 0 {
            return false;
        }
        let prefer_x = (tx as i32 - x as i32).abs() >= (ty as i32 - y as i32).abs();
        let cands: [(i32, i32); 2] = if prefer_x {
            [(x as i32 + dx, y as i32), (x as i32, y as i32 + dy)]
        } else {
            [(x as i32, y as i32 + dy), (x as i32 + dx, y as i32)]
        };
        for &(nx, ny) in &cands {
            if nx == x as i32 && ny == y as i32 {
                continue;
            }
            if nx < 0 || ny < 0 || nx >= self.width as i32 || ny >= self.height as i32 {
                continue;
            }
            if self.try_step(slot, nx as i16, ny as i16, c) {
                return true;
            }
        }
        false
    }

    // -----------------------------------------------------------------------
    // 死亡落定（DeferredOps.kills）
    // -----------------------------------------------------------------------
    pub(crate) fn apply_kills(&mut self, _tick: u64, c: &mut TickCounters) {
        let kills = std::mem::take(&mut self.deferred.kills);
        for k in kills {
            let s = k.slot as usize;
            if s >= self.ents.len() || !self.ents.alive[s] {
                continue;
            }
            self.ents.alive[s] = false;
            self.ents.hp[s] = 0;
            self.ents.intent[s] = Intent::None as u8;
            self.ents.has_target[s] = false;
            self.ents.path_token[s] = self.ents.path_token[s].wrapping_add(1);
            self.ents.path_wait[s] = 0;
            self.ents.path_idx[s] = 0;
            self.ents.paths[s].clear();
            let x = self.ents.x[s];
            let y = self.ents.y[s];
            let oi = y as usize * self.width + x as usize;
            if self.occ[oi] == s as i32 + 1 {
                self.occ[oi] = 0;
            }
            // 释放/回滚工单
            let jid = self.ents.job[s];
            if jid > 0 && (jid as usize) <= self.jobs.len() {
                let j = &mut self.jobs[jid as usize - 1];
                if j.worker == s as u32 && j.status == JOB_CLAIMED {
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
            self.ents.job[s] = 0;
            let sp_idx = self.ents.species[s] as usize;
            if k.cause == CAUSE_PREDATION {
                self.stats.deaths_predation[sp_idx] += 1;
            } else {
                self.stats.deaths_starvation[sp_idx] += 1;
            }
            self.stats.deaths_total += 1;
            c.deaths_applied += 1;
        }
    }

    // -----------------------------------------------------------------------
    // 阶段 5：Path（计数预算内按优先级处理 A* 请求；结果缓存给下一 tick 移动用）
    // -----------------------------------------------------------------------
    pub(crate) fn stage_path(&mut self, tick: u64, c: &mut TickCounters) -> CountBudget {
        let mut budget = CountBudget::new(PATH_EXPANSION_BUDGET);
        if !due_sys(SystemId::PATH, 0, tick, 0, self.seed) {
            c.path_pending_end = self.queue.pending.len() as u32;
            return budget;
        }
        let mut path_buf: Vec<u32> = Vec::new();
        while budget.remaining() > 0 {
            let Some(req) = self.queue.pop_highest() else {
                break;
            };
            c.path_processed += 1;
            let s = req.slot as usize;
            let valid = s < self.ents.len()
                && self.ents.alive[s]
                && self.ents.hp[s] > 0
                && self.ents.path_token[s] == req.token
                && self.ents.path_wait[s] == req.id;
            if !valid {
                c.path_stale += 1;
                if s < self.ents.len() && self.ents.path_wait[s] == req.id {
                    self.ents.path_wait[s] = 0;
                }
                continue;
            }
            let cur_key = self.world.cell_key(self.ents.x[s], self.ents.y[s]);
            if cur_key != req.start {
                c.path_stale += 1;
                self.ents.path_wait[s] = 0;
                continue;
            }
            let cap = PATH_PER_REQUEST_CAP.min(budget.remaining()).max(1);
            let status = self
                .astar
                .find_path(&self.world, req.start, req.goal, cap, &mut path_buf);
            let used = self.astar.last_expansions;
            let _ = budget.take(used);
            c.path_expansions += used;
            self.ents.path_wait[s] = 0;
            match status {
                SearchStatus::Found => {
                    self.ents.paths[s].clear();
                    self.ents.paths[s].extend_from_slice(&path_buf);
                    self.ents.path_idx[s] = 0;
                    c.path_found += 1;
                }
                SearchStatus::NotFound => {
                    self.ents.paths[s].clear();
                    self.ents.path_idx[s] = 0;
                    c.path_failed += 1;
                }
                SearchStatus::BudgetExhausted => {
                    self.ents.paths[s].clear();
                    self.ents.path_idx[s] = 0;
                    c.path_failed += 1;
                    c.path_budget_failed += 1;
                }
            }
        }
        c.path_pending_end = self.queue.pending.len() as u32;
        budget
    }
}
