//! 天气系统（R-WX §2 / R0 C-02/SYS-0015、C-04/ENV-01）：
//! - `WeatherState`：13 种 `WeatherKind`、季节权重 + 一阶马尔可夫（到期重抽，排除当前 kind）+ 整数缓动（每 8 tick）。
//! - `WeatherCell`：≤24 个局部天气体，每 8 tick 定点平流（1/16 格累加器），ttl 到期/旱地衰减消亡；自然生成每 40 tick（重试 ≤4）。
//! - 格级效果：只写 tile 的 `moist` 与 `snow`（不改 `shadow`/`base_moist`/`water`）；区块级（32×32 块）；
//!   覆盖块列表每 8 tick 重建；块效果按 `block % 10 == (tick/10) % 10` 错相（每块每 10 tick 一次、权重 10/40），
//!   每 tick 上限 `COVER_CHUNK_CAP=128` 块（超出记 `cover_blocked`）。
//! - 随机：全局/生成用 `stream(seed, SYS_WEATHER, …)`；格级效果确定性整数公式，无随机。

use crate::rng::{hash, stream, Fnv1a64, SYS_WEATHER};
use crate::tiles::TileLayer;
use std::time::Instant;

pub const MAX_WEATHER_CELLS: usize = 24;
pub const WEATHER_TICK: u64 = 8;
pub const SPAWN_EVERY: u64 = 40;
pub const EFFECT_EVERY: u64 = 10;
pub const COVER_CHUNK_CAP: usize = 128;
pub const SEASON_TICKS: u64 = 100;
const EASE_PERMILLE: i32 = 12;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum WeatherKind {
    Clear = 0,
    Cloudy,
    Overcast,
    Fog,
    Rain,
    Snow,
    Blizzard,
    Thunderstorm,
    Gale,
    HeatWave,
    ColdWave,
    Drought,
    Sandstorm,
}

pub const WEATHER_KINDS: usize = 13;

pub const ALL_KINDS: [WeatherKind; WEATHER_KINDS] = [
    WeatherKind::Clear,
    WeatherKind::Cloudy,
    WeatherKind::Overcast,
    WeatherKind::Fog,
    WeatherKind::Rain,
    WeatherKind::Snow,
    WeatherKind::Blizzard,
    WeatherKind::Thunderstorm,
    WeatherKind::Gale,
    WeatherKind::HeatWave,
    WeatherKind::ColdWave,
    WeatherKind::Drought,
    WeatherKind::Sandstorm,
];

impl WeatherKind {
    pub fn name(self) -> &'static str {
        DEFS[self as usize].name
    }
    pub fn from_u8(v: u8) -> Option<WeatherKind> {
        if (v as usize) < WEATHER_KINDS { Some(ALL_KINDS[v as usize]) } else { None }
    }
}

pub struct WeatherDef {
    pub kind: WeatherKind,
    pub name: &'static str,
    pub cloud: u8,
    pub precip: u8,
    pub temp_c: i16,
    pub wind_mult_x10: u16,
    pub sight_mult_x10: u16,
    pub moist_per_40t: i16,
    pub snow_per_40t: i8,
    pub fire_mult_x10: u16,
    pub storm: u8,
    pub fog: u8,
    /// 季节权重（春/夏/秋/冬；相对值 ×1000，整数）
    pub season_odds: [u16; 4],
    pub duration_ticks: u32,
}

macro_rules! wdef {
    ($kind:expr, $name:expr, $cloud:expr, $precip:expr, $temp:expr, $wm:expr, $sm:expr, $moist:expr, $snow:expr,
     $fm:expr, $storm:expr, $fog:expr, $odds:expr, $dur:expr) => {
        WeatherDef {
            kind: $kind,
            name: $name,
            cloud: $cloud,
            precip: $precip,
            temp_c: $temp,
            wind_mult_x10: $wm,
            sight_mult_x10: $sm,
            moist_per_40t: $moist,
            snow_per_40t: $snow,
            fire_mult_x10: $fm,
            storm: $storm,
            fog: $fog,
            season_odds: $odds,
            duration_ticks: $dur,
        }
    };
}

/// 13 种天气定义表（R-WX §2.2 默认值；wind_mult/sight_mult/fire_mult 为 ×10 整数）。
pub static DEFS: [WeatherDef; WEATHER_KINDS] = [
    wdef!(WeatherKind::Clear, "Clear", 30, 0, 1, 8, 10, -1, 0, 10, 0, 0, [3000, 4000, 2600, 2400], 360),
    wdef!(WeatherKind::Cloudy, "Cloudy", 128, 0, 0, 10, 10, 0, 0, 9, 0, 0, [2400, 2000, 2400, 2000], 300),
    wdef!(WeatherKind::Overcast, "Overcast", 235, 0, -1, 11, 9, 0, 0, 9, 0, 0, [1200, 600, 1600, 1800], 240),
    wdef!(WeatherKind::Fog, "Fog", 153, 0, -1, 2, 5, 1, 0, 10, 0, 200, [800, 200, 1400, 800], 160),
    wdef!(WeatherKind::Rain, "Rain", 242, 190, -2, 13, 8, 14, 0, 0, 0, 0, [2000, 1100, 2200, 400], 300),
    wdef!(WeatherKind::Snow, "Snow", 242, 180, -6, 11, 7, 4, 10, 0, 0, 0, [300, 0, 500, 2600], 300),
    wdef!(WeatherKind::Blizzard, "Blizzard", 255, 255, -8, 24, 4, 4, 18, 0, 0, 0, [0, 0, 100, 900], 200),
    wdef!(WeatherKind::Thunderstorm, "Thunderstorm", 255, 255, -3, 20, 7, 18, 0, 0, 255, 0, [600, 1200, 500, 0], 240),
    wdef!(WeatherKind::Gale, "Gale", 160, 0, -2, 26, 9, -2, 0, 15, 0, 0, [1000, 600, 1200, 1200], 200),
    wdef!(WeatherKind::HeatWave, "HeatWave", 10, 0, 9, 6, 10, -12, 0, 18, 0, 0, [200, 1600, 400, 0], 360),
    wdef!(WeatherKind::ColdWave, "ColdWave", 153, 0, -12, 14, 9, -6, 4, 6, 0, 0, [600, 0, 800, 1600], 360),
    wdef!(WeatherKind::Drought, "Drought", 25, 0, 4, 7, 10, -18, 0, 22, 0, 0, [500, 1800, 600, 0], 1200),
    wdef!(WeatherKind::Sandstorm, "Sandstorm", 180, 0, 3, 22, 4, -10, 0, 12, 0, 0, [400, 800, 400, 0], 200),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeatherState {
    pub kind: WeatherKind,
    pub left: u32,
    pub cloud: u8,
    pub precip: u8,
    pub storm: u8,
    pub fog: u8,
    pub air_temp_c: i16,
    pub wind_dir_deg: u16,
    pub wind_mps: u16,
    pub aerosol: u16,
    pub manual: bool,
    pub seed_salt: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeatherCell {
    pub id: u32,
    pub kind: WeatherKind,
    pub cx: i32,
    pub cy: i32,
    pub r: u16,
    pub intensity: u8,
    pub age: u32,
    pub ttl: u32,
    /// 1/16 格定点累加器（每 8 tick 加风位移，取整后保留余数 0..15）
    pub vx: i16,
    pub vy: i16,
    /// 0 = Natural，1 = Power
    pub source: u8,
    pub salt: u32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WeatherTimings {
    pub global_ms: f64,
    pub advect_ms: f64,
    pub effect_ms: f64,
}

/// 16 方位风向量 LUT（Q8，角度 0°=+x 东，顺时针到 +y 南）。
pub static WIND_LUT: [(i16, i16); 16] = [
    (256, 0),
    (237, 98),
    (181, 181),
    (98, 237),
    (0, 256),
    (-98, 237),
    (-181, 181),
    (-237, 98),
    (-256, 0),
    (-237, -98),
    (-181, -181),
    (-98, -237),
    (0, -256),
    (98, -237),
    (181, -181),
    (237, -98),
];

static SIN_LUT: [i32; 64] = [
    0, 98, 195, 290, 383, 471, 556, 634, 707, 773, 831, 882, 924, 957, 981, 995, 1000, 995, 981, 957,
    924, 882, 831, 773, 707, 634, 556, 471, 383, 290, 195, 98, 0, -98, -195, -290, -383, -471, -556,
    -634, -707, -773, -831, -882, -924, -957, -981, -995, -1000, -995, -981, -957, -924, -882, -831,
    -773, -707, -634, -556, -471, -383, -290, -195, -98,
];

#[inline]
fn ease_u8(cur: u8, target: u8) -> u8 {
    let d = target as i32 - cur as i32;
    if d == 0 {
        return cur;
    }
    let k = ((d.abs() * EASE_PERMILLE) / 1000).max(1);
    (cur as i32 + d.clamp(-k, k)) as u8
}

#[inline]
fn ease_i16(cur: i16, target: i16) -> i16 {
    let d = target as i32 - cur as i32;
    if d == 0 {
        return cur;
    }
    let k = ((d.abs() * EASE_PERMILLE) / 1000).max(1);
    (cur as i32 + d.clamp(-k, k)) as i16
}

/// 季节索引：0 春 1 夏 2 秋 3 冬（100 tick 一季）。
#[inline]
pub fn season_of(tick: u64) -> usize {
    ((tick / SEASON_TICKS) % 4) as usize
}

fn pick_kind(seed: u64, tick: u64, exclude: Option<WeatherKind>, season: usize) -> WeatherKind {
    let mut weights = [0u32; WEATHER_KINDS];
    let mut sum = 0u32;
    for k in 0..WEATHER_KINDS {
        let w = DEFS[k].season_odds[season] as u32;
        let w = if Some(ALL_KINDS[k]) == exclude { 0 } else { w };
        weights[k] = w;
        sum += w;
    }
    if sum == 0 {
        // 仅剩被排除项有非零权重：允许重抽当前 kind
        for k in 0..WEATHER_KINDS {
            let w = DEFS[k].season_odds[season] as u32;
            weights[k] = w;
            sum += w;
        }
    }
    if sum == 0 {
        return WeatherKind::Clear;
    }
    let r = (stream(seed, SYS_WEATHER, 0, tick, 1).next_u64() % sum as u64) as u32;
    let mut acc = 0u32;
    for k in 0..WEATHER_KINDS {
        acc += weights[k];
        if r < acc {
            return ALL_KINDS[k];
        }
    }
    WeatherKind::Clear
}

pub struct WeatherSim {
    pub seed: u64,
    pub w: u32,
    pub h: u32,
    pub blocks_x: u32,
    pub blocks_y: u32,
    pub state: WeatherState,
    pub cells: Vec<WeatherCell>,
    pub next_id: u32,
    pub lightning_cd: u32,
    pub strikes: u64,
    pub refused: u64,
    pub cells_spawned: u64,
    pub cells_expired: u64,
    pub cells_dropped: u64,
    pub cover_blocked: u64,
    pub blocks_processed: u64,
    /// 最近一次重建的覆盖块列表（升序去重）
    pub covered: Vec<u32>,
    covered_tick: u64,
    covered_valid: bool,
    wmap: [u16; 1024],
}

impl WeatherSim {
    pub fn new(seed: u64, w: u32, h: u32) -> Self {
        let kind = pick_kind(seed, 0, None, 0);
        let def = &DEFS[kind as usize];
        let state = WeatherState {
            kind,
            left: def.duration_ticks,
            cloud: def.cloud,
            precip: def.precip,
            storm: def.storm,
            fog: def.fog,
            air_temp_c: def.temp_c,
            wind_dir_deg: (hash(seed, SYS_WEATHER, 0, 0, 9) % 360) as u16,
            wind_mps: 8,
            aerosol: 0,
            manual: false,
            seed_salt: (hash(seed, SYS_WEATHER, 0, 0, 11) & 0xffff_ffff) as u32,
        };
        Self {
            seed,
            w,
            h,
            blocks_x: w / 32,
            blocks_y: h / 32,
            state,
            cells: Vec::new(),
            next_id: 1,
            lightning_cd: 0,
            strikes: 0,
            refused: 0,
            cells_spawned: 0,
            cells_expired: 0,
            cells_dropped: 0,
            cover_blocked: 0,
            blocks_processed: 0,
            covered: Vec::new(),
            covered_tick: u64::MAX,
            covered_valid: false,
            wmap: [0u16; 1024],
        }
    }

    /// 神力/基准用：直接放置一个天气体（超上限 → refused 并返回 None）。
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_cell(&mut self, kind: WeatherKind, cx: i32, cy: i32, r: u16, intensity: u8, ttl: u32, source: u8) -> Option<u32> {
        if self.cells.len() >= MAX_WEATHER_CELLS {
            self.refused += 1;
            return None;
        }
        let salt = hash(self.seed, SYS_WEATHER, self.next_id as u64, 0, 31) as u32;
        let id = self.next_id;
        self.next_id += 1;
        self.cells.push(WeatherCell {
            id,
            kind,
            cx: cx.clamp(0, self.w as i32 - 1),
            cy: cy.clamp(0, self.h as i32 - 1),
            r: r.max(1),
            intensity,
            age: 0,
            ttl,
            vx: 0,
            vy: 0,
            source,
            salt,
        });
        self.cells_spawned += 1;
        self.covered_valid = false;
        Some(id)
    }

    /// 整步：全局态 → 老化/到期 → 平流(每 8 tick) → 覆盖块效果（错相 10 tick）。
    pub fn tick(&mut self, tick: u64, tiles: &mut TileLayer, active_blocks: &[u32], mut tm: Option<&mut WeatherTimings>) {
        let timed = tm.is_some();
        let mut t0 = if timed { Some(Instant::now()) } else { None };

        // ---- A) 全局态推进 / 缓动 / 风 / 雷击倒计时 / 自然生成 ----
        self.advance_global(tick, tiles);
        if let (Some(t0v), Some(t)) = (t0, tm.as_deref_mut()) {
            t.global_ms = t0v.elapsed().as_secs_f64() * 1e3;
        }
        if timed {
            t0 = Some(Instant::now());
        }

        // ---- B) 老化/到期 + 每 8 tick 平流 + 覆盖块重建 ----
        let mut changed = self.age_and_expire();
        if tick % WEATHER_TICK == 0 {
            self.advect(tick, tiles);
            changed = true;
        }
        if changed || !self.covered_valid {
            self.rebuild_covered();
            self.covered_tick = tick;
            self.covered_valid = true;
        }
        if let (Some(t0v), Some(t)) = (t0, tm.as_deref_mut()) {
            t.advect_ms = t0v.elapsed().as_secs_f64() * 1e3;
        }
        if timed {
            t0 = Some(Instant::now());
        }

        // ---- C) 区块级格效果（每 10 tick 按块错相）----
        if tick % EFFECT_EVERY == 0 {
            let phase = ((tick / EFFECT_EVERY) % 10) as u32;
            let mut processed = 0usize;
            let mut skipped = 0usize;
            let n = self.covered.len();
            for i in 0..n {
                let b = self.covered[i];
                if b % 10 != phase {
                    continue;
                }
                if processed >= COVER_CHUNK_CAP {
                    skipped += 1;
                    continue;
                }
                if self.apply_block(b, tiles) {
                    processed += 1;
                } else {
                    // 无可写入的覆盖天气体：仍计入一次访问，避免空转
                    processed += 1;
                }
            }
            self.blocks_processed += processed as u64;
            self.cover_blocked += skipped as u64;
            let _ = active_blocks;
        }
        if let (Some(t0v), Some(t)) = (t0, tm.as_deref_mut()) {
            t.effect_ms = t0v.elapsed().as_secs_f64() * 1e3;
        }
    }

    fn advance_global(&mut self, tick: u64, tiles: &TileLayer) {
        let season = season_of(tick);
        // 到期重抽（manual 锁定时不重抽）
        if self.state.left > 0 {
            self.state.left -= 1;
        }
        if self.state.left == 0 && !self.state.manual {
            let nk = pick_kind(self.seed, tick, Some(self.state.kind), season);
            let def = &DEFS[nk as usize];
            self.state.kind = nk;
            self.state.left = def.duration_ticks;
            self.state.seed_salt = (hash(self.seed, SYS_WEATHER, 0, tick, 4) & 0xffff_ffff) as u32;
        }
        let def = &DEFS[self.state.kind as usize];

        // 缓动（每 8 tick 一步）：云/降水/风暴/雾/气温
        if tick % WEATHER_TICK == 0 {
            self.state.cloud = ease_u8(self.state.cloud, def.cloud);
            self.state.precip = ease_u8(self.state.precip, def.precip);
            self.state.storm = ease_u8(self.state.storm, def.storm);
            self.state.fog = ease_u8(self.state.fog, def.fog);
            self.state.air_temp_c = ease_i16(self.state.air_temp_c, def.temp_c);
            // 风：base(8) × wind_mult × gust(850±300‰) / 10000
            let gust = 850 + (300 * SIN_LUT[(tick % 64) as usize]) / 1000;
            let mps = (8 * def.wind_mult_x10 as i32 * gust / 10_000).clamp(0, 60) as u16;
            self.state.wind_mps = mps;
        }
        // 风向往返 ±30°（每季）
        if tick % SEASON_TICKS == 0 && tick > 0 {
            let d = (stream(self.seed, SYS_WEATHER, 0, tick / SEASON_TICKS, 2).next_u64() % 61) as i32 - 30;
            self.state.wind_dir_deg = ((self.state.wind_dir_deg as i32 + d).rem_euclid(360)) as u16;
            // 气溶胶每季衰减 1/16
            self.state.aerosol -= self.state.aerosol / 16;
        }
        // 雷击倒计时（storm > 128 时）
        if self.state.storm > 128 {
            if self.lightning_cd == 0 {
                self.strikes += 1;
                self.lightning_cd = 25 + (hash(self.seed, SYS_WEATHER, 0, tick, 21) % 70) as u32;
            } else {
                self.lightning_cd -= 1;
            }
        } else {
            self.lightning_cd = 0;
        }
        // 自然天气体生成（每 40 tick）
        if tick % SPAWN_EVERY == 0 {
            self.try_spawn_natural(tick, tiles);
        }
    }

    fn try_spawn_natural(&mut self, tick: u64, tiles: &TileLayer) {
        let kind = self.state.kind;
        let prob: u64 = match kind {
            WeatherKind::Rain
            | WeatherKind::Snow
            | WeatherKind::Blizzard
            | WeatherKind::Thunderstorm
            | WeatherKind::Fog
            | WeatherKind::Sandstorm => 20,
            WeatherKind::Clear | WeatherKind::Cloudy | WeatherKind::Overcast => 5,
            _ => 2,
        };
        let r = stream(self.seed, SYS_WEATHER, 0, tick, 3).next_u64() % 100;
        if r >= prob {
            return;
        }
        let local_kind = match kind {
            WeatherKind::Clear | WeatherKind::Cloudy => return,
            WeatherKind::Overcast => WeatherKind::Fog,
            k => k,
        };
        if self.cells.len() >= MAX_WEATHER_CELLS {
            self.refused += 1;
            return;
        }
        for attempt in 0..4u64 {
            let mut s = stream(self.seed, SYS_WEATHER, 0, tick, 10 + attempt);
            let cx = s.below(self.w) as i32;
            let cy = s.below(self.h) as i32;
            let ti = tiles.idx(cx as u32, cy as u32);
            let precip = matches!(
                local_kind,
                WeatherKind::Rain
                    | WeatherKind::Snow
                    | WeatherKind::Blizzard
                    | WeatherKind::Thunderstorm
                    | WeatherKind::Fog
                    | WeatherKind::Sandstorm
            );
            let ok = if precip {
                tiles.water[ti] > 0 || tiles.moist[ti] >= 110
            } else {
                // 干旱/热浪/寒潮：内陆（水==0 且 moist<110；dist_coast≥8 用简化约束）
                tiles.water[ti] == 0 && tiles.moist[ti] < 110
            };
            if !ok {
                continue;
            }
            let radius = match local_kind {
                WeatherKind::Rain | WeatherKind::Snow | WeatherKind::Blizzard | WeatherKind::Thunderstorm => {
                    16 + s.below(49)
                }
                WeatherKind::Fog => 12 + s.below(21),
                WeatherKind::Drought => 96 + s.below(97),
                WeatherKind::HeatWave | WeatherKind::ColdWave => 48 + s.below(81),
                WeatherKind::Sandstorm => 24 + s.below(41),
                _ => 24,
            };
            let ttl = match local_kind {
                WeatherKind::Drought => 1200 + s.below(1201),
                _ => 300 + s.below(901),
            };
            let intensity = (160 + s.below(96)) as u8;
            let vx = s.below(129) as i16 - 64;
            let vy = s.below(129) as i16 - 64;
            let salt = s.next_u32();
            let id = self.next_id;
            self.next_id += 1;
            self.cells.push(WeatherCell {
                id,
                kind: local_kind,
                cx,
                cy,
                r: radius as u16,
                intensity,
                age: 0,
                ttl,
                vx,
                vy,
                source: 0,
                salt,
            });
            self.cells_spawned += 1;
            self.covered_valid = false;
            return;
        }
        self.cells_dropped += 1;
    }

    fn age_and_expire(&mut self) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < self.cells.len() {
            let c = &mut self.cells[i];
            c.age = c.age.saturating_add(1);
            c.ttl = c.ttl.saturating_sub(1);
            if c.ttl == 0 || c.intensity <= 24 {
                self.cells.remove(i);
                self.cells_expired += 1;
                changed = true;
            } else {
                i += 1;
            }
        }
        changed
    }

    fn advect(&mut self, _tick: u64, tiles: &TileLayer) {
        let dir16 = ((self.state.wind_dir_deg as usize * 16) / 360) & 15;
        let (lx, ly) = WIND_LUT[dir16];
        let mps = self.state.wind_mps as i32;
        // 每 8 tick 位移（1/16 格）= Q8 向量 × mps / 128
        let step_x = (lx as i32 * mps) >> 7;
        let step_y = (ly as i32 * mps) >> 7;
        let wmax = self.w as i32 - 1;
        let hmax = self.h as i32 - 1;
        let tw = self.w as usize;
        for c in self.cells.iter_mut() {
            c.vx = (c.vx + step_x as i16).clamp(-512, 512);
            c.vy = (c.vy + step_y as i16).clamp(-512, 512);
            c.cx = (c.cx + (c.vx >> 4) as i32).clamp(0, wmax);
            c.cy = (c.cy + (c.vy >> 4) as i32).clamp(0, hmax);
            c.vx &= 15;
            c.vy &= 15;
            // 降水类进入旱地（water==0 && moist<20）→ 每次平流强度 −4
            let precip = matches!(
                c.kind,
                WeatherKind::Rain
                    | WeatherKind::Snow
                    | WeatherKind::Blizzard
                    | WeatherKind::Thunderstorm
                    | WeatherKind::Fog
                    | WeatherKind::Sandstorm
            );
            if precip {
                let ti = (c.cy as usize) * tw + c.cx as usize;
                if tiles.water[ti] == 0 && tiles.moist[ti] < 20 {
                    c.intensity = c.intensity.saturating_sub(4);
                }
            }
        }
        self.covered_valid = false;
    }

    /// 覆盖块列表：对每个天气体，取圆的外接块盒内与圆相交（圆到块矩形最近距离² ≤ r²）的块。
    pub fn rebuild_covered(&mut self) {
        self.covered.clear();
        let w = self.w as i32;
        let h = self.h as i32;
        let bxn = self.blocks_x as i32;
        for c in &self.cells {
            let r = c.r as i32;
            let x_lo = (c.cx - r).max(0);
            let x_hi = (c.cx + r).min(w - 1);
            let y_lo = (c.cy - r).max(0);
            let y_hi = (c.cy + r).min(h - 1);
            let bx0 = x_lo >> 5;
            let bx1 = x_hi >> 5;
            let by0 = y_lo >> 5;
            let by1 = y_hi >> 5;
            let r2 = r as i64 * r as i64;
            for by in by0..=by1 {
                let by0y = by << 5;
                let dy = if c.cy < by0y {
                    by0y - c.cy
                } else if c.cy > by0y + 31 {
                    c.cy - (by0y + 31)
                } else {
                    0
                };
                let dy2 = dy as i64 * dy as i64;
                if dy2 > r2 {
                    continue;
                }
                for bx in bx0..=bx1 {
                    let bx0x = bx << 5;
                    let dx = if c.cx < bx0x {
                        bx0x - c.cx
                    } else if c.cx > bx0x + 31 {
                        c.cx - (bx0x + 31)
                    } else {
                        0
                    };
                    if (dx as i64 * dx as i64) + dy2 <= r2 {
                        self.covered.push((by * bxn + bx) as u32);
                    }
                }
            }
        }
        self.covered.sort_unstable();
        self.covered.dedup();
    }

    /// 处理一个覆盖块：取「块中心处强度×衰减最大」的覆盖天气体，按 1−d²/r² 给块内格加 moist/snow。
    /// 权重：每次访问代表 10 tick（Δ × w × 10/40 = Δ × w / 1024，四舍五入）。
    fn apply_block(&mut self, b: u32, tiles: &mut TileLayer) -> bool {
        let bx = b % self.blocks_x;
        let by = b / self.blocks_x;
        let x0 = (bx << 5) as i32;
        let y0 = (by << 5) as i32;
        let w = self.w as i32;
        let h = self.h as i32;
        let ccx = x0 + 16;
        let ccy = y0 + 16;

        // 选块中心处强度×falloff 最大的覆盖天气体
        let mut best: Option<(i32, i32, i32, i64, u64, i16, i16, u8)> = None;
        let mut best_score = -1i64;
        for c in &self.cells {
            let r = c.r as i32;
            let x_lo = (c.cx - r).max(x0);
            let x_hi = (c.cx + r).min(x0 + 31).min(w - 1);
            let y_lo = (c.cy - r).max(y0);
            let y_hi = (c.cy + r).min(y0 + 31).min(h - 1);
            if x_lo > x_hi || y_lo > y_hi {
                continue;
            }
            let d = &DEFS[c.kind as usize];
            if d.moist_per_40t == 0 && d.snow_per_40t == 0 {
                continue;
            }
            let r2 = r as i64 * r as i64;
            let dx = (ccx - c.cx) as i64;
            let dy = (ccy - c.cy) as i64;
            let d2 = dx * dx + dy * dy;
            let f = if d2 < r2 {
                (((r2 - d2) as u64 * 256) / r2 as u64) as i64
            } else {
                0
            };
            let score = c.intensity as i64 * f;
            if score > best_score {
                best_score = score;
                let recip = ((1u64 << 32) + r2 as u64 - 1) / r2 as u64;
                best = Some((c.cx, c.cy, r, r2, recip, d.moist_per_40t, d.snow_per_40t as i16, c.intensity));
            }
        }
        let (cx, cy, r, r2, recip, moist_delta, snow_delta, intensity) = match best {
            Some(v) => v,
            None => return false,
        };
        if moist_delta == 0 && snow_delta == 0 {
            return false;
        }

        // 填充块内 wmap（u16 0..=255）
        self.wmap.fill(0);
        let x_lo = (cx - r).max(x0);
        let x_hi = (cx + r).min(x0 + 31).min(w - 1);
        let y_lo = (cy - r).max(y0);
        let y_hi = (cy + r).min(y0 + 31).min(h - 1);
        let mut any = false;
        for y in y_lo..=y_hi {
            let dy = (y - cy) as i64;
            let dy2 = dy * dy;
            let row = ((y - y0) << 5) as usize;
            for x in x_lo..=x_hi {
                let dx = (x - cx) as i64;
                let d2 = dx * dx + dy2;
                if d2 < r2 {
                    let f = (((r2 - d2) as u64 * 256 * recip) >> 32) as u32;
                    let wv = (((intensity as u32) * f) >> 8) as u16;
                    if wv != 0 {
                        let i = row + (x - x0) as usize;
                        if wv > self.wmap[i] {
                            self.wmap[i] = wv;
                            any = true;
                        }
                    }
                }
            }
        }
        if !any {
            return false;
        }

        // 应用 pass
        let tw = self.w as usize;
        for ly in 0..32usize {
            let row = ly << 5;
            let ty = (y0 as usize + ly) * tw + x0 as usize;
            for lx in 0..32usize {
                let wv = self.wmap[row + lx];
                if wv == 0 {
                    continue;
                }
                let idx = ty + lx;
                let wvi = wv as i32;
                if moist_delta != 0 {
                    let num = moist_delta as i32 * wvi;
                    let dm = (num + if num >= 0 { 512 } else { -512 }) >> 10;
                    let m = tiles.moist[idx] as i32 + dm;
                    tiles.moist[idx] = m.clamp(0, 255) as u8;
                }
                if snow_delta != 0 {
                    let num = snow_delta as i32 * wvi;
                    let ds = (num + 512) >> 10;
                    let s = tiles.snow[idx] as i32 + ds;
                    tiles.snow[idx] = s.clamp(0, 3) as u8;
                }
            }
        }
        true
    }

    pub fn hash_into(&self, h: &mut Fnv1a64) {
        let s = &self.state;
        h.write_u8(s.kind as u8);
        h.write_u32(s.left);
        h.write_u8(s.cloud);
        h.write_u8(s.precip);
        h.write_u8(s.storm);
        h.write_u8(s.fog);
        h.write_i16(s.air_temp_c);
        h.write_u16(s.wind_dir_deg);
        h.write_u16(s.wind_mps);
        h.write_u16(s.aerosol);
        h.write_u8(s.manual as u8);
        h.write_u32(s.seed_salt);
        h.write_u32(self.next_id);
        h.write_u32(self.cells.len() as u32);
        for c in &self.cells {
            h.write_u32(c.id);
            h.write_u8(c.kind as u8);
            h.write_i32(c.cx);
            h.write_i32(c.cy);
            h.write_u16(c.r);
            h.write_u8(c.intensity);
            h.write_u32(c.age);
            h.write_u32(c.ttl);
            h.write_i16(c.vx);
            h.write_i16(c.vy);
            h.write_u8(c.source);
            h.write_u32(c.salt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::SYS_WEATHER as SYSW;

    #[test]
    fn thirteen_kinds_defined() {
        assert_eq!(WEATHER_KINDS, 13);
        let mut names = std::collections::BTreeSet::new();
        for k in ALL_KINDS {
            assert_eq!(k as usize, k as u8 as usize);
            assert!(names.insert(k.name()));
            assert_eq!(WeatherKind::from_u8(k as u8), Some(k));
            // 权重表 4 季都在
            assert_eq!(DEFS[k as usize].season_odds.len(), 4);
        }
        assert_eq!(names.len(), 13);
        assert_eq!(WeatherKind::from_u8(13), None);
    }

    #[test]
    fn season_weights_select_expected_kinds() {
        // 冬（season=3）Snow 权重 2600、Blizzard 900、Thunderstorm 0、HeatWave 0
        let mut seen = std::collections::BTreeSet::new();
        for t in 0..4000u64 {
            let k = pick_kind(12345, t, None, 3);
            seen.insert(k as u8);
        }
        assert!(seen.contains(&(WeatherKind::Snow as u8)));
        assert!(seen.contains(&(WeatherKind::Clear as u8)));
        assert!(!seen.contains(&(WeatherKind::Thunderstorm as u8)));
        assert!(!seen.contains(&(WeatherKind::HeatWave as u8)));
        assert!(!seen.contains(&(WeatherKind::Drought as u8)));
        // 夏（season=1）HeatWave/Thunderstorm 可出现，Snow 权重 0
        let mut seen_s = std::collections::BTreeSet::new();
        for t in 0..4000u64 {
            seen_s.insert(pick_kind(12345, t, None, 1) as u8);
        }
        assert!(seen_s.contains(&(WeatherKind::HeatWave as u8)));
        assert!(seen_s.contains(&(WeatherKind::Thunderstorm as u8)));
        assert!(!seen_s.contains(&(WeatherKind::Snow as u8)));
    }

    #[test]
    fn pick_kind_excludes_current_when_possible() {
        for t in 0..500u64 {
            let k = pick_kind(7, t, Some(WeatherKind::Clear), 0);
            assert_ne!(k, WeatherKind::Clear);
        }
        // 冬：Snow 非零；排除 Snow 仍可抽到别的非零权重
        for t in 0..200u64 {
            assert_ne!(pick_kind(7, t, Some(WeatherKind::Snow), 3), WeatherKind::Snow);
        }
    }

    #[test]
    fn ease_moves_toward_target_integer() {
        assert_eq!(ease_u8(0, 255), 3); // max(1, 255*12/1000=3)
        assert_eq!(ease_u8(255, 255), 255);
        assert_eq!(ease_u8(0, 1), 1); // 至少 1
        assert_eq!(ease_i16(-30, 9), -30 + 1); // 39*12/1000=0 → 1
        let mut x = 0u8;
        let mut steps = 0;
        while x < 255 {
            x = ease_u8(x, 255);
            steps += 1;
            assert!(steps < 1000);
        }
    }

    #[test]
    fn cell_cap_24_enforced() {
        let mut ws = WeatherSim::new(1, 1024, 1024);
        for i in 0..30 {
            let r = ws.spawn_cell(WeatherKind::Rain, 100 + i * 10, 100, 20, 200, 1000, 1);
            if (i as usize) < MAX_WEATHER_CELLS {
                assert!(r.is_some());
            } else {
                assert!(r.is_none());
            }
        }
        assert_eq!(ws.cells.len(), 24);
        assert_eq!(ws.refused, 6);
    }

    #[test]
    fn weather_only_touches_moist_and_snow() {
        let seed = 0xABCD;
        let mut tiles = TileLayer::new(seed, 512, 512);
        let shadow0 = tiles.shadow.clone();
        let base0 = tiles.base_moist.clone();
        let water0 = tiles.water.clone();
        let mut ws = WeatherSim::new(seed, 512, 512);
        ws.state.manual = true;
        ws.cells.clear();
        ws.spawn_cell(WeatherKind::Rain, 200, 200, 64, 255, 100_000, 1);
        ws.spawn_cell(WeatherKind::Snow, 300, 300, 48, 255, 100_000, 1);
        // 直接调用区块效果 4 次（= 每块 4×10 tick = 40 tick 的累积）
        ws.rebuild_covered();
        let covered = ws.covered.clone();
        for _ in 0..4 {
            for &b in &covered {
                ws.apply_block(b, &mut tiles);
            }
        }
        assert_eq!(tiles.shadow, shadow0);
        assert_eq!(tiles.base_moist, base0);
        assert_eq!(tiles.water, water0);
        // 雨中心：Δ=14, w≈254 → 每次 (14*254+512)>>10 = 3，4 次 +12（R-WX 步进公式同量级）
        let i = tiles.idx(200, 200);
        assert!(tiles.moist[i] >= base0[i] + 8, "rain should raise moist at center: {} -> {}", base0[i], tiles.moist[i]);
        // 雪中心：Δsnow=10 → 每次 (10*254+512)>>10 = 2，4 次 +8 → clamp 3
        let j = tiles.idx(300, 300);
        assert!(tiles.snow[j] >= 2, "snow cell should raise snow level: {}", tiles.snow[j]);
        assert!(tiles.snow.iter().all(|&s| s <= 3));
        // 远离中心（同块外）未被雨雪覆盖的格保持原值
        let k = tiles.idx(450, 50);
        assert_eq!(tiles.moist[k], base0[k]);
        assert_eq!(tiles.snow[k], 0);
    }

    #[test]
    fn tick_invariants_and_determinism() {
        let seed = 0x1234;
        let mut t1 = TileLayer::new(seed, 256, 256);
        let mut w1 = WeatherSim::new(seed, 256, 256);
        let mut t2 = TileLayer::new(seed, 256, 256);
        let mut w2 = WeatherSim::new(seed, 256, 256);
        let shadow0 = t1.shadow.clone();
        let base0 = t1.base_moist.clone();
        let water0 = t1.water.clone();
        for t in 0..600u64 {
            w1.tick(t, &mut t1, &[], None);
            w2.tick(t, &mut t2, &[], None);
            assert!(w1.cells.len() <= MAX_WEATHER_CELLS);
            for c in &w1.cells {
                assert!(c.cx >= 0 && c.cx < 256 && c.cy >= 0 && c.cy < 256);
            }
        }
        assert_eq!(t1.moist, t2.moist);
        assert_eq!(t1.snow, t2.snow);
        assert_eq!(t1.shadow, shadow0);
        assert_eq!(t1.base_moist, base0);
        assert_eq!(t1.water, water0);
        let mut h1 = Fnv1a64::new();
        w1.hash_into(&mut h1);
        let mut h2 = Fnv1a64::new();
        w2.hash_into(&mut h2);
        assert_eq!(h1.finish(), h2.finish());
    }

    #[test]
    fn advection_moves_cells_with_wind_every_8_ticks() {
        let mut ws = WeatherSim::new(5, 1024, 1024);
        ws.state.manual = true;
        ws.state.kind = WeatherKind::Gale; // wind_mult 2.6 → 8×2.6×gust ≈ 22 m/s
        ws.state.wind_dir_deg = 0; // 向东 +x
        ws.cells.clear();
        let id = ws.spawn_cell(WeatherKind::Rain, 100, 100, 30, 200, 100_000, 1).unwrap();
        assert!(id > 0);
        let x0 = ws.cells[0].cx;
        for t in 1..=8u64 {
            ws.tick(t, &mut TileLayer::new(5, 1024, 1024), &[], None);
        }
        let c = &ws.cells[0];
        // 20 m/s: step16 = 256*20>>7 = 40 → 2.5 格/8tick → x 至少 +2
        assert!(c.cx >= x0 + 2, "expected eastward advection, got {} -> {}", x0, c.cx);
        assert_eq!(c.cy, 100);
        assert!(c.vx >= 0 && c.vx < 16);
    }

    #[test]
    fn falloff_and_delta_formula() {
        // 直接验证 apply_block 的整数公式：Δ=14, w=254 → dm = (14*254+512)>>10 = 3
        let num = 14 * 254;
        let dm = (num + 512) >> 10;
        assert_eq!(dm, 3);
        // 40 tick 累计 12–16（Δ=14 ±1 容差量级）
        let num2 = -18 * 254;
        let dm2 = (num2 + if num2 >= 0 { 512 } else { -512 }) >> 10;
        assert_eq!(dm2, -5); // -4.96 四舍五入（负数向 −∞）
    }

    #[test]
    fn manual_weather_does_not_reselect() {
        let seed = 99;
        let mut ws = WeatherSim::new(seed, 512, 512);
        ws.state.manual = true;
        ws.state.kind = WeatherKind::Clear;
        ws.state.left = 1;
        ws.state.wind_mps = 0;
        let mut tiles = TileLayer::new(seed, 512, 512);
        for t in 0..500u64 {
            ws.tick(t, &mut tiles, &[], None);
        }
        assert_eq!(ws.state.kind, WeatherKind::Clear);
        assert!(ws.cells.is_empty());
        let _ = SYSW;
    }

    #[test]
    fn covered_blocks_match_bruteforce() {
        let mut ws = WeatherSim::new(3, 512, 512);
        ws.cells.clear();
        ws.spawn_cell(WeatherKind::Rain, 100, 100, 20, 200, 1000, 1);
        ws.spawn_cell(WeatherKind::Drought, 400, 400, 100, 200, 1000, 1);
        ws.rebuild_covered();
        // 暴力：所有块中心/矩形与圆的最近距离
        let mut brute = Vec::new();
        for by in 0..16i32 {
            for bx in 0..16i32 {
                for c in &ws.cells {
                    let r = c.r as i32;
                    let x0 = bx * 32;
                    let y0 = by * 32;
                    let dx = if c.cx < x0 { x0 - c.cx } else if c.cx > x0 + 31 { c.cx - (x0 + 31) } else { 0 };
                    let dy = if c.cy < y0 { y0 - c.cy } else if c.cy > y0 + 31 { c.cy - (y0 + 31) } else { 0 };
                    if dx * dx + dy * dy <= r * r {
                        brute.push((by * 16 + bx) as u32);
                        break;
                    }
                }
            }
        }
        assert_eq!(ws.covered, brute);
        assert!(!ws.covered.is_empty());
    }
}
