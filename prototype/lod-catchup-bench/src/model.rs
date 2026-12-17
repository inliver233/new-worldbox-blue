//! 微观聚落/统计群体模型（最小但真实）：
//! - 每个 `Group` = 一个「统计群体单位/聚落」，字段 `pop/food/housing/mood/...` 全部整数或 Q12 定点；
//! - `step_active` 是参考全量精算步进（10 Hz 语义，每 tick 调一次）；
//! - `metrics` 是观察者一致性测试比较的聚合指标。
//!
//! 规则（每 tick，固定顺序，全部整数确定性）：
//! 1. 食物：`prod = min(pop, land_cap) * YIELD_Q12`，`consume = pop * CONSUME_Q12`，`food' = clamp(food + prod − consume, 0, food_cap)`；
//! 2. 饥荒死亡：`shortfall = max(0, −(food + prod − consume))`，`famine_deaths = shortfall / STARVE_Q12`；
//! 3. 人口：几何松弛 `pop' = pop + (r·(Popt − pop)) / 4096 − famine_deaths`，`Popt = min(land_cap, housing)`（INT-07 同形：
//!    净出生−死亡合并为几何收敛；Δ>0 记出生、Δ<0 记自然死亡），再 clamp 到 `[0, min(housing, POP_MAX)]`；
//! 4. 情绪：`target = 300 + 700·food/food_cap`，`mood' = mood + (target − mood) / 8`，clamp `[0, 1000]`；
//! 5. 离散事件（到期 tick，`(tick + id) % EVENT_PERIOD == 0`）：由 `hash3(seed, id, tick)` 判定丰收/瘟疫，先连续后离散。
//!
//! 所有除法均为 Rust 整数除法（向零截断），与闭式 `F_n` 的 n=1 形式逐位一致（见 `integrate::apply_f_n` 与测试 `f1_equals_active_*`）。

use crate::rng::{Rng, fnv1a, hash3};

pub const Q12: i64 = 4096;

/// 土地产出：每人每 tick 12/4096 食物单位（Q12）。
pub const YIELD_Q12: i64 = 12;
/// 消耗：每人每 tick 8/4096 食物单位（Q12）。
pub const CONSUME_Q12: i64 = 8;
/// 饥荒死亡换算：每 512 Q12（=0.125 食物单位）缺口死 1 人。
pub const STARVE_Q12: i64 = 512;
/// 情绪松弛除数（每 tick 向目标走 1/8）。
pub const MOOD_DIV: i64 = 8;
/// 人口硬上限。
pub const POP_MAX: i32 = 100_000;

/// 离散事件（丰收/瘟疫）周期，与 RTSIM/背景积分周期同量级（40 tick，错相 `(tick+id)%40==0`）。
pub const EVENT_PERIOD: u64 = 40;
pub const EVENT_SALT: u64 = 0x52545349; // "RTSI"

/// LOD 四档（`SimMode`，与 13 §4.2 / 06 §4.4 / R0 `C-03/SAVE-10` 同名）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SimMode {
    /// L0：活跃精算，每 tick `step_active`。
    Loaded = 0,
    /// 近活跃低频精算（每 `SETTLED_PERIOD` tick 精确补步，等价逐 tick 精算）。
    Settled = 1,
    /// 远区积分（每 8 tick `INTEGRATE` 到点用闭式 `F_n`，`integrated` 才启用；否则精确补步）。
    Periphery = 2,
    /// rtsim 表（每 40 tick 闭式 `F_40`；只存少量标量，与活跃态可互转）。
    Background = 3,
}

impl SimMode {
    pub fn to_u8(self) -> u8 {
        self as u8
    }
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(SimMode::Loaded),
            1 => Some(SimMode::Settled),
            2 => Some(SimMode::Periphery),
            3 => Some(SimMode::Background),
            _ => None,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            SimMode::Loaded => "Loaded",
            SimMode::Settled => "Settled",
            SimMode::Periphery => "Periphery",
            SimMode::Background => "Background",
        }
    }
}

/// 活跃态（完整字段）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Group {
    pub id: u32,
    pub pop: i32,
    /// 人口小数余量（Q12，0..=4095）：`pop_q12 = pop * 4096 + pop_acc`，消除整数松弛的死区（gap < 4096/r 时不再停住）。
    pub pop_acc: i32,
    /// 食物储备，Q12 定点（`1.0 食物 = 4096`）。
    pub food: i64,
    /// 情绪千分比 0..=1000。
    pub mood: i16,
    /// 住房上限。
    pub housing: i32,
    /// 土地承载（食物产出上限人数）。
    pub land_cap: i32,
    /// 人口几何松弛率 r（Q12；典型 12..40）。
    pub r_q12: i32,
    /// 食物上限，Q12。
    pub food_cap: i64,
    /// 状态已推进到的 tick（背景积分/精确步进共用；Loaded 时 = 当前 tick）。
    pub last_tick: u64,
    pub mode: SimMode,
    /// 切回/写回后置 dirty（供视图/哈希/存档增量消费）。
    pub dirty: bool,
    pub revision: u32,
    /// 迟滞计数：连续热/冷检查次数。
    pub streak_hot: u8,
    pub streak_cold: u8,
    /// 模拟状态「热」标记（由 Focus 命令/事件设置；绝不读镜头）。
    pub focus: bool,
}

impl Group {
    /// 人口平衡点 `Popt = min(land_cap, housing)`。
    #[inline]
    pub fn popt(&self) -> i32 {
        self.land_cap.min(self.housing).max(0)
    }
}

/// 背景态（L3 rtsim 表口径：只存少量标量 `pop_q12/food/mood/last_tick`，与活跃态字段不同但可互转）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BgState {
    pub id: u32,
    /// 人口（Q12 单一标量：`pop * 4096 + pop_acc`）。
    pub pop_q12: i64,
    pub food: i64,
    pub mood: i16,
    pub last_tick: u64,
}

impl Group {
    /// 活跃态 → 背景态（降档压缩：整数 pop + 余量合并为单一 Q12 标量）。
    #[inline]
    pub fn to_bg(&self) -> BgState {
        BgState {
            id: self.id,
            pop_q12: self.pop as i64 * Q12 + self.pop_acc as i64,
            food: self.food,
            mood: self.mood,
            last_tick: self.last_tick,
        }
    }

    /// 背景态 → 活跃态写回（保留静态参数/zone 元数据；升档 `catch_up` 第 4 步的字段写回）。
    #[inline]
    pub fn write_bg(&mut self, bg: &BgState) {
        let q = bg.pop_q12.max(0);
        self.pop = (q / Q12) as i32;
        self.pop_acc = (q % Q12) as i32;
        self.food = bg.food;
        self.mood = bg.mood;
        self.last_tick = bg.last_tick;
    }
}

/// 离散事件到期判定：`(tick + id) % EVENT_PERIOD == 0`（tick > 0）。
#[inline]
pub fn due_event(id: u32, tick: u64) -> bool {
    tick > 0 && (tick.wrapping_add(id as u64)) % EVENT_PERIOD == 0
}

/// 应用到期离散事件（先连续量、后离散事件；与精算顺序一致）。
#[inline]
pub fn apply_event(g: &mut Group, tick: u64, seed: u64) {
    let h = hash3(seed ^ EVENT_SALT, g.id as u64, tick);
    match h % 8 {
        0 => {
            // 丰收：+1/16 上限（clamp）
            g.food = (g.food + g.food_cap / 16).min(g.food_cap);
        }
        1 => {
            // 瘟疫：−1/64 人口
            let d = g.pop / 64;
            if d > 0 {
                g.pop -= d;
            }
        }
        _ => {}
    }
}

/// 参考全量精算步进（tick 从 1 开始语义：状态为 tick−1 结束时，推进到 tick）。
#[inline]
pub fn step_active(g: &mut Group, tick: u64, seed: u64) {
    let pop0 = g.pop as i64;

    // 1) 食物：产出（受土地承载限制）− 消耗
    let prod = g.pop.min(g.land_cap).max(0) as i64 * YIELD_Q12;
    let consume = pop0.max(0) * CONSUME_Q12;
    let raw = g.food + prod - consume;
    let shortfall = if raw < 0 { -raw } else { 0 };
    let food = raw.clamp(0, g.food_cap);

    // 2) 饥荒死亡（向上取整：任何缺口至少死 1 人，避免小群体在 0 食物下卡死）
    let famine_deaths = (shortfall + STARVE_Q12 - 1) / STARVE_Q12;

    // 3) 人口几何松弛（Q12 累积：pop_q12 = pop*4096 + pop_acc，消除整数松弛死区）+ 饥荒死亡 + 上限钳制
    let pop0_q12 = pop0 * Q12 + g.pop_acc as i64;
    let popt_q12 = g.popt() as i64 * Q12;
    // pop == 0 为灭绝吸收态（不自动重生）
    let delta_q12 = if pop0_q12 == 0 { 0 } else { (g.r_q12 as i64 * (popt_q12 - pop0_q12)) / Q12 };
    let cap_q12 = g.housing.min(POP_MAX).max(0) as i64 * Q12;
    let new_q12 = (pop0_q12 + delta_q12 - famine_deaths * Q12).clamp(0, cap_q12);
    let pop = (new_q12 >> 12) as i32;
    let pop_acc = (new_q12 & 0xFFF) as i32;

    // 4) 情绪向目标松弛
    let food_ratio = ((food * 1000) / g.food_cap.max(1)).clamp(0, 1000);
    let target = 300 + (food_ratio * 700) / 1000;
    let mood = (g.mood as i64 + (target - g.mood as i64) / MOOD_DIV).clamp(0, 1000) as i16;

    g.pop = pop;
    g.pop_acc = pop_acc;
    g.food = food;
    g.mood = mood;

    // 5) 到期离散事件
    if due_event(g.id, tick) {
        apply_event(g, tick, seed);
    }
}

/// 聚合指标（观察者一致性测试比较用）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Metrics {
    pub pop: i64,
    pub food: i64,
    pub mood_sum: i64,
    pub groups: u64,
    pub pop_zero: u64,
    pub food_zero: u64,
    pub food_at_cap: u64,
}

pub fn metrics(gs: &[Group]) -> Metrics {
    let mut m = Metrics { groups: gs.len() as u64, ..Default::default() };
    for g in gs {
        m.pop += g.pop as i64;
        m.food += g.food;
        m.mood_sum += g.mood as i64;
        if g.pop == 0 {
            m.pop_zero += 1;
        }
        if g.food == 0 {
            m.food_zero += 1;
        }
        if g.food >= g.food_cap {
            m.food_at_cap += 1;
        }
    }
    m
}

/// 确定性世界校验和（FNV-1a over canonical LE fields；等价于最小 `world_hash`）。
pub fn world_checksum(gs: &[Group]) -> u64 {
    let mut buf = Vec::with_capacity(gs.len() * 48 + 8);
    buf.extend_from_slice(&(gs.len() as u64).to_le_bytes());
    for g in gs {
        buf.extend_from_slice(&g.id.to_le_bytes());
        buf.extend_from_slice(&g.pop.to_le_bytes());
        buf.extend_from_slice(&g.pop_acc.to_le_bytes());
        buf.extend_from_slice(&g.food.to_le_bytes());
        buf.extend_from_slice(&g.mood.to_le_bytes());
        buf.extend_from_slice(&g.housing.to_le_bytes());
        buf.extend_from_slice(&g.land_cap.to_le_bytes());
        buf.extend_from_slice(&g.r_q12.to_le_bytes());
        buf.extend_from_slice(&g.food_cap.to_le_bytes());
        buf.extend_from_slice(&g.last_tick.to_le_bytes());
        buf.push(g.mode.to_u8());
        buf.push(g.dirty as u8);
        buf.extend_from_slice(&g.revision.to_le_bytes());
        buf.push(g.streak_hot);
        buf.push(g.streak_cold);
        buf.push(g.focus as u8);
    }
    fnv1a(&buf)
}

/// 确定性初始化：N 个聚落/统计群体（约 25% 初始 land_cap < pop，用于覆盖饥荒分支）。
pub fn init_world(n: usize, seed: u64) -> Vec<Group> {
    let mut rng = Rng::new(seed ^ 0x4C4F4442_454E4348); // "LODBENCH"
    let rates = [12i32, 16, 20, 24, 32];
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let pop0 = 50 + rng.range(350) as i32;
        let housing = pop0 + 50 + rng.range(500) as i32;
        // land_cap 在 [0.75*pop0, 1.75*pop0] 之间：部分群体初始超载（饥荒压力）
        let land_cap = (pop0 * 3 / 4) + rng.range(pop0 as u64) as i32;
        let food_cap = (150 + rng.range(250) as i64) * Q12;
        let food = food_cap * (30 + rng.range(60) as i64) / 100;
        let mood = (500 + rng.range(400)) as i16;
        let r_q12 = rates[(rng.range(5)) as usize];
        out.push(Group {
            id: i as u32,
            pop: pop0,
            pop_acc: 0,
            food,
            mood,
            housing,
            land_cap,
            r_q12,
            food_cap,
            last_tick: 0,
            mode: SimMode::Loaded,
            dirty: false,
            revision: 0,
            streak_hot: 0,
            streak_cold: 0,
            focus: false,
        });
    }
    out
}
