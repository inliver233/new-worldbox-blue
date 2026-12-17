//! 自然灾害 FSM（R-WX §3 / R0 C-02/SYS-0016）：
//! - 稀疏 `Hazard` 列表（按 HazardId 升序，活跃 ≤ `MAX_HAZARDS=32`，超限 `Refused(TooManyHazards)`）。
//! - 状态机：`Pending → Warning → Active → Waning → Recover → Done`（另 `Cancelled`）；阶段时长在 spawn 时确定。
//! - 5 类参数化实现（R-WX §3.2–3.6 简化）：
//!   * `Wildfire`（原型扩展枚举：R-WX 将野火归 04 `Burns` 增量；此处以灾害 FSM 简化驱动，写 tile.moist + 生成 Ember 元素）
//!   * `Flood`（稀疏 `flood: BTreeMap<u32, FloodCell>`，Active 扩张 / Waning 退水 / Done 清理）
//!   * `Volcano`（Active 喷发写 Lava 元素 + `lava: BTreeMap<u32, LavaCell>`；Waning 冷却）
//!   * `Earthquake`（瞬时：Active 1 tick 批处理 + 生成少量 Gravel + edit revision）
//!   * `Tornado`（每 8 tick 沿 8 方位路径移动，核心区扰动元素/湿度）
//! - 每 tick 共享格预算 `HAZARD_BUDGET_CELLS_PER_TICK=4096`；不足记 `budget_exceeded`（不静默丢）。
//! - 其余 9 种 `HazardKind` 枚举占位（可 spawn，但无效果，仅走 FSM）。

use crate::elem::{ElemLayer, K_EMBER, K_GRAVEL, K_LAVA};
use crate::rng::{hash, Fnv1a64, SYS_HAZARD};
use crate::tiles::TileLayer;
use std::collections::BTreeMap;

pub const MAX_HAZARDS: usize = 32;
pub const HAZARD_BUDGET_CELLS_PER_TICK: u32 = 4096;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HazardKind {
    Earthquake = 0,
    Tsunami,
    Flood,
    Volcano,
    Tornado,
    Hurricane,
    Meteor,
    Plague,
    Locust,
    Avalanche,
    Landslide,
    Drought,
    Blight,
    /// 原型扩展（非 R-WX 13 种 `HazardKind`）：野火以 FSM 简化驱动（R-WX §3.2 把野火归 04 Burns）
    Wildfire,
}

pub const HAZARD_KINDS: usize = 14;

pub static IMPLEMENTED_KINDS: [HazardKind; 5] = [
    HazardKind::Wildfire,
    HazardKind::Flood,
    HazardKind::Volcano,
    HazardKind::Earthquake,
    HazardKind::Tornado,
];

impl HazardKind {
    pub fn name(self) -> &'static str {
        match self {
            HazardKind::Earthquake => "Earthquake",
            HazardKind::Tsunami => "Tsunami",
            HazardKind::Flood => "Flood",
            HazardKind::Volcano => "Volcano",
            HazardKind::Tornado => "Tornado",
            HazardKind::Hurricane => "Hurricane",
            HazardKind::Meteor => "Meteor",
            HazardKind::Plague => "Plague",
            HazardKind::Locust => "Locust",
            HazardKind::Avalanche => "Avalanche",
            HazardKind::Landslide => "Landslide",
            HazardKind::Drought => "Drought",
            HazardKind::Blight => "Blight",
            HazardKind::Wildfire => "Wildfire",
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HazardPhase {
    Pending = 0,
    Warning,
    Active,
    Waning,
    Recover,
    Done,
    Cancelled,
}

impl HazardPhase {
    pub fn name(self) -> &'static str {
        match self {
            HazardPhase::Pending => "Pending",
            HazardPhase::Warning => "Warning",
            HazardPhase::Active => "Active",
            HazardPhase::Waning => "Waning",
            HazardPhase::Recover => "Recover",
            HazardPhase::Done => "Done",
            HazardPhase::Cancelled => "Cancelled",
        }
    }
    pub fn order(self) -> u8 {
        self as u8
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RefuseReason {
    TooManyHazards,
    OutOfBounds,
}

#[derive(Clone, Copy, Debug)]
pub struct FloodCell {
    pub depth: u8,
    pub ttl: u16,
    pub owner: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct LavaCell {
    pub heat: u8,
    pub owner: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct Hazard {
    pub id: u64,
    pub kind: HazardKind,
    pub phase: HazardPhase,
    pub cell: (i32, i32),
    pub radius: u16,
    pub age: u32,
    pub seq: u32,
    pub strength: u16,
    pub salt: u32,
    pub origin: u8,
    pub phase_left: u32,
    pub pending_ticks: u32,
    pub warn_ticks: u32,
    pub active_ticks: u32,
    pub waning_ticks: u32,
    pub recover_ticks: u32,
    pub work_per_tick: u32,
    pub vx: i16,
    pub vy: i16,
    pub affected: u32,
}

impl Hazard {
    /// 推进 1 tick；返回 `true` 表示进入 Done（应从 list 移除）。
    pub fn advance(&mut self) -> bool {
        if matches!(self.phase, HazardPhase::Done | HazardPhase::Cancelled) {
            return true;
        }
        if self.phase_left > 0 {
            self.phase_left -= 1;
        }
        while self.phase_left == 0 {
            match self.phase {
                HazardPhase::Pending => {
                    self.phase = HazardPhase::Warning;
                    self.phase_left = self.warn_ticks;
                }
                HazardPhase::Warning => {
                    self.phase = HazardPhase::Active;
                    self.phase_left = self.active_ticks;
                    self.seq = 0;
                }
                HazardPhase::Active => {
                    self.phase = HazardPhase::Waning;
                    self.phase_left = self.waning_ticks;
                }
                HazardPhase::Waning => {
                    self.phase = HazardPhase::Recover;
                    self.phase_left = self.recover_ticks;
                }
                HazardPhase::Recover => {
                    self.phase = HazardPhase::Done;
                    return true;
                }
                HazardPhase::Done | HazardPhase::Cancelled => return true,
            }
        }
        false
    }
}

/// 每类默认阶段时长（tick）与每 tick 工作格数（R-WX §3 / §7.1 简化参数）。
pub fn default_params(kind: HazardKind) -> (u32, u32, u32, u32, u32, u32) {
    // (pending, warn, active, waning, recover, work_per_tick)
    match kind {
        HazardKind::Wildfire => (2, 4, 60, 10, 6, 384),
        HazardKind::Flood => (2, 6, 80, 20, 10, 384),
        HazardKind::Volcano => (4, 8, 60, 20, 10, 192),
        HazardKind::Earthquake => (1, 1, 1, 1, 6, 2048),
        HazardKind::Tornado => (2, 6, 80, 10, 6, 256),
        _ => (1, 4, 20, 5, 5, 128),
    }
}

static TORNADO_DIRS: [(i16, i16); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

#[derive(Clone, Copy, Debug, Default)]
pub struct HazardTickStats {
    pub in_flight: u32,
    pub in_active: u32,
    pub in_waning: u32,
    pub cells_processed: u32,
    pub budget_exceeded: u32,
    pub ended: u32,
    pub edit_bumps: u32,
}

pub struct HazardSim {
    pub seed: u64,
    pub w: u32,
    pub h: u32,
    pub list: Vec<Hazard>,
    pub next_id: u64,
    pub flood: BTreeMap<u32, FloodCell>,
    pub lava: BTreeMap<u32, LavaCell>,
    pub refused: u64,
    pub ended: u64,
    pub facts_ended: u64,
    pub budget_exceeded: u64,
    pub cells_processed_total: u64,
    pub elems_spawned: u64,
    scratch_keys: Vec<u32>,
}

impl HazardSim {
    pub fn new(seed: u64, w: u32, h: u32) -> Self {
        Self {
            seed,
            w,
            h,
            list: Vec::new(),
            next_id: 1,
            flood: BTreeMap::new(),
            lava: BTreeMap::new(),
            refused: 0,
            ended: 0,
            facts_ended: 0,
            budget_exceeded: 0,
            cells_processed_total: 0,
            elems_spawned: 0,
            scratch_keys: Vec::new(),
        }
    }

    pub fn spawn(
        &mut self,
        kind: HazardKind,
        x: i32,
        y: i32,
        radius: u16,
        strength: u16,
        tick: u64,
    ) -> Result<u64, RefuseReason> {
        self.spawn_with_active(kind, x, y, radius, strength, tick, None)
    }

    /// `active_override`: `Some(n)` 覆盖 Active 时长（基准用于保持持续活跃）。
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_with_active(
        &mut self,
        kind: HazardKind,
        x: i32,
        y: i32,
        radius: u16,
        strength: u16,
        tick: u64,
        active_override: Option<u32>,
    ) -> Result<u64, RefuseReason> {
        if x < 0 || y < 0 || x as u32 >= self.w || y as u32 >= self.h {
            return Err(RefuseReason::OutOfBounds);
        }
        if self.list.len() >= MAX_HAZARDS {
            self.refused += 1;
            return Err(RefuseReason::TooManyHazards);
        }
        let (pending, warn, active, waning, recover, work) = default_params(kind);
        let active = active_override.unwrap_or(active);
        let id = self.next_id;
        self.next_id += 1;
        let salt = (hash(self.seed, SYS_HAZARD, id, tick, 5) & 0xffff_ffff) as u32;
        let (vx, vy) = if kind == HazardKind::Tornado {
            TORNADO_DIRS[(salt & 7) as usize]
        } else {
            (0, 0)
        };
        self.list.push(Hazard {
            id,
            kind,
            phase: HazardPhase::Pending,
            cell: (x, y),
            radius: radius.max(1),
            age: 0,
            seq: 0,
            strength: strength.min(1000),
            salt,
            origin: 0,
            phase_left: pending,
            pending_ticks: pending,
            warn_ticks: warn,
            active_ticks: active,
            waning_ticks: waning,
            recover_ticks: recover,
            work_per_tick: work,
            vx,
            vy,
            affected: 0,
        });
        Ok(id)
    }

    /// 取消（神力/天气提前终止）。
    pub fn cancel(&mut self, id: u64) -> bool {
        if let Some(h) = self.list.iter_mut().find(|h| h.id == id) {
            h.phase = HazardPhase::Cancelled;
            true
        } else {
            false
        }
    }

    pub fn tick(&mut self, tick: u64, tiles: &mut TileLayer, elems: &mut ElemLayer) -> HazardTickStats {
        let mut stats = HazardTickStats::default();
        let mut budget = HAZARD_BUDGET_CELLS_PER_TICK;
        let mut i = 0;
        while i < self.list.len() {
            let done = {
                let h = &mut self.list[i];
                h.age = h.age.saturating_add(1);
                h.advance()
            };
            if done {
                let id = self.list[i].id;
                self.cleanup_owned(id);
                self.list.remove(i);
                self.ended += 1;
                self.facts_ended += 1;
                stats.ended += 1;
                continue;
            }
            // 龙卷风路径：每 8 tick 沿预生成 8 方位方向走 1 格（R-WX §3.6）
            if self.list[i].kind == HazardKind::Tornado
                && self.list[i].phase == HazardPhase::Active
                && tick % 8 == 0
            {
                let wmax = self.w as i32 - 1;
                let hmax = self.h as i32 - 1;
                let h = &mut self.list[i];
                h.cell.0 = (h.cell.0 + h.vx as i32).clamp(0, wmax);
                h.cell.1 = (h.cell.1 + h.vy as i32).clamp(0, hmax);
            }
            let h = self.list[i];
            stats.in_flight += 1;
            match h.phase {
                HazardPhase::Active => {
                    stats.in_active += 1;
                    let want = h.work_per_tick;
                    let take = want.min(budget);
                    budget -= take;
                    if take < want {
                        self.budget_exceeded += 1;
                        stats.budget_exceeded += 1;
                    }
                    if take > 0 {
                        let processed = self.apply_effect(&h, h.phase, take, tick, tiles, elems, &mut stats);
                        stats.cells_processed += processed;
                        self.cells_processed_total += processed as u64;
                        if let Some(hh) = self.list.iter_mut().find(|q| q.id == h.id) {
                            hh.affected = hh.affected.saturating_add(processed);
                        }
                    }
                }
                HazardPhase::Waning => {
                    stats.in_waning += 1;
                    // Waning 仅对需要退水/冷却/余波的类别施加效果（Earthquake 为瞬时）
                    if matches!(
                        h.kind,
                        HazardKind::Flood | HazardKind::Volcano | HazardKind::Wildfire | HazardKind::Tornado
                    ) {
                        let want = h.work_per_tick;
                        let take = want.min(budget);
                        budget -= take;
                        if take < want {
                            self.budget_exceeded += 1;
                            stats.budget_exceeded += 1;
                        }
                        if take > 0 {
                            let processed = self.apply_effect(&h, h.phase, take, tick, tiles, elems, &mut stats);
                            stats.cells_processed += processed;
                            self.cells_processed_total += processed as u64;
                        }
                    }
                }
                _ => {}
            }
            i += 1;
        }
        stats
    }

    fn sample_in_circle(&self, h: &Hazard, i: u32, tick: u64, salt: u64) -> Option<(u32, u32)> {
        let r = h.radius as i32;
        let span = (2 * r + 1) as u64;
        let h1 = hash(self.seed, SYS_HAZARD, h.id, tick, salt.wrapping_add(i as u64 * 2));
        let h2 = hash(self.seed, SYS_HAZARD, h.id, tick, salt.wrapping_add(i as u64 * 2 + 1));
        let dx = (h1 % span) as i32 - r;
        let dy = (h2 % span) as i32 - r;
        if dx * dx + dy * dy > r * r {
            return None;
        }
        let x = (h.cell.0 + dx).clamp(0, self.w as i32 - 1) as u32;
        let y = (h.cell.1 + dy).clamp(0, self.h as i32 - 1) as u32;
        Some((x, y))
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_effect(
        &mut self,
        h: &Hazard,
        phase: HazardPhase,
        take: u32,
        tick: u64,
        tiles: &mut TileLayer,
        elems: &mut ElemLayer,
        stats: &mut HazardTickStats,
    ) -> u32 {
        let mut processed = 0u32;
        match h.kind {
            HazardKind::Wildfire => {
                for i in 0..take {
                    if let Some((x, y)) = self.sample_in_circle(h, i, tick, 0x100) {
                        let ti = tiles.idx(x, y);
                        if tiles.moist[ti] > 0 {
                            tiles.moist[ti] = tiles.moist[ti].saturating_sub(8);
                        }
                        if phase == HazardPhase::Active {
                            let hh = hash(self.seed, SYS_HAZARD, h.id, tick, 0x200 + i as u64);
                            if (hh & 3) == 0 && elems.get(x, y) == 0 {
                                elems.place(x, y, K_EMBER);
                                self.elems_spawned += 1;
                            }
                        }
                        processed += 1;
                    }
                }
            }
            HazardKind::Flood => {
                if phase == HazardPhase::Active {
                    for i in 0..take {
                        if let Some((x, y)) = self.sample_in_circle(h, i, tick, 0x300) {
                            let key = y * self.w + x;
                            if !self.flood.contains_key(&key) {
                                let hh = hash(self.seed, SYS_HAZARD, h.id, tick, 0x380 + i as u64);
                                self.flood.insert(
                                    key,
                                    FloodCell {
                                        depth: 8 + (hh % 16) as u8,
                                        ttl: 40,
                                        owner: h.id,
                                    },
                                );
                            }
                            let ti = tiles.idx(x, y);
                            tiles.moist[ti] = tiles.moist[ti].saturating_add(4);
                            processed += 1;
                        }
                    }
                } else {
                    // Waning：按 key 升序退水
                    self.scratch_keys.clear();
                    for (&k, v) in self.flood.iter() {
                        if v.owner == h.id {
                            self.scratch_keys.push(k);
                            if self.scratch_keys.len() as u32 >= take {
                                break;
                            }
                        }
                    }
                    for &k in &self.scratch_keys {
                        if self.flood.remove(&k).is_some() {
                            processed += 1;
                        }
                    }
                }
            }
            HazardKind::Volcano => {
                if phase == HazardPhase::Active {
                    let rr = (h.radius as i32 / 3).max(2);
                    let span = (2 * rr + 1) as u64;
                    for i in 0..take {
                        let h1 = hash(self.seed, SYS_HAZARD, h.id, tick, 0x400 + i as u64 * 2);
                        let h2 = hash(self.seed, SYS_HAZARD, h.id, tick, 0x400 + i as u64 * 2 + 1);
                        let dx = (h1 % span) as i32 - rr;
                        let dy = (h2 % span) as i32 - rr;
                        if dx * dx + dy * dy > rr * rr {
                            continue;
                        }
                        let x = (h.cell.0 + dx).clamp(0, self.w as i32 - 1) as u32;
                        let y = (h.cell.1 + dy).clamp(0, self.h as i32 - 1) as u32;
                        if elems.get(x, y) == 0 {
                            elems.place(x, y, K_LAVA);
                            self.elems_spawned += 1;
                            self.lava.insert(y * self.w + x, LavaCell { heat: 255, owner: h.id });
                        }
                        processed += 1;
                    }
                } else {
                    // Waning：熔岩冷却
                    self.scratch_keys.clear();
                    for (&k, v) in self.lava.iter() {
                        if v.owner == h.id {
                            self.scratch_keys.push(k);
                            if self.scratch_keys.len() as u32 >= take {
                                break;
                            }
                        }
                    }
                    for &k in &self.scratch_keys {
                        let remove = match self.lava.get_mut(&k) {
                            Some(v) => {
                                if v.heat <= 16 {
                                    true
                                } else {
                                    v.heat -= 16;
                                    false
                                }
                            }
                            None => false,
                        };
                        if remove {
                            self.lava.remove(&k);
                        }
                        processed += 1;
                    }
                }
            }
            HazardKind::Tornado => {
                for i in 0..take {
                    if let Some((x, y)) = self.sample_in_circle(h, i, tick, 0x500) {
                        let ti = tiles.idx(x, y);
                        tiles.moist[ti] = tiles.moist[ti].saturating_sub(1);
                        if phase == HazardPhase::Active && elems.get(x, y) != 0 {
                            let hh = hash(self.seed, SYS_HAZARD, h.id, tick, 0x580 + i as u64);
                            let ox = (hh % 9) as i32 - 4;
                            let oy = ((hh >> 8) % 9) as i32 - 4;
                            let nx = (x as i32 + ox).clamp(0, self.w as i32 - 1) as u32;
                            let ny = (y as i32 + oy).clamp(0, self.h as i32 - 1) as u32;
                            if (nx != x || ny != y) && elems.move_elem(x, y, nx, ny) {
                                self.elems_spawned += 0; // 仅搬运，不新增
                            }
                        }
                        processed += 1;
                    }
                }
            }
            HazardKind::Earthquake => {
                for i in 0..take {
                    if let Some((x, y)) = self.sample_in_circle(h, i, tick, 0x600) {
                        let hh = hash(self.seed, SYS_HAZARD, h.id, tick, 0x680 + i as u64);
                        if (hh & 63) == 0 && elems.get(x, y) == 0 {
                            elems.place(x, y, K_GRAVEL);
                            self.elems_spawned += 1;
                        }
                        processed += 1;
                    }
                }
                stats.edit_bumps += 1;
            }
            _ => {
                processed = take;
            }
        }
        processed
    }

    fn cleanup_owned(&mut self, id: u64) {
        self.scratch_keys.clear();
        for (&k, v) in self.flood.iter() {
            if v.owner == id {
                self.scratch_keys.push(k);
            }
        }
        for &k in &self.scratch_keys {
            self.flood.remove(&k);
        }
        self.scratch_keys.clear();
        for (&k, v) in self.lava.iter() {
            if v.owner == id {
                self.scratch_keys.push(k);
            }
        }
        for &k in &self.scratch_keys {
            self.lava.remove(&k);
        }
    }

    pub fn hash_into(&self, h: &mut Fnv1a64) {
        h.write_u64(self.next_id);
        h.write_u32(self.list.len() as u32);
        for q in &self.list {
            h.write_u64(q.id);
            h.write_u8(q.kind as u8);
            h.write_u8(q.phase as u8);
            h.write_i32(q.cell.0);
            h.write_i32(q.cell.1);
            h.write_u16(q.radius);
            h.write_u32(q.age);
            h.write_u32(q.seq);
            h.write_u16(q.strength);
            h.write_u32(q.salt);
            h.write_u32(q.phase_left);
            h.write_i16(q.vx);
            h.write_i16(q.vy);
            h.write_u32(q.affected);
        }
        h.write_u32(self.flood.len() as u32);
        for (&k, v) in self.flood.iter() {
            h.write_u32(k);
            h.write_u8(v.depth);
            h.write_u16(v.ttl);
            h.write_u64(v.owner);
        }
        h.write_u32(self.lava.len() as u32);
        for (&k, v) in self.lava.iter() {
            h.write_u32(k);
            h.write_u8(v.heat);
            h.write_u64(v.owner);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small_world() -> (TileLayer, ElemLayer) {
        (TileLayer::new(11, 256, 256), ElemLayer::new(256, 256))
    }

    #[test]
    fn fsm_traverses_all_phases_in_order() {
        let (mut tiles, mut elems) = small_world();
        let mut hs = HazardSim::new(7, 256, 256);
        let id = hs.spawn(HazardKind::Flood, 128, 128, 20, 800, 0).unwrap();
        assert_eq!(id, 1);
        let mut seen: Vec<HazardPhase> = Vec::new();
        for t in 0..200u64 {
            let _ = hs.tick(t, &mut tiles, &mut elems);
            if let Some(h) = hs.list.iter().find(|q| q.id == id) {
                if seen.last() != Some(&h.phase) {
                    seen.push(h.phase);
                }
            } else {
                break;
            }
        }
        // 记录到的阶段序列应为 Pending, Warning, Active, Waning, Recover（Done 后移除）
        assert_eq!(
            seen,
            vec![
                HazardPhase::Pending,
                HazardPhase::Warning,
                HazardPhase::Active,
                HazardPhase::Waning,
                HazardPhase::Recover
            ]
        );
        assert!(hs.list.is_empty());
        assert_eq!(hs.ended, 1);
        assert_eq!(hs.facts_ended, 1);
        // 有序性
        assert!(seen.windows(2).all(|w| w[0].order() < w[1].order()));
    }

    #[test]
    fn all_five_kinds_reach_done() {
        for kind in IMPLEMENTED_KINDS {
            let (mut tiles, mut elems) = small_world();
            let mut hs = HazardSim::new(3, 256, 256);
            hs.spawn(kind, 128, 128, 24, 800, 0).unwrap();
            for t in 0..400u64 {
                let _ = hs.tick(t, &mut tiles, &mut elems);
                if hs.list.is_empty() {
                    break;
                }
            }
            assert!(hs.list.is_empty(), "{} should finish", kind.name());
            assert_eq!(hs.ended, 1);
            assert_eq!(hs.facts_ended, 1);
            assert!(hs.flood.is_empty(), "{} left flood cells", kind.name());
            assert!(hs.lava.is_empty(), "{} left lava cells", kind.name());
        }
    }

    #[test]
    fn cap_32_and_refuse() {
        let mut hs = HazardSim::new(1, 1024, 1024);
        for i in 0..40 {
            let r = hs.spawn(HazardKind::Flood, 10 + i, 10, 8, 500, 0);
            if (i as usize) < MAX_HAZARDS {
                assert!(r.is_ok());
            } else {
                assert_eq!(r, Err(RefuseReason::TooManyHazards));
            }
        }
        assert_eq!(hs.list.len(), 32);
        assert_eq!(hs.refused, 8);
    }

    #[test]
    fn budget_caps_cells_per_tick() {
        let (mut tiles, mut elems) = small_world();
        let mut hs = HazardSim::new(1, 256, 256);
        for i in 0..20 {
            let kind = IMPLEMENTED_KINDS[i % 5];
            hs.spawn_with_active(kind, 30 + (i as i32) * 10, 128, 24, 900, 0, Some(100_000)).unwrap();
        }
        let mut max_cells = 0u32;
        for t in 0..30u64 {
            let st = hs.tick(t, &mut tiles, &mut elems);
            max_cells = max_cells.max(st.cells_processed);
        }
        assert!(max_cells <= HAZARD_BUDGET_CELLS_PER_TICK, "processed {} > budget", max_cells);
        assert!(hs.budget_exceeded > 0, "20 hazards should exceed the shared budget");
    }

    #[test]
    fn wildfire_spawns_embers_and_dries_moist() {
        let (mut tiles, mut elems) = small_world();
        let before: u32 = tiles.moist.iter().map(|&m| m as u32).sum();
        let mut hs = HazardSim::new(5, 256, 256);
        hs.spawn_with_active(HazardKind::Wildfire, 128, 128, 40, 900, 0, Some(50)).unwrap();
        for t in 0..20u64 {
            let _ = hs.tick(t, &mut tiles, &mut elems);
        }
        let after: u32 = tiles.moist.iter().map(|&m| m as u32).sum();
        assert!(after < before, "wildfire should dry moist: {} -> {}", before, after);
        assert!(elems.count_kind(K_EMBER) > 0, "wildfire should spawn Ember elements");
        assert!(hs.elems_spawned > 0);
    }

    #[test]
    fn flood_fills_and_drains() {
        let (mut tiles, mut elems) = small_world();
        let mut hs = HazardSim::new(5, 256, 256);
        hs.spawn(HazardKind::Flood, 128, 128, 30, 900, 0).unwrap();
        let mut peak = 0usize;
        for t in 0..200u64 {
            let _ = hs.tick(t, &mut tiles, &mut elems);
            peak = peak.max(hs.flood.len());
        }
        assert!(peak > 0, "flood should fill cells while Active");
        assert!(hs.flood.is_empty(), "flood must drain to empty after Done");
        assert!(hs.list.is_empty());
    }

    #[test]
    fn volcano_spawns_lava_then_cools_to_empty() {
        let (mut tiles, mut elems) = small_world();
        let mut hs = HazardSim::new(5, 256, 256);
        hs.spawn(HazardKind::Volcano, 128, 128, 30, 900, 0).unwrap();
        let mut peak_lava = 0usize;
        let mut peak_elems = 0u32;
        for t in 0..200u64 {
            let _ = hs.tick(t, &mut tiles, &mut elems);
            peak_lava = peak_lava.max(hs.lava.len());
            peak_elems = peak_elems.max(elems.count_nonempty());
        }
        assert!(peak_lava > 0, "volcano should emit lava");
        assert!(peak_elems > 0, "volcano should place Lava elements");
        assert!(hs.lava.is_empty(), "lava map must be cleaned after Done");
        assert!(hs.list.is_empty());
    }

    #[test]
    fn earthquake_is_instant_and_bumps_edit() {
        let (mut tiles, mut elems) = small_world();
        let mut hs = HazardSim::new(5, 256, 256);
        hs.spawn(HazardKind::Earthquake, 128, 128, 40, 1000, 0).unwrap();
        let mut active_ticks = 0u32;
        let mut bumps = 0u32;
        for t in 0..30u64 {
            let st = hs.tick(t, &mut tiles, &mut elems);
            if st.in_active > 0 {
                active_ticks += 1;
            }
            bumps += st.edit_bumps;
        }
        assert_eq!(active_ticks, 1, "earthquake Active lasts exactly 1 tick");
        assert_eq!(bumps, 1);
        assert!(hs.list.is_empty());
    }

    #[test]
    fn tornado_moves_along_path() {
        let (mut tiles, mut elems) = small_world();
        let mut hs = HazardSim::new(9, 256, 256);
        hs.spawn_with_active(HazardKind::Tornado, 128, 128, 20, 800, 0, Some(1000)).unwrap();
        let mut first_active_pos = None;
        for t in 0..40u64 {
            let _ = hs.tick(t, &mut tiles, &mut elems);
            if let Some(h) = hs.list.first() {
                if h.phase == HazardPhase::Active && first_active_pos.is_none() {
                    first_active_pos = Some(h.cell);
                }
            }
        }
        let h = hs.list.first().expect("tornado still active");
        assert_ne!(Some(h.cell), first_active_pos, "tornado should move every 8 ticks");
        assert!(h.cell.0 >= 0 && h.cell.0 < 256 && h.cell.1 >= 0 && h.cell.1 < 256);
    }

    #[test]
    fn cancel_removes_hazard_next_tick() {
        let (mut tiles, mut elems) = small_world();
        let mut hs = HazardSim::new(9, 256, 256);
        let id = hs.spawn(HazardKind::Flood, 128, 128, 20, 500, 0).unwrap();
        assert!(hs.cancel(id));
        let _ = hs.tick(0, &mut tiles, &mut elems);
        assert!(hs.list.is_empty());
    }
}
