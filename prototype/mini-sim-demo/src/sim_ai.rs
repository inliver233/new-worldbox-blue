//! 阶段 1–3：Input/Cmd、Perception（空间桶 CSR + 线索）、AI（需求 + 数据驱动效用规则）。

use crate::content::*;
use crate::entities::{Cue, NONE_U32};
use crate::rng::{Tick, WorldSeed, salt, stream};
use crate::schedule::*;
use crate::sim::*;

impl Sim {
    // -----------------------------------------------------------------------
    // 阶段 1：Input/Cmd（脚本命令按 tick 到达；seq 去重；epoch 门控）
    // -----------------------------------------------------------------------
    pub(crate) fn stage_command(&mut self, tick: u64, c: &mut TickCounters) -> CountBudget {
        let mut budget = CountBudget::new(CMD_BUDGET);
        if !due_sys(SystemId::COMMAND_INPUT, 0, tick, 0, self.seed) {
            return budget;
        }
        loop {
            let Some(cmd) = self.scripted.get(self.scripted_idx).cloned() else {
                break;
            };
            if cmd.tick > tick {
                break;
            }
            c.commands_due += 1;
            if !budget.take(1) {
                break;
            }
            self.scripted_idx += 1;
            // seq 去重（BTreeSet，确定性）与 epoch 校验
            if !self.seen_seqs.insert(cmd.seq) {
                c.commands_ignored += 1;
                continue;
            }
            match cmd.kind {
                CmdKind::Ignite { x, y } => {
                    if self.apply_ignite(x, y, tick) {
                        c.commands_applied += 1;
                        self.stats.commands_applied += 1;
                    } else {
                        c.commands_ignored += 1;
                    }
                }
            }
        }
        if self.scripted_idx < self.scripted.len() && self.scripted[self.scripted_idx].tick <= tick
        {
            budget.hits += 1; // 预算耗尽导致指令延后
        }
        budget
    }

    fn apply_ignite(&mut self, x: i16, y: i16, tick: u64) -> bool {
        if !self.world.in_bounds(x as i32, y as i32) {
            return false;
        }
        let cell = *self.world.cell(x, y);
        if cell.water > 0 || cell.fire() != 0 {
            return false;
        }
        let fuel = crate::ca::fire_fuel(cell.veg, cell.tree);
        if fuel == 0 {
            return false;
        }
        {
            let cm = self.world.cell_mut(x, y);
            cm.set_fire(1);
        }
        self.world
            .push_burn(x, y, FIRE_TTL, fuel.clamp(4, 60) as u16);
        self.world.wake_3x3(x, y, tick, FIRE_WAKE_TICKS);
        true
    }

    // -----------------------------------------------------------------------
    // 阶段 2：Perception（重建 8×8 CSR；按物种 think 周期 Hash 错峰感知）
    // -----------------------------------------------------------------------
    pub(crate) fn stage_perception(&mut self, tick: u64, c: &mut TickCounters) -> CountBudget {
        let mut budget = CountBudget::new(PERCEPTION_BUDGET);
        // 空间桶每 tick 重建（计数排序 CSR；不读取 Cue/路径）
        self.spatial.build(&self.ents, self.width, self.height);
        c.perception_csr_entities = self.ents.alive_count() as u32;
        let seed = self.seed;
        for slot in 0..self.ents.len() {
            if !self.ents.alive[slot] || self.ents.hp[slot] <= 0 {
                continue;
            }
            let sp = self.ents.species[slot] as usize;
            let variant = SPECIES[sp].think_variant;
            if !due_sys(
                SystemId::PERCEPTION,
                variant,
                tick,
                self.ents.perm_id[slot],
                seed,
            ) {
                continue;
            }
            c.perception_due += 1;
            if !budget.take(1) {
                c.perception_deferred += 1;
                continue;
            }
            self.perceive_entity(slot, tick, c);
        }
        budget
    }

    fn perceive_entity(&mut self, slot: usize, tick: u64, c: &mut TickCounters) {
        let species_idx = self.ents.species[slot] as usize;
        let sp = SPECIES[species_idx];
        let x = self.ents.x[slot];
        let y = self.ents.y[slot];
        let sight = sp.sight as i32;
        let sight2 = sight * sight;
        let mut cue = Cue::default();
        cue.stamp_tick = tick;
        let mut best_prey_d2 = i32::MAX;
        let mut best_prey_pid = u64::MAX;
        let mut best_pred_d2 = i32::MAX;
        let mut best_pred_pid = u64::MAX;
        let mut same_near: u16 = 0;
        let mut candidates: u32 = 0;
        let ents = &self.ents;
        let my_bit = 1u8 << species_idx;
        self.spatial.for_each_in_radius(x, y, sight, |cand| {
            let cs = cand as usize;
            if cs == slot || !ents.alive[cs] || ents.hp[cs] <= 0 {
                return;
            }
            let dx = ents.x[cs] as i32 - x as i32;
            let dy = ents.y[cs] as i32 - y as i32;
            let d2 = dx * dx + dy * dy;
            if d2 > sight2 {
                return;
            }
            candidates += 1;
            let csp = ents.species[cs] as usize;
            let cpid = ents.perm_id[cs];
            // 它是我的捕食者？
            if SPECIES[csp].prey_mask & my_bit != 0 {
                if d2 < best_pred_d2 || (d2 == best_pred_d2 && cpid < best_pred_pid) {
                    best_pred_d2 = d2;
                    best_pred_pid = cpid;
                    cue.predator = cand;
                }
            }
            // 它是我的猎物？
            if sp.prey_mask & (1u8 << csp) != 0 {
                if d2 < best_prey_d2 || (d2 == best_prey_d2 && cpid < best_prey_pid) {
                    best_prey_d2 = d2;
                    best_prey_pid = cpid;
                    cue.prey = cand;
                }
            }
            if csp == species_idx {
                same_near = same_near.saturating_add(1);
            }
        });
        cue.same_near = same_near;

        // 食草动物：在 forage_radius 内找得分最高的草格（veg - 距离×15）
        if sp.is_herbivore {
            let r = sp.forage_radius as i32;
            let mut best_score = -1i32;
            let mut bx = 0i16;
            let mut by = 0i16;
            for dy in -r..=r {
                for dx in -r..=r {
                    let dist = dx.abs() + dy.abs();
                    if dist > r {
                        continue;
                    }
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if !self.world.in_bounds(nx, ny) {
                        continue;
                    }
                    let cell = *self.world.cell(nx as i16, ny as i16);
                    if cell.water > 0 || cell.fire() != 0 || cell.veg < 25 {
                        continue;
                    }
                    let score = cell.veg as i32 - dist * 15;
                    if score > best_score {
                        best_score = score;
                        bx = nx as i16;
                        by = ny as i16;
                    }
                }
            }
            if best_score > 0 {
                cue.has_food = true;
                cue.food_x = bx;
                cue.food_y = by;
            }
            c.perception_food_scans += ((2 * r + 1) * (2 * r + 1)) as u32;
        }
        self.ents.cues[slot] = cue;
        c.perception_queries += 1;
        c.perception_candidates += candidates;
    }

    // -----------------------------------------------------------------------
    // 阶段 3：AI（每 tick 需求结算；按 PLANNING 分频做数据驱动效用决策）
    // -----------------------------------------------------------------------
    pub(crate) fn stage_ai(&mut self, tick: u64, c: &mut TickCounters) -> CountBudget {
        let mut budget = CountBudget::new(AI_BUDGET);
        let n = self.ents.len();
        // 3a) 需求：饥饿↑、能量↓、年龄↑、冷却↓、饿死判定（每 tick，所有存活个体）
        let mut needs_deferred = 0u32;
        for slot in 0..n {
            if !self.ents.alive[slot] {
                continue;
            }
            if !budget.take(1) {
                needs_deferred += 1;
                continue;
            }
            c.ai_needs_updated += 1;
            let sp_idx = self.ents.species[slot] as usize;
            let sp = SPECIES[sp_idx];
            let hunger =
                (self.ents.hunger[slot] as u32 + sp.hunger_rate as u32).min(Q12_FULL as u32) as u16;
            self.ents.hunger[slot] = hunger;
            self.ents.energy[slot] = self.ents.energy[slot].saturating_sub(sp.energy_rate);
            self.ents.age[slot] = self.ents.age[slot].saturating_add(1);
            if self.ents.attack_cd[slot] > 0 {
                self.ents.attack_cd[slot] -= 1;
            }
            if self.ents.birth_cd[slot] > 0 {
                self.ents.birth_cd[slot] -= 1;
            }
            if hunger >= Q12_FULL {
                let prev = self.ents.hp[slot];
                self.ents.hp[slot] = prev - 1;
                if self.ents.hp[slot] <= 0 && prev > 0 {
                    self.queue_kill(slot as u32, CAUSE_STARVATION);
                    c.kills_starvation += 1;
                }
            }
        }
        c.ai_deferred += needs_deferred;
        if needs_deferred > 0 {
            return budget; // 预算已耗尽：本 tick 不再决策
        }
        // 3b) 决策：按物种 think 周期（Hash 错峰）
        let seed = self.seed;
        for slot in 0..n {
            if !self.ents.alive[slot] || self.ents.hp[slot] <= 0 {
                continue;
            }
            let sp_idx = self.ents.species[slot] as usize;
            let variant = SPECIES[sp_idx].think_variant;
            if !due_sys(
                SystemId::PLANNING,
                variant,
                tick,
                self.ents.perm_id[slot],
                seed,
            ) {
                continue;
            }
            c.ai_due += 1;
            if !budget.take(1) {
                c.ai_deferred += 1;
                continue;
            }
            c.ai_decisions += 1;
            self.decide_intent(slot, tick, c);
        }
        budget
    }

    fn decide_intent(&mut self, slot: usize, tick: u64, c: &mut TickCounters) {
        let species_idx = self.ents.species[slot] as usize;
        let sp = SPECIES[species_idx];
        let perm_id = self.ents.perm_id[slot];
        let x = self.ents.x[slot];
        let y = self.ents.y[slot];
        let hunger = self.ents.hunger[slot];
        let energy = self.ents.energy[slot];
        let cue = self.ents.cues[slot];

        // 线索有效性检查（可能指向已死/过期目标）
        let mut predator = cue.predator;
        if predator != NONE_U32 {
            let ps = predator as usize;
            let ok = ps < self.ents.len()
                && self.ents.alive[ps]
                && self.ents.hp[ps] > 0
                && (SPECIES[self.ents.species[ps] as usize].prey_mask & (1u8 << species_idx)) != 0;
            if !ok {
                predator = NONE_U32;
            }
        }
        let mut prey = cue.prey;
        if prey != NONE_U32 {
            let ps = prey as usize;
            let ok = ps < self.ents.len()
                && self.ents.alive[ps]
                && self.ents.hp[ps] > 0
                && (sp.prey_mask & (1u8 << self.ents.species[ps])) != 0;
            if !ok {
                prey = NONE_U32;
            }
        }
        let has_food = cue.has_food && {
            let fc = *self.world.cell(cue.food_x, cue.food_y);
            fc.water == 0 && fc.fire() == 0 && fc.veg >= 20
        };
        let job_id = self.ents.job[slot];
        let has_job = job_id > 0
            && (job_id as usize) <= self.jobs.len()
            && self.jobs[job_id as usize - 1].worker == slot as u32
            && self.jobs[job_id as usize - 1].status == JOB_CLAIMED;
        let home = self.ents.home[slot];
        let home_food = self
            .settlement_index(home)
            .map(|i| self.settlements[i].stock_food > 0)
            .unwrap_or(false);

        // 规则求值：全条件满足的规则按效用分取最大；同分取 priority 高者，再取表中靠前者。
        let mut best_score = i32::MIN;
        let mut best_rule: Option<&'static DecisionRule> = None;
        for rule in RULES.iter().filter(|r| r.species == species_idx as u8) {
            if rule.min_hunger > 0 && hunger < rule.min_hunger {
                continue;
            }
            if rule.max_energy > 0 && energy > rule.max_energy {
                continue;
            }
            if rule.need_predator && predator == NONE_U32 {
                continue;
            }
            if rule.need_prey && prey == NONE_U32 {
                continue;
            }
            if rule.need_food_cell && !has_food {
                continue;
            }
            if rule.need_job && !has_job {
                continue;
            }
            if rule.need_home_food && !home_food {
                continue;
            }
            let score = rule.base
                + rule.hunger_w * (hunger as i32) / 64
                + rule.energy_w * ((Q12_FULL - energy) as i32) / 64;
            let better = score > best_score
                || (score == best_score
                    && best_rule
                        .map(|b| rule.priority > b.priority)
                        .unwrap_or(true));
            if better {
                best_score = score;
                best_rule = Some(rule);
            }
        }
        let Some(rule) = best_rule else {
            return;
        };
        let intent = rule.intent;
        let old_intent = self.ents.intent[slot];
        let old_has = self.ents.has_target[slot];

        // 保持既有目标直到完成，避免每 2–3 tick 重掷造成路径请求风暴
        if matches!(intent, Intent::Wander | Intent::Graze) && old_intent == intent as u8 && old_has
        {
            if intent == Intent::Wander {
                return;
            }
            let tx = self.ents.target_x[slot];
            let ty = self.ents.target_y[slot];
            let tc = *self.world.cell(tx, ty);
            if tc.water == 0 && tc.fire() == 0 && tc.veg >= 20 {
                return;
            }
        }

        match intent {
            Intent::None => self.finish_action(slot),
            Intent::Rest => self.begin_action(slot, Intent::Rest, x, y, false, tick, c),
            Intent::Wander => {
                let (cx, cy) = if sp.is_human {
                    match self.settlement_index(home) {
                        Some(si) => (self.settlements[si].x, self.settlements[si].y),
                        None => (x, y),
                    }
                } else {
                    (x, y)
                };
                let mut rng = stream(
                    WorldSeed(self.seed),
                    SystemId::PLANNING,
                    perm_id,
                    Tick(tick),
                    salt::WANDER,
                );
                let mut tx = x;
                let mut ty = y;
                for _ in 0..8 {
                    let dx = rng.below(11) as i32 - 5;
                    let dy = rng.below(11) as i32 - 5;
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nx = cx as i32 + dx;
                    let ny = cy as i32 + dy;
                    if self.world.in_bounds(nx, ny) && self.world.is_land(nx as i16, ny as i16) {
                        tx = nx as i16;
                        ty = ny as i16;
                        break;
                    }
                }
                self.begin_action(slot, Intent::Wander, tx, ty, true, tick, c);
            }
            Intent::Graze => {
                if has_food {
                    self.begin_action(slot, Intent::Graze, cue.food_x, cue.food_y, true, tick, c);
                } else {
                    self.finish_action(slot);
                }
            }
            Intent::Flee => {
                let target = if predator != NONE_U32 {
                    self.flee_target(slot, predator as usize, tick)
                } else {
                    (x, y)
                };
                self.begin_action(slot, Intent::Flee, target.0, target.1, true, tick, c);
            }
            Intent::Hunt => {
                if prey != NONE_U32 {
                    let p = prey as usize;
                    let (px, py) = (self.ents.x[p], self.ents.y[p]);
                    self.begin_action(slot, Intent::Hunt, px, py, true, tick, c);
                } else {
                    self.finish_action(slot);
                }
            }
            Intent::EatStock => {
                if let Some(si) = self.settlement_index(home) {
                    let (sx, sy) = (self.settlements[si].x, self.settlements[si].y);
                    self.begin_action(slot, Intent::EatStock, sx, sy, true, tick, c);
                } else {
                    self.finish_action(slot);
                }
            }
            Intent::Work => {
                let j = self.jobs[job_id as usize - 1];
                self.begin_action(slot, Intent::Work, j.x, j.y, true, tick, c);
            }
        }
    }

    fn flee_target(&self, slot: usize, pred: usize, tick: u64) -> (i16, i16) {
        let x = self.ents.x[slot];
        let y = self.ents.y[slot];
        let px = self.ents.x[pred];
        let py = self.ents.y[pred];
        let mut dx = (x as i32 - px as i32).signum();
        let dy = (y as i32 - py as i32).signum();
        if dx == 0 && dy == 0 {
            dx = 1;
        }
        let dirs: [(i32, i32); 8] = [
            (dx, dy),
            (dx, 0),
            (0, dy),
            (-dy, dx),
            (dy, -dx),
            (dx, -dy),
            (-dx, dy),
            (-dx, -dy),
        ];
        for &len in &[7i32, 5, 3, 2, 1] {
            for &(ux, uy) in &dirs {
                if ux == 0 && uy == 0 {
                    continue;
                }
                let nx = x as i32 + ux * len;
                let ny = y as i32 + uy * len;
                if self.world.in_bounds(nx, ny) && self.world.is_land(nx as i16, ny as i16) {
                    return (nx as i16, ny as i16);
                }
            }
        }
        let mut rng = stream(
            WorldSeed(self.seed),
            SystemId::PLANNING,
            self.ents.perm_id[slot],
            Tick(tick),
            salt::FLEE,
        );
        for _ in 0..8 {
            let ux = rng.below(3) as i32 - 1;
            let uy = rng.below(3) as i32 - 1;
            if ux == 0 && uy == 0 {
                continue;
            }
            let nx = x as i32 + ux * 3;
            let ny = y as i32 + uy * 3;
            if self.world.in_bounds(nx, ny) && self.world.is_land(nx as i16, ny as i16) {
                return (nx as i16, ny as i16);
            }
        }
        (x, y)
    }

    /// 设置意图与目标；若意图/目标未变则保留已有路径或等待中的请求。
    pub(crate) fn begin_action(
        &mut self,
        slot: usize,
        intent: Intent,
        tx: i16,
        ty: i16,
        has_target: bool,
        tick: u64,
        c: &mut TickCounters,
    ) {
        let old_intent = self.ents.intent[slot];
        let old_has = self.ents.has_target[slot];
        let old_tx = self.ents.target_x[slot];
        let old_ty = self.ents.target_y[slot];
        if old_intent == intent as u8
            && old_has == has_target
            && (!has_target || (old_tx == tx && old_ty == ty))
        {
            return;
        }
        self.ents.intent[slot] = intent as u8;
        self.ents.has_target[slot] = has_target;
        self.ents.target_x[slot] = tx;
        self.ents.target_y[slot] = ty;
        self.ents.path_token[slot] = self.ents.path_token[slot].wrapping_add(1);
        self.ents.path_wait[slot] = 0;
        self.ents.path_idx[slot] = 0;
        self.ents.paths[slot].clear();
        if has_target {
            let x = self.ents.x[slot];
            let y = self.ents.y[slot];
            let dist = (x as i32 - tx as i32).abs() + (y as i32 - ty as i32).abs();
            if dist > 1 {
                let token = self.ents.path_token[slot];
                self.enqueue_path(slot, token, tx, ty, intent.priority(), tick, c);
            }
        }
    }

    fn enqueue_path(
        &mut self,
        slot: usize,
        token: u32,
        tx: i16,
        ty: i16,
        priority: u8,
        tick: u64,
        c: &mut TickCounters,
    ) {
        let start = self.world.cell_key(self.ents.x[slot], self.ents.y[slot]);
        let goal = self.world.cell_key(tx, ty);
        let req = crate::path::PathRequest {
            id: 0,
            slot: slot as u32,
            token,
            start,
            goal,
            priority,
            issue_tick: tick,
        };
        match self.queue.push(req) {
            Some(id) => {
                self.ents.path_wait[slot] = id;
                c.path_enqueued += 1;
            }
            None => {
                self.ents.path_wait[slot] = 0;
                c.path_dropped_full += 1;
            }
        }
    }
}
