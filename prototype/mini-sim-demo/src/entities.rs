//! 实体存储（显式 SoA + 稳定 PermId，D-03 契约子集）与 8×8 空间桶 CSR（D-06）。
//!
//! 生命周期规则：槽位只追加、不复用；死亡槽保留 `alive=false`，因此槽位序 == PermId 升序，
//! 遍历天然满足“按 PermId 升序、平局全序”的确定性要求（代价是死亡槽占少量内存，原型可接受）。

use std::mem::size_of;

use crate::content::{Intent, Q12_FULL};

pub const NONE_U32: u32 = u32::MAX;

pub const BUCKET: usize = 8;

#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub stamp_tick: u64, // 最近一次感知的 tick
    pub prey: u32,       // 最近猎物槽位；NONE_U32 = 无
    pub predator: u32,   // 最近捕食者槽位；NONE_U32 = 无
    pub food_x: i16,     // 最近草格坐标（食草动物）
    pub food_y: i16,
    pub has_food: bool,
    pub same_near: u16, // 视距内同种数量（用于密度感知/统计）
}

impl Default for Cue {
    fn default() -> Self {
        Self {
            stamp_tick: 0,
            prey: NONE_U32,
            predator: NONE_U32,
            food_x: 0,
            food_y: 0,
            has_food: false,
            same_near: 0,
        }
    }
}

/// 热列 SoA。所有列等长；索引 = 槽位。
pub struct Entities {
    pub alive: Vec<bool>,
    pub perm_id: Vec<u64>,
    pub species: Vec<u8>,
    pub x: Vec<i16>,
    pub y: Vec<i16>,
    pub hp: Vec<i32>,
    pub hunger: Vec<u16>, // Q12：0 饱 … 4096 饿死边缘
    pub energy: Vec<u16>, // Q12：0 力竭 … 4096 满
    pub age: Vec<u32>,
    pub intent: Vec<u8>, // Intent as u8
    pub target_x: Vec<i16>,
    pub target_y: Vec<i16>,
    pub has_target: Vec<bool>,
    pub job: Vec<u64>,  // JobId；0 = 无
    pub home: Vec<u64>, // SettlementId；0 = 无
    pub attack_cd: Vec<u16>,
    pub birth_cd: Vec<u16>,
    pub path_token: Vec<u32>,
    pub path_wait: Vec<u32>, // 等待中的 PathRequest id；0 = 无
    pub path_idx: Vec<u16>,
    pub paths: Vec<Vec<u32>>, // 派生缓存（不入 StateHash）
    pub cues: Vec<Cue>,       // 派生缓存（不入 StateHash）
    pub next_perm_id: u64,
}

impl Entities {
    pub fn new() -> Self {
        Self {
            alive: Vec::new(),
            perm_id: Vec::new(),
            species: Vec::new(),
            x: Vec::new(),
            y: Vec::new(),
            hp: Vec::new(),
            hunger: Vec::new(),
            energy: Vec::new(),
            age: Vec::new(),
            intent: Vec::new(),
            target_x: Vec::new(),
            target_y: Vec::new(),
            has_target: Vec::new(),
            job: Vec::new(),
            home: Vec::new(),
            attack_cd: Vec::new(),
            birth_cd: Vec::new(),
            path_token: Vec::new(),
            path_wait: Vec::new(),
            path_idx: Vec::new(),
            paths: Vec::new(),
            cues: Vec::new(),
            next_perm_id: 1,
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.alive.len()
    }

    /// 追加一个实体并返回槽位（PermId 自动递增）。
    #[allow(clippy::too_many_arguments)]
    pub fn push_entity(
        &mut self,
        species: u8,
        x: i16,
        y: i16,
        hp: i32,
        hunger: u16,
        energy: u16,
        age: u32,
        home: u64,
        birth_cd: u16,
    ) -> u32 {
        let slot = self.alive.len() as u32;
        let pid = self.next_perm_id;
        self.next_perm_id += 1;
        self.alive.push(true);
        self.perm_id.push(pid);
        self.species.push(species);
        self.x.push(x);
        self.y.push(y);
        self.hp.push(hp);
        self.hunger.push(hunger.min(Q12_FULL));
        self.energy.push(energy.min(Q12_FULL));
        self.age.push(age);
        self.intent.push(Intent::None as u8);
        self.target_x.push(x);
        self.target_y.push(y);
        self.has_target.push(false);
        self.job.push(0);
        self.home.push(home);
        self.attack_cd.push(0);
        self.birth_cd.push(birth_cd);
        self.path_token.push(0);
        self.path_wait.push(0);
        self.path_idx.push(0);
        self.paths.push(Vec::new());
        self.cues.push(Cue::default());
        slot
    }

    #[inline]
    pub fn alive_count(&self) -> usize {
        self.alive.iter().filter(|&&a| a).count()
    }

    pub fn alive_by_species(&self) -> [u32; crate::content::SPECIES_COUNT] {
        let mut out = [0u32; crate::content::SPECIES_COUNT];
        for i in 0..self.len() {
            if self.alive[i] {
                out[self.species[i] as usize] += 1;
            }
        }
        out
    }

    /// 显式 SoA 列 + 派生缓存的容量估算（字节）。
    pub fn memory_bytes(&self) -> usize {
        let n = self.len();
        let mut bytes = 0usize;
        bytes += n * size_of::<bool>();
        bytes += n * size_of::<u64>(); // perm_id
        bytes += n * size_of::<u8>(); // species
        bytes += n * size_of::<i16>(); // x
        bytes += n * size_of::<i16>(); // y
        bytes += n * size_of::<i32>(); // hp
        bytes += n * size_of::<u16>(); // hunger
        bytes += n * size_of::<u16>(); // energy
        bytes += n * size_of::<u32>(); // age
        bytes += n * size_of::<u8>(); // intent
        bytes += n * size_of::<i16>(); // target_x
        bytes += n * size_of::<i16>(); // target_y
        bytes += n * size_of::<bool>(); // has_target
        bytes += n * size_of::<u64>(); // job
        bytes += n * size_of::<u64>(); // home
        bytes += n * size_of::<u16>(); // attack_cd
        bytes += n * size_of::<u16>(); // birth_cd
        bytes += n * size_of::<u32>(); // path_token
        bytes += n * size_of::<u32>(); // path_wait
        bytes += n * size_of::<u16>(); // path_idx
        bytes += n * size_of::<Cue>(); // cues
        let path_bytes: usize = self
            .paths
            .iter()
            .map(|p| p.capacity() * size_of::<u32>())
            .sum();
        bytes + path_bytes
    }
}

impl Default for Entities {
    fn default() -> Self {
        Self::new()
    }
}

/// 8×8 空间桶 CSR（C-04/MEM-05：offsets u32 + members u32/实体）。
pub struct SpatialCsr {
    pub cols: usize,
    pub rows: usize,
    pub offsets: Vec<u32>, // len = cols*rows + 1
    pub members: Vec<u32>, // 槽位，升序（按 PermId）
    cursor: Vec<u32>,
}

impl SpatialCsr {
    pub fn new(width: usize, height: usize) -> Self {
        let cols = width.div_ceil(BUCKET);
        let rows = height.div_ceil(BUCKET);
        let nb = cols * rows;
        Self {
            cols,
            rows,
            offsets: vec![0; nb + 1],
            members: Vec::new(),
            cursor: vec![0; nb],
        }
    }

    #[inline]
    pub fn bucket_index(&self, x: i16, y: i16) -> usize {
        let bx = (x as usize) / BUCKET;
        let by = (y as usize) / BUCKET;
        by * self.cols + bx
    }

    /// 计数排序重建（O(n + buckets)，无堆分配，按槽位升序填充）。
    pub fn build(&mut self, ents: &Entities, width: usize, height: usize) {
        let cols = width.div_ceil(BUCKET);
        let rows = height.div_ceil(BUCKET);
        let nb = cols * rows;
        debug_assert_eq!(self.cols, cols);
        debug_assert_eq!(self.rows, rows);
        for v in self.offsets.iter_mut() {
            *v = 0;
        }
        // 1) 计数（存到 offsets[b+1]）
        let mut alive_n = 0u32;
        for slot in 0..ents.len() {
            if !ents.alive[slot] {
                continue;
            }
            let x = ents.x[slot] as usize;
            let y = ents.y[slot] as usize;
            debug_assert!(x < width && y < height);
            let b = (y / BUCKET) * cols + (x / BUCKET);
            self.offsets[b + 1] += 1;
            alive_n += 1;
        }
        // 2) 前缀和
        for b in 0..nb {
            self.offsets[b + 1] += self.offsets[b];
        }
        // 3) 回填（保持槽位升序）
        self.members.clear();
        self.members.resize(alive_n as usize, 0);
        for b in 0..nb {
            self.cursor[b] = self.offsets[b];
        }
        for slot in 0..ents.len() {
            if !ents.alive[slot] {
                continue;
            }
            let x = ents.x[slot] as usize;
            let y = ents.y[slot] as usize;
            let b = (y / BUCKET) * cols + (x / BUCKET);
            let p = self.cursor[b] as usize;
            self.members[p] = slot as u32;
            self.cursor[b] += 1;
        }
    }

    /// 半径内实体（欧氏距离平方 ≤ r²），按桶行列升序、桶内槽位升序访问；调用方自行过滤自身/平局。
    #[inline]
    pub fn for_each_in_radius<F: FnMut(u32)>(&self, cx: i16, cy: i16, r: i32, mut f: F) {
        let x0 = (cx as i32 - r).max(0);
        let y0 = (cy as i32 - r).max(0);
        let bx0 = (x0 as usize) / BUCKET;
        let by0 = (y0 as usize) / BUCKET;
        let bx1 = ((cx as i32 + r).min((self.cols * BUCKET - 1) as i32) as usize) / BUCKET;
        let by1 = ((cy as i32 + r).min((self.rows * BUCKET - 1) as i32) as usize) / BUCKET;
        let r2 = r * r;
        for by in by0..=by1 {
            for bx in bx0..=bx1 {
                let b = by * self.cols + bx;
                let s = self.offsets[b] as usize;
                let e = self.offsets[b + 1] as usize;
                for &slot in &self.members[s..e] {
                    f(slot);
                }
            }
        }
        let _ = r2; // 距离过滤由调用方按坐标计算，避免重复传坐标数组
    }

    pub fn memory_bytes(&self) -> usize {
        (self.offsets.capacity() + self.cursor.capacity() + self.members.capacity())
            * size_of::<u32>()
    }

    #[cfg(test)]
    pub fn query_naive(ents: &Entities, cx: i16, cy: i16, r: i32) -> Vec<u32> {
        let mut out = Vec::new();
        for slot in 0..ents.len() {
            if !ents.alive[slot] {
                continue;
            }
            let dx = ents.x[slot] as i32 - cx as i32;
            let dy = ents.y[slot] as i32 - cy as i32;
            if dx * dx + dy * dy <= r * r {
                out.push(slot as u32);
            }
        }
        out
    }

    #[cfg(test)]
    pub fn query_vec(&self, ents: &Entities, cx: i16, cy: i16, r: i32) -> Vec<u32> {
        let mut out = Vec::new();
        let r2 = r * r;
        self.for_each_in_radius(cx, cy, r, |slot| {
            let dx = ents.x[slot as usize] as i32 - cx as i32;
            let dy = ents.y[slot as usize] as i32 - cy as i32;
            if dx * dx + dy * dy <= r2 {
                out.push(slot);
            }
        });
        out.sort_unstable();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csr_matches_naive_after_moves_and_deaths() {
        let mut e = Entities::new();
        for i in 0..200i32 {
            let x = (i * 37 % 97) as i16;
            let y = (i * 53 % 83) as i16;
            e.push_entity((i % 3) as u8, x, y, 50, 100, 2000, 300, 0, 0);
        }
        // 移动/删除一部分
        for i in 0..e.len() {
            if i % 7 == 0 {
                e.alive[i] = false;
            } else if i % 5 == 0 {
                e.x[i] = (e.x[i] as i32 + 11).min(96) as i16;
                e.y[i] = (e.y[i] as i32 + 7).min(82) as i16;
            }
        }
        let mut csr = SpatialCsr::new(97, 83);
        csr.build(&e, 97, 83);
        for &(cx, cy, r) in &[(48i16, 41i16, 9i32), (3, 3, 12), (90, 75, 15), (20, 60, 6)] {
            let a = csr.query_vec(&e, cx, cy, r);
            let b = SpatialCsr::query_naive(&e, cx, cy, r);
            assert_eq!(a, b, "query at ({cx},{cy}) r={r}");
        }
    }
}
