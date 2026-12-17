//! 确定性随机数：PCG32 (XSH-RR) 与 xoshiro256**，以及噪声生成微基准。
//! 种子固定，结果可在任意平台逐位复现（纯整数运算）。

use std::hint::black_box;
use std::time::Instant;

use crate::util::{fmt_ms, fmt_ns_per, stats};

// ---------------------------------------------------------------------------
// SplitMix64（xoshiro 种子扩展与哈希错峰）
// ---------------------------------------------------------------------------

#[inline(always)]
pub fn splitmix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

// ---------------------------------------------------------------------------
// PCG32 (XSH-RR 64/32)
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct Pcg32 {
    state: u64,
    inc: u64,
}

impl Pcg32 {
    pub fn new(seed: u64, seq: u64) -> Self {
        let mut r = Pcg32 {
            state: 0,
            inc: (seq << 1) | 1,
        };
        r.next_u32();
        r.state = r.state.wrapping_add(seed);
        r.next_u32();
        r
    }

    #[inline(always)]
    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old
            .wrapping_mul(6364136223846793005)
            .wrapping_add(self.inc);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xorshifted.rotate_right(rot)
    }

    #[inline(always)]
    pub fn next_u64(&mut self) -> u64 {
        let hi = self.next_u32() as u64;
        let lo = self.next_u32() as u64;
        (hi << 32) | lo
    }

    /// Lemire 乘法降偏差：返回 [0, n) 的均匀整数。
    #[inline(always)]
    pub fn below(&mut self, n: u32) -> u32 {
        ((self.next_u32() as u64 * n as u64) >> 32) as u32
    }

    /// [0, 1) 的 24 位精度浮点。
    #[inline(always)]
    pub fn f32(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 * (1.0 / 16_777_216.0)
    }

    /// [lo, hi) 的浮点。
    #[inline(always)]
    pub fn range_f32(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.f32() * (hi - lo)
    }
}

// ---------------------------------------------------------------------------
// xoshiro256**
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct Xoshiro256ss {
    s: [u64; 4],
}

impl Xoshiro256ss {
    /// 按 Vigna 参考实现用 SplitMix64 扩展种子。
    pub fn from_seed(seed: u64) -> Self {
        let mut z = seed;
        let mut s = [0u64; 4];
        for x in &mut s {
            *x = splitmix64(z);
            z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
        }
        Self { s }
    }

    #[inline(always)]
    pub fn next_u64(&mut self) -> u64 {
        let result = self.s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);
        result
    }

    #[inline(always)]
    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    #[inline(always)]
    pub fn below(&mut self, n: u32) -> u32 {
        ((self.next_u32() as u64 * n as u64) >> 32) as u32
    }

    #[inline(always)]
    pub fn f32(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 * (1.0 / 16_777_216.0)
    }
}

// ---------------------------------------------------------------------------
// 噪声：白噪声 + 4 倍频 value noise（fBm）
// ---------------------------------------------------------------------------

#[inline(always)]
fn hash2(x: i32, y: i32, seed: u64) -> u32 {
    let k = ((x as u32 as u64) << 32) | (y as u32 as u64);
    (splitmix64(k ^ seed) >> 32) as u32
}

#[inline(always)]
fn lattice(x: i32, y: i32, seed: u64) -> f32 {
    (hash2(x, y, seed) >> 8) as f32 * (1.0 / 16_777_216.0)
}

#[inline(always)]
fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// 单层 value noise，坐标以格为单位，返回 [0,1)。
#[inline(always)]
pub fn value_noise(x: f32, y: f32, seed: u64) -> f32 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let fx = smooth(x - xi as f32);
    let fy = smooth(y - yi as f32);
    let a = lattice(xi, yi, seed);
    let b = lattice(xi + 1, yi, seed);
    let c = lattice(xi, yi + 1, seed);
    let d = lattice(xi + 1, yi + 1, seed);
    let top = a + (b - a) * fx;
    let bot = c + (d - c) * fx;
    top + (bot - top) * fy
}

/// 4 倍频 fBm，返回 [0,1) 的 1024×1024 噪声图。
pub fn fbm_1024(seed: u64, out: &mut [f32]) {
    const W: usize = 1024;
    const OCTAVES: [(f32, f32); 4] = [(1.0 / 128.0, 1.0), (1.0 / 64.0, 0.5), (1.0 / 32.0, 0.25), (1.0 / 16.0, 0.125)];
    let norm = 1.0 / (1.0 + 0.5 + 0.25 + 0.125);
    for y in 0..W {
        for x in 0..W {
            let (xf, yf) = (x as f32, y as f32);
            let mut acc = 0.0f32;
            for (o, &(freq, amp)) in OCTAVES.iter().enumerate() {
                acc += amp * value_noise(xf * freq, yf * freq, seed ^ (o as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            }
            out[y * W + x] = acc * norm;
        }
    }
}

// ---------------------------------------------------------------------------
// 基准
// ---------------------------------------------------------------------------

pub fn run() {
    const N: u32 = 100_000_000;
    const RUNS: usize = 5;

    // --- PCG32 ---
    let mut pcg_ns = Vec::with_capacity(RUNS);
    let mut sink = 0u32;
    for r in 0..RUNS {
        let mut rng = Pcg32::new(0x1234_5678_9ABC_DEF0 ^ r as u64, 0xDA3E_39CB_94B9_5BDB);
        let t0 = Instant::now();
        let mut acc = 0u32;
        for _ in 0..N {
            acc = acc.wrapping_add(rng.next_u32());
        }
        let dt = t0.elapsed().as_secs_f64() * 1e9;
        sink ^= black_box(acc);
        pcg_ns.push(dt);
    }
    let (med, p95, _, mean) = stats(&pcg_ns);
    println!(
        "[rng] PCG32 next_u32 x1e8: median={} p95={} mean={} | {} ({:.2} G u32/s, 输出 {:.2} GB/s)",
        fmt_ms(med),
        fmt_ms(p95),
        fmt_ms(mean),
        fmt_ns_per(med / N as f64),
        N as f64 / med,
        4.0 * N as f64 / med
    );

    // --- xoshiro256** ---
    let mut xo_ns = Vec::with_capacity(RUNS);
    for r in 0..RUNS {
        let mut rng = Xoshiro256ss::from_seed(0x1234_5678_9ABC_DEF0 ^ r as u64);
        let t0 = Instant::now();
        let mut acc = 0u32;
        for _ in 0..N {
            acc = acc.wrapping_add(rng.next_u32());
        }
        let dt = t0.elapsed().as_secs_f64() * 1e9;
        sink ^= black_box(acc);
        xo_ns.push(dt);
    }
    let (med, p95, _, mean) = stats(&xo_ns);
    println!(
        "[rng] xoshiro256** next_u32 x1e8: median={} p95={} mean={} | {} ({:.2} G u32/s, 输出 {:.2} GB/s)",
        fmt_ms(med),
        fmt_ms(p95),
        fmt_ms(mean),
        fmt_ns_per(med / N as f64),
        N as f64 / med,
        4.0 * N as f64 / med
    );

    // --- 噪声：白噪声 ---
    let mut white_ns = Vec::with_capacity(RUNS);
    let mut white = vec![0u32; 1024 * 1024];
    for r in 0..RUNS {
        let mut rng = Xoshiro256ss::from_seed(0x00C0_FFEE_0000_0001 ^ r as u64);
        let t0 = Instant::now();
        for v in white.iter_mut() {
            *v = rng.next_u32();
        }
        let dt = t0.elapsed().as_secs_f64() * 1e9;
        white_ns.push(dt);
    }
    sink ^= black_box(white[1024 * 512 + 17]);
    let (med, p95, _, _) = stats(&white_ns);
    println!(
        "[rng] 白噪声 1024x1024 u32 (xoshiro256**): median={} p95={} | {:.1} Mcell/s",
        fmt_ms(med),
        fmt_ms(p95),
        1024.0 * 1024.0 / (med / 1000.0)
    );

    // --- 噪声：4 倍频 value-noise fBm ---
    let mut fbm_ns = Vec::with_capacity(RUNS);
    let mut fbm = vec![0f32; 1024 * 1024];
    for r in 0..RUNS {
        let t0 = Instant::now();
        fbm_1024(0x3271 ^ r as u64, &mut fbm);
        let dt = t0.elapsed().as_secs_f64() * 1e9;
        fbm_ns.push(dt);
    }
    let fbm_sum: f32 = fbm.iter().sum();
    sink ^= black_box(fbm_sum.to_bits());
    let (med, p95, _, _) = stats(&fbm_ns);
    println!(
        "[rng] fBm 4 倍频 value noise 1024x1024 f32: median={} p95={} | {:.1} Mcell/s, ns/cell={:.2}",
        fmt_ms(med),
        fmt_ms(p95),
        1024.0 * 1024.0 / (med / 1000.0),
        med / (1024.0 * 1024.0)
    );

    black_box(sink);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pcg32_reference_vector() {
        // PCG 官方示例：pcg32_srandom(42, 54) 的前 5 个输出
        let mut rng = Pcg32::new(42, 54);
        let got: Vec<u32> = (0..5).map(|_| rng.next_u32()).collect();
        assert_eq!(
            got,
            vec![0xa15c02b7, 0x7b47f409, 0xba1d3330, 0x83d2f293, 0xbfa4784b]
        );
    }

    #[test]
    fn xoshiro_reference_vector() {
        // Vigna 参考实现：splitmix64(seed=1) 扩展出的状态为
        // [0x910a2dec89025cc1, 0xbeeb8da1658eec67, 0xf893a2eefb32555e, 0x71c18690ee42c90b]，
        // 下面前 5 个输出由参考 next() 公式（rotl(s[1]*5,7)*9 + 状态推进）独立推得。
        let rng = Xoshiro256ss::from_seed(1);
        assert_eq!(
            rng.s,
            [
                0x910a2dec89025cc1,
                0xbeeb8da1658eec67,
                0xf893a2eefb32555e,
                0x71c18690ee42c90b
            ]
        );
        let mut rng = rng;
        let got: Vec<u64> = (0..5).map(|_| rng.next_u64()).collect();
        assert_eq!(
            got,
            vec![
                12966619160104079557,
                9600361134598540522,
                10590380919521690900,
                7218738570589545383,
                12860671823995680371
            ]
        );
    }

    #[test]
    fn noise_range() {
        let mut buf = vec![0f32; 1024 * 1024];
        fbm_1024(7, &mut buf);
        assert!(buf.iter().all(|&v| (0.0..=1.0).contains(&v)));
        let mean = buf.iter().sum::<f32>() / buf.len() as f32;
        assert!((0.35..0.65).contains(&mean), "fBm 均值异常: {mean}");
    }
}
