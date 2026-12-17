//! 场景数据：瓦片层（地面/装饰/覆盖）、实体精灵（4 帧行走动画 + 受击闪白）、
//! Y 排序（16-bit 基数排序 vs 标准排序）、实例构建（48 B/实例）。

use bytemuck::{Pod, Zeroable};

use crate::atlas::{
    self, ENT_KINDS, ENT_PAGE_DIM, TILE_ATLAS_DIM, TILE_DECOR, TILE_DIRT, TILE_GRASS, TILE_OVERLAY, TILE_SAND,
    TILE_SIZE, TILE_WATER,
};

/// 48 B 紧凑实例（与蓝图 10 §3.2 对齐）：pos8 + size8 + uv16 + tint4 + flash/page2 + flags2 + sort_key8
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Instance {
    pub pos: [f32; 2],   // 0..8   左上角（世界像素）
    pub size: [f32; 2],  // 8..16  宽高（世界像素）
    pub uv: [f32; 4],    // 16..32 u0,v0,u1,v1
    pub color: [u8; 4],  // 32..36 乘色 RGBA
    pub flash: u8,       // 36     受击闪白 0..255
    pub page: u8,        // 37     图集页（texture array 层）
    pub flags: u16,      // 38..40 bit0 = flip_x
    pub sort_key: u64,   // 40..48 (y 量化 << 16) | id
}

const _: () = assert!(std::mem::size_of::<Instance>() == 48);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortMode {
    None,
    Y,
    PageY,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchMode {
    /// 单页合并图集 + 实例化（Y 排序后 1 次 draw）
    Instanced,
    /// 4 页图集 + 实例化 + Y 排序（页随机 → 相邻断批，draw 数 ≈ 0.75N）
    MultiPageYSort,
    /// 4 页图集 + 按 (页, Y) 分桶排序（4 次 draw，但跨页 Y 序失效）
    MultiPageBucketed,
    /// 逐精灵 draw（每精灵 1 次 draw，无实例化合并）
    PerSprite,
}

impl BatchMode {
    pub fn name(self) -> &'static str {
        match self {
            BatchMode::Instanced => "instanced-merged",
            BatchMode::MultiPageYSort => "instanced-4page-ysort",
            BatchMode::MultiPageBucketed => "instanced-4page-bucketed",
            BatchMode::PerSprite => "per-sprite",
        }
    }
    pub fn uses_pages(self) -> bool {
        matches!(self, BatchMode::MultiPageYSort | BatchMode::MultiPageBucketed)
    }
    pub fn default_sort(self) -> SortMode {
        match self {
            BatchMode::Instanced => SortMode::Y,
            BatchMode::MultiPageYSort => SortMode::Y,
            BatchMode::MultiPageBucketed => SortMode::PageY,
            BatchMode::PerSprite => SortMode::Y,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Entity {
    pub x: f32,
    pub y: f32, // 脚点 y（排序键）
    pub vx: f32,
    pub phase: f32,
    pub flash: f32,
    pub kind: u8,
    pub page: u8,
    pub id: u32,
}

pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    #[inline]
    pub fn f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32)
    }
    #[inline]
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f32()
    }
}

pub struct Scene {
    pub entities: Vec<Entity>,
    pub world_w: f32,
    pub world_h: f32,
    pub time: f32,
    pub keys: Vec<u32>,
    pub order: Vec<u32>,
    pub runs: Vec<(u8, u32, u32)>,
    // 基数排序工作区
    counts: Vec<u32>,
    tmp: Vec<u32>,
}

impl Scene {
    pub fn new(n: usize, seed: u64, world_w: f32, world_h: f32) -> Self {
        let mut rng = Rng::new(seed);
        let mut entities = Vec::with_capacity(n);
        let usable_w = (world_w - 16.0).max(1.0);
        let usable_h = (world_h - 28.0).max(1.0);
        let cols = ((n as f32 * usable_w / usable_h).sqrt().ceil() as usize).max(1);
        let rows = n.div_ceil(cols).max(1);
        let sx = usable_w / cols as f32;
        let sy = usable_h / rows as f32;
        for i in 0..n {
            let col = i % cols;
            let row = i / cols;
            let jx = rng.range(-0.38, 0.38) * sx;
            let jy = rng.range(-0.38, 0.38) * sy;
            let x = (8.0 + (col as f32 + 0.5) * sx + jx).clamp(8.0, world_w - 8.0);
            let y = (24.0 + (row as f32 + 0.5) * sy + jy).clamp(24.0, world_h - 4.0);
            let speed = rng.range(8.0, 16.0); // 0.5–1.0 格/秒（16 px/格）
            let dir = if rng.next_u64() & 1 == 0 { 1.0 } else { -1.0 };
            entities.push(Entity {
                x,
                y,
                vx: dir * speed,
                phase: rng.range(0.0, 4.0),
                flash: 0.0,
                kind: (rng.next_u64() % ENT_KINDS as u64) as u8,
                page: (rng.next_u64() % atlas::ENT_PAGES as u64) as u8,
                id: i as u32,
            });
        }
        Self {
            entities,
            world_w,
            world_h,
            time: 0.0,
            keys: Vec::with_capacity(n),
            order: Vec::with_capacity(n),
            runs: Vec::new(),
            counts: vec![0u32; 65536],
            tmp: Vec::with_capacity(n),
        }
    }

    /// 更新：位移 + 动画相位（4 帧循环，约 6 帧/秒）+ 5% 受击闪白
    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        let w = self.world_w;
        let t = self.time;
        for e in &mut self.entities {
            e.x += e.vx * dt;
            if e.x < 8.0 {
                e.x = 8.0;
                e.vx = e.vx.abs();
            } else if e.x > w - 8.0 {
                e.x = w - 8.0;
                e.vx = -e.vx.abs();
            }
            e.phase += dt * 6.0; // 6 帧/秒 → 4 帧 0.667 s 循环
            if e.phase >= 4.0 {
                e.phase -= 4.0;
            }
            if e.id % 20 == 0 {
                let s = (t * 5.0 + e.id as f32 * 0.37).sin();
                e.flash = if s > 0.55 { ((s - 0.55) / 0.45).clamp(0.0, 1.0) } else { 0.0 };
            }
        }
    }

    /// 写排序键（量化到 1/16 px），不排序
    pub fn fill_keys(&mut self, mode: SortMode) {
        let n = self.entities.len();
        self.keys.clear();
        if self.keys.capacity() < n {
            self.keys.reserve(n - self.keys.capacity());
        }
        match mode {
            SortMode::PageY => {
                for e in &self.entities {
                    let yq = ((e.y * 16.0) as i32).clamp(0, 0x3fff) as u32;
                    self.keys.push(((e.page as u32) << 30) | (yq << 14) | (e.id & 0x3fff));
                }
            }
            _ => {
                for e in &self.entities {
                    let yq = ((e.y * 16.0) as i32).clamp(0, 0xffff) as u32;
                    self.keys.push((yq << 16) | (e.id & 0xffff));
                }
            }
        }
    }

    /// 2 趟 16-bit 稳定基数排序（O(n)）
    pub fn sort_radix(&mut self) {
        let n = self.keys.len();
        if n == 0 {
            self.order.clear();
            return;
        }
        let counts = &mut self.counts;
        counts.fill(0);
        for &k in &self.keys {
            counts[(k & 0xffff) as usize] += 1;
        }
        let mut sum = 0u32;
        for c in counts.iter_mut() {
            let v = *c;
            *c = sum;
            sum += v;
        }
        self.tmp.resize(n, 0);
        for (i, &k) in self.keys.iter().enumerate() {
            let b = (k & 0xffff) as usize;
            self.tmp[counts[b] as usize] = i as u32;
            counts[b] += 1;
        }
        counts.fill(0);
        for &idx in &self.tmp {
            counts[(self.keys[idx as usize] >> 16) as usize] += 1;
        }
        let mut sum = 0u32;
        for c in counts.iter_mut() {
            let v = *c;
            *c = sum;
            sum += v;
        }
        self.order.resize(n, 0);
        for &idx in &self.tmp {
            let b = (self.keys[idx as usize] >> 16) as usize;
            self.order[counts[b] as usize] = idx;
            counts[b] += 1;
        }
    }

    /// 标准库不稳定排序（对照）
    pub fn sort_std(&mut self) {
        let keys = &self.keys;
        let mut order: Vec<u32> = (0..keys.len() as u32).collect();
        order.sort_unstable_by_key(|&i| keys[i as usize]);
        self.order = order;
    }

    /// 按当前 order 构建精灵实例；返回 runs（若多页）
    pub fn build_instances(&mut self, batch: BatchMode, out: &mut Vec<Instance>) {
        out.clear();
        self.runs.clear();
        let n = self.order.len();
        let inv = 1.0 / ENT_PAGE_DIM as f32;
        let mut cur_page: i32 = -1;
        let mut run_start: u32 = 0;
        for pos in 0..n {
            let ei = self.order[pos];
            let e = &self.entities[ei as usize];
            let frame = (e.phase as u32) % atlas::ENT_FRAMES;
            let (rx, ry, rw, rh) = atlas::entity_frame_rect(e.kind as u32, frame);
            let page = if batch.uses_pages() { e.page } else { 0 };
            let snap = |v: f32| v.round();
            let inst = Instance {
                pos: [snap(e.x - 8.0), snap(e.y - 24.0)],
                size: [16.0, 24.0],
                uv: [rx as f32 * inv, ry as f32 * inv, (rx + rw) as f32 * inv, (ry + rh) as f32 * inv],
                color: [255, 255, 255, 255],
                flash: (e.flash * 255.0).clamp(0.0, 255.0) as u8,
                page,
                flags: if e.vx < 0.0 { 1 } else { 0 },
                sort_key: (self.keys.get(ei as usize).copied().unwrap_or(0) as u64) << 16 | e.id as u64,
            };
            out.push(inst);
            if batch.uses_pages() {
                let p = page as i32;
                if p != cur_page {
                    if cur_page >= 0 {
                        self.runs.push((cur_page as u8, run_start, pos as u32 - run_start));
                    }
                    cur_page = p;
                    run_start = pos as u32;
                }
            }
        }
        if batch.uses_pages() && cur_page >= 0 {
            self.runs.push((cur_page as u8, run_start, n as u32 - run_start));
        }
    }
}

fn hash2(x: u32, y: u32, seed: u32) -> u32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

fn tile_instance(tx: u32, ty: u32, tile_id: u32) -> Instance {
    let (rx, ry, rw, rh) = atlas::tile_rect(tile_id);
    let inv = 1.0 / TILE_ATLAS_DIM as f32;
    Instance {
        pos: [(tx * TILE_SIZE) as f32, (ty * TILE_SIZE) as f32],
        size: [TILE_SIZE as f32, TILE_SIZE as f32],
        uv: [rx as f32 * inv, ry as f32 * inv, (rx + rw) as f32 * inv, (ry + rh) as f32 * inv],
        color: [255, 255, 255, 255],
        flash: 0,
        page: 0,
        flags: 0,
        sort_key: 0,
    }
}

pub struct TileLayers {
    pub ground: Vec<Instance>,
    pub decor: Vec<Instance>,
    pub overlay: Vec<Instance>,
    pub ground_ids: Vec<u32>, // 供 CPU 软渲染/自测核对
}

/// 生成全屏瓦片层（世界 640×360 → 41×23 格）。地面/装饰/覆盖三层共 3 个 draw。
pub fn build_tile_layers(world_w: u32, world_h: u32) -> TileLayers {
    let cols = world_w.div_ceil(TILE_SIZE);
    let rows = world_h.div_ceil(TILE_SIZE);
    let mut ground = Vec::with_capacity((cols * rows) as usize);
    let mut decor = Vec::new();
    let mut overlay = Vec::new();
    let mut ground_ids = Vec::with_capacity((cols * rows) as usize);
    for ty in 0..rows {
        for tx in 0..cols {
            let region = hash2(tx / 4, ty / 4, 7) % 100;
            let fam = if region < 16 {
                TILE_WATER
            } else if region < 26 {
                TILE_SAND
            } else if region < 38 {
                TILE_DIRT
            } else {
                TILE_GRASS
            };
            let id = fam + hash2(tx, ty, 11) % 16;
            ground_ids.push(id);
            ground.push(tile_instance(tx, ty, id));
            if hash2(tx, ty, 23) % 4 == 0 {
                decor.push(tile_instance(tx, ty, TILE_DECOR + hash2(tx, ty, 29) % 16));
            }
            if hash2(tx, ty, 31) % 10 == 0 {
                overlay.push(tile_instance(tx, ty, TILE_OVERLAY + hash2(tx, ty, 37) % 16));
            }
        }
    }
    TileLayers { ground, decor, overlay, ground_ids }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radix_matches_std_and_is_stable_y_order() {
        let mut sc = Scene::new(5000, 12345, 640.0, 360.0);
        sc.update(0.016);
        sc.fill_keys(SortMode::Y);
        sc.sort_radix();
        let radix = sc.order.clone();
        sc.sort_std();
        if radix != sc.order {
            for (k, (&a, &b)) in radix.iter().zip(sc.order.iter()).enumerate() {
                if a != b {
                    eprintln!("first diff at {k}: radix={a} (key {:#x}, y={}) std={b} (key {:#x}, y={})", sc.keys[a as usize], sc.entities[a as usize].y, sc.keys[b as usize], sc.entities[b as usize].y);
                    break;
                }
            }
        }
        assert_eq!(radix, sc.order, "基数排序与标准排序结果必须一致");
        // Y 序：脚点 y 单调不减
        let mut prev = f32::MIN;
        for &i in &radix {
            let y = sc.entities[i as usize].y;
            assert!(y >= prev - 1e-4, "Y 排序必须单调");
            prev = y;
        }
    }

    #[test]
    fn page_bucketed_groups_pages() {
        let mut sc = Scene::new(2000, 99, 640.0, 360.0);
        sc.fill_keys(SortMode::PageY);
        sc.sort_radix();
        let mut prev_page = 0u8;
        let mut pages_seen = 0;
        for &i in &sc.order {
            let p = sc.entities[i as usize].page;
            if p != prev_page {
                assert!(p > prev_page, "页必须单调递增");
                prev_page = p;
                pages_seen += 1;
            }
        }
        assert!(pages_seen >= 3);
    }

    #[test]
    fn instance_size_and_pixel_snap() {
        assert_eq!(std::mem::size_of::<Instance>(), 48);
        let mut sc = Scene::new(100, 7, 640.0, 360.0);
        sc.fill_keys(SortMode::Y);
        sc.sort_radix();
        let mut out = Vec::new();
        sc.build_instances(BatchMode::Instanced, &mut out);
        assert_eq!(out.len(), 100);
        for i in &out {
            assert_eq!(i.pos[0].fract(), 0.0, "精灵必须吸附到整数像素");
            assert_eq!(i.pos[1].fract(), 0.0);
        }
    }
}
