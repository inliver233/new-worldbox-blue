//! 确定性 RNG 与噪声（纯 std）。
//!
//! - `splitmix64`：无状态/可派生流（按 `(seed, purpose, tick)` 派生），蓝图 12 章 §3 的裁决随机口径。
//! - `Xoshiro256`：有状态流，用于「入档 PRNG 子流状态」覆盖测试（16E）。
//! - `value_noise`：整数 Q8 双线性平滑值噪声，仅用于合成地形（不是生产世界生成器）。

#![allow(dead_code)]

#[inline(always)]
pub fn splitmix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut x = z;
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// 按 `(seed, purpose, a, b)` 派生确定性随机值（无状态）。
#[inline(always)]
pub fn derive(seed: u64, purpose: u64, a: u64, b: u64) -> u64 {
    let mut z = seed ^ purpose.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = splitmix64(z ^ a);
    z = splitmix64(z ^ b);
    z
}

/// SplitMix64 状态流（用于命令脚本录制等外部序列）。
#[derive(Clone)]
pub struct SplitMix64 {
    pub state: u64,
}

impl SplitMix64 {
    pub fn new(seed: u64) -> Self {
        SplitMix64 { state: seed }
    }
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }
    #[inline]
    pub fn range(&mut self, n: u32) -> u32 {
        if n == 0 { 0 } else { (self.next_u64() % n as u64) as u32 }
    }
}

/// xoshiro256** 有状态流（入档 PRNG 子流原型）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Xoshiro256 {
    pub s: [u64; 4],
}

impl Xoshiro256 {
    pub fn from_seed(seed: u64) -> Self {
        let mut sm = SplitMix64::new(seed);
        Xoshiro256 { s: [sm.next_u64(), sm.next_u64(), sm.next_u64(), sm.next_u64()] }
    }
    #[inline]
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
}

/// 整数 Q8 值噪声：格点哈希 + 双线性插值，返回 0..=255。
#[inline]
pub fn value_noise(x: u32, y: u32, scale: u32, seed: u64) -> u32 {
    let scale = scale.max(1);
    let gx = x / scale;
    let gy = y / scale;
    let fx = (x % scale) as u64;
    let fy = (y % scale) as u64;
    let s = scale as u64;
    let h = |ix: u32, iy: u32| -> u64 {
        let key = ((ix as u64) << 32) | (iy as u64);
        splitmix64(key ^ seed.wrapping_mul(0x9E37_79B9_7F4A_7C15))
    };
    let v00 = (h(gx, gy) >> 56) as u64;
    let v10 = (h(gx + 1, gy) >> 56) as u64;
    let v01 = (h(gx, gy + 1) >> 56) as u64;
    let v11 = (h(gx + 1, gy + 1) >> 56) as u64;
    let sx = fx * 256 / s; // 0..255
    let sy = fy * 256 / s;
    let top = v00 * (256 - sx) + v10 * sx;
    let bot = v01 * (256 - sx) + v11 * sx;
    let val = (top * (256 - sy) + bot * sy) >> 16; // 0..255
    val.min(255) as u32
}

/// 组合 3 倍频噪声 → 0..=255（整数）。
#[inline]
pub fn fbm3(x: u32, y: u32, scale: u32, seed: u64) -> u32 {
    let a = value_noise(x, y, scale, seed);
    let b = value_noise(x, y, scale / 4 + 1, seed ^ 0xA5A5_5A5A);
    let c = value_noise(x, y, scale / 16 + 1, seed ^ 0x5A5A_A5A5);
    (a * 4 + b * 2 + c) / 7
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix_reference_vector() {
        // SplitMix64 参考输出（seed=0）
        assert_eq!(splitmix64(0), 0xE220A8397B1DCDAF);
        assert_eq!(splitmix64(1), 0x910A2DEC89025CC1);
    }

    #[test]
    fn xoshiro_reproducible() {
        let mut a = Xoshiro256::from_seed(12345);
        let mut b = Xoshiro256::from_seed(12345);
        for _ in 0..1000 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn noise_bounded() {
        for y in (0..256).step_by(17) {
            for x in (0..256).step_by(13) {
                assert!(fbm3(x, y, 96, 42) <= 255);
            }
        }
    }
}
