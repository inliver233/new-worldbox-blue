//! 稀疏元素层 `ElemChunk`（R-WG §4 / R0 C-01/W-02、C-01/INV-07）。
//!
//! - 32×32 活跃块，持久 4 B/格：`kind: [u8;1024]` + `aux: [u8;1024]` + `temp_cx10: [i16;1024]` = 4096 B/块
//!   （`size_of::<ElemChunk>() == 4096` 静态断言）；另有瞬态 `moved: [u64;16]` = 128 B/块（0.125 B/格，不入档）。
//! - 24 个 `ElemKind`（R-WG §4.2 v1 表，id 0..23）；其中 12+ 个有实际行为（沙/水/蒸汽/烟/火粒 Ember/熔岩/油/酸/灰/火花/冰/气）。
//!   R-WX §3.2 的 tile 级 Fire 仍归 `Burns`；元素层用 `Ember(21)` 作火粒（"fire" 对应项）。
//! - 每 tick 固定阶段顺序（`tick_impl`）：
//!   0 活跃块集合 → 1 粗格空气/热场 → 2 相变/热传导/反应 → 3 元素 update（寿命/Ember 放热）
//!   → 4 移动（奇偶扫描 + moved 位图）→ 5 桥接桩 → 6 空块回收。
//! - 伪随机一律无状态 `hash(seed, SYS_ELEM, cell_key(x,y), tick, salt)`；禁浮点。

use crate::field::CoarseField;
use crate::rng::{cell_key, hash, SYS_ELEM};
use crate::tiles::TileLayer;
use std::sync::OnceLock;
use std::time::Instant;

pub const BLOCK: usize = 32;
pub const BLOCK_CELLS: usize = BLOCK * BLOCK;
pub const ELEM_KINDS: usize = 24;

// 元素 id（R-WG §4.2 v1 24 元素）
pub const K_EMPTY: u8 = 0;
pub const K_STONE: u8 = 1;
pub const K_WALL: u8 = 2;
pub const K_ICE: u8 = 3;
pub const K_SNOW: u8 = 4;
pub const K_WOOD: u8 = 5;
pub const K_LEAVES: u8 = 6;
pub const K_ASH: u8 = 7;
pub const K_SAND: u8 = 8;
pub const K_SOIL: u8 = 9;
pub const K_GRAVEL: u8 = 10;
pub const K_SALT: u8 = 11;
pub const K_SEED: u8 = 12;
pub const K_WATER: u8 = 13;
pub const K_LAVA: u8 = 14;
pub const K_OIL: u8 = 15;
pub const K_ACID: u8 = 16;
pub const K_MUD: u8 = 17;
pub const K_STEAM: u8 = 18;
pub const K_SMOKE: u8 = 19;
pub const K_GAS: u8 = 20;
pub const K_EMBER: u8 = 21;
pub const K_SPARK: u8 = 22;
pub const K_MAGIC: u8 = 23;

// 每用途 salt（R-WG §4.3：DIAGONAL/REACTION/SPREAD/LIFE…）
pub const SALT_CONDUCT: u64 = 1;
pub const SALT_REACTION: u64 = 2;
pub const SALT_DIAG: u64 = 3;
pub const SALT_SPREAD: u64 = 4;
pub const SALT_WIND: u64 = 5;

/// R-WG 的 `ElemKind` 枚举（与 id 常量一一对应；测试/可读性用）。
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ElemKind {
    Empty = 0,
    Stone,
    Wall,
    Ice,
    Snow,
    Wood,
    Leaves,
    Ash,
    Sand,
    Soil,
    Gravel,
    Salt,
    Seed,
    Water,
    Lava,
    Oil,
    Acid,
    Mud,
    Steam,
    Smoke,
    Gas,
    Ember,
    Spark,
    Magic,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cat {
    Static,
    Powder,
    Liquid,
    Gas,
    Energy,
}

#[derive(Clone, Copy, Debug)]
pub struct ElemDef {
    pub id: u8,
    pub name: &'static str,
    pub cat: Cat,
    /// 密度：可置换判据 `mover.density > target.density`（静态元素不可被置换）
    pub density: u8,
    pub dispersion: u8,
    pub viscosity: u8,
    /// 0..=250：每 tick 以 conduct/250 概率向 1 个随机 4 邻传导
    pub heat_conduct: u8,
    pub heat_capacity: u16,
    pub default_temp: i16,
    pub high_temp: i16,
    pub high_target: u8,
    pub low_temp: i16,
    pub low_target: u8,
    pub flammable: u8,
    /// 寿命（tick）；>0 时 `aux` 存剩余寿命（原型压缩到 u8 ≤255，见 README）
    pub life: u16,
    pub movable: bool,
    pub blocks_air: bool,
    pub corrosive: u8,
}

const NO_HI: i16 = i16::MAX;
const NO_LO: i16 = i16::MIN;

macro_rules! def {
    ($id:expr, $name:expr, $cat:expr, $dens:expr, $disp:expr, $visc:expr, $cond:expr, $cap:expr,
     $temp:expr, $hi:expr, $hit:expr, $lo:expr, $lot:expr, $flam:expr, $life:expr, $mov:expr, $blk:expr, $corr:expr) => {
        ElemDef {
            id: $id,
            name: $name,
            cat: $cat,
            density: $dens,
            dispersion: $disp,
            viscosity: $visc,
            heat_conduct: $cond,
            heat_capacity: $cap,
            default_temp: $temp,
            high_temp: $hi,
            high_target: $hit,
            low_temp: $lo,
            low_target: $lot,
            flammable: $flam,
            life: $life,
            movable: $mov,
            blocks_air: $blk,
            corrosive: $corr,
        }
    };
}

/// 元素定义表（24 项，索引 = id）。阈值单位 0.1 °C；相变用滞回避免 0 点振荡
/// （水 high=100.1 °C → Steam；蒸汽 low=100.0 °C → Water；冰 high=0.0 °C → Water；水 low=−0.1 °C → Ice）。
pub static DEFS: [ElemDef; ELEM_KINDS] = [
    def!(0, "Empty", Cat::Static, 0, 0, 0, 0, 1000, 200, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 0, 0, false, false, 0),
    def!(1, "Stone", Cat::Static, 255, 0, 255, 128, 800, 200, 11000, K_LAVA, NO_LO, K_EMPTY, 0, 0, false, true, 0),
    def!(2, "Wall", Cat::Static, 255, 0, 255, 0, 1000, 200, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 0, 0, false, true, 0),
    def!(3, "Ice", Cat::Static, 100, 0, 255, 200, 2100, -500, 0, K_WATER, NO_LO, K_EMPTY, 0, 0, false, true, 0),
    def!(4, "Snow", Cat::Static, 80, 0, 255, 60, 2100, -500, 0, K_WATER, NO_LO, K_EMPTY, 0, 0, false, false, 0),
    def!(5, "Wood", Cat::Static, 100, 0, 255, 40, 1200, 200, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 120, 0, false, true, 0),
    def!(6, "Leaves", Cat::Static, 80, 0, 255, 40, 1000, 200, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 200, 0, false, false, 0),
    def!(7, "Ash", Cat::Powder, 20, 0, 0, 30, 800, 400, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 0, 0, true, false, 0),
    def!(8, "Sand", Cat::Powder, 60, 0, 0, 50, 800, 200, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 0, 0, true, false, 0),
    def!(9, "Soil", Cat::Powder, 55, 0, 0, 50, 800, 200, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 0, 0, true, false, 0),
    def!(10, "Gravel", Cat::Powder, 65, 0, 0, 50, 800, 200, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 0, 0, true, false, 0),
    def!(11, "Salt", Cat::Powder, 50, 0, 0, 50, 800, 200, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 0, 0, true, false, 0),
    def!(12, "Seed", Cat::Powder, 40, 0, 0, 30, 800, 200, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 0, 0, true, false, 0),
    def!(13, "Water", Cat::Liquid, 30, 5, 0, 200, 4184, 200, 1001, K_STEAM, -1, K_ICE, 0, 0, true, false, 0),
    def!(14, "Lava", Cat::Liquid, 90, 2, 180, 40, 800, 12000, NO_HI, K_EMPTY, 7000, K_STONE, 0, 0, true, false, 0),
    def!(15, "Oil", Cat::Liquid, 20, 4, 60, 40, 1800, 200, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 160, 0, true, false, 0),
    def!(16, "Acid", Cat::Liquid, 32, 4, 40, 100, 2000, 200, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 0, 0, true, false, 200),
    def!(17, "Mud", Cat::Liquid, 35, 1, 200, 60, 3000, 200, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 0, 0, true, false, 0),
    def!(18, "Steam", Cat::Gas, 3, 0, 0, 80, 2000, 1100, NO_HI, K_EMPTY, 1000, K_WATER, 0, 200, true, false, 0),
    def!(19, "Smoke", Cat::Gas, 2, 0, 0, 30, 1000, 600, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 0, 100, true, false, 0),
    def!(20, "Gas", Cat::Gas, 1, 0, 0, 40, 1000, 200, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 200, 200, true, false, 0),
    def!(21, "Ember", Cat::Energy, 1, 0, 0, 60, 500, 6000, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 0, 20, true, false, 0),
    def!(22, "Spark", Cat::Energy, 1, 0, 0, 0, 500, 200, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 0, 4, false, false, 0),
    def!(23, "Magic", Cat::Static, 100, 0, 255, 0, 1000, 200, NO_HI, K_EMPTY, NO_LO, K_EMPTY, 0, 0, false, true, 0),
];

#[inline]
pub fn kind_name(k: u8) -> &'static str {
    DEFS[k as usize].name
}

/// 通用四阈值相变（R-WG §4.6）：`temp >= high_temp → high_target`；否则 `temp <= low_temp → low_target`。
/// 单位 0.1 °C；阈值对带滞回（见 DEFS 注释），无相变返回 `None`。
#[inline(always)]
pub fn phase_target(kind: u8, temp: i16) -> Option<u8> {
    let def = &DEFS[kind as usize];
    if temp >= def.high_temp && def.high_target != K_EMPTY {
        Some(def.high_target)
    } else if temp <= def.low_temp && def.low_target != K_EMPTY {
        Some(def.low_target)
    } else {
        None
    }
}

#[inline]
fn life_aux(kind: u8) -> u8 {
    let l = DEFS[kind as usize].life;
    if l > 0 { l.min(255) as u8 } else { 0 }
}

// ---------------------------------------------------------------------------
// 反应表（R-WG §4.7，15 条 / 9 类，规范化 a<=b；对无序 4 邻对匹配并交换结果）
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct Reaction {
    pub a: u8,
    pub b: u8,
    pub result_a: u8,
    pub result_b: u8,
    pub prob_permille: u16,
    pub temp_delta: i16,
    /// 低于此温度不反应（`i16::MIN` = 总是）
    pub needs_heat: i16,
    pub tag: u8,
}

pub const TAG_QUENCH: u8 = 1;
pub const TAG_EXTINGUISH: u8 = 2;
pub const TAG_CONDENSE: u8 = 3;
pub const TAG_CORRODE: u8 = 4;
pub const TAG_IGNITE: u8 = 5;
pub const TAG_BURN: u8 = 6;
pub const TAG_SPARK: u8 = 7;

/// 规范化反应表（a <= b）。数值取自 R-WG §4.7 示例表。
pub static REACTIONS: &[Reaction] = &[
    // Water + Lava → Steam + Stone（接触即凝固）
    Reaction { a: K_WATER, b: K_LAVA, result_a: K_STEAM, result_b: K_STONE, prob_permille: 1000, temp_delta: -200, needs_heat: i16::MIN, tag: TAG_QUENCH },
    // Water + Ember → Steam + Empty（灭火）
    Reaction { a: K_WATER, b: K_EMBER, result_a: K_STEAM, result_b: K_EMPTY, prob_permille: 800, temp_delta: -50, needs_heat: i16::MIN, tag: TAG_EXTINGUISH },
    // Ice + Steam → Ice + Water（冷凝）
    Reaction { a: K_ICE, b: K_STEAM, result_a: K_ICE, result_b: K_WATER, prob_permille: 300, temp_delta: 20, needs_heat: i16::MIN, tag: TAG_CONDENSE },
    // Snow + Steam → Snow + Water
    Reaction { a: K_SNOW, b: K_STEAM, result_a: K_SNOW, result_b: K_WATER, prob_permille: 300, temp_delta: 20, needs_heat: i16::MIN, tag: TAG_CONDENSE },
    // Stone + Acid → Empty + Acid（腐蚀）
    Reaction { a: K_STONE, b: K_ACID, result_a: K_EMPTY, result_b: K_ACID, prob_permille: 100, temp_delta: 0, needs_heat: i16::MIN, tag: TAG_CORRODE },
    // Wood + Acid → Ash + Acid
    Reaction { a: K_WOOD, b: K_ACID, result_a: K_ASH, result_b: K_ACID, prob_permille: 150, temp_delta: 0, needs_heat: i16::MIN, tag: TAG_CORRODE },
    // Wood/Leaves/Oil + Lava → Ember + Smoke（点燃）
    Reaction { a: K_WOOD, b: K_LAVA, result_a: K_EMBER, result_b: K_SMOKE, prob_permille: 600, temp_delta: 80, needs_heat: i16::MIN, tag: TAG_IGNITE },
    Reaction { a: K_LEAVES, b: K_LAVA, result_a: K_EMBER, result_b: K_SMOKE, prob_permille: 600, temp_delta: 80, needs_heat: i16::MIN, tag: TAG_IGNITE },
    Reaction { a: K_LAVA, b: K_OIL, result_a: K_SMOKE, result_b: K_EMBER, prob_permille: 600, temp_delta: 80, needs_heat: i16::MIN, tag: TAG_IGNITE },
    // Wood/Leaves/Oil + Ember → Smoke + Ember（蔓延；概率 ≈ flammable×3‰ 查表）
    Reaction { a: K_WOOD, b: K_EMBER, result_a: K_SMOKE, result_b: K_EMBER, prob_permille: 360, temp_delta: 40, needs_heat: i16::MIN, tag: TAG_BURN },
    Reaction { a: K_LEAVES, b: K_EMBER, result_a: K_SMOKE, result_b: K_EMBER, prob_permille: 600, temp_delta: 40, needs_heat: i16::MIN, tag: TAG_BURN },
    Reaction { a: K_OIL, b: K_EMBER, result_a: K_SMOKE, result_b: K_EMBER, prob_permille: 480, temp_delta: 40, needs_heat: i16::MIN, tag: TAG_BURN },
    // Gas + Ember → Smoke + Ember
    Reaction { a: K_GAS, b: K_EMBER, result_a: K_SMOKE, result_b: K_EMBER, prob_permille: 500, temp_delta: 100, needs_heat: i16::MIN, tag: TAG_BURN },
    // Gas/Oil + Spark → Ember + Ember
    Reaction { a: K_GAS, b: K_SPARK, result_a: K_EMBER, result_b: K_EMBER, prob_permille: 900, temp_delta: 60, needs_heat: i16::MIN, tag: TAG_SPARK },
    Reaction { a: K_OIL, b: K_SPARK, result_a: K_EMBER, result_b: K_EMBER, prob_permille: 900, temp_delta: 60, needs_heat: i16::MIN, tag: TAG_SPARK },
];

/// 按 `(min(a,b)*24 + max(a,b))` 的定长索引（无 HashMap；构建一次后只读）。
pub struct ReactionIndex {
    start: [u16; ELEM_KINDS * ELEM_KINDS + 1],
    items: Vec<Reaction>,
    /// `mask[k]` 的 bit n = 1 表示 (k,n) 存在反应（快速跳过无关邻格）
    pub mask: [u32; ELEM_KINDS],
}

impl ReactionIndex {
    fn build() -> Self {
        let nkeys = ELEM_KINDS * ELEM_KINDS;
        let mut counts = [0u16; ELEM_KINDS * ELEM_KINDS];
        let mut mask = [0u32; ELEM_KINDS];
        for r in REACTIONS {
            debug_assert!(r.a <= r.b && (r.a as usize) < ELEM_KINDS && (r.b as usize) < ELEM_KINDS);
            debug_assert!(r.prob_permille <= 1000);
            let key = r.a as usize * ELEM_KINDS + r.b as usize;
            counts[key] += 1;
            mask[r.a as usize] |= 1u32 << r.b;
            mask[r.b as usize] |= 1u32 << r.a;
        }
        let mut start = [0u16; ELEM_KINDS * ELEM_KINDS + 1];
        let mut acc = 0u16;
        for k in 0..nkeys {
            start[k] = acc;
            acc += counts[k];
        }
        start[nkeys] = acc;
        let mut cursor = start;
        let mut items = vec![REACTIONS[0]; acc as usize];
        for r in REACTIONS {
            let key = r.a as usize * ELEM_KINDS + r.b as usize;
            items[cursor[key] as usize] = *r;
            cursor[key] += 1;
        }
        Self { start, items, mask }
    }

    #[inline(always)]
    pub fn get(&self, a: u8, b: u8) -> &[Reaction] {
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        let key = lo as usize * ELEM_KINDS + hi as usize;
        let s = self.start[key] as usize;
        let e = self.start[key + 1] as usize;
        &self.items[s..e]
    }
}

pub fn reaction_index() -> &'static ReactionIndex {
    static IDX: OnceLock<ReactionIndex> = OnceLock::new();
    IDX.get_or_init(ReactionIndex::build)
}

// ---------------------------------------------------------------------------
// ElemChunk（持久 4096 B）与 ElemLayer
// ---------------------------------------------------------------------------

/// 持久部分 4096 B（4 B/格）：`kind` + `aux` + `temp_cx10`。`moved` 位图为瞬态，放在 `ElemLayer` 侧表。
pub struct ElemChunk {
    pub kind: [u8; BLOCK_CELLS],
    pub aux: [u8; BLOCK_CELLS],
    pub temp_cx10: [i16; BLOCK_CELLS],
}

impl ElemChunk {
    fn new() -> Self {
        Self {
            kind: [0u8; BLOCK_CELLS],
            aux: [0u8; BLOCK_CELLS],
            temp_cx10: [200i16; BLOCK_CELLS],
        }
    }
}

const _: () = assert!(std::mem::size_of::<ElemChunk>() == 4096);
/// 含瞬态 moved 位图：4.125 B/格（R-WG §4.10）。
pub const ELEM_BYTES_PER_CELL_PERSISTENT: f32 = 4.0;
pub const ELEM_BYTES_PER_CELL_TOTAL: f32 = 4.125;

#[derive(Clone, Copy, Debug, Default)]
pub struct ElemTickStats {
    pub active_blocks: u32,
    pub active_cells: u32,
    pub processed_cells: u32,
    pub backlog_cells: u32,
    pub coarse_active: u32,
    pub coarse_backlog: u32,
    pub transitions: u32,
    pub reactions: u32,
    pub updated: u32,
    pub moved: u32,
    pub bridged: u32,
    pub bounds_violations: u32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ElemTimings {
    pub field_ms: f64,
    pub transition_ms: f64,
    pub update_ms: f64,
    pub move_ms: f64,
    pub bridge_ms: f64,
}

const ORD_EVEN: [usize; 16] = [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30];
const ORD_ODD: [usize; 16] = [1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31];

pub struct ElemLayer {
    pub w: u32,
    pub h: u32,
    pub blocks_x: u32,
    pub blocks_y: u32,
    pub chunks: Vec<Option<Box<ElemChunk>>>,
    /// 瞬态：每块 128 B moved 位图 + 清除代次 tick
    pub moved: Vec<[u64; 16]>,
    pub moved_tick: Vec<u32>,
    /// 每块非空格数（0..=1024）
    pub counts: Vec<u16>,
    /// 脏块：自上次 rebuild 后被写入过
    pub dirty: Vec<bool>,
    /// 本 tick 活跃块（升序：count>0 或 dirty）
    pub active: Vec<u32>,
    /// 上限截断后实际处理的块序（未截断时 = active）
    pub work: Vec<u32>,
    /// 上一 tick 的活跃块快照（供天气使用）
    pub snapshot: Vec<u32>,
    /// 活跃元素格上限/tick（1024²→64_000、2048²→128_000；0=不限）
    pub cell_cap: u32,
    pub stats: ElemTickStats,
    /// 累计越界写尝试次数（测试断言 0；跨 tick 累计，不随 stats 清零）
    pub bounds_violations_total: u64,
    cur_tick32: u32,
    bridge: Vec<(u32, u32, u8)>,
}

impl ElemLayer {
    pub fn new(w: u32, h: u32) -> Self {
        let blocks_x = w / BLOCK as u32;
        let blocks_y = h / BLOCK as u32;
        let nb = (blocks_x as usize) * (blocks_y as usize);
        Self {
            w,
            h,
            blocks_x,
            blocks_y,
            chunks: (0..nb).map(|_| None).collect(),
            moved: vec![[0u64; 16]; nb],
            moved_tick: vec![u32::MAX; nb],
            counts: vec![0u16; nb],
            dirty: vec![false; nb],
            active: Vec::new(),
            work: Vec::new(),
            snapshot: Vec::new(),
            cell_cap: default_elem_cap(w),
            stats: ElemTickStats::default(),
            bounds_violations_total: 0,
            cur_tick32: u32::MAX,
            bridge: Vec::new(),
        }
    }

    #[inline(always)]
    fn block_of(&self, x: u32, y: u32) -> usize {
        ((y >> 5) * self.blocks_x + (x >> 5)) as usize
    }

    #[inline(always)]
    fn local_of(x: u32, y: u32) -> usize {
        (((y & 31) << 5) | (x & 31)) as usize
    }

    #[inline(always)]
    fn read_cell(&self, x: u32, y: u32) -> (u8, i16, u8) {
        let ci = self.block_of(x, y);
        let li = Self::local_of(x, y);
        match &self.chunks[ci] {
            Some(c) => (c.kind[li], c.temp_cx10[li], c.aux[li]),
            None => (K_EMPTY, 200, 0),
        }
    }

    #[inline(always)]
    pub fn get(&self, x: u32, y: u32) -> u8 {
        if x >= self.w || y >= self.h {
            return K_EMPTY;
        }
        self.read_cell(x, y).0
    }

    #[inline(always)]
    pub fn temp_of(&self, x: u32, y: u32) -> i16 {
        if x >= self.w || y >= self.h {
            return 200;
        }
        self.read_cell(x, y).1
    }

    /// 写入一格（维护 counts/dirty/懒分配）。kind==0 时写 Empty。
    #[inline]
    pub fn write_cell(&mut self, x: u32, y: u32, kind: u8, temp: i16, aux: u8) {
        let ci = self.block_of(x, y);
        let li = Self::local_of(x, y);
        if kind != K_EMPTY && self.chunks[ci].is_none() {
            self.chunks[ci] = Some(Box::new(ElemChunk::new()));
        }
        if let Some(c) = self.chunks[ci].as_mut() {
            let old = c.kind[li];
            if old == K_EMPTY && kind != K_EMPTY {
                self.counts[ci] += 1;
            } else if old != K_EMPTY && kind == K_EMPTY {
                self.counts[ci] -= 1;
            }
            c.kind[li] = kind;
            c.aux[li] = aux;
            c.temp_cx10[li] = temp;
            self.dirty[ci] = true;
        }
    }

    /// 公开放置接口（越界忽略并计入 bounds_violations）。
    pub fn set(&mut self, x: u32, y: u32, kind: u8, temp: i16, aux: u8) {
        if x >= self.w || y >= self.h {
            self.stats.bounds_violations += 1;
            self.bounds_violations_total += 1;
            return;
        }
        self.write_cell(x, y, kind, temp, aux);
    }

    /// 用元素默认温度与寿命放置。
    pub fn place(&mut self, x: u32, y: u32, kind: u8) {
        let d = &DEFS[kind as usize];
        self.set(x, y, kind, d.default_temp, life_aux(kind));
    }

    /// 灾害/神力用：把 (x,y) 的元素搬到空的 (nx,ny)（越界计入 bounds_violations）。
    pub fn move_elem(&mut self, x: u32, y: u32, nx: u32, ny: u32) -> bool {
        if x >= self.w || y >= self.h || nx >= self.w || ny >= self.h {
            self.stats.bounds_violations += 1;
            self.bounds_violations_total += 1;
            return false;
        }
        let (k, t, a) = self.read_cell(x, y);
        if k == K_EMPTY || self.read_cell(nx, ny).0 != K_EMPTY {
            return false;
        }
        self.write_cell(nx, ny, k, t, a);
        self.write_cell(x, y, K_EMPTY, 200, 0);
        true
    }

    #[inline]
    fn set_temp(&mut self, x: u32, y: u32, temp: i16) {
        let ci = self.block_of(x, y);
        let li = Self::local_of(x, y);
        if let Some(c) = self.chunks[ci].as_mut() {
            if c.kind[li] != K_EMPTY {
                c.temp_cx10[li] = temp;
            }
        }
    }

    #[inline]
    fn add_temp(&mut self, x: u32, y: u32, delta: i16) {
        let ci = self.block_of(x, y);
        let li = Self::local_of(x, y);
        if let Some(c) = self.chunks[ci].as_mut() {
            if c.kind[li] != K_EMPTY {
                c.temp_cx10[li] = c.temp_cx10[li].saturating_add(delta);
            }
        }
    }

    #[inline(always)]
    fn is_moved_ci(&self, ci: usize, li: usize) -> bool {
        if self.moved_tick[ci] != self.cur_tick32 {
            return false;
        }
        (self.moved[ci][li >> 6] >> (li & 63)) & 1 != 0
    }

    #[inline(always)]
    fn set_moved_ci(&mut self, ci: usize, li: usize) {
        if self.moved_tick[ci] != self.cur_tick32 {
            self.moved[ci] = [0u64; 16];
            self.moved_tick[ci] = self.cur_tick32;
        }
        self.moved[ci][li >> 6] |= 1u64 << (li & 63);
    }

    #[inline(always)]
    fn set_moved(&mut self, x: u32, y: u32) {
        let ci = self.block_of(x, y);
        let li = Self::local_of(x, y);
        self.set_moved_ci(ci, li);
    }

    #[inline]
    fn note_bridge(&mut self, x: u32, y: u32, kind: u8) {
        if matches!(kind, K_WATER | K_LAVA | K_ICE | K_EMBER | K_ASH) && self.bridge.len() < 131_072 {
            self.bridge.push((x, y, kind));
        }
    }

    /// 活跃块集合重建：`count > 0 || dirty`，升序。
    pub fn rebuild_active(&mut self) -> u32 {
        self.active.clear();
        let mut cells = 0u32;
        for ci in 0..self.counts.len() {
            let c = self.counts[ci] as u32;
            cells += c;
            if c > 0 || self.dirty[ci] {
                self.active.push(ci as u32);
            }
        }
        cells
    }

    /// 供测试：暴力扫描得到的活跃块集合（与 `active` 应一致）。
    pub fn active_set_bruteforce(&self) -> Vec<u32> {
        let mut v = Vec::new();
        for ci in 0..self.chunks.len() {
            let nonempty = match &self.chunks[ci] {
                Some(c) => c.kind.iter().any(|&k| k != K_EMPTY),
                None => false,
            };
            if nonempty || self.dirty[ci] {
                v.push(ci as u32);
            }
        }
        v
    }

    /// 非空格总数（测试/统计）。
    pub fn count_nonempty(&self) -> u32 {
        self.counts.iter().map(|&c| c as u32).sum()
    }

    pub fn count_kind(&self, kind: u8) -> u32 {
        let mut n = 0u32;
        for c in self.chunks.iter().flatten() {
            n += c.kind.iter().filter(|&&k| k == kind).count() as u32;
        }
        n
    }

    pub fn allocated_chunks(&self) -> u32 {
        self.chunks.iter().filter(|c| c.is_some()).count() as u32
    }

    /// 整步（不计时）。
    pub fn tick(&mut self, tick: u64, field: &mut CoarseField, tiles: &mut TileLayer, seed: u64) -> ElemTickStats {
        self.tick_impl(tick, field, tiles, seed, None)
    }

    /// 整步（带分项计时）。
    pub fn tick_timed(
        &mut self,
        tick: u64,
        field: &mut CoarseField,
        tiles: &mut TileLayer,
        seed: u64,
        tm: &mut ElemTimings,
    ) -> ElemTickStats {
        self.tick_impl(tick, field, tiles, seed, Some(tm))
    }

    fn tick_impl(
        &mut self,
        tick: u64,
        field: &mut CoarseField,
        tiles: &mut TileLayer,
        seed: u64,
        mut tm: Option<&mut ElemTimings>,
    ) -> ElemTickStats {
        let timed = tm.is_some();
        let mut t0 = if timed { Some(Instant::now()) } else { None };
        self.cur_tick32 = tick as u32;
        self.stats = ElemTickStats::default();

        // ---- 0) 活跃块集合 + 活跃格上限（超限按块轮转欠账 elem_backlog）----
        let active_cells = self.rebuild_active();
        self.snapshot.clear();
        self.snapshot.extend_from_slice(&self.active);
        self.work.clear();
        let mut processed_cells = 0u32;
        let cap = self.cell_cap;
        let n_act = self.active.len();
        if cap == 0 || active_cells <= cap || n_act == 0 {
            self.work.extend_from_slice(&self.active);
            processed_cells = active_cells;
        } else {
            let start = (tick as usize) % n_act;
            for k in 0..n_act {
                let ci = self.active[(start + k) % n_act] as usize;
                let c = self.counts[ci] as u32;
                if processed_cells + c > cap && processed_cells > 0 {
                    break;
                }
                self.work.push(ci as u32);
                processed_cells += c;
            }
        }
        self.stats.active_blocks = self.active.len() as u32;
        self.stats.active_cells = active_cells;
        self.stats.processed_cells = processed_cells;
        self.stats.backlog_cells = active_cells.saturating_sub(processed_cells);

        // ---- 1) 粗格空气/热场（只算活跃块覆盖 + 1 圈）----
        field.build_active(&self.work, self.blocks_x);
        field.update();
        self.stats.coarse_active = field.active.len() as u32;
        self.stats.coarse_backlog = field.backlog;
        if let (Some(t0v), Some(t)) = (t0, tm.as_deref_mut()) {
            t.field_ms = t0v.elapsed().as_secs_f64() * 1e3;
        }
        if timed {
            t0 = Some(Instant::now());
        }

        // ---- 2) 相变 / 热传导 / 反应 ----
        self.phase_transition(tick, field, seed);
        if let (Some(t0v), Some(t)) = (t0, tm.as_deref_mut()) {
            t.transition_ms = t0v.elapsed().as_secs_f64() * 1e3;
        }
        if timed {
            t0 = Some(Instant::now());
        }

        // ---- 3) 元素 update（寿命 / Ember 放热）----
        self.phase_update();
        if let (Some(t0v), Some(t)) = (t0, tm.as_deref_mut()) {
            t.update_ms = t0v.elapsed().as_secs_f64() * 1e3;
        }
        if timed {
            t0 = Some(Instant::now());
        }

        // ---- 4) 移动（奇偶扫描 + moved 位图）----
        self.phase_move(tick, seed, field);
        if let (Some(t0v), Some(t)) = (t0, tm.as_deref_mut()) {
            t.move_ms = t0v.elapsed().as_secs_f64() * 1e3;
        }
        if timed {
            t0 = Some(Instant::now());
        }

        // ---- 5) 桥接桩（批量去重、按 cell 升序）----
        self.phase_bridge(tiles);
        if let (Some(t0v), Some(t)) = (t0, tm.as_deref_mut()) {
            t.bridge_ms = t0v.elapsed().as_secs_f64() * 1e3;
        }

        // ---- 6) 空块回收（阶段末，确定性）+ 清除本 tick 活跃块的 dirty 标记 ----
        for &ci in &self.active {
            let ci = ci as usize;
            if self.counts[ci] == 0 && self.chunks[ci].is_some() {
                self.chunks[ci] = None;
            }
            self.dirty[ci] = false;
        }
        self.stats
    }

    // -----------------------------------------------------------------------
    // 2) 相变 / 热传导 / 反应
    // -----------------------------------------------------------------------
    fn phase_transition(&mut self, tick: u64, field: &CoarseField, seed: u64) {
        let idx = reaction_index();
        let work_len = self.work.len();
        for wi in 0..work_len {
            let ci = self.work[wi] as usize;
            if self.counts[ci] == 0 {
                continue;
            }
            let bx = (ci as u32 % self.blocks_x) as u32;
            let by = (ci as u32 / self.blocks_x) as u32;
            let x0 = bx << 5;
            let y0 = by << 5;
            for ly in 0..32u32 {
                for lx in 0..32u32 {
                    let li = ((ly << 5) | lx) as usize;
                    let (kind0, temp0, aux0) = match self.chunks[ci].as_ref() {
                        Some(c) => (c.kind[li], c.temp_cx10[li], c.aux[li]),
                        None => continue,
                    };
                    if kind0 == K_EMPTY || self.is_moved_ci(ci, li) {
                        continue;
                    }
                    let x = x0 + lx;
                    let y = y0 + ly;
                    let def = &DEFS[kind0 as usize];
                    let mut temp = temp0;

                    // 2a) 热传导：向 1 个随机 4 邻（仅非空邻格且温差≠0 时掷骰）；空邻格 → 环境弛豫
                    if def.heat_conduct > 0 {
                        let h = hash(seed, SYS_ELEM, cell_key(x, y), tick, SALT_CONDUCT);
                        if let Some((nx, ny)) = neighbor_xy(x, y, (h & 3) as u32, self.w, self.h) {
                            let (nk, nt, _) = self.read_cell(nx, ny);
                            if nk != K_EMPTY {
                                if nt != temp && ((h >> 8) % 250) < def.heat_conduct as u64 {
                                    let kb = DEFS[nk as usize].heat_capacity as i32;
                                    let ka = def.heat_capacity as i32;
                                    let diff = temp as i32 - nt as i32;
                                    let q = diff * kb / (ka + kb) / 4;
                                    if q != 0 {
                                        temp = (temp as i32 - q).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
                                        let nt2 = (nt as i32 + q).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
                                        self.set_temp(nx, ny, nt2);
                                    }
                                }
                            } else {
                                let amb = field.temp_at(x, y) as i32;
                                let d = amb - temp as i32;
                                if d != 0 {
                                    temp = (temp as i32 + (d >> 6)) as i16;
                                }
                            }
                        }
                    }

                    // 2b) 相变（四阈值：先高温后低温；变类型后本 tick 不再 update/移动）
                    let mut kind = kind0;
                    if let Some(nk) = phase_target(kind0, temp) {
                        kind = nk;
                        self.write_cell(x, y, kind, temp, life_aux(kind));
                        self.set_moved_ci(ci, li);
                        self.note_bridge(x, y, kind);
                        self.stats.transitions += 1;
                        continue;
                    }

                    // 2c) 反应：4 邻（N,E,S,W），只对 mask 命中的邻格掷骰
                    let mask = idx.mask[kind as usize];
                    if mask != 0 {
                        'react: for dir in 0..4u32 {
                            let (nx, ny) = match neighbor_xy(x, y, dir, self.w, self.h) {
                                Some(p) => p,
                                None => continue,
                            };
                            let (nk, nt, na) = self.read_cell(nx, ny);
                            if nk == K_EMPTY || (mask & (1u32 << nk)) == 0 {
                                continue;
                            }
                            for r in idx.get(kind, nk) {
                                if temp < r.needs_heat {
                                    continue;
                                }
                                let roll = hash(seed, SYS_ELEM, cell_key(x, y), tick, SALT_REACTION + dir as u64) % 1000;
                                if (roll as u16) < r.prob_permille {
                                    let (new_cell, new_nb) = if kind == r.a && nk == r.b {
                                        (r.result_a, r.result_b)
                                    } else {
                                        (r.result_b, r.result_a)
                                    };
                                    let ct = temp.saturating_add(r.temp_delta);
                                    let nt2 = nt.saturating_add(r.temp_delta);
                                    let caux = if new_cell == kind { aux0 } else { life_aux(new_cell) };
                                    let naux = if new_nb == nk { na } else { life_aux(new_nb) };
                                    self.write_cell(x, y, new_cell, ct, caux);
                                    self.write_cell(nx, ny, new_nb, nt2, naux);
                                    self.set_moved_ci(ci, li);
                                    self.set_moved(nx, ny);
                                    self.note_bridge(x, y, new_cell);
                                    self.note_bridge(nx, ny, new_nb);
                                    self.stats.reactions += 1;
                                    break 'react;
                                }
                            }
                        }
                        if self.is_moved_ci(ci, li) {
                            continue;
                        }
                    }

                    if temp != temp0 {
                        self.write_cell(x, y, kind, temp, aux0);
                    }
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // 3) 元素 update：寿命递减；Ember 对 4 邻放热
    // -----------------------------------------------------------------------
    fn phase_update(&mut self) {
        let work_len = self.work.len();
        for wi in 0..work_len {
            let ci = self.work[wi] as usize;
            if self.counts[ci] == 0 {
                continue;
            }
            let bx = (ci as u32 % self.blocks_x) as u32;
            let by = (ci as u32 / self.blocks_x) as u32;
            let x0 = bx << 5;
            let y0 = by << 5;
            for ly in 0..32u32 {
                for lx in 0..32u32 {
                    let li = ((ly << 5) | lx) as usize;
                    let (kind, aux) = match self.chunks[ci].as_ref() {
                        Some(c) => (c.kind[li], c.aux[li]),
                        None => continue,
                    };
                    if kind == K_EMPTY || self.is_moved_ci(ci, li) {
                        continue;
                    }
                    let def = &DEFS[kind as usize];
                    if def.life > 0 {
                        if aux <= 1 {
                            let x = x0 + lx;
                            let y = y0 + ly;
                            self.write_cell(x, y, K_EMPTY, 200, 0);
                            self.set_moved_ci(ci, li);
                        } else if let Some(c) = self.chunks[ci].as_mut() {
                            c.aux[li] = aux - 1;
                        }
                        self.stats.updated += 1;
                    }
                    if kind == K_EMBER {
                        let x = x0 + lx;
                        let y = y0 + ly;
                        for dir in 0..4u32 {
                            if let Some((nx, ny)) = neighbor_xy(x, y, dir, self.w, self.h) {
                                self.add_temp(nx, ny, 4);
                            }
                        }
                        self.stats.updated += 1;
                    }
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // 4) 移动：块内 y 自底向上、x 按 tick 奇偶交替；moved 位图防重入
    // -----------------------------------------------------------------------
    fn phase_move(&mut self, tick: u64, seed: u64, field: &CoarseField) {
        let work_len = self.work.len();
        let (order, order2): (&[usize; 16], &[usize; 16]) = if tick & 1 == 0 {
            (&ORD_EVEN, &ORD_ODD)
        } else {
            (&ORD_ODD, &ORD_EVEN)
        };
        for wi in 0..work_len {
            let ci = self.work[wi] as usize;
            if self.counts[ci] == 0 {
                continue;
            }
            let bx = (ci as u32 % self.blocks_x) as u32;
            let by = (ci as u32 / self.blocks_x) as u32;
            let x0 = bx << 5;
            let y0 = by << 5;
            for ly in (0..32u32).rev() {
                for pass in 0..2 {
                    let ord = if pass == 0 { order } else { order2 };
                    for &lxu in ord.iter() {
                        let lx = lxu as u32;
                        let li = ((ly << 5) | lx) as usize;
                        let kind = match self.chunks[ci].as_ref() {
                            Some(c) => c.kind[li],
                            None => continue,
                        };
                        if kind == K_EMPTY || self.is_moved_ci(ci, li) {
                            continue;
                        }
                        if !DEFS[kind as usize].movable {
                            continue;
                        }
                        let x = x0 + lx;
                        let y = y0 + ly;
                        self.try_move(kind, x, y, tick, seed, field);
                    }
                }
            }
        }
    }

    #[inline]
    fn can_into(mover: u8, target: u8) -> bool {
        if target == K_EMPTY {
            return true;
        }
        let td = &DEFS[target as usize];
        if td.cat == Cat::Static {
            return false;
        }
        DEFS[mover as usize].density > td.density
    }

    fn try_move(&mut self, kind: u8, x: u32, y: u32, tick: u64, seed: u64, field: &CoarseField) {
        let def = &DEFS[kind as usize];
        let w = self.w as i32;
        let h = self.h as i32;
        let xi = x as i32;
        let yi = y as i32;
        let cell = cell_key(x, y);
        match def.cat {
            Cat::Powder => {
                if yi + 1 < h {
                    if Self::can_into(kind, self.get(x, y + 1)) {
                        self.move_cell(x, y, x, y + 1);
                        return;
                    }
                    let hsh = hash(seed, SYS_ELEM, cell, tick, SALT_DIAG);
                    let first: i32 = if hsh & 1 == 0 { -1 } else { 1 };
                    for d in [first, -first] {
                        let nx = xi + d;
                        if nx >= 0 && nx < w && Self::can_into(kind, self.get(nx as u32, y + 1)) {
                            self.move_cell(x, y, nx as u32, y + 1);
                            return;
                        }
                    }
                }
            }
            Cat::Liquid => {
                // ① 下落
                if yi + 1 < h && Self::can_into(kind, self.get(x, y + 1)) {
                    self.move_cell(x, y, x, y + 1);
                    return;
                }
                // ② 斜下
                let hsh = hash(seed, SYS_ELEM, cell, tick, SALT_DIAG);
                let first: i32 = if hsh & 1 == 0 { -1 } else { 1 };
                if yi + 1 < h {
                    for d in [first, -first] {
                        let nx = xi + d;
                        if nx >= 0 && nx < w && Self::can_into(kind, self.get(nx as u32, y + 1)) {
                            self.move_cell(x, y, nx as u32, y + 1);
                            return;
                        }
                    }
                }
                // ③ 横向扩散：沿首选方向找 ≤dispersion 内最远可入格；否则另一方向
                let disp = def.dispersion as i32;
                if disp > 0 {
                    let hsh2 = hash(seed, SYS_ELEM, cell, tick, SALT_SPREAD);
                    let first: i32 = if hsh2 & 1 == 0 { -1 } else { 1 };
                    for d in [first, -first] {
                        let mut best: Option<u32> = None;
                        let mut k = 1;
                        while k <= disp {
                            let nx = xi + d * k;
                            if nx < 0 || nx >= w {
                                break;
                            }
                            let t = self.get(nx as u32, y);
                            if t == K_EMPTY {
                                best = Some(nx as u32);
                                k += 1;
                            } else if DEFS[t as usize].cat != Cat::Static
                                && def.density > DEFS[t as usize].density
                            {
                                best = Some(nx as u32);
                                break;
                            } else {
                                break;
                            }
                        }
                        if let Some(nx) = best {
                            self.move_cell(x, y, nx, y);
                            return;
                        }
                    }
                }
            }
            Cat::Gas | Cat::Energy => {
                // ① 上升
                let hsh = hash(seed, SYS_ELEM, cell, tick, SALT_DIAG);
                let first: i32 = if hsh & 1 == 0 { -1 } else { 1 };
                if yi > 0 {
                    if Self::can_into(kind, self.get(x, y - 1)) {
                        self.move_cell(x, y, x, y - 1);
                        return;
                    }
                    for d in [first, -first] {
                        let nx = xi + d;
                        if nx >= 0 && nx < w && Self::can_into(kind, self.get(nx as u32, y - 1)) {
                            self.move_cell(x, y, nx as u32, y - 1);
                            return;
                        }
                    }
                }
                // ② 横向随机（50% 概率漂移）
                for d in [first, -first] {
                    let nx = xi + d;
                    if nx >= 0 && nx < w && Self::can_into(kind, self.get(nx as u32, y)) {
                        if (hash(seed, SYS_ELEM, cell, tick, SALT_SPREAD) & 1) == 0 {
                            self.move_cell(x, y, nx as u32, y);
                            return;
                        }
                        break;
                    }
                }
                // ③ 粗格风平流（1/8 概率，方向 = sign(vx)）
                if def.cat == Cat::Gas || kind == K_EMBER {
                    let fi = ((y >> 2) * field.cw + (x >> 2)) as usize;
                    let v = field.vx[fi];
                    if v != 0 && (hash(seed, SYS_ELEM, cell, tick, SALT_WIND) & 7) == 0 {
                        let nx = xi + if v > 0 { 1 } else { -1 };
                        if nx >= 0 && nx < w && Self::can_into(kind, self.get(nx as u32, y)) {
                            self.move_cell(x, y, nx as u32, y);
                        }
                    }
                }
            }
            Cat::Static => {}
        }
    }

    /// 移动/置换：目标格得到 mover，源格得到原目标（空或被置换元素）；两格均置 moved 位。
    #[inline]
    fn move_cell(&mut self, x: u32, y: u32, nx: u32, ny: u32) {
        let (mk, mt, ma) = self.read_cell(x, y);
        let (tk, tt, ta) = self.read_cell(nx, ny);
        self.write_cell(nx, ny, mk, mt, ma);
        self.write_cell(x, y, tk, tt, ta);
        self.set_moved(x, y);
        self.set_moved(nx, ny);
        self.stats.moved += 1;
    }

    // -----------------------------------------------------------------------
    // 5) 桥接桩：按 (y,x) 排序去重后写 tile 的 moist / fire / ice 位
    // -----------------------------------------------------------------------
    fn phase_bridge(&mut self, tiles: &mut TileLayer) {
        if self.bridge.is_empty() {
            return;
        }
        self.bridge.sort_unstable_by_key(|t| (t.1, t.0));
        self.bridge.dedup_by_key(|t| (t.1, t.0));
        let mut bridged = 0u32;
        for &(x, y, k) in &self.bridge {
            let i = tiles.idx(x, y);
            match k {
                K_WATER => tiles.moist[i] = tiles.moist[i].saturating_add(2),
                K_ASH => tiles.moist[i] = tiles.moist[i].saturating_add(1),
                K_ICE => {
                    if tiles.ice_bits[i] < 1 {
                        tiles.ice_bits[i] = 1;
                    }
                }
                K_LAVA | K_EMBER => tiles.fire_bits[i] = 1,
                _ => {}
            }
            bridged += 1;
        }
        self.bridge.clear();
        self.stats.bridged = bridged;
    }
}

pub fn default_elem_cap(w: u32) -> u32 {
    match w {
        512 => 32_000,
        1024 => 64_000,
        2048 => 128_000,
        _ => 64_000,
    }
}

/// 方向邻居：0=N(y-1) 1=E(x+1) 2=S(y+1) 3=W(x-1)；越界返回 None。
#[inline(always)]
pub fn neighbor_xy(x: u32, y: u32, dir: u32, w: u32, h: u32) -> Option<(u32, u32)> {
    match dir {
        0 => {
            if y > 0 {
                Some((x, y - 1))
            } else {
                None
            }
        }
        1 => {
            if x + 1 < w {
                Some((x + 1, y))
            } else {
                None
            }
        }
        2 => {
            if y + 1 < h {
                Some((x, y + 1))
            } else {
                None
            }
        }
        _ => {
            if x > 0 {
                Some((x - 1, y))
            } else {
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::CoarseField;
    use crate::tiles::TileLayer;

    fn world(w: u32, h: u32) -> (ElemLayer, CoarseField, TileLayer) {
        (ElemLayer::new(w, h), CoarseField::new(w, h), TileLayer::new(1, w, h))
    }

    #[test]
    fn chunk_layout_is_4096_bytes_plus_transient_moved() {
        assert_eq!(std::mem::size_of::<ElemChunk>(), 4096);
        assert_eq!(BLOCK_CELLS, 1024);
        let e = ElemLayer::new(1024, 1024);
        assert_eq!(e.moved.len(), 1024);
        assert_eq!(std::mem::size_of_val(&e.moved[0]), 128);
        // 持久 4 B/格 + 瞬态 0.125 B/格 = 4.125 B/格
        assert!((ELEM_BYTES_PER_CELL_PERSISTENT + 0.125 - ELEM_BYTES_PER_CELL_TOTAL).abs() < 1e-6);
        // 24 个元素定义齐全，id 连续
        for (i, d) in DEFS.iter().enumerate() {
            assert_eq!(d.id as usize, i);
        }
        assert_eq!(DEFS.len(), ELEM_KINDS);
        // 12 个样例元素均有定义
        for k in [K_SAND, K_WATER, K_STEAM, K_SMOKE, K_EMBER, K_LAVA, K_OIL, K_ACID, K_ASH, K_SPARK, K_ICE, K_GAS] {
            assert!((k as usize) < ELEM_KINDS);
            assert!(!kind_name(k).is_empty());
        }
        // R-WG ElemKind 枚举与常量一致
        assert_eq!(ElemKind::Water as u8, K_WATER);
        assert_eq!(ElemKind::Ember as u8, K_EMBER);
        assert_eq!(ElemKind::Magic as u8, K_MAGIC);
    }

    #[test]
    fn phase_thresholds_with_hysteresis() {
        // 水 ↔ 蒸汽：Water high=1001 (100.1°C)；Steam low=1000 (100.0°C)
        assert_eq!(phase_target(K_WATER, 1001), Some(K_STEAM));
        assert_eq!(phase_target(K_WATER, 1000), None);
        assert_eq!(phase_target(K_STEAM, 1000), Some(K_WATER));
        assert_eq!(phase_target(K_STEAM, 1001), None);
        // 水 ↔ 冰：Water low=-1 (-0.1°C)；Ice high=0 (0.0°C)
        assert_eq!(phase_target(K_WATER, -1), Some(K_ICE));
        assert_eq!(phase_target(K_WATER, 0), None);
        assert_eq!(phase_target(K_ICE, 0), Some(K_WATER));
        assert_eq!(phase_target(K_ICE, -1), None);
        assert_eq!(phase_target(K_SNOW, 0), Some(K_WATER));
        // 熔岩 ↔ 石：Lava low=7000 (700°C)；Stone high=11000 (1100°C)
        assert_eq!(phase_target(K_LAVA, 7000), Some(K_STONE));
        assert_eq!(phase_target(K_LAVA, 7001), None);
        assert_eq!(phase_target(K_STONE, 11000), Some(K_LAVA));
        assert_eq!(phase_target(K_STONE, 10999), None);
        // 无相变元素
        assert_eq!(phase_target(K_SAND, 30000), None);
        assert_eq!(phase_target(K_EMPTY, 30000), None);

        // 集成：高于阈值 → tick 后变类型（带传导弛豫余量）
        let (mut e, mut f, mut t) = world(64, 64);
        e.set(5, 5, K_WATER, 1500, 0); // 150°C
        e.set(20, 5, K_ICE, 500, 0); // 50°C
        e.set(40, 5, K_LAVA, 300, 0); // 30°C
        e.tick(0, &mut f, &mut t, 1);
        assert_eq!(e.get(5, 5), K_STEAM, "hot water should boil");
        assert_eq!(e.get(20, 5), K_WATER, "ice above 0°C should melt");
        assert_eq!(e.get(40, 5), K_STONE, "cold lava should solidify");
    }

    #[test]
    fn reaction_table_is_valid() {
        let idx = reaction_index();
        let mut pairs = std::collections::BTreeSet::new();
        for r in REACTIONS {
            assert!(r.prob_permille <= 1000);
            assert!(r.a <= r.b);
            assert!((r.a as usize) < ELEM_KINDS && (r.b as usize) < ELEM_KINDS);
            assert!((r.result_a as usize) < ELEM_KINDS && (r.result_b as usize) < ELEM_KINDS);
            assert_ne!(r.a, K_EMPTY);
            assert_ne!(r.b, K_EMPTY);
            // 非永动：结果不能与原对完全相同且无温度变化
            assert!(!(r.result_a == r.a && r.result_b == r.b && r.temp_delta == 0 && r.prob_permille == 1000));
            pairs.insert((r.a, r.b));
            assert!(!idx.get(r.a, r.b).is_empty());
            assert!(!idx.get(r.b, r.a).is_empty());
        }
        assert!(pairs.len() >= 6, "need >= 6 distinct reactions, got {}", pairs.len());
        // 无反应对返回空
        assert!(idx.get(K_SAND, K_WATER).is_empty());
        assert!(idx.mask[K_WATER as usize] & (1 << K_LAVA) != 0);
        assert!(idx.mask[K_SAND as usize] == 0);
    }

    #[test]
    fn reaction_water_lava_gives_steam_stone() {
        let (mut e, mut f, mut t) = world(64, 64);
        e.set(10, 10, K_WATER, 200, 0);
        e.set(11, 10, K_LAVA, 12000, 0);
        e.tick(0, &mut f, &mut t, 7);
        assert_eq!(e.get(10, 10), K_STEAM);
        assert_eq!(e.get(11, 10), K_STONE);
        assert_eq!(e.count_nonempty(), 2, "2→2 reaction conserves cell count");
    }

    #[test]
    fn reaction_water_ember_ledger() {
        let (mut e, mut f, mut t) = world(64, 64);
        let pairs = 48u32;
        for k in 0..pairs {
            let x = 2 + (k % 16) * 3;
            let y = 4 + (k / 16) * 8;
            e.set(x, y, K_WATER, 200, 0);
            e.set(x + 1, y, K_EMBER, 6000, 20);
        }
        e.tick(0, &mut f, &mut t, 7);
        let steam = e.count_kind(K_STEAM);
        let water = e.count_kind(K_WATER);
        let ember = e.count_kind(K_EMBER);
        assert!(steam > 0 && steam < pairs, "steam={steam}");
        assert_eq!(water, pairs - steam, "each reaction consumes 1 Water");
        assert_eq!(ember, pairs - steam, "each reaction consumes 1 Ember");
        assert_eq!(e.count_nonempty(), 2 * pairs - steam, "Water+Ember→Steam+Empty: -1 cell per reaction");
    }

    #[test]
    fn reactions_acid_wood_ember_spark() {
        // Acid + Stone → Empty + Acid（酸不消耗）
        let (mut e, mut f, mut t) = world(64, 64);
        let pairs = 48u32;
        for k in 0..pairs {
            let x = 2 + (k % 16) * 3;
            let y = 4 + (k / 16) * 8;
            e.set(x, y, K_STONE, 200, 0);
            e.set(x + 1, y, K_ACID, 200, 0);
        }
        e.tick(0, &mut f, &mut t, 7);
        let stone = e.count_kind(K_STONE);
        assert!(stone < pairs, "acid should corrode some stone");
        assert_eq!(e.count_kind(K_ACID), pairs, "acid is not consumed in Stone+Acid→Empty+Acid");

        // Ember + Wood → Smoke + Ember（火粒保留，木→烟）
        let (mut e, mut f, mut t) = world(64, 64);
        for k in 0..pairs {
            let x = 2 + (k % 16) * 3;
            let y = 4 + (k / 16) * 8;
            e.set(x, y, K_WOOD, 200, 0);
            e.set(x + 1, y, K_EMBER, 6000, 20);
        }
        e.tick(0, &mut f, &mut t, 7);
        let smoke = e.count_kind(K_SMOKE);
        assert!(smoke > 0 && smoke < pairs, "smoke={smoke}");
        assert_eq!(e.count_kind(K_WOOD), pairs - smoke);
        assert_eq!(e.count_kind(K_EMBER), pairs, "ember persists after igniting wood");

        // Spark + Gas → Ember + Ember
        let (mut e, mut f, mut t) = world(64, 64);
        for k in 0..pairs {
            let x = 2 + (k % 16) * 3;
            let y = 4 + (k / 16) * 8;
            e.set(x, y, K_GAS, 200, 200);
            e.set(x + 1, y, K_SPARK, 200, 4);
        }
        e.tick(0, &mut f, &mut t, 7);
        let ember = e.count_kind(K_EMBER);
        assert!(ember > 0 && ember % 2 == 0, "ember={ember}");
        let reacted = ember / 2;
        assert_eq!(e.count_kind(K_GAS), pairs - reacted);
        assert_eq!(e.count_kind(K_SPARK), pairs - reacted);

        // Lava + Wood → Ember + Smoke
        let (mut e, mut f, mut t) = world(64, 64);
        for k in 0..pairs {
            let x = 2 + (k % 16) * 3;
            let y = 4 + (k / 16) * 8;
            e.set(x, y, K_WOOD, 200, 0);
            e.set(x + 1, y, K_LAVA, 12000, 0);
        }
        e.tick(0, &mut f, &mut t, 7);
        assert!(e.count_kind(K_SMOKE) > 0);
        assert!(e.count_kind(K_EMBER) > 0);
    }

    #[test]
    fn element_count_conserved_without_life_limited_kinds() {
        let (mut e, mut f, mut t) = world(64, 64);
        // 40 Water + 10 Lava：只发生 Water+Lava → Steam+Stone（2→2），Steam 寿命 200 tick
        for r in 0..4u32 {
            for c in 0..10u32 {
                e.set(10 + c, 10 + r, K_WATER, 200, 0);
            }
        }
        for c in 0..10u32 {
            e.set(10 + c, 14, K_LAVA, 12000, 0);
        }
        assert_eq!(e.count_nonempty(), 50);
        let mut saw_steam = false;
        for tick in 0..30u64 {
            e.tick(tick, &mut f, &mut t, 3);
            assert_eq!(e.count_nonempty(), 50, "count changed at tick {tick}");
            if e.count_kind(K_STEAM) > 0 {
                saw_steam = true;
            }
        }
        assert!(saw_steam, "water+lava should have produced steam");
    }

    #[test]
    fn active_block_set_tracks_inserts_removals_and_reclaim() {
        let mut e = ElemLayer::new(128, 128); // 4×4 块
        e.set(1, 1, K_SAND, 200, 0); // block 0
        e.set(33, 33, K_SAND, 200, 0); // block 5 = (1,1)
        e.set(97, 97, K_WALL, 200, 0); // block 15 = (3,3)
        let n = e.rebuild_active();
        assert_eq!(n, 3);
        assert_eq!(e.active, vec![0u32, 5, 15]);
        assert_eq!(e.active, e.active_set_bruteforce());
        // 清空 block 5 的格 → dirty 使其仍出现在本次活跃集
        e.write_cell(33, 33, K_EMPTY, 200, 0);
        e.rebuild_active();
        assert_eq!(e.active, e.active_set_bruteforce());
        assert!(e.active.contains(&5), "dirty block must be in active set");
        // tick 后空块回收；下一 tick 活跃集不再含 5
        let mut f = CoarseField::new(128, 128);
        let mut t = TileLayer::new(1, 128, 128);
        e.tick(0, &mut f, &mut t, 1);
        assert!(e.chunks[5].is_none(), "empty chunk should be reclaimed at end of tick");
        e.rebuild_active();
        assert_eq!(e.active, vec![0u32, 15]);
        assert_eq!(e.active, e.active_set_bruteforce());
        // 越界 set 计入 bounds_violations
        e.set(128, 0, K_SAND, 200, 0);
        assert_eq!(e.bounds_violations_total, 1);
    }

    #[test]
    fn movement_crosses_chunk_boundary_updating_counts() {
        let (mut e, mut f, mut t) = world(64, 64);
        e.set(30, 63, K_WALL, 200, 0); // block 0 左侧挡板
        e.set(31, 63, K_WATER, 200, 0); // 块 0 最右列底行
        e.tick(0, &mut f, &mut t, 5);
        assert_eq!(e.count_kind(K_WATER), 1);
        assert_eq!(e.count_kind(K_WALL), 1);
        // 64×64 = 2×2 块：底行属于块行 1 → 左块 2、右块 3
        assert_eq!(e.counts[2], 1, "block 2 should keep only the wall");
        assert_eq!(e.counts[3], 1, "water should have moved into block 3");
        assert!(e.chunks[3].is_some());
        let mut wx = None;
        for x in 32..64u32 {
            if e.get(x, 63) == K_WATER {
                wx = Some(x);
            }
        }
        assert!(wx.is_some(), "water should be in block 1 at bottom row");
        assert!(wx.unwrap() <= 36, "lateral spread bounded by dispersion 5");
        assert_eq!(e.count_nonempty(), 2);
    }

    #[test]
    fn sand_falls_one_cell_per_tick_and_water_spreads() {
        let (mut e, mut f, mut t) = world(64, 64);
        e.set(10, 0, K_SAND, 200, 0);
        e.tick(0, &mut f, &mut t, 5);
        assert_eq!(e.get(10, 0), K_EMPTY);
        assert_eq!(e.get(10, 1), K_SAND, "sand falls exactly 1 cell per tick");
        for tick in 1..5u64 {
            e.tick(tick, &mut f, &mut t, 5);
        }
        assert_eq!(e.get(10, 5), K_SAND);
        assert_eq!(e.count_nonempty(), 1);

        // 水落到底后横向铺开（≤dispersion=5 格/侧）
        let (mut e, mut f, mut t) = world(64, 64);
        for x in [29u32, 30, 31] {
            e.set(x, 63, K_WATER, 200, 0);
        }
        for tick in 0..40u64 {
            e.tick(tick, &mut f, &mut t, 9);
        }
        let mut xs = Vec::new();
        for x in 0..64u32 {
            if e.get(x, 63) == K_WATER {
                xs.push(x);
            }
        }
        assert_eq!(xs.len(), 3);
        assert!(xs.iter().max().unwrap() - xs.iter().min().unwrap() >= 2, "water should spread: {:?}", xs);
    }

    #[test]
    fn gas_rises_and_ember_has_life() {
        let (mut e, mut f, mut t) = world(64, 64);
        e.set(10, 30, K_GAS, 200, 200);
        e.tick(0, &mut f, &mut t, 5);
        assert_eq!(e.get(10, 29), K_GAS, "gas should rise 1 cell");
        assert_eq!(e.get(10, 30), K_EMPTY);

        // Ember 寿命 20 tick 后消失
        let (mut e, mut f, mut t) = world(64, 64);
        e.set(10, 10, K_EMBER, 6000, 20);
        for tick in 0..20u64 {
            e.tick(tick, &mut f, &mut t, 5);
        }
        assert_eq!(e.count_kind(K_EMBER), 0, "ember should die after 20 ticks");
        assert_eq!(e.count_nonempty(), 0);
    }

    #[test]
    fn bridge_stub_writes_tile_moist_and_fire() {
        let (mut e, mut f, mut t) = world(64, 64);
        let before = t.moist[t.idx(20, 5)];
        e.set(20, 5, K_ICE, 500, 0); // 50°C → 融为 Water → 桥接 moist+2
        e.tick(0, &mut f, &mut t, 1);
        assert_eq!(e.get(20, 5), K_WATER);
        assert_eq!(t.moist[t.idx(20, 5)], before + 2);
        assert_eq!(t.ice_bits[t.idx(20, 5)], 0, "melting ice does not set ice bit");
    }

    #[test]
    fn no_out_of_bounds_under_edge_stress() {
        let (mut e, mut f, mut t) = world(64, 64);
        let edge = [
            (0u32, 0u32), (63, 0), (0, 63), (63, 63), (31, 63), (32, 63), (0, 32), (63, 32),
            (31, 0), (32, 0), (31, 31), (32, 32),
        ];
        let kinds = [K_SAND, K_WATER, K_GAS, K_STEAM, K_EMBER, K_OIL, K_ACID, K_LAVA, K_SMOKE, K_SPARK, K_ICE, K_SAND];
        for (i, &(x, y)) in edge.iter().enumerate() {
            e.place(x, y, kinds[i % kinds.len()]);
        }
        // 随机 300 格（含边界附近）
        for i in 0..300u64 {
            let h0 = hash(77, SYS_ELEM, i, 0, 0xBEEF);
            let x = (h0 % 64) as u32;
            let y = ((h0 >> 32) % 64) as u32;
            if e.get(x, y) == 0 {
                e.place(x, y, kinds[(i as usize) % kinds.len()]);
            }
        }
        for tick in 0..250u64 {
            e.tick(tick, &mut f, &mut t, 77);
            assert_eq!(e.bounds_violations_total, 0, "bounds violation at tick {tick}");
            // 计数不变量：counts 之和 == 非空格数；每块 counts ≤ 1024
            let sum: u32 = e.counts.iter().map(|&c| c as u32).sum();
            assert_eq!(sum, e.count_nonempty());
            assert!(e.counts.iter().all(|&c| c <= 1024));
            // chunk 存在性与 counts 一致
            for ci in 0..e.chunks.len() {
                if let Some(c) = &e.chunks[ci] {
                    let real = c.kind.iter().filter(|&&k| k != 0).count() as u16;
                    assert_eq!(real, e.counts[ci], "counts[{}] mismatch", ci);
                } else {
                    assert_eq!(e.counts[ci], 0);
                }
            }
        }
    }
}
