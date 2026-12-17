//! 整步编排（固定阶段顺序）+ 状态哈希。
//!
//! 阶段顺序（每 tick 固定，对应 R0 C-02/STAGE-02 的 2a → 2b）：
//!   1) 天气（2a）：全局态 → 天气体老化/平流(每 8 tick) → 覆盖块格效果(错相 10 tick)
//!   2) 灾害（2a）：稀疏 Hazard FSM → 5 类效果（共享 4096 格/tick 预算）
//!   3) 网格物理（2b）：活跃块集合 → 粗格空气/热场 → 相变/热传导/反应 → 元素 update → 移动 → 桥接桩 → 空块回收
//!   4) tick += 1
//! 天气风向/风速写入粗格场背景风与环境温度（供下一 tick 2b 使用）。

use crate::elem::{ElemLayer, ElemTickStats, ElemTimings};
use crate::field::CoarseField;
use crate::hazard::{HazardSim, HazardTickStats};
use crate::rng::Fnv1a64;
use crate::tiles::TileLayer;
use crate::weather::{WeatherSim, WeatherTimings, WIND_LUT};
use std::time::Instant;

#[derive(Clone, Copy, Debug, Default)]
pub struct StepTimings {
    pub total_ms: f64,
    pub weather_ms: f64,
    pub hazard_ms: f64,
    pub field_ms: f64,
    pub transition_ms: f64,
    pub update_ms: f64,
    pub move_ms: f64,
    pub bridge_ms: f64,
    pub wx_global_ms: f64,
    pub wx_advect_ms: f64,
    pub wx_effect_ms: f64,
}

impl StepTimings {
    /// 2b 网格物理合计（元素 + 粗格场）。
    #[inline]
    pub fn grid_ms(&self) -> f64 {
        self.field_ms + self.transition_ms + self.update_ms + self.move_ms + self.bridge_ms
    }
}

pub struct Sim {
    pub seed: u64,
    pub tick: u64,
    pub w: u32,
    pub h: u32,
    pub tiles: TileLayer,
    pub elems: ElemLayer,
    pub field: CoarseField,
    pub weather: WeatherSim,
    pub hazards: HazardSim,
    pub edit_revision: u64,
    pub last_elems: ElemTickStats,
    pub last_hazard: HazardTickStats,
}

impl Sim {
    pub fn new(seed: u64, w: u32, h: u32) -> Self {
        Self {
            seed,
            tick: 0,
            w,
            h,
            tiles: TileLayer::new(seed, w, h),
            elems: ElemLayer::new(w, h),
            field: CoarseField::new(w, h),
            weather: WeatherSim::new(seed, w, h),
            hazards: HazardSim::new(seed, w, h),
            edit_revision: 0,
            last_elems: ElemTickStats::default(),
            last_hazard: HazardTickStats::default(),
        }
    }

    /// 无计时整步。
    pub fn step(&mut self) {
        let _ = self.step_impl(false);
    }

    /// 带分项计时的整步（每 tick 约 8 次 `Instant::now`，仅基准用）。
    pub fn step_timed(&mut self) -> StepTimings {
        self.step_impl(true)
    }

    fn step_impl(&mut self, timed: bool) -> StepTimings {
        let mut st = StepTimings::default();
        let t_all = if timed { Some(Instant::now()) } else { None };
        let tick = self.tick;

        // ---- 1) 天气（2a）----
        let t0 = if timed { Some(Instant::now()) } else { None };
        let mut wt = WeatherTimings::default();
        self.weather.tick(tick, &mut self.tiles, &self.elems.snapshot, if timed { Some(&mut wt) } else { None });
        if let (Some(t0v), true) = (t0, timed) {
            st.weather_ms = t0v.elapsed().as_secs_f64() * 1e3;
            st.wx_global_ms = wt.global_ms;
            st.wx_advect_ms = wt.advect_ms;
            st.wx_effect_ms = wt.effect_ms;
        }

        // 天气 → 粗格场背景风 / 环境温度（供本 tick 2b 读取）
        let dir16 = ((self.weather.state.wind_dir_deg as usize * 16) / 360) & 15;
        let (lx, ly) = WIND_LUT[dir16];
        let mps = self.weather.state.wind_mps as i32;
        self.field.bg_vx = ((lx as i32 * mps) >> 4).clamp(-2000, 2000) as i16;
        self.field.bg_vy = ((ly as i32 * mps) >> 4).clamp(-2000, 2000) as i16;
        self.field.ambient_cx10 = (200 + self.weather.state.air_temp_c * 10).clamp(-3000, 14000) as i16;

        // ---- 2) 灾害（2a）----
        let t1 = if timed { Some(Instant::now()) } else { None };
        let hs = self.hazards.tick(tick, &mut self.tiles, &mut self.elems);
        if hs.edit_bumps > 0 {
            self.edit_revision += hs.edit_bumps as u64;
        }
        self.last_hazard = hs;
        if let (Some(t1v), true) = (t1, timed) {
            st.hazard_ms = t1v.elapsed().as_secs_f64() * 1e3;
        }

        // ---- 3) 网格物理（2b）----
        let mut et = ElemTimings::default();
        let es = if timed {
            self.elems.tick_timed(tick, &mut self.field, &mut self.tiles, self.seed, &mut et)
        } else {
            self.elems.tick(tick, &mut self.field, &mut self.tiles, self.seed)
        };
        self.last_elems = es;
        if timed {
            st.field_ms = et.field_ms;
            st.transition_ms = et.transition_ms;
            st.update_ms = et.update_ms;
            st.move_ms = et.move_ms;
            st.bridge_ms = et.bridge_ms;
        }

        self.tick += 1;
        if let (Some(tv), true) = (t_all, timed) {
            st.total_ms = tv.elapsed().as_secs_f64() * 1e3;
        }
        st
    }

    /// 状态哈希（FNV-1a 64）：tile 动态列 + 元素层已分配块 + 天气 + 灾害 + edit_revision + tick。
    /// 不含派生缓存（与 R-WX §7.3 / R0 C-04/GATE-06 口径一致的最小版）。
    pub fn state_hash(&self) -> u64 {
        let mut h = Fnv1a64::new();
        h.write_u64(self.tick);
        h.write_u64(self.seed);
        h.write_u64(self.edit_revision);
        h.write_bytes(&self.tiles.moist);
        h.write_bytes(&self.tiles.snow);
        h.write_bytes(&self.tiles.fire_bits);
        h.write_bytes(&self.tiles.ice_bits);
        h.write_u32(self.elems.counts.len() as u32);
        for (ci, ch) in self.elems.chunks.iter().enumerate() {
            match ch {
                Some(c) => {
                    h.write_u8(1);
                    h.write_u16(self.elems.counts[ci]);
                    h.write_bytes(&c.kind);
                    h.write_bytes(&c.aux);
                    for &t in c.temp_cx10.iter() {
                        h.write_i16(t);
                    }
                }
                None => h.write_u8(0),
            }
        }
        self.weather.hash_into(&mut h);
        self.hazards.hash_into(&mut h);
        h.finish()
    }

    /// 逐字节比较两个实例的模拟状态（元素块 kind/aux/temp、tile 动态列、天气、灾害）。
    pub fn state_bytes_equal(&self, o: &Sim) -> bool {
        if self.tick != o.tick || self.edit_revision != o.edit_revision {
            return false;
        }
        if self.tiles.moist != o.tiles.moist
            || self.tiles.snow != o.tiles.snow
            || self.tiles.fire_bits != o.tiles.fire_bits
            || self.tiles.ice_bits != o.tiles.ice_bits
        {
            return false;
        }
        if self.elems.counts != o.elems.counts {
            return false;
        }
        for (a, b) in self.elems.chunks.iter().zip(o.elems.chunks.iter()) {
            match (a, b) {
                (Some(a), Some(b)) => {
                    if a.kind[..] != b.kind[..] || a.aux[..] != b.aux[..] || a.temp_cx10[..] != b.temp_cx10[..] {
                        return false;
                    }
                }
                (None, None) => {}
                _ => return false,
            }
        }
        if self.weather.state != o.weather.state || self.weather.cells != o.weather.cells {
            return false;
        }
        if self.hazards.list.len() != o.hazards.list.len() {
            return false;
        }
        for (a, b) in self.hazards.list.iter().zip(o.hazards.list.iter()) {
            if a.id != b.id
                || a.kind != b.kind
                || a.phase != b.phase
                || a.cell != b.cell
                || a.age != b.age
                || a.seq != b.seq
                || a.phase_left != b.phase_left
                || a.affected != b.affected
                || a.vx != b.vx
                || a.vy != b.vy
            {
                return false;
            }
        }
        if self.hazards.flood.len() != o.hazards.flood.len() || self.hazards.lava.len() != o.hazards.lava.len() {
            return false;
        }
        for ((ka, va), (kb, vb)) in self.hazards.flood.iter().zip(o.hazards.flood.iter()) {
            if ka != kb || va.depth != vb.depth || va.owner != vb.owner || va.ttl != vb.ttl {
                return false;
            }
        }
        for ((ka, va), (kb, vb)) in self.hazards.lava.iter().zip(o.hazards.lava.iter()) {
            if ka != kb || va.heat != vb.heat || va.owner != vb.owner {
                return false;
            }
        }
        true
    }
}
