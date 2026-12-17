//! 最小但真实的确定性世界 + 命令模型 + world_hash / PartsHash + 简化快照 blob。
//!
//! 原型口径（均标 `[原型未迁移]`）：
//! - 世界 = 32×32 环形网格（1024 格，terrain u8）+ 若干单位（pop/位置/能量，整数）。
//! - 哈希为自写 128-bit 混合（FNV-1a 双车道 + splitmix64 终混），**仅供原型**，
//!   生产用 `wb_save::world_hash`（BLAKE3，12 §8）；本原型不追求密码学强度。
//! - 快照 blob 是简化 `wb_save`（WBSV 子集），不是生产容器；生产快照 = 完整 `wb_save` 字节（I-NET-1）。

pub const GRID_W: usize = 32;
pub const GRID_H: usize = 32;
pub const N_CELLS: usize = GRID_W * GRID_H;

/// PartsHash 分部件（原型取 4 栏；12 §8 生产为 10 栏：roster/fauna/custody/jobs/realms/terrain/weather/elem/facts/rng）。
pub const N_PARTS: usize = 4;
pub const PART_ROSTER: usize = 0;
pub const PART_TERRAIN: usize = 1;
pub const PART_RNG: usize = 2;
pub const PART_CLOCK: usize = 3;
pub const PART_NAMES: [&str; N_PARTS] = ["roster", "terrain", "rng", "clock"];

pub type PartsHash = [Hash128; N_PARTS];

#[inline]
pub fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

#[inline]
pub fn splitmix64(z: u64) -> u64 {
    mix64(z.wrapping_add(0x9e3779b97f4a7c15))
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Default, Debug)]
pub struct Hash128(pub [u8; 16]);

impl Hash128 {
    pub fn to_hex(&self) -> String {
        let mut s = String::with_capacity(32);
        for b in self.0 {
            s.push_str(&format!("{:02x}", b));
        }
        s
    }
    pub fn short_hex(&self) -> String {
        self.to_hex()[..16].to_string()
    }
    pub fn from_slice(b: &[u8]) -> Option<Hash128> {
        if b.len() < 16 {
            return None;
        }
        let mut o = [0u8; 16];
        o.copy_from_slice(&b[..16]);
        Some(Hash128(o))
    }
    pub fn write_to(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.0);
    }
}

/// 自写 128-bit 混合哈希（原型专用，非密码学）。
pub struct Hasher128 {
    a: u64,
    b: u64,
    len: u64,
}

impl Hasher128 {
    pub fn new(domain: &[u8]) -> Self {
        let mut h = Hasher128 {
            a: 0xcbf29ce484222325,
            b: 0x84222325cbf29ce4 ^ 0x9e3779b97f4a7c15,
            len: 0,
        };
        h.write(domain);
        h
    }
    pub fn write(&mut self, bytes: &[u8]) {
        for &x in bytes {
            self.a ^= x as u64;
            self.a = self.a.wrapping_mul(0x100000001b3);
            self.b = self.b.rotate_left(5) ^ (x as u64).wrapping_mul(0x9e3779b185ebca87);
            self.b = self.b.wrapping_add(self.a);
            self.len += 1;
        }
    }
    pub fn write_u8(&mut self, v: u8) {
        self.write(&[v]);
    }
    pub fn write_u32(&mut self, v: u32) {
        self.write(&v.to_le_bytes());
    }
    pub fn write_u64(&mut self, v: u64) {
        self.write(&v.to_le_bytes());
    }
    pub fn write_i32(&mut self, v: i32) {
        self.write(&(v as u32).to_le_bytes());
    }
    pub fn finish(&self) -> Hash128 {
        let x = mix64(self.a ^ self.len.rotate_left(32) ^ 0x243f6a8885a308d3);
        let y = mix64(self.b ^ self.a.rotate_left(17) ^ 0x13198a2e03707344);
        let mut out = [0u8; 16];
        out[..8].copy_from_slice(&x.to_le_bytes());
        out[8..].copy_from_slice(&y.to_le_bytes());
        Hash128(out)
    }
}

pub fn hash_bytes(domain: &[u8], bytes: &[u8]) -> Hash128 {
    let mut h = Hasher128::new(domain);
    h.write(bytes);
    h.finish()
}

// ---------------------------------------------------------------------------
// 命令 / 意图模型（23 §2.2 的原型子集）
// ---------------------------------------------------------------------------

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Issuer {
    /// 排序者/房主（issuer_rank = 0）
    Host,
    /// 联机对端（issuer_rank = 1 + peer，peer 按加入序）
    Player(u32),
}

impl Issuer {
    pub fn rank(&self) -> u8 {
        match self {
            Issuer::Host => 0,
            Issuer::Player(p) => (1 + *p).min(255) as u8,
        }
    }
    pub fn peer(&self) -> u32 {
        match self {
            Issuer::Host => 0,
            Issuer::Player(p) => *p,
        }
    }
    pub fn tag(&self) -> u8 {
        match self {
            Issuer::Host => 0,
            Issuer::Player(_) => 1,
        }
    }
    pub fn from_tag(tag: u8, peer: u32) -> Option<Issuer> {
        match tag {
            0 => Some(Issuer::Host),
            1 => Some(Issuer::Player(peer)),
            _ => None,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum CommandKind {
    SetCell {
        x: u16,
        y: u16,
        value: u8,
    },
    Spawn {
        x: u16,
        y: u16,
        pop: u32,
        energy: u32,
    },
    Nudge {
        unit: u32,
        dx: i8,
        dy: i8,
    },
}

impl CommandKind {
    pub fn tag(&self) -> u16 {
        match self {
            CommandKind::SetCell { .. } => 1,
            CommandKind::Spawn { .. } => 2,
            CommandKind::Nudge { .. } => 3,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            CommandKind::SetCell { .. } => "SetCell",
            CommandKind::Spawn { .. } => "Spawn",
            CommandKind::Nudge { .. } => "Nudge",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Command {
    pub seq: u64,
    pub commit_tick: u64,
    pub issuer: Issuer,
    pub client_seq: u64,
    pub kind: CommandKind,
}

/// 排序键（23 §2.2 职责 4）：同一 commit_tick 内 `(issuer_rank, client_seq, kind_tag)` 全序。
impl Command {
    pub fn order_key(&self) -> (u8, u64, u16) {
        (self.issuer.rank(), self.client_seq, self.kind.tag())
    }
}

/// 客户端 → 排序者的意图（未定序）。`PlayerOp` 是 23 §2.2 `PlayerOp` 的原型子集。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum PlayerOp {
    SetCell {
        x: u16,
        y: u16,
        value: u8,
    },
    Spawn {
        x: u16,
        y: u16,
        pop: u32,
        energy: u32,
    },
    Nudge {
        unit: u32,
        dx: i8,
        dy: i8,
    },
    Ping {
        cell: u16,
    },
    /// 会话控制：仅排序者允许（非排序者 → RejectIntent{NotSequencer}）。
    SetPaused(bool),
    SetSpeed(u8),
}

impl PlayerOp {
    pub fn tag(&self) -> u16 {
        match self {
            PlayerOp::SetCell { .. } => 1,
            PlayerOp::Spawn { .. } => 2,
            PlayerOp::Nudge { .. } => 3,
            PlayerOp::Ping { .. } => 4,
            PlayerOp::SetPaused(_) => 5,
            PlayerOp::SetSpeed(_) => 6,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            PlayerOp::SetCell { .. } => "SetCell",
            PlayerOp::Spawn { .. } => "Spawn",
            PlayerOp::Nudge { .. } => "Nudge",
            PlayerOp::Ping { .. } => "Ping",
            PlayerOp::SetPaused(_) => "SetPaused",
            PlayerOp::SetSpeed(_) => "SetSpeed",
        }
    }
    pub fn to_kind(&self) -> Option<CommandKind> {
        match self {
            PlayerOp::SetCell { x, y, value } => Some(CommandKind::SetCell {
                x: *x,
                y: *y,
                value: *value,
            }),
            PlayerOp::Spawn { x, y, pop, energy } => Some(CommandKind::Spawn {
                x: *x,
                y: *y,
                pop: *pop,
                energy: *energy,
            }),
            PlayerOp::Nudge { unit, dx, dy } => Some(CommandKind::Nudge {
                unit: *unit,
                dx: *dx,
                dy: *dy,
            }),
            PlayerOp::Ping { .. } | PlayerOp::SetPaused(_) | PlayerOp::SetSpeed(_) => None,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct IntentEnvelope {
    pub client: u32,
    pub client_seq: u64,
    pub sent_tick: u64,
    pub epoch: u64,
    pub op: PlayerOp,
}

// ---------------------------------------------------------------------------
// 世界与确定性步进
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub id: u32,
    pub x: u16,
    pub y: u16,
    pub pop: u32,
    pub energy: u32,
    pub alive: bool,
    pub kind: u8,
}

#[derive(Clone, Debug)]
pub struct World {
    pub tick: u64,
    pub world_id: u64,
    pub seed: u64,
    /// 入档 PRNG 子流状态（每个 step 推进；决定单位移动方向）。
    pub rng: u64,
    pub next_id: u32,
    pub cells: Vec<u8>,
    pub units: Vec<Unit>,
}

impl World {
    pub fn new(seed: u64) -> Self {
        let mut cells = vec![0u8; N_CELLS];
        for (i, c) in cells.iter_mut().enumerate() {
            *c = (mix64(seed ^ (i as u64).wrapping_mul(0x9e3779b97f4a7c15)) % 4) as u8;
        }
        let mut units = Vec::with_capacity(64);
        for i in 0..64u32 {
            let r1 = mix64(seed ^ 0x1111_2222_3333_4444 ^ (i as u64) << 8);
            let r2 = mix64(seed ^ 0x5555_6666_7777_8888 ^ (i as u64) << 8);
            units.push(Unit {
                id: i + 1,
                x: (r1 % GRID_W as u64) as u16,
                y: (r1 / GRID_W as u64 % GRID_H as u64) as u16,
                pop: 10 + (r2 % 20) as u32,
                energy: 150 + (r2 / 32 % 200) as u32,
                alive: true,
                kind: (i % 4) as u8,
            });
        }
        World {
            tick: 0,
            world_id: 0x5742_0000_0000_0001,
            seed,
            rng: splitmix64(seed ^ 0xdead_beef_cafe_f00d),
            next_id: 65,
            cells,
            units,
        }
    }

    #[inline]
    pub fn cell_index(x: u16, y: u16) -> usize {
        ((y as usize) % GRID_H) * GRID_W + ((x as usize) % GRID_W)
    }

    pub fn apply_command(&mut self, c: &Command) {
        match &c.kind {
            CommandKind::SetCell { x, y, value } => {
                let idx = Self::cell_index(*x, *y);
                self.cells[idx] = *value;
            }
            CommandKind::Spawn { x, y, pop, energy } => {
                let id = self.next_id;
                self.next_id = self.next_id.wrapping_add(1);
                self.units.push(Unit {
                    id,
                    x: *x % GRID_W as u16,
                    y: *y % GRID_H as u16,
                    pop: *pop,
                    energy: *energy,
                    alive: true,
                    kind: 0,
                });
            }
            CommandKind::Nudge { unit, dx, dy } => {
                if let Some(u) = self.units.iter_mut().find(|u| u.id == *unit) {
                    if u.alive {
                        u.x = (u.x as i32 + *dx as i32).rem_euclid(GRID_W as i32) as u16;
                        u.y = (u.y as i32 + *dy as i32).rem_euclid(GRID_H as i32) as u16;
                    }
                }
            }
        }
    }

    /// 确定性推进：`tick` 必须等于 `self.tick`；先按序应用 `commands`（Phase::Command），
    /// 再跑地形/单位演化（Phase 2..8 的极简版），最后 `tick += 1`。
    pub fn step(&mut self, tick: u64, commands: &[Command]) {
        debug_assert_eq!(tick, self.tick, "step() tick mismatch");
        for c in commands {
            self.apply_command(c);
        }

        // 地形演化：fire(3) 烧尽 → soil(1)；lava(4) 冷却 → fire(3)
        for c in self.cells.iter_mut() {
            if *c == 3 {
                *c = 1;
            } else if *c == 4 {
                *c = 3;
            }
        }
        // 每 8 tick 稀疏回草：soil(1) → grass(2)
        if tick % 8 == 0 {
            for i in 0..N_CELLS {
                if self.cells[i] == 1
                    && (mix64(self.seed ^ (i as u64) ^ tick.wrapping_mul(0x9e3779b97f4a7c15)) & 7)
                        == 0
                {
                    self.cells[i] = 2;
                }
            }
        }

        // 单位演化：每单位一次 PRNG 抽样决定方向；吃地形能量；繁殖/饿死。
        let dirs: [(i32, i32); 8] = [
            (0, -1),
            (1, -1),
            (1, 0),
            (1, 1),
            (0, 1),
            (-1, 1),
            (-1, 0),
            (-1, -1),
        ];
        let mut rng = self.rng;
        for ui in 0..self.units.len() {
            if !self.units[ui].alive {
                continue;
            }
            rng = splitmix64(rng);
            let r = rng;
            let (dx, dy) = dirs[(r % 8) as usize];
            let nx = (self.units[ui].x as i32 + dx).rem_euclid(GRID_W as i32) as u16;
            let ny = (self.units[ui].y as i32 + dy).rem_euclid(GRID_H as i32) as u16;
            self.units[ui].x = nx;
            self.units[ui].y = ny;
            let idx = (ny as usize) * GRID_W + (nx as usize);
            let cell = self.cells[idx];
            let food: u32 = match cell {
                2 => 6,
                1 => 2,
                _ => 0,
            };
            let e = self.units[ui].energy.saturating_add(food).saturating_sub(1);
            self.units[ui].energy = e;
            if cell == 2 && (r & 3) == 0 {
                self.cells[idx] = 1;
            }
            if self.units[ui].energy >= 500 {
                self.units[ui].energy -= 400;
                self.units[ui].pop = self.units[ui].pop.saturating_add(1);
            }
            if self.units[ui].energy == 0 {
                self.units[ui].alive = false;
            }
        }
        self.rng = rng;
        self.tick += 1;
    }

    /// 全图 world_hash（原型轻量版；覆盖 tick/world_id/seed/rng/next_id/全部格/全部单位）。
    pub fn world_hash(&self) -> Hash128 {
        let mut h = Hasher128::new(b"WBH1proto");
        h.write_u64(self.tick);
        h.write_u64(self.world_id);
        h.write_u64(self.seed);
        h.write_u64(self.rng);
        h.write_u32(self.next_id);
        h.write(&self.cells);
        h.write_u32(self.units.len() as u32);
        for u in &self.units {
            h.write_u32(u.id);
            h.write_u32((u.x as u32) | ((u.y as u32) << 16));
            h.write_u32(u.pop);
            h.write_u32(u.energy);
            h.write_u8(u.alive as u8);
            h.write_u8(u.kind);
        }
        h.finish()
    }

    /// 分部件哈希（对应 12 §8 PartsHash 的原型 4 栏子集），用于失步定位。
    pub fn parts_hash(&self) -> PartsHash {
        // roster
        let mut hr = Hasher128::new(b"WBH1proto/roster");
        hr.write_u32(self.next_id);
        hr.write_u32(self.units.len() as u32);
        for u in &self.units {
            hr.write_u32(u.id);
            hr.write_u32((u.x as u32) | ((u.y as u32) << 16));
            hr.write_u32(u.pop);
            hr.write_u32(u.energy);
            hr.write_u8(u.alive as u8);
            hr.write_u8(u.kind);
        }
        // terrain
        let mut ht = Hasher128::new(b"WBH1proto/terrain");
        ht.write(&self.cells);
        // rng（调试栏）
        let mut hg = Hasher128::new(b"WBH1proto/rng");
        hg.write_u64(self.seed);
        hg.write_u64(self.rng);
        // clock
        let mut hc = Hasher128::new(b"WBH1proto/clock");
        hc.write_u64(self.tick);
        hc.write_u64(self.world_id);
        [hr.finish(), ht.finish(), hg.finish(), hc.finish()]
    }
}

/// 比较两个 PartsHash，返回差异栏位下标（`PART_NAMES`）。
pub fn diff_parts(a: &PartsHash, b: &PartsHash) -> Vec<usize> {
    let mut v = Vec::new();
    for i in 0..N_PARTS {
        if a[i] != b[i] {
            v.push(i);
        }
    }
    v
}

pub fn diff_mask(a: &PartsHash, b: &PartsHash) -> u32 {
    let mut m = 0u32;
    for i in 0..N_PARTS {
        if a[i] != b[i] {
            m |= 1 << i;
        }
    }
    m
}

pub fn part_names_from_mask(mask: u32) -> Vec<&'static str> {
    let mut v = Vec::new();
    for i in 0..N_PARTS {
        if mask & (1 << i) != 0 {
            v.push(PART_NAMES[i]);
        }
    }
    v
}

// ---------------------------------------------------------------------------
// 简化快照 blob（WBSV 子集；生产为完整 wb_save 字节）
// ---------------------------------------------------------------------------

pub const SNAP_MAGIC: [u8; 4] = *b"WBSV";
pub const SNAP_VERSION: u16 = 1;

#[derive(Clone, Debug)]
pub struct Snapshot {
    pub epoch: u64,
    /// 快照世界时钟：已应用 `commit_tick < tick` 的命令（`tick` 刻开始前状态）。
    pub tick: u64,
    /// 快照中已应用的最后一个批次 seq（下一批次的 prev_seq）。
    pub seq: u64,
    pub world: World,
}

pub fn encode_snapshot(epoch: u64, seq: u64, w: &World) -> Vec<u8> {
    let mut out = Vec::with_capacity(2048);
    out.extend_from_slice(&SNAP_MAGIC);
    out.extend_from_slice(&SNAP_VERSION.to_le_bytes());
    out.extend_from_slice(&epoch.to_le_bytes());
    out.extend_from_slice(&w.tick.to_le_bytes());
    out.extend_from_slice(&seq.to_le_bytes());
    out.extend_from_slice(&w.world_id.to_le_bytes());
    out.extend_from_slice(&w.seed.to_le_bytes());
    out.extend_from_slice(&w.rng.to_le_bytes());
    out.extend_from_slice(&w.next_id.to_le_bytes());
    out.extend_from_slice(&(w.cells.len() as u32).to_le_bytes());
    out.extend_from_slice(&w.cells);
    out.extend_from_slice(&(w.units.len() as u32).to_le_bytes());
    for u in &w.units {
        out.extend_from_slice(&u.id.to_le_bytes());
        out.extend_from_slice(&u.x.to_le_bytes());
        out.extend_from_slice(&u.y.to_le_bytes());
        out.extend_from_slice(&u.pop.to_le_bytes());
        out.extend_from_slice(&u.energy.to_le_bytes());
        out.push(u.alive as u8);
        out.push(u.kind);
    }
    let sum = hash_bytes(b"WBSVsum", &out);
    sum.write_to(&mut out);
    out
}

struct Rd<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> Rd<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.p + n > self.b.len() {
            return Err(format!("snapshot truncated at {} (need {})", self.p, n));
        }
        let s = &self.b[self.p..self.p + n];
        self.p += n;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, String> {
        let s = self.take(2)?;
        Ok(u16::from_le_bytes([s[0], s[1]]))
    }
    fn u32(&mut self) -> Result<u32, String> {
        let s = self.take(4)?;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn u64(&mut self) -> Result<u64, String> {
        let s = self.take(8)?;
        let mut a = [0u8; 8];
        a.copy_from_slice(s);
        Ok(u64::from_le_bytes(a))
    }
}

pub fn decode_snapshot(bytes: &[u8]) -> Result<Snapshot, String> {
    if bytes.len() < 4 + 2 + 16 {
        return Err("snapshot too short".into());
    }
    let body = &bytes[..bytes.len() - 16];
    let want = Hash128::from_slice(&bytes[bytes.len() - 16..]).unwrap();
    if hash_bytes(b"WBSVsum", body) != want {
        return Err("snapshot checksum mismatch".into());
    }
    let mut r = Rd { b: body, p: 0 };
    if r.take(4)? != SNAP_MAGIC {
        return Err("snapshot bad magic".into());
    }
    let ver = r.u16()?;
    if ver != SNAP_VERSION {
        return Err(format!("snapshot version {} unsupported", ver));
    }
    let epoch = r.u64()?;
    let tick = r.u64()?;
    let seq = r.u64()?;
    let world_id = r.u64()?;
    let seed = r.u64()?;
    let rng = r.u64()?;
    let next_id = r.u32()?;
    let n_cells = r.u32()? as usize;
    if n_cells != N_CELLS {
        return Err(format!("snapshot cells {} != {}", n_cells, N_CELLS));
    }
    let cells = r.take(n_cells)?.to_vec();
    let n_units = r.u32()? as usize;
    if n_units > 100_000 {
        return Err("snapshot unit count too large".into());
    }
    let mut units = Vec::with_capacity(n_units);
    for _ in 0..n_units {
        let id = r.u32()?;
        let x = r.u16()?;
        let y = r.u16()?;
        let pop = r.u32()?;
        let energy = r.u32()?;
        let alive = r.u8()? != 0;
        let kind = r.u8()?;
        if x as usize >= GRID_W || y as usize >= GRID_H {
            return Err("snapshot unit out of range".into());
        }
        units.push(Unit {
            id,
            x,
            y,
            pop,
            energy,
            alive,
            kind,
        });
    }
    if r.p != body.len() {
        return Err(format!("snapshot trailing bytes {} != {}", r.p, body.len()));
    }
    let world = World {
        tick,
        world_id,
        seed,
        rng,
        next_id,
        cells,
        units,
    };
    Ok(Snapshot {
        epoch,
        tick,
        seq,
        world,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cmd(seq: u64, commit_tick: u64, kind: CommandKind) -> Command {
        Command {
            seq,
            commit_tick,
            issuer: Issuer::Player(1),
            client_seq: seq,
            kind,
        }
    }

    #[test]
    fn world_step_same_seed_identical() {
        let mut a = World::new(3271);
        let mut b = World::new(3271);
        for t in 0..500 {
            let cmds = if t % 50 == 0 {
                vec![cmd(
                    t,
                    t,
                    CommandKind::SetCell {
                        x: (t % 32) as u16,
                        y: 3,
                        value: 4,
                    },
                )]
            } else {
                vec![]
            };
            a.step(t, &cmds);
            b.step(t, &cmds);
        }
        assert_eq!(a.world_hash(), b.world_hash());
        assert_eq!(a.parts_hash(), b.parts_hash());
        assert_eq!(a.tick, 500);
    }

    #[test]
    fn world_hash_and_parts_sensitive_to_state() {
        let base = World::new(3271);
        let mut w = base.clone();
        w.cells[17] ^= 1;
        assert_ne!(base.world_hash(), w.world_hash());
        let dp = diff_parts(&base.parts_hash(), &w.parts_hash());
        assert_eq!(dp, vec![PART_TERRAIN]);

        let mut w2 = base.clone();
        w2.units[5].energy += 1;
        let dp2 = diff_parts(&base.parts_hash(), &w2.parts_hash());
        assert_eq!(dp2, vec![PART_ROSTER]);

        let mut w3 = base.clone();
        w3.rng ^= 1;
        let dp3 = diff_parts(&base.parts_hash(), &w3.parts_hash());
        assert_eq!(dp3, vec![PART_RNG]);

        let mut w4 = base.clone();
        w4.tick += 1;
        assert_eq!(
            diff_parts(&base.parts_hash(), &w4.parts_hash()),
            vec![PART_CLOCK]
        );
    }

    #[test]
    fn snapshot_roundtrip_and_tamper() {
        let mut w = World::new(3271);
        for t in 0..37 {
            w.step(t, &[]);
        }
        let bytes = encode_snapshot(9, 123, &w);
        let snap = decode_snapshot(&bytes).unwrap();
        assert_eq!(snap.epoch, 9);
        assert_eq!(snap.tick, 37);
        assert_eq!(snap.seq, 123);
        assert_eq!(snap.world.world_hash(), w.world_hash());

        let mut bad = bytes.clone();
        let mid = bad.len() / 2;
        bad[mid] ^= 0x55;
        assert!(decode_snapshot(&bad).is_err());
        assert!(decode_snapshot(&bytes[..bytes.len() - 3]).is_err());
    }

    #[test]
    fn commands_are_applied_in_order() {
        let mut w = World::new(1);
        let n0 = w.units.len();
        let cmds = vec![
            cmd(
                1,
                0,
                CommandKind::Spawn {
                    x: 5,
                    y: 6,
                    pop: 7,
                    energy: 8,
                },
            ),
            cmd(
                2,
                0,
                CommandKind::SetCell {
                    x: 5,
                    y: 6,
                    value: 2,
                },
            ),
        ];
        for c in &cmds {
            w.apply_command(c);
        }
        assert_eq!(w.units.len(), n0 + 1);
        let u = w.units.last().unwrap();
        assert_eq!(
            (u.id, u.x, u.y, u.pop, u.energy),
            (n0 as u32 + 1, 5, 6, 7, 8)
        );
        assert_eq!(w.next_id, n0 as u32 + 2);
        assert_eq!(w.cells[World::cell_index(5, 6)], 2);
        let before = w.tick;
        w.step(0, &cmds); // 再应用一次命令 + 演化 + tick += 1
        assert_eq!(w.tick, before + 1);
        assert_eq!(w.units.len(), n0 + 2, "second Spawn applied");
    }

    #[test]
    fn order_key_is_total_and_deterministic() {
        let mk = |issuer, client_seq, kind| Command {
            seq: 0,
            commit_tick: 5,
            issuer,
            client_seq,
            kind,
        };
        let mut v = vec![
            mk(
                Issuer::Player(2),
                9,
                CommandKind::Spawn {
                    x: 0,
                    y: 0,
                    pop: 1,
                    energy: 1,
                },
            ),
            mk(
                Issuer::Host,
                3,
                CommandKind::SetCell {
                    x: 0,
                    y: 0,
                    value: 1,
                },
            ),
            mk(
                Issuer::Player(1),
                9,
                CommandKind::SetCell {
                    x: 0,
                    y: 0,
                    value: 1,
                },
            ),
            mk(
                Issuer::Player(2),
                9,
                CommandKind::Nudge {
                    unit: 1,
                    dx: 1,
                    dy: 0,
                },
            ),
            mk(
                Issuer::Player(1),
                2,
                CommandKind::SetCell {
                    x: 0,
                    y: 0,
                    value: 1,
                },
            ),
        ];
        v.sort_by_key(|c| c.order_key());
        let keys: Vec<(u8, u64, u16)> = v.iter().map(|c| c.order_key()).collect();
        assert_eq!(keys[0], (0, 3, 1)); // Host first
        assert_eq!(keys[1], (2, 2, 1)); // Player(1) rank=2
        assert_eq!(keys[2], (2, 9, 1));
        assert_eq!(keys[3], (3, 9, 2)); // Player(2) rank=3, Spawn tag 2 before Nudge tag 3
        assert_eq!(keys[4], (3, 9, 3));
    }
}
