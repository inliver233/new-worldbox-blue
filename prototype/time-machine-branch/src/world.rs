//! 玩具世界状态 + 确定性最小模拟（I-06 时间机器原型）。
//!
//! 目标不是玩法，而是给「时间轴 scrub / 关键帧快照 / If-世界分支 / 分支 diff」一个
//! **真实规模、真实布局、完全确定性（整数）**的玩具世界：
//! - 地形：`w×h` 格 × 16 B/格（16 个字节平面，平面主序：`plane * w*h + y*w + x`）；
//!   默认 1024² = 16 MiB 热层（可配 256²/512²）。
//! - 实体：定长 32 B 记录（默认 10,000 条；2k–20k 可配），按稳定 id 升序。
//! - 事件：定长 32 B 记录（死亡/出生/聚落/编年史/灾害/陨石/洪水等），按时间追加。
//! - 命令：定长 17 B（kind u8 + 4×u32），6 种：RaiseElev/WaterFlood/PaintBiome/Spawn/Kill/Meteor。
//! - 时钟/身份：`tick/epoch/seq/world_seed/world_id/branch_id/rng_state`。
//! - 增量累加器：`terrain_acc[2]`、`entity_acc[2]`（可加性 64 位哈希，随写入增量更新），
//!   用于每 tick O(1) 的 `state_hash()`；`world_hash()`/`base_state_hash()` 为全量 BLAKE3。
//!
//! 标记：本原型为 `[原型未迁移]` 的玩具模拟（不是生产 `wb_sim`），所有实测数字只用于
//! 机制验证与量级参考。

#![allow(dead_code)]

use std::collections::BTreeSet;

use crate::blake3;
use crate::rng::{SplitMix64, derive, fbm3, splitmix64};

// ---------------------------------------------------------------------------
// 常量
// ---------------------------------------------------------------------------
pub const PLANES: usize = 16;
pub const P_ELEV_LO: usize = 0;
pub const P_ELEV_HI: usize = 1;
pub const P_BIOME: usize = 2;
pub const P_MOIST: usize = 3;
pub const P_TEMP: usize = 4;
pub const P_VEG: usize = 5;
pub const P_TREE: usize = 6;
pub const P_WATER: usize = 7;
pub const P_FLAGS: usize = 8;
pub const P_FLOW: usize = 9;
pub const P_RES: usize = 10;
pub const P_STATE: usize = 11;
pub const P_OWNER_LO: usize = 12;
pub const P_OWNER_HI: usize = 13;
pub const P_RESERVED: usize = 14;
pub const P_RESERVED2: usize = 15;

pub const SEA_LEVEL: i16 = 540; // elev 0..3060 中的海平面
pub const ENV_UPDATES: usize = 24; // 每 tick 随机环境格更新数

pub const F_ALIVE: u8 = 1 << 0;
pub const F_SETTLER: u8 = 1 << 1;
pub const F_LEADER: u8 = 1 << 2;

pub const DOM_ENV: u64 = 1;
pub const DOM_ENTITY: u64 = 2;
pub const DOM_PERIODIC: u64 = 3;
pub const DOM_SPAWN: u64 = 4;
pub const DOM_EVENT: u64 = 5;

const SALT_T0: u64 = 0x9E37_79B9_7F4A_7C15;
const SALT_T1: u64 = 0xC2B2_AE3D_27D4_EB4F;
const SALT_E0: u64 = 0x1656_67B1_9E37_79F9;
const SALT_E1: u64 = 0xD1B5_4A32_D192_ED03;

// 事件 kind
pub const EV_SPAWN: u16 = 0;
pub const EV_DEATH: u16 = 1;
pub const EV_METEOR: u16 = 2;
pub const EV_FLOOD: u16 = 3;
pub const EV_SETTLE: u16 = 4;
pub const EV_HARVEST: u16 = 5;
pub const EV_DISASTER: u16 = 6;
pub const EV_CHRONICLE: u16 = 8;

// 命令 kind
pub const CMD_RAISE_ELEV: u8 = 0;
pub const CMD_WATER_FLOOD: u8 = 1;
pub const CMD_PAINT_BIOME: u8 = 2;
pub const CMD_SPAWN: u8 = 3;
pub const CMD_KILL: u8 = 4;
pub const CMD_METEOR: u8 = 5;

// ---------------------------------------------------------------------------
// 命令
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Command {
    pub kind: u8,
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

pub const CMD_BYTES: usize = 17;

impl Command {
    pub fn encode(&self) -> [u8; CMD_BYTES] {
        let mut b = [0u8; CMD_BYTES];
        b[0] = self.kind;
        b[1..5].copy_from_slice(&self.a.to_le_bytes());
        b[5..9].copy_from_slice(&self.b.to_le_bytes());
        b[9..13].copy_from_slice(&self.c.to_le_bytes());
        b[13..17].copy_from_slice(&self.d.to_le_bytes());
        b
    }
    pub fn decode(b: &[u8]) -> Command {
        Command {
            kind: b[0],
            a: u32::from_le_bytes([b[1], b[2], b[3], b[4]]),
            b: u32::from_le_bytes([b[5], b[6], b[7], b[8]]),
            c: u32::from_le_bytes([b[9], b[10], b[11], b[12]]),
            d: u32::from_le_bytes([b[13], b[14], b[15], b[16]]),
        }
    }
}

// ---------------------------------------------------------------------------
// 实体 / 事件
// ---------------------------------------------------------------------------
pub const ENTITY_BYTES: usize = 32;
pub const EVENT_BYTES: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Entity {
    pub id: u32,
    pub kind: u16,
    pub x: u16,
    pub y: u16,
    pub hp: i16,
    pub energy: u16,
    pub age: u16,
    pub role: u8,
    pub flags: u8,
    pub home: u16,
    pub last_tick: u32,
    pub data: u32,
    pub reserved: u32,
}

impl Entity {
    pub fn encode(&self) -> [u8; ENTITY_BYTES] {
        let mut b = [0u8; ENTITY_BYTES];
        b[0..4].copy_from_slice(&self.id.to_le_bytes());
        b[4..6].copy_from_slice(&self.kind.to_le_bytes());
        b[6..8].copy_from_slice(&self.x.to_le_bytes());
        b[8..10].copy_from_slice(&self.y.to_le_bytes());
        b[10..12].copy_from_slice(&self.hp.to_le_bytes());
        b[12..14].copy_from_slice(&self.energy.to_le_bytes());
        b[14..16].copy_from_slice(&self.age.to_le_bytes());
        b[16] = self.role;
        b[17] = self.flags;
        b[18..20].copy_from_slice(&self.home.to_le_bytes());
        b[20..24].copy_from_slice(&self.last_tick.to_le_bytes());
        b[24..28].copy_from_slice(&self.data.to_le_bytes());
        b[28..32].copy_from_slice(&self.reserved.to_le_bytes());
        b
    }
    pub fn decode(b: &[u8]) -> Entity {
        Entity {
            id: u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
            kind: u16::from_le_bytes([b[4], b[5]]),
            x: u16::from_le_bytes([b[6], b[7]]),
            y: u16::from_le_bytes([b[8], b[9]]),
            hp: i16::from_le_bytes([b[10], b[11]]),
            energy: u16::from_le_bytes([b[12], b[13]]),
            age: u16::from_le_bytes([b[14], b[15]]),
            role: b[16],
            flags: b[17],
            home: u16::from_le_bytes([b[18], b[19]]),
            last_tick: u32::from_le_bytes([b[20], b[21], b[22], b[23]]),
            data: u32::from_le_bytes([b[24], b[25], b[26], b[27]]),
            reserved: u32::from_le_bytes([b[28], b[29], b[30], b[31]]),
        }
    }
    #[inline]
    pub fn alive(&self) -> bool {
        self.flags & F_ALIVE != 0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Event {
    pub id: u32,
    pub tick: u64,
    pub kind: u16,
    pub importance: u8,
    pub actor: u32,
    pub target: u32,
    pub x: u16,
    pub y: u16,
    pub param: u32,
}

impl Event {
    pub fn encode(&self) -> [u8; EVENT_BYTES] {
        let mut b = [0u8; EVENT_BYTES];
        b[0..4].copy_from_slice(&self.id.to_le_bytes());
        b[4..12].copy_from_slice(&self.tick.to_le_bytes());
        b[12..14].copy_from_slice(&self.kind.to_le_bytes());
        b[14] = self.importance;
        b[15] = 0;
        b[16..20].copy_from_slice(&self.actor.to_le_bytes());
        b[20..24].copy_from_slice(&self.target.to_le_bytes());
        b[24..26].copy_from_slice(&self.x.to_le_bytes());
        b[26..28].copy_from_slice(&self.y.to_le_bytes());
        b[28..32].copy_from_slice(&self.param.to_le_bytes());
        b
    }
    pub fn decode(b: &[u8]) -> Event {
        Event {
            id: u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
            tick: u64::from_le_bytes([b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11]]),
            kind: u16::from_le_bytes([b[12], b[13]]),
            importance: b[14],
            actor: u32::from_le_bytes([b[16], b[17], b[18], b[19]]),
            target: u32::from_le_bytes([b[20], b[21], b[22], b[23]]),
            x: u16::from_le_bytes([b[24], b[25]]),
            y: u16::from_le_bytes([b[26], b[27]]),
            param: u32::from_le_bytes([b[28], b[29], b[30], b[31]]),
        }
    }
    pub fn kind_name(&self) -> &'static str {
        match self.kind {
            EV_SPAWN => "Spawn",
            EV_DEATH => "Death",
            EV_METEOR => "Meteor",
            EV_FLOOD => "Flood",
            EV_SETTLE => "Settle",
            EV_HARVEST => "Harvest",
            EV_DISASTER => "Disaster",
            EV_CHRONICLE => "Chronicle",
            _ => "Other",
        }
    }
}

// ---------------------------------------------------------------------------
// 指标
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Metrics {
    pub population: u32,
    pub settlements: u32,
    pub realms: u32,
    pub food: u64,
    pub water_cells: u32,
    pub elev_sum: u64,
    pub events_count: u32,
}

// ---------------------------------------------------------------------------
// 增量哈希混合
// ---------------------------------------------------------------------------
#[inline]
fn mix_cell(cell: &[u8; 16], idx: u32, salt: u64) -> u64 {
    let a = u64::from_le_bytes([cell[0], cell[1], cell[2], cell[3], cell[4], cell[5], cell[6], cell[7]]);
    let b = u64::from_le_bytes([cell[8], cell[9], cell[10], cell[11], cell[12], cell[13], cell[14], cell[15]]);
    let mut h = salt ^ (idx as u64).wrapping_mul(SALT_T0);
    h = splitmix64(h ^ a);
    h = splitmix64(h ^ b);
    h
}

#[inline]
fn mix_entity(e: &Entity, salt: u64) -> u64 {
    let a = ((e.id as u64) << 32) | ((e.kind as u64) << 16) | ((e.role as u64) << 8) | (e.flags as u64);
    let b = ((e.x as u64) << 48) | ((e.y as u64) << 32) | (e.home as u64);
    let c = ((e.hp as u16 as u64) << 48) | ((e.energy as u64) << 32) | (e.age as u64);
    let d = ((e.last_tick as u64) << 32) | (e.data as u64);
    let mut h = salt ^ a.wrapping_mul(SALT_T0);
    h = splitmix64(h ^ b);
    h = splitmix64(h ^ c);
    h = splitmix64(h ^ d);
    h
}

pub fn derive_world_id(seed: u64) -> [u8; 16] {
    let mut h = blake3::Hasher::new();
    h.update(b"WTM-WORLD-ID-v1");
    h.update_u64(seed);
    let d = h.finalize();
    let mut out = [0u8; 16];
    out.copy_from_slice(&d[0..16]);
    out
}

pub fn derive_branch_world_id(parent_world_id: &[u8; 16], branch_id: u64) -> [u8; 16] {
    let mut h = blake3::Hasher::new();
    h.update(b"WTM-BRANCH-ID-v1");
    h.update(parent_world_id);
    h.update_u64(branch_id);
    let d = h.finalize();
    let mut out = [0u8; 16];
    out.copy_from_slice(&d[0..16]);
    out
}

// ---------------------------------------------------------------------------
// World
// ---------------------------------------------------------------------------
#[derive(Clone)]
pub struct World {
    pub w: u16,
    pub h: u16,
    /// 平面主序：`terrain[p * n + y*w + x]`，16 平面。
    pub terrain: Vec<u8>,
    /// 按 id 升序；死亡实体保留（flags 清 F_ALIVE），id 单调不回填。
    pub entities: Vec<Entity>,
    pub events: Vec<Event>,
    pub tick: u64,
    pub epoch: u32,
    pub seq: u64,
    pub world_seed: u64,
    pub world_id: [u8; 16],
    /// 0 = 主线；>0 = 分支命名空间（只进身份字段，不进 base_state_hash）。
    pub branch_id: u64,
    pub rng_state: u64,
    pub next_entity_id: u32,
    pub next_event_id: u32,
    pub metrics: Metrics,
    pub terrain_acc: [u64; 2],
    pub entity_acc: [u64; 2],
}

impl World {
    #[inline]
    pub fn n_cells(&self) -> usize {
        self.w as usize * self.h as usize
    }

    /// 生成合成世界（噪声地形 + 实体），确定性。
    pub fn new(seed: u64, w: u16, h: u16, n_entities: u32) -> World {
        assert!(w > 0 && h > 0 && w % 64 == 0 && h % 64 == 0, "w/h must be multiples of 64");
        let n = w as usize * h as usize;
        let mut terrain = vec![0u8; PLANES * n];
        let wu = w as u32;
        for y in 0..h as u32 {
            for x in 0..wu {
                let idx = y as usize * w as usize + x as usize;
                let e0 = fbm3(x, y, 96, seed ^ 0x1111_1111) as i32;
                let e1 = fbm3(x, y, 24, seed ^ 0x2222_2222) as i32;
                let elev = (e0 * 3 + e1) / 4; // 0..255
                let elev16 = (elev * 12) as i16; // 0..3060
                let eb = elev16.to_le_bytes();
                terrain[P_ELEV_LO * n + idx] = eb[0];
                terrain[P_ELEV_HI * n + idx] = eb[1];
                let moist = fbm3(x, y, 128, seed ^ 0x3333_3333) as u8;
                let temp = fbm3(x, y, 160, seed ^ 0x4444_4444) as u8;
                let water = if elev16 < SEA_LEVEL {
                    (((SEA_LEVEL - elev16) / 8).clamp(1, 255)) as u8
                } else {
                    0
                };
                terrain[P_MOIST * n + idx] = moist;
                terrain[P_TEMP * n + idx] = temp;
                terrain[P_WATER * n + idx] = water;
                let veg = if water > 0 {
                    0
                } else {
                    ((moist as u32 * (255 - temp as u32)) / 255).min(255) as u8
                };
                terrain[P_VEG * n + idx] = veg;
                let tree = if veg > 190 && fbm3(x, y, 32, seed ^ 0x5555_5555) > 150 {
                    1 + veg / 64
                } else {
                    0
                };
                terrain[P_TREE * n + idx] = tree;
                let biome = if water > 0 {
                    0
                } else if elev16 > 2200 {
                    5
                } else if temp > 170 {
                    if moist > 110 { 2 } else { 1 }
                } else if moist > 140 {
                    3
                } else {
                    4
                };
                terrain[P_BIOME * n + idx] = biome;
                terrain[P_FLAGS * n + idx] = 0;
                terrain[P_FLOW * n + idx] = if water > 0 { 1 } else { 0 };
                terrain[P_RES * n + idx] = (fbm3(x, y, 48, seed ^ 0x6666_6666) / 64) as u8;
                terrain[P_STATE * n + idx] = 0;
                let owner = ((fbm3(x, y, 256, seed ^ 0x7777_7777) / 32) as u16) & 0x3F;
                terrain[P_OWNER_LO * n + idx] = owner as u8;
                terrain[P_OWNER_HI * n + idx] = 0;
                terrain[P_RESERVED * n + idx] = 0;
                terrain[P_RESERVED2 * n + idx] = 0;
            }
        }
        let mut wld = World {
            w,
            h,
            terrain,
            entities: Vec::new(),
            events: Vec::new(),
            tick: 0,
            epoch: 0,
            seq: 0,
            world_seed: seed,
            world_id: derive_world_id(seed),
            branch_id: 0,
            rng_state: splitmix64(seed ^ 0xBEEF_1234),
            next_entity_id: 1,
            next_event_id: 1,
            metrics: Metrics::default(),
            terrain_acc: [0, 0],
            entity_acc: [0, 0],
        };
        // 初始化地形累加器与指标
        let mut t0 = 0u64;
        let mut t1 = 0u64;
        let mut water = 0u32;
        let mut elev_sum = 0u64;
        let mut cell = [0u8; 16];
        for idx in 0..n {
            for p in 0..PLANES {
                cell[p] = wld.terrain[p * n + idx];
            }
            t0 = t0.wrapping_add(mix_cell(&cell, idx as u32, SALT_T0));
            t1 = t1.wrapping_add(mix_cell(&cell, idx as u32, SALT_T1));
            if cell[P_WATER] > 0 {
                water += 1;
            }
            elev_sum += i16::from_le_bytes([cell[P_ELEV_LO], cell[P_ELEV_HI]]) as u64;
        }
        wld.terrain_acc = [t0, t1];
        wld.metrics.water_cells = water;
        wld.metrics.elev_sum = elev_sum;
        // 初始实体
        let mut sm = SplitMix64::new(seed ^ 0x1234_5678_9ABC_DEF0);
        for _ in 0..n_entities {
            let r1 = sm.next_u64();
            let r2 = sm.next_u64();
            let x = (r1 % w as u64) as u16;
            let y = ((r1 >> 32) % h as u64) as u16;
            let kind = ((r2 >> 8) % 4) as u16;
            wld.spawn_entity(kind, x, y);
        }
        wld
    }

    #[inline]
    pub fn plane_offset(&self, x: usize, y: usize, p: usize) -> usize {
        p * (self.w as usize * self.h as usize) + y * self.w as usize + x
    }

    #[inline]
    pub fn cell_idx(&self, idx: usize) -> [u8; 16] {
        let n = self.w as usize * self.h as usize;
        let mut c = [0u8; 16];
        for p in 0..PLANES {
            c[p] = self.terrain[p * n + idx];
        }
        c
    }

    #[inline]
    pub fn cell_at(&self, x: usize, y: usize) -> [u8; 16] {
        let idx = y * self.w as usize + x;
        self.cell_idx(idx)
    }

    /// 写入一格（更新累加器与 water/elev 指标）。
    #[inline]
    pub fn write_cell_idx(&mut self, idx: usize, cell: &[u8; 16]) {
        let n = self.w as usize * self.h as usize;
        let mut old = [0u8; 16];
        for p in 0..PLANES {
            old[p] = self.terrain[p * n + idx];
        }
        if old == *cell {
            return;
        }
        let o0 = mix_cell(&old, idx as u32, SALT_T0);
        let o1 = mix_cell(&old, idx as u32, SALT_T1);
        for p in 0..PLANES {
            self.terrain[p * n + idx] = cell[p];
        }
        let n0 = mix_cell(cell, idx as u32, SALT_T0);
        let n1 = mix_cell(cell, idx as u32, SALT_T1);
        self.terrain_acc[0] = self.terrain_acc[0].wrapping_sub(o0).wrapping_add(n0);
        self.terrain_acc[1] = self.terrain_acc[1].wrapping_sub(o1).wrapping_add(n1);
        let ow = old[P_WATER] > 0;
        let nw = cell[P_WATER] > 0;
        if ow != nw {
            if nw {
                self.metrics.water_cells += 1;
            } else {
                self.metrics.water_cells -= 1;
            }
        }
        let oe = i16::from_le_bytes([old[P_ELEV_LO], old[P_ELEV_HI]]) as i64;
        let ne = i16::from_le_bytes([cell[P_ELEV_LO], cell[P_ELEV_HI]]) as i64;
        self.metrics.elev_sum = (self.metrics.elev_sum as i64 + (ne - oe)) as u64;
    }

    pub fn set_cell_at(&mut self, x: usize, y: usize, cell: &[u8; 16]) {
        let idx = y * self.w as usize + x;
        self.write_cell_idx(idx, cell);
    }

    #[inline]
    fn update_entity_acc(&mut self, old: Entity, new: Entity) {
        let o0 = mix_entity(&old, SALT_E0);
        let o1 = mix_entity(&old, SALT_E1);
        let n0 = mix_entity(&new, SALT_E0);
        let n1 = mix_entity(&new, SALT_E1);
        self.entity_acc[0] = self.entity_acc[0].wrapping_sub(o0).wrapping_add(n0);
        self.entity_acc[1] = self.entity_acc[1].wrapping_sub(o1).wrapping_add(n1);
    }

    pub fn spawn_entity(&mut self, kind: u16, x: u16, y: u16) -> u32 {
        let id = self.next_entity_id;
        self.next_entity_id += 1;
        let r = derive(self.world_seed, DOM_SPAWN, id as u64, self.tick);
        let role = match kind {
            0 => 1u8,
            1 => 2u8,
            2 => 0u8,
            _ => 3u8,
        };
        let mut flags = F_ALIVE;
        if role == 2 {
            flags |= F_SETTLER;
        }
        if role == 3 {
            flags |= F_LEADER;
        }
        let e = Entity {
            id,
            kind,
            x: x % self.w,
            y: y % self.h,
            hp: 100 + (r & 0x3f) as i16,
            energy: 150 + ((r >> 8) & 0x7f) as u16,
            age: 0,
            role,
            flags,
            home: ((r >> 16) & 0xFF) as u16,
            last_tick: self.tick as u32,
            data: (r >> 32) as u32,
            reserved: 0,
        };
        // 单调 id → 直接 push 保持升序
        self.entities.push(e);
        let a0 = mix_entity(&e, SALT_E0);
        let a1 = mix_entity(&e, SALT_E1);
        self.entity_acc[0] = self.entity_acc[0].wrapping_add(a0);
        self.entity_acc[1] = self.entity_acc[1].wrapping_add(a1);
        self.metrics.population += 1;
        self.metrics.food += e.energy as u64;
        id
    }

    fn kill_entity_idx(&mut self, i: usize) -> bool {
        let old = self.entities[i];
        if !old.alive() {
            return false;
        }
        let mut new = old;
        new.flags &= !F_ALIVE;
        self.entities[i] = new;
        self.update_entity_acc(old, new);
        self.metrics.population -= 1;
        self.metrics.food -= old.energy as u64;
        true
    }

    pub fn kill_entity_by_id(&mut self, id: u32) -> bool {
        if let Ok(i) = self.entities.binary_search_by_key(&id, |e| e.id) {
            return self.kill_entity_idx(i);
        }
        false
    }

    pub fn emit(&mut self, kind: u16, importance: u8, actor: u32, target: u32, x: u16, y: u16, param: u32) -> u32 {
        let id = self.next_event_id;
        self.next_event_id += 1;
        self.events.push(Event {
            id,
            tick: self.tick,
            kind,
            importance,
            actor,
            target,
            x: x % self.w,
            y: y % self.h,
            param,
        });
        self.metrics.events_count += 1;
        id
    }

    pub fn apply_command(&mut self, c: &Command) {
        let w_i = self.w as i32;
        let h_i = self.h as i32;
        let w = self.w as usize;
        let h = self.h as usize;
        match c.kind {
            CMD_RAISE_ELEV => {
                let x = (c.a as usize) % w;
                let y = (c.b as usize) % h;
                let idx = y * w + x;
                let mut cell = self.cell_idx(idx);
                let e = i16::from_le_bytes([cell[P_ELEV_LO], cell[P_ELEV_HI]]) as i32;
                let ne = (e + c.c as i32).clamp(0, 3000) as i16;
                let b = ne.to_le_bytes();
                cell[P_ELEV_LO] = b[0];
                cell[P_ELEV_HI] = b[1];
                cell[P_WATER] = if ne < SEA_LEVEL { ((SEA_LEVEL - ne) / 8).clamp(1, 255) as u8 } else { 0 };
                self.write_cell_idx(idx, &cell);
            }
            CMD_WATER_FLOOD => {
                let cx = c.a as i32;
                let cy = c.b as i32;
                let r = (c.c as i32).clamp(0, 8);
                for dy in -r..=r {
                    for dx in -r..=r {
                        if dx * dx + dy * dy <= r * r {
                            let x = (cx + dx).rem_euclid(w_i) as usize;
                            let y = (cy + dy).rem_euclid(h_i) as usize;
                            let idx = y * w + x;
                            let mut cell = self.cell_idx(idx);
                            if cell[P_WATER] == 0 || cell[P_MOIST] < 255 {
                                cell[P_WATER] = cell[P_WATER].max(1);
                                cell[P_MOIST] = 255;
                                self.write_cell_idx(idx, &cell);
                            }
                        }
                    }
                }
                self.emit(EV_FLOOD, 55, 0, 0, (cx.rem_euclid(w_i)) as u16, (cy.rem_euclid(h_i)) as u16, c.c);
            }
            CMD_PAINT_BIOME => {
                let cx = c.a as i32;
                let cy = c.b as i32;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let x = (cx + dx).rem_euclid(w_i) as usize;
                        let y = (cy + dy).rem_euclid(h_i) as usize;
                        let idx = y * w + x;
                        let mut cell = self.cell_idx(idx);
                        cell[P_BIOME] = (c.c as u8) & 7;
                        self.write_cell_idx(idx, &cell);
                    }
                }
            }
            CMD_SPAWN => {
                let kind = (c.a & 3) as u16;
                let x = (c.b as u16) % self.w;
                let y = (c.c as u16) % self.h;
                let id = self.spawn_entity(kind, x, y);
                self.emit(EV_SPAWN, 30, id, 0, x, y, kind as u32);
            }
            CMD_KILL => {
                if self.kill_entity_by_id(c.a) {
                    self.emit(EV_DEATH, 35, c.a, 0, 0, 0, 0);
                }
            }
            CMD_METEOR => {
                let cx = c.a as i32;
                let cy = c.b as i32;
                let r = (c.c as i32).clamp(0, 16);
                for dy in -r..=r {
                    for dx in -r..=r {
                        if dx * dx + dy * dy <= r * r {
                            let x = (cx + dx).rem_euclid(w_i) as usize;
                            let y = (cy + dy).rem_euclid(h_i) as usize;
                            let idx = y * w + x;
                            let mut cell = self.cell_idx(idx);
                            let e = i16::from_le_bytes([cell[P_ELEV_LO], cell[P_ELEV_HI]]);
                            let ne = (e as i32 - 300).max(0) as i16;
                            let b = ne.to_le_bytes();
                            cell[P_ELEV_LO] = b[0];
                            cell[P_ELEV_HI] = b[1];
                            cell[P_VEG] = 0;
                            cell[P_TREE] = 0;
                            cell[P_BIOME] = 0;
                            cell[P_WATER] = if ne < SEA_LEVEL { 1 } else { 0 };
                            self.write_cell_idx(idx, &cell);
                        }
                    }
                }
                let r2 = r * r;
                let mut killed = 0u32;
                for i in 0..self.entities.len() {
                    let e = self.entities[i];
                    if e.alive() {
                        let dx = e.x as i32 - cx;
                        let dy = e.y as i32 - cy;
                        if dx * dx + dy * dy <= r2 && self.kill_entity_idx(i) {
                            killed += 1;
                        }
                    }
                }
                self.emit(EV_METEOR, 92, 0, 0, (cx.rem_euclid(w_i)) as u16, (cy.rem_euclid(h_i)) as u16, killed);
            }
            _ => {}
        }
    }

    /// 模拟一步：命令 → 环境 → 实体 → 周期（出生/死亡/聚落/编年史）。
    pub fn step(&mut self, cmds: &[Command]) {
        let t = self.tick;
        for c in cmds {
            self.apply_command(c);
        }
        // 2. 环境：随机格水分/植被漂移
        self.rng_state = splitmix64(self.rng_state ^ 0xA5A5_5A5A_1234_5678);
        let w = self.w as usize;
        let h = self.h as usize;
        for k in 0..ENV_UPDATES {
            let r = derive(self.rng_state, DOM_ENV, k as u64, t);
            let x = (r % w as u64) as usize;
            let y = ((r >> 20) % h as u64) as usize;
            let idx = y * w + x;
            let mut cell = self.cell_idx(idx);
            let mut m = cell[P_MOIST];
            m = if (r >> 40) & 1 == 0 { m.saturating_sub(1) } else { m.saturating_add(1) };
            cell[P_MOIST] = m;
            if cell[P_WATER] > 0 || m > 140 {
                cell[P_VEG] = cell[P_VEG].saturating_add(1);
            } else {
                cell[P_VEG] = cell[P_VEG].saturating_sub(1);
            }
            if cell[P_VEG] > 200 && ((r >> 44) & 7) == 0 {
                cell[P_TREE] = cell[P_TREE].saturating_add(1);
            }
            self.write_cell_idx(idx, &cell);
        }
        // 3. 实体：确定性随机游走 + 能量/年龄
        let w_i = self.w as i32;
        let h_i = self.h as i32;
        let n_ent = self.entities.len();
        for i in 0..n_ent {
            let old = self.entities[i];
            if !old.alive() {
                continue;
            }
            let r = derive(self.world_seed, DOM_ENTITY, old.id as u64, t);
            let mut e = old;
            let dx = (r % 3) as i32 - 1;
            let dy = ((r >> 8) % 3) as i32 - 1;
            e.x = (old.x as i32 + dx).clamp(0, w_i - 1) as u16;
            e.y = (old.y as i32 + dy).clamp(0, h_i - 1) as u16;
            let mut energy = old.energy.saturating_sub(1);
            if energy == 0 {
                energy = 180 + ((r >> 16) % 100) as u16;
            }
            e.energy = energy;
            e.age = old.age.wrapping_add(1);
            e.last_tick = t as u32;
            e.data = old.data.wrapping_add(((r >> 24) & 0xFF) as u32);
            self.entities[i] = e;
            self.update_entity_acc(old, e);
            self.metrics.food = (self.metrics.food as i64 + (energy as i64 - old.energy as i64)) as u64;
        }
        // 4. 周期：每 8 tick 一次死亡 + 出生（事件）
        if t % 8 == 0 && self.metrics.population > 64 {
            let r = derive(self.rng_state, DOM_PERIODIC, t, 1);
            let pop = self.metrics.population;
            let target = (r % pop as u64) as u32;
            let mut seen = 0u32;
            let mut kill_idx = None;
            for i in 0..self.entities.len() {
                if self.entities[i].alive() {
                    if seen == target {
                        kill_idx = Some(i);
                        break;
                    }
                    seen += 1;
                }
            }
            if let Some(ki) = kill_idx {
                let e = self.entities[ki];
                self.kill_entity_idx(ki);
                self.emit(EV_DEATH, 20 + ((r >> 8) % 16) as u8, e.id, 0, e.x, e.y, e.kind as u32);
                let nx = (e.x as i32 + ((r >> 16) % 11) as i32 - 5).rem_euclid(w_i) as u16;
                let ny = (e.y as i32 + ((r >> 24) % 11) as i32 - 5).rem_euclid(h_i) as u16;
                let kind = ((r >> 32) % 4) as u16;
                let id = self.spawn_entity(kind, nx, ny);
                self.emit(EV_SPAWN, 20, id, e.id, nx, ny, kind as u32);
            }
        }
        // 4b. 每 40 tick 重算聚落/政权指标
        if t % 40 == 0 {
            let mut settlers = 0u32;
            let mut realms: BTreeSet<u16> = BTreeSet::new();
            for e in &self.entities {
                if !e.alive() {
                    continue;
                }
                if e.role == 2 {
                    settlers += 1;
                }
                if e.role == 3 {
                    realms.insert(e.home >> 4);
                }
            }
            self.metrics.settlements = settlers;
            self.metrics.realms = realms.len() as u32;
        }
        // 4c. 每 100 tick 编年史事件（importance 40..95，小概率灾害 85+）
        if t % 100 == 0 {
            let r = derive(self.rng_state, DOM_EVENT, t, 7);
            let x = (r % w as u64) as u16;
            let y = ((r >> 20) % h as u64) as u16;
            let imp = 40 + ((r >> 40) % 56) as u8;
            let kind = if (r >> 48) % 10 == 0 { EV_DISASTER } else { EV_CHRONICLE };
            self.emit(kind, imp, 0, 0, x, y, (t / 100) as u32);
        }
        // 4d. 每 16 tick 次要事件
        if t % 16 == 0 {
            let r = derive(self.rng_state, DOM_EVENT, t, 9);
            let x = (r % w as u64) as u16;
            let y = ((r >> 20) % h as u64) as u16;
            self.emit(EV_HARVEST, 10 + ((r >> 40) % 25) as u8, 0, 0, x, y, 0);
        }
        self.tick += 1;
        self.seq += cmds.len() as u64;
    }

    /// 每 tick 轻量状态哈希（O(1)：只哈希紧凑摘要 + 增量累加器，~1 µs）。
    /// **不含身份字段**（world_id/branch_id/epoch/seq）：同一内容在主线与分支上
    /// `state_hash` 相等，便于分支基线与首分歧比较（`world_hash` 才含身份）。
    pub fn state_hash(&self) -> [u8; 32] {
        let mut h = blake3::Hasher::new();
        h.update(b"WTSH2");
        h.update_u64(self.tick);
        h.update_u64(self.world_seed);
        h.update_u64(self.rng_state);
        h.update_u32(self.next_entity_id);
        h.update_u32(self.next_event_id);
        h.update_u32(self.metrics.population);
        h.update_u32(self.metrics.settlements);
        h.update_u32(self.metrics.realms);
        h.update_u64(self.metrics.food);
        h.update_u32(self.metrics.water_cells);
        h.update_u64(self.metrics.elev_sum);
        h.update_u32(self.metrics.events_count);
        h.update_u64(self.terrain_acc[0]);
        h.update_u64(self.terrain_acc[1]);
        h.update_u64(self.entity_acc[0]);
        h.update_u64(self.entity_acc[1]);
        h.update_u32(self.entities.len() as u32);
        h.update_u32(self.events.len() as u32);
        h.finalize()
    }

    fn hash_full(&self, include_identity: bool) -> [u8; 32] {
        let mut h = blake3::Hasher::new();
        h.update(b"WTH1");
        h.update_u16(self.w);
        h.update_u16(self.h);
        h.update_u64(self.tick);
        if include_identity {
            h.update_u32(self.epoch);
            h.update_u64(self.seq);
            h.update(&self.world_id);
            h.update_u64(self.branch_id);
        } else {
            h.update_u32(0);
            h.update_u64(0);
            h.update(&[0u8; 16]);
            h.update_u64(0);
        }
        h.update_u64(self.world_seed);
        h.update_u64(self.rng_state);
        h.update_u32(self.next_entity_id);
        h.update_u32(self.next_event_id);
        h.update_u32(self.metrics.population);
        h.update_u32(self.metrics.settlements);
        h.update_u32(self.metrics.realms);
        h.update_u64(self.metrics.food);
        h.update_u32(self.metrics.water_cells);
        h.update_u64(self.metrics.elev_sum);
        h.update_u32(self.metrics.events_count);
        h.update_u64(self.terrain_acc[0]);
        h.update_u64(self.terrain_acc[1]);
        h.update_u64(self.entity_acc[0]);
        h.update_u64(self.entity_acc[1]);
        h.update(&self.terrain);
        h.update_u32(self.entities.len() as u32);
        let mut eb = [0u8; ENTITY_BYTES];
        for e in &self.entities {
            eb = e.encode();
            h.update(&eb);
        }
        h.update_u32(self.events.len() as u32);
        let mut vb = [0u8; EVENT_BYTES];
        for ev in &self.events {
            vb = ev.encode();
            h.update(&vb);
        }
        h.finalize()
    }

    /// 全量 `world_hash`（含 world_id/epoch/seq/branch_id；全图 BLAKE3，1024² 约 20 ms）。
    pub fn world_hash(&self) -> [u8; 32] {
        self.hash_full(true)
    }

    /// 分支基线/对照口径 `base_state_hash`：排除 `world_id/epoch/seq/branch_id`，
    /// 保留 `tick/world_seed/状态/事实`。
    pub fn base_state_hash(&self) -> [u8; 32] {
        self.hash_full(false)
    }

    pub fn alive_count(&self) -> u32 {
        self.entities.iter().filter(|e| e.alive()).count() as u32
    }

    pub fn alive_entities(&self) -> impl Iterator<Item = &Entity> {
        self.entities.iter().filter(|e| e.alive())
    }

    pub fn make_branch_identity(&mut self, branch_id: u64) {
        let parent_world_id = self.world_id;
        self.world_id = derive_branch_world_id(&parent_world_id, branch_id);
        self.branch_id = branch_id;
        self.epoch = 0;
        self.seq = 0;
    }
}
