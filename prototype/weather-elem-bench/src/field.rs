//! 粗格空气/热场（R-WG §4.5–4.6，CELL=4，3×3 核 / 散度→压力→梯度→速度 / 平流简化 / 热扩散）。
//!
//! 实现要点：
//! - 每个粗格 10 B：`vx, vy, p, temp: i16`（Q8 速度/压力、0.1 °C 温度）+ `hum, smoke: u8`（R-WG §4.10 10–12 B/粗格）。
//! - 「双缓冲」语义：每 tick 只读当前数组、把活跃粗格的新值写入可复用 scratch（写缓冲），再 scatter 回当前数组；
//!   等价于「读旧写新 + swap」，但内存只有 1×全图 + 1×活跃集（scratch 容量复用）。
//! - 只更新活跃粗格单元（由活跃元素块覆盖 + 1 圈粗格；或基准强制指定）；上限 `cap` 之外的计入 `backlog`。
//! - 整数运算：3×3 平滑核 [1,2,1;2,4,2;1,2,1]/16；散度→压力、压力梯度→速度、背景风缓慢回拉、热扩散 + 环境弛豫。

pub const CELL: u32 = 4;
pub const COARSE_BLOCK: u32 = 8; // 32×32 世界块 = 8×8 粗格

#[derive(Clone, Copy, Debug, Default)]
pub struct FieldTimings {
    pub active_build_ms: f64,
    pub update_ms: f64,
}

#[derive(Default)]
struct Scratch {
    vx: Vec<i16>,
    vy: Vec<i16>,
    p: Vec<i16>,
    temp: Vec<i16>,
    hum: Vec<u8>,
    smoke: Vec<u8>,
}

pub struct CoarseField {
    pub w: u32,
    pub h: u32,
    pub cw: u32,
    pub ch: u32,
    pub vx: Vec<i16>,
    pub vy: Vec<i16>,
    pub p: Vec<i16>,
    pub temp: Vec<i16>,
    pub hum: Vec<u8>,
    pub smoke: Vec<u8>,
    scratch: Scratch,
    mark: Vec<u32>,
    mark_gen: u32,
    touched: Vec<u32>,
    /// 本 tick 活跃粗格索引（升序）
    pub active: Vec<u32>,
    /// 基准强制活跃列表（`Some` 时忽略活跃块推导，用于粗格压力扫描）
    pub forced: Option<Vec<u32>>,
    /// 活跃粗格上限（0 = 不限）；1024²→16_000、2048²→32_000（R0 C-04/ENV-02）
    pub cap: usize,
    /// 最近一次 update 因上限截断的粗格数
    pub backlog: u32,
    /// 背景风（Q8，由天气风场写入）
    pub bg_vx: i16,
    pub bg_vy: i16,
    /// 环境温度（0.1 °C）
    pub ambient_cx10: i16,
    pub updates: u64,
}

impl CoarseField {
    pub fn new(w: u32, h: u32) -> Self {
        let cw = w / CELL;
        let ch = h / CELL;
        let n = (cw as usize) * (ch as usize);
        Self {
            w,
            h,
            cw,
            ch,
            vx: vec![0; n],
            vy: vec![0; n],
            p: vec![0; n],
            temp: vec![200; n],
            hum: vec![128; n],
            smoke: vec![0; n],
            scratch: Scratch::default(),
            mark: vec![0; n],
            mark_gen: 0,
            touched: Vec::new(),
            active: Vec::new(),
            forced: None,
            cap: default_coarse_cap(w),
            backlog: 0,
            bg_vx: 0,
            bg_vy: 0,
            ambient_cx10: 200,
            updates: 0,
        }
    }

    #[inline]
    pub fn temp_at(&self, x: u32, y: u32) -> i16 {
        let cx = (x / CELL).min(self.cw - 1);
        let cy = (y / CELL).min(self.ch - 1);
        self.temp[(cy * self.cw + cx) as usize]
    }

    /// 由活跃元素块（32×32）推导活跃粗格：每块覆盖 8×8 粗格 + 1 圈边界。
    pub fn build_active(&mut self, blocks: &[u32], blocks_x: u32) {
        self.active.clear();
        self.backlog = 0;
        if let Some(f) = &self.forced {
            self.active.extend_from_slice(f);
            self.apply_cap();
            return;
        }
        if blocks.is_empty() {
            return;
        }
        self.mark_gen = self.mark_gen.wrapping_add(1);
        if self.mark_gen == 0 {
            self.mark.fill(0);
            self.mark_gen = 1;
        }
        let cur_gen = self.mark_gen;
        self.touched.clear();
        let cw = self.cw as i32;
        let ch = self.ch as i32;
        for &b in blocks {
            let bx = (b % blocks_x) as i32;
            let by = (b / blocks_x) as i32;
            let cx0 = (bx * COARSE_BLOCK as i32 - 1).max(0);
            let cx1 = (bx * COARSE_BLOCK as i32 + COARSE_BLOCK as i32).min(cw - 1);
            let cy0 = (by * COARSE_BLOCK as i32 - 1).max(0);
            let cy1 = (by * COARSE_BLOCK as i32 + COARSE_BLOCK as i32).min(ch - 1);
            for cy in cy0..=cy1 {
                let row = (cy * cw) as usize;
                for cx in cx0..=cx1 {
                    let c = row + cx as usize;
                    if self.mark[c] != cur_gen {
                        self.mark[c] = cur_gen;
                        self.touched.push(c as u32);
                    }
                }
            }
        }
        if self.touched.len() * 6 >= self.mark.len() {
            // 大范围活跃：直接按行主序扫描标记位图得到升序列表（避免 O(n log n) 排序）
            let cur_gen = self.mark_gen;
            let mut active = std::mem::take(&mut self.active);
            active.clear();
            for (i, &m) in self.mark.iter().enumerate() {
                if m == cur_gen {
                    active.push(i as u32);
                }
            }
            self.active = active;
        } else {
            self.touched.sort_unstable();
            self.active.extend_from_slice(&self.touched);
        }
        self.apply_cap();
    }

    fn apply_cap(&mut self) {
        if self.cap > 0 && self.active.len() > self.cap {
            self.backlog = (self.active.len() - self.cap) as u32;
            self.active.truncate(self.cap);
        }
    }

    /// 场更新：对 `self.active` 的每个粗格读旧值 → 写 scratch → scatter 回数组。
    pub fn update(&mut self) {
        let n = self.active.len();
        self.updates += 1;
        if n == 0 {
            return;
        }
        let cw = self.cw as i32;
        let ch = self.ch as i32;
        let bg_vx = self.bg_vx as i32;
        let bg_vy = self.bg_vy as i32;
        let amb = self.ambient_cx10 as i32;

        let s = &mut self.scratch;
        s.vx.clear();
        s.vy.clear();
        s.p.clear();
        s.temp.clear();
        s.hum.clear();
        s.smoke.clear();
        s.vx.reserve(n);
        s.vy.reserve(n);
        s.p.reserve(n);
        s.temp.reserve(n);
        s.hum.reserve(n);
        s.smoke.reserve(n);

        let vx = &self.vx;
        let vy = &self.vy;
        let p = &self.p;
        let temp = &self.temp;
        let hum = &self.hum;
        let smoke = &self.smoke;

        for &c in &self.active {
            let ci = c as usize;
            let cx = (c % self.cw) as i32;
            let cy = (c / self.cw) as i32;
            let xm = if cx > 0 { cx - 1 } else { 0 } as usize;
            let xp = if cx + 1 < cw { cx + 1 } else { cw - 1 } as usize;
            let ym = if cy > 0 { cy - 1 } else { 0 } as usize;
            let yp = if cy + 1 < ch { cy + 1 } else { ch - 1 } as usize;
            let xcu = cx as usize;
            let ycu = cy as usize;
            let r0 = ym * cw as usize;
            let r1 = ycu * cw as usize;
            let r2 = yp * cw as usize;

            // 1) 3×3 平滑（核 [1,2,1;2,4,2;1,2,1]/16）
            let svx = (vx[r0 + xm] as i32
                + 2 * vx[r0 + xcu] as i32
                + vx[r0 + xp] as i32
                + 2 * vx[r1 + xm] as i32
                + 4 * vx[ci] as i32
                + 2 * vx[r1 + xp] as i32
                + vx[r2 + xm] as i32
                + 2 * vx[r2 + xcu] as i32
                + vx[r2 + xp] as i32)
                >> 4;
            let svy = (vy[r0 + xm] as i32
                + 2 * vy[r0 + xcu] as i32
                + vy[r0 + xp] as i32
                + 2 * vy[r1 + xm] as i32
                + 4 * vy[ci] as i32
                + 2 * vy[r1 + xp] as i32
                + vy[r2 + xm] as i32
                + 2 * vy[r2 + xcu] as i32
                + vy[r2 + xp] as i32)
                >> 4;

            // 2) 散度 → 压力（mix 损失 ~1023/1024；dp 系数 3/16）
            let dp = vx[r1 + xm] as i32 - vx[r1 + xp] as i32 + vy[r0 + xcu] as i32 - vy[r2 + xcu] as i32;
            let np = (((p[ci] as i32) * 1023) >> 10) + ((dp * 3) >> 4);
            let np = np.clamp(-30000, 30000);

            // 3) 压力梯度 → 速度（损失 255/256）+ 背景风缓慢回拉（1/64）
            let dx = p[r1 + xm] as i32 - p[r1 + xp] as i32;
            let dy = p[r0 + xcu] as i32 - p[r2 + xcu] as i32;
            let mut nvx = ((svx * 255) >> 8) + ((dx * 3) >> 4) + ((bg_vx - svx) >> 6);
            let mut nvy = ((svy * 255) >> 8) + ((dy * 3) >> 4) + ((bg_vy - svy) >> 6);
            if cx == 0 || cx == cw - 1 {
                nvx = 0;
            }
            if cy == 0 || cy == ch - 1 {
                nvy = 0;
            }
            let nvx = nvx.clamp(-2000, 2000) as i16;
            let nvy = nvy.clamp(-2000, 2000) as i16;

            // 4) 热扩散（4 邻平均 1/32）+ 环境弛豫（1/128）
            let t_self = temp[ci] as i32;
            let t_avg = (temp[r0 + xcu] as i32
                + temp[r2 + xcu] as i32
                + temp[r1 + xm] as i32
                + temp[r1 + xp] as i32
                + 2)
                >> 2;
            let nt = (t_self + ((t_avg - t_self) >> 5) + ((amb - t_self) >> 7)).clamp(-3000, 14000);

            // 5) 烟衰减（1/32）、湿度弛豫到 128（1/64）
            let sm = smoke[ci] as i32;
            let nsmoke = (sm - (sm >> 5)).clamp(0, 255) as u8;
            let hm = hum[ci] as i32;
            let nhum = (hm + ((128 - hm) >> 6)).clamp(0, 255) as u8;

            s.vx.push(nvx);
            s.vy.push(nvy);
            s.p.push(np as i16);
            s.temp.push(nt as i16);
            s.hum.push(nhum);
            s.smoke.push(nsmoke);
        }

        // scatter 回当前数组（双缓冲「新值覆盖旧值」）
        for (k, &c) in self.active.iter().enumerate() {
            let i = c as usize;
            self.vx[i] = s.vx[k];
            self.vy[i] = s.vy[k];
            self.p[i] = s.p[k];
            self.temp[i] = s.temp[k];
            self.hum[i] = s.hum[k];
            self.smoke[i] = s.smoke[k];
        }
    }
}

pub fn default_coarse_cap(w: u32) -> usize {
    match w {
        512 => 8_000,
        1024 => 16_000,
        2048 => 32_000,
        _ => 16_000,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calm_field_stays_calm() {
        let mut f = CoarseField::new(1024, 1024);
        assert_eq!(f.cw, 256);
        assert_eq!(f.ch, 256);
        f.cap = 0;
        // 强制前 64 个粗格活跃
        f.forced = Some((0..64).collect());
        f.build_active(&[], 32);
        assert_eq!(f.active.len(), 64);
        for _ in 0..50 {
            f.update();
        }
        // 无扰动、无背景风：速度保持 0，温度回到环境 200
        for &c in &f.active {
            assert_eq!(f.vx[c as usize], 0);
            assert_eq!(f.vy[c as usize], 0);
            assert!((f.temp[c as usize] - 200).abs() <= 1);
        }
    }

    #[test]
    fn active_derivation_covers_block_plus_ring() {
        let mut f = CoarseField::new(1024, 1024);
        f.cap = 0;
        // 块 (bx=1, by=1) 在 blocks_x=32 下的索引 = 1*32+1 = 33 → 粗格 8..16 行列 + 1 圈 = 7..=16（10×10=100）
        f.build_active(&[33], 32);
        assert_eq!(f.active.len(), 100);
        assert!(f.active.contains(&(7 * 256 + 7)));
        assert!(f.active.contains(&(16 * 256 + 16)));
        assert!(!f.active.contains(&(6 * 256 + 7)));
        // 角块 (0,0) 贴边：粗格 0..=8 → 9×9=81
        f.build_active(&[0], 32);
        assert_eq!(f.active.len(), 81);
        // 升序
        assert!(f.active.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn cap_truncates_and_counts_backlog() {
        let mut f = CoarseField::new(1024, 1024);
        f.cap = 16_000;
        f.forced = Some((0..20_000).collect());
        f.build_active(&[], 32);
        assert_eq!(f.active.len(), 16_000);
        assert_eq!(f.backlog, 4_000);
    }

    #[test]
    fn pressure_gradient_moves_velocity() {
        let mut f = CoarseField::new(1024, 1024);
        f.cap = 0;
        f.forced = Some(vec![256 + 128]); // 中心格 (128,1) 远离边界
        f.p[(1 * 256 + 127) as usize] = 1000;
        f.p[(1 * 256 + 129) as usize] = -1000;
        f.build_active(&[], 32);
        f.update();
        let i = (1 * 256 + 128) as usize;
        assert!(f.vx[i] > 0, "vx should accelerate from high p(left) to low p(right): {}", f.vx[i]);
    }
}
