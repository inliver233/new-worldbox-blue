//! 8×8 空间桶 CSR（按层）+ 覆盖层 `delta/gone` + 每 32×32 块存在位图 + 每格占用表。
//! 对应蓝图 09 章 §2 / R-SA §4.1 / D-06。
//!
//! 与蓝图伪代码的差异（见 README「与蓝图差异」）：
//! 1. `rebuild` 复用 scratch（`cnt/key/fill`）与 `starts/ids` 容量，测稳态零分配重建；
//! 2. 覆盖层语义修正：`insert` 不清除 `gone`（否则被移动实体的旧 CSR 条目重新可见 → 重复输出）；
//!    `remove` 同时从 `delta[b]` 向量中摘除（否则已删除实体仍从 delta 被返回）；
//! 3. 查询的块位图检查用 chunk 坐标 `(bx/4, by/4)`（桶 8×8 在 32×32 块内）；
//! 4. `delta` 用 `BTreeMap<u32, Vec<u32>>`（std-only，替代 `SmallVec`），迭代序确定。

use std::collections::{BTreeMap, BTreeSet};

use crate::grid::{LAYERS, Layer};

pub const BUCKET: u32 = 8;
pub const CHUNK: u32 = 32;
pub const REBUILD_DIV: usize = 4;

#[inline(always)]
pub fn layer_bucket(l: Layer, x: u32, y: u32, bw: u32, bh: u32) -> u32 {
    (l as u32) * (bw * bh) + (y / BUCKET) * bw + (x / BUCKET)
}

pub struct SpatialIndex {
    pub bw: u32,
    pub bh: u32,
    pub starts: Vec<u32>, // LAYERS*bw*bh + 1，前缀和
    pub ids: Vec<u32>,    // 按桶排序的实体 id（桶内升序）
    pub delta: BTreeMap<u32, Vec<u32>>,
    pub delta_bucket: BTreeMap<u32, u32>,
    pub gone: BTreeSet<u32>,
    pub built_tick: u64,
    pub needs_rebuild: bool,
    // scratch（复用，避免每次重建分配）
    cnt: Vec<u32>,
    key: Vec<u32>,
    fill: Vec<u32>,
}

impl SpatialIndex {
    pub fn new() -> Self {
        SpatialIndex {
            bw: 0,
            bh: 0,
            starts: Vec::new(),
            ids: Vec::new(),
            delta: BTreeMap::new(),
            delta_bucket: BTreeMap::new(),
            gone: BTreeSet::new(),
            built_tick: 0,
            needs_rebuild: false,
            cnt: Vec::new(),
            key: Vec::new(),
            fill: Vec::new(),
        }
    }

    pub fn mem_bytes(&self) -> usize {
        self.starts.capacity() * 4
            + self.ids.capacity() * 4
            + self.delta.len() * 48
            + self.delta.values().map(|v| v.capacity() * 4).sum::<usize>()
            + self.delta_bucket.len() * 48
            + self.gone.len() * 48
    }

    /// 批量构建（计数排序 O(n)）。`ids` 由调用方保证按 id 升序；`pos` 为打包坐标 `x | y<<16`。
    pub fn rebuild(&mut self, w: u32, h: u32, ids: &[u32], pos: &[u32], tick: u64) {
        self.bw = w.div_ceil(BUCKET);
        self.bh = h.div_ceil(BUCKET);
        let rows = (LAYERS as u32 * self.bw * self.bh) as usize;
        let n = ids.len();
        self.cnt.resize(rows + 1, 0);
        self.cnt[..rows + 1].fill(0);
        self.key.resize(n, 0);
        for (k, &id) in ids.iter().enumerate() {
            let p = pos[id as usize];
            let (x, y) = (p & 0xFFFF, p >> 16);
            debug_assert!(x < w && y < h, "entity {id} out of bounds");
            let b = (y / BUCKET) * self.bw + (x / BUCKET); // layer = Ground(0)
            self.key[k] = b;
            self.cnt[b as usize + 1] += 1;
        }
        for r in 0..rows {
            self.cnt[r + 1] += self.cnt[r];
        }
        self.starts.resize(rows + 1, 0);
        self.starts.copy_from_slice(&self.cnt[..rows + 1]);
        self.fill.resize(rows, 0);
        self.fill.copy_from_slice(&self.cnt[..rows]);
        self.ids.resize(n, 0);
        for (k, &id) in ids.iter().enumerate() {
            let b = self.key[k] as usize;
            let at = self.fill[b] as usize;
            self.ids[at] = id;
            self.fill[b] += 1;
        }
        self.delta.clear();
        self.delta_bucket.clear();
        self.gone.clear();
        self.built_tick = tick;
        self.needs_rebuild = false;
    }

    #[inline]
    pub fn bucket_of(&self, l: Layer, x: u32, y: u32) -> u32 {
        layer_bucket(l, x, y, self.bw, self.bh)
    }

    /// 覆盖层插入/迁入（不清 `gone`：若 id 在 CSR 中有旧条目，墓碑必须保留）。
    pub fn insert(&mut self, id: u32, b: u32) {
        if let Some(&old) = self.delta_bucket.get(&id) {
            if old == b {
                return;
            }
            self.remove_from_delta(id, old);
        }
        self.delta.entry(b).or_default().push(id);
        self.delta_bucket.insert(id, b);
    }

    pub fn remove(&mut self, id: u32) {
        if let Some(&old) = self.delta_bucket.get(&id) {
            self.remove_from_delta(id, old);
        }
        self.gone.insert(id);
    }

    fn remove_from_delta(&mut self, id: u32, b: u32) {
        self.delta_bucket.remove(&id);
        if let Some(v) = self.delta.get_mut(&b) {
            if let Some(p) = v.iter().position(|&x| x == id) {
                v.swap_remove(p);
            }
            if v.is_empty() {
                self.delta.remove(&b);
            }
        }
    }

    pub fn moved(&mut self, id: u32, from_b: u32, to_b: u32) {
        if from_b != to_b {
            self.remove(id);
            self.insert(id, to_b);
        }
    }

    /// 覆盖层超过活跃实体 1/4 时置位。
    pub fn note_overlay(&mut self, live: usize) {
        let overlay = self.gone.len() + self.delta_bucket.len();
        if overlay > live / REBUILD_DIV {
            self.needs_rebuild = true;
        }
    }

    #[inline(always)]
    fn scan_bucket(
        &self,
        b: u32,
        pos: &[u32],
        cx: u32,
        cy: u32,
        r2: u32,
        out: &mut Vec<u32>,
        probes: &mut u64,
    ) {
        let (s, e) = (
            self.starts[b as usize] as usize,
            self.starts[b as usize + 1] as usize,
        );
        *probes += (e - s) as u64;
        let gone_empty = self.gone.is_empty();
        for &id in &self.ids[s..e] {
            if !gone_empty && self.gone.contains(&id) {
                continue;
            }
            let p = pos[id as usize];
            let dx = (p & 0xFFFF).abs_diff(cx);
            let dy = (p >> 16).abs_diff(cy);
            if dx * dx + dy * dy <= r2 {
                out.push(id);
            }
        }
        if let Some(d) = self.delta.get(&b) {
            *probes += d.len() as u64;
            for &id in d {
                let p = pos[id as usize];
                let dx = (p & 0xFFFF).abs_diff(cx);
                let dy = (p >> 16).abs_diff(cy);
                if dx * dx + dy * dy <= r2 {
                    out.push(id);
                }
            }
        }
    }

    /// 圆形半径 r（闭区间，欧氏 d² ≤ r²）。结果按 id 升序（契约：交裁决前排序）。
    /// 返回候选检查数（CSR 条目 + delta 条目）。
    pub fn query_radius(
        &self,
        l: Layer,
        cx: u32,
        cy: u32,
        r: u32,
        presence: &BlockPresenceSet,
        pos: &[u32],
        out: &mut Vec<u32>,
    ) -> u64 {
        out.clear();
        if self.bw == 0 {
            return 0;
        }
        let (w, h) = (self.bw * BUCKET, self.bh * BUCKET);
        let x0 = cx.saturating_sub(r).min(w - 1);
        let x1 = (cx + r).min(w - 1);
        let y0 = cy.saturating_sub(r).min(h - 1);
        let y1 = (cy + r).min(h - 1);
        let base = (l as u32) * (self.bw * self.bh);
        let r2 = r * r;
        let mut probes = 0u64;
        for by in (y0 / BUCKET)..=(y1 / BUCKET) {
            for bx in (x0 / BUCKET)..=(x1 / BUCKET) {
                if !presence.any_in_chunk(l, bx / 4, by / 4) {
                    continue;
                }
                let b = base + by * self.bw + bx;
                self.scan_bucket(b, pos, cx, cy, r2, out, &mut probes);
            }
        }
        out.sort_unstable();
        probes
    }

    /// 矩形 [x0,x1]×[y0,y1]（闭区间）。结果按 id 升序。
    pub fn query_rect(
        &self,
        l: Layer,
        x0: u32,
        y0: u32,
        x1: u32,
        y1: u32,
        presence: &BlockPresenceSet,
        pos: &[u32],
        out: &mut Vec<u32>,
    ) -> u64 {
        out.clear();
        if self.bw == 0 || x0 > x1 || y0 > y1 {
            return 0;
        }
        let (w, h) = (self.bw * BUCKET, self.bh * BUCKET);
        let (x0, x1) = (x0.min(w - 1), x1.min(w - 1));
        let (y0, y1) = (y0.min(h - 1), y1.min(h - 1));
        let base = (l as u32) * (self.bw * self.bh);
        let mut probes = 0u64;
        for by in (y0 / BUCKET)..=(y1 / BUCKET) {
            for bx in (x0 / BUCKET)..=(x1 / BUCKET) {
                if !presence.any_in_chunk(l, bx / 4, by / 4) {
                    continue;
                }
                let b = base + by * self.bw + bx;
                let (s, e) = (
                    self.starts[b as usize] as usize,
                    self.starts[b as usize + 1] as usize,
                );
                probes += (e - s) as u64;
                let gone_empty = self.gone.is_empty();
                for &id in &self.ids[s..e] {
                    if !gone_empty && self.gone.contains(&id) {
                        continue;
                    }
                    let p = pos[id as usize];
                    let (px, py) = (p & 0xFFFF, p >> 16);
                    if px >= x0 && px <= x1 && py >= y0 && py <= y1 {
                        out.push(id);
                    }
                }
                if let Some(d) = self.delta.get(&b) {
                    probes += d.len() as u64;
                    for &id in d {
                        let p = pos[id as usize];
                        let (px, py) = (p & 0xFFFF, p >> 16);
                        if px >= x0 && px <= x1 && py >= y0 && py <= y1 {
                            out.push(id);
                        }
                    }
                }
            }
        }
        out.sort_unstable();
        probes
    }
}

impl Default for SpatialIndex {
    fn default() -> Self {
        Self::new()
    }
}

/// 每 32×32 块、每层：1024 格存在位（16×u64 = 128 B）+ 占用格计数。
#[derive(Clone, Copy)]
pub struct BlockPresence {
    pub bits: [u64; 16],
    pub count: u16,
}

impl Default for BlockPresence {
    fn default() -> Self {
        BlockPresence {
            bits: [0u64; 16],
            count: 0,
        }
    }
}

pub struct BlockPresenceSet {
    pub w: u32,
    pub h: u32,
    pub chunks_x: u32,
    pub chunks_y: u32,
    pub data: Vec<BlockPresence>,
}

impl BlockPresenceSet {
    pub fn new() -> Self {
        BlockPresenceSet {
            w: 0,
            h: 0,
            chunks_x: 0,
            chunks_y: 0,
            data: Vec::new(),
        }
    }

    pub fn build(&mut self, w: u32, h: u32, pos: &[u32]) {
        self.w = w;
        self.h = h;
        self.chunks_x = w.div_ceil(CHUNK);
        self.chunks_y = h.div_ceil(CHUNK);
        let total = (LAYERS as u32 * self.chunks_x * self.chunks_y) as usize;
        self.data.clear();
        self.data.resize(total, BlockPresence::default());
        let cw = self.chunks_x;
        for &p in pos {
            let (x, y) = (p & 0xFFFF, p >> 16);
            let cx = x / CHUNK;
            let cy = y / CHUNK;
            let c = &mut self.data[(cy * cw + cx) as usize]; // Ground 层 = 0
            let bit = ((y % CHUNK) * CHUNK + (x % CHUNK)) as usize;
            let mask = 1u64 << (bit & 63);
            let word = &mut c.bits[bit >> 6];
            if *word & mask == 0 {
                *word |= mask;
                c.count += 1;
            }
        }
    }

    #[inline(always)]
    pub fn any_in_chunk(&self, l: Layer, cx: u32, cy: u32) -> bool {
        if cx >= self.chunks_x || cy >= self.chunks_y {
            return false;
        }
        let idx = (l as u32) * (self.chunks_x * self.chunks_y) + cy * self.chunks_x + cx;
        self.data[idx as usize].count != 0
    }

    pub fn mem_bytes(&self) -> usize {
        self.data.capacity() * std::mem::size_of::<BlockPresence>()
    }
}

impl Default for BlockPresenceSet {
    fn default() -> Self {
        Self::new()
    }
}

/// 同层同格唯一占用（Ground 常驻 u32；其余层原型未用，按蓝图懒分配留作扩展点）。
pub struct Occupancy {
    pub w: u32,
    pub h: u32,
    pub ground: Vec<u32>, // id + 1；0 = 空
}

impl Occupancy {
    pub fn new() -> Self {
        Occupancy {
            w: 0,
            h: 0,
            ground: Vec::new(),
        }
    }

    pub fn build(&mut self, w: u32, h: u32, pos: &[u32]) {
        self.w = w;
        self.h = h;
        let n = (w as usize) * (h as usize);
        self.ground.clear();
        self.ground.resize(n, 0);
        for (id, &p) in pos.iter().enumerate() {
            let (x, y) = ((p & 0xFFFF) as usize, (p >> 16) as usize);
            self.ground[y * (w as usize) + x] = id as u32 + 1;
        }
    }

    #[inline(always)]
    pub fn at(&self, x: u32, y: u32) -> Option<u32> {
        if x >= self.w || y >= self.h {
            return None;
        }
        let v = self.ground[(y as usize) * (self.w as usize) + (x as usize)];
        if v == 0 { None } else { Some(v - 1) }
    }

    pub fn mem_bytes(&self) -> usize {
        self.ground.capacity() * 4
    }
}

impl Default for Occupancy {
    fn default() -> Self {
        Self::new()
    }
}

/// 原型辅助：打包坐标。
#[inline(always)]
pub fn pack(x: u32, y: u32) -> u32 {
    (x & 0xFFFF) | (y << 16)
}

/// 朴素 O(N²) 半径查询（对照用）。
pub fn naive_radius(pos: &[u32], alive: &[bool], cx: u32, cy: u32, r: u32, out: &mut Vec<u32>) {
    out.clear();
    let r2 = r * r;
    for (id, &p) in pos.iter().enumerate() {
        if !alive[id] {
            continue;
        }
        let dx = (p & 0xFFFF).abs_diff(cx);
        let dy = (p >> 16).abs_diff(cy);
        if dx * dx + dy * dy <= r2 {
            out.push(id as u32);
        }
    }
    out.sort_unstable();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::SplitMix64;

    #[test]
    fn csr_matches_bruteforce_with_overlay() {
        let (w, h) = (256u32, 256u32);
        let mut rng = SplitMix64::new(42);
        let n = 1500usize;
        let mut used = vec![false; (w as usize) * (h as usize)];
        let mut pos: Vec<u32> = Vec::with_capacity(n);
        for _ in 0..n {
            loop {
                let x = rng.below(w);
                let y = rng.below(h);
                let i = (y as usize) * (w as usize) + (x as usize);
                if !used[i] {
                    used[i] = true;
                    pos.push(pack(x, y));
                    break;
                }
            }
        }
        let ids: Vec<u32> = (0..n as u32).collect();
        let mut idx = SpatialIndex::new();
        idx.rebuild(w, h, &ids, &pos, 0);
        let mut pres = BlockPresenceSet::new();
        pres.build(w, h, &pos);
        let mut occ = Occupancy::new();
        occ.build(w, h, &pos);
        for (id, &p) in pos.iter().enumerate() {
            assert_eq!(occ.at(p & 0xFFFF, p >> 16), Some(id as u32));
        }
        let mut alive = vec![true; n];
        let mut out = Vec::new();
        let mut brute = Vec::new();
        let mut check =
            |idx: &SpatialIndex, pres: &BlockPresenceSet, pos: &[u32], alive: &[bool]| {
                let mut rng = SplitMix64::new(7);
                for _ in 0..200 {
                    let cx = rng.below(w);
                    let cy = rng.below(h);
                    let r = rng.range(1, 24);
                    idx.query_radius(Layer::Ground, cx, cy, r, pres, pos, &mut out);
                    naive_radius(pos, alive, cx, cy, r, &mut brute);
                    assert_eq!(out, brute, "radius query mismatch");
                }
            };
        check(&idx, &pres, &pos, &alive);
        // 覆盖层：50% move / 25% remove / 25% insert
        for _ in 0..4000 {
            let id = rng.below(n as u32);
            let roll = rng.below(100);
            let b_old = idx.bucket_of(
                Layer::Ground,
                pos[id as usize] & 0xFFFF,
                pos[id as usize] >> 16,
            );
            if alive[id as usize] {
                if roll < 50 {
                    let (nx, ny) = (rng.below(w), rng.below(h));
                    let b_new = idx.bucket_of(Layer::Ground, nx, ny);
                    pos[id as usize] = pack(nx, ny);
                    idx.moved(id, b_old, b_new);
                } else {
                    idx.remove(id);
                    alive[id as usize] = false;
                }
            } else {
                let (nx, ny) = (rng.below(w), rng.below(h));
                let b_new = idx.bucket_of(Layer::Ground, nx, ny);
                pos[id as usize] = pack(nx, ny);
                idx.insert(id, b_new);
                alive[id as usize] = true;
            }
        }
        // 位图随 pos 重建（原型：覆盖层期间位图仅用于空块跳过，可能偏保守为"非空"）
        pres.build(w, h, &pos);
        check(&idx, &pres, &pos, &alive);
        // 查询结果无重复（修复 insert 清除 gone 的重复 bug 回归）
        idx.query_radius(Layer::Ground, 128, 128, 40, &pres, &pos, &mut out);
        let mut sorted = out.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), out.len(), "duplicate ids in query output");
    }

    #[test]
    fn overlay_rebuild_threshold() {
        let mut idx = SpatialIndex::new();
        let pos = vec![pack(10, 10); 100];
        let ids: Vec<u32> = (0..100).collect();
        idx.rebuild(1024, 1024, &ids, &pos, 0);
        for i in 0..30u32 {
            idx.remove(i);
        }
        idx.note_overlay(100);
        assert!(idx.needs_rebuild);
        idx.rebuild(1024, 1024, &ids, &pos, 1);
        assert!(!idx.needs_rebuild);
        assert!(idx.gone.is_empty() && idx.delta.is_empty());
    }
}
