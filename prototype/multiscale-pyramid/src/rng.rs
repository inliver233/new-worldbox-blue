//! 确定性 PRNG / 位置哈希 / FNV-1a（全整数，无浮点、无地址依赖）。

/// SplitMix64 终混函数。
pub fn mix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// 统一位置哈希：`hash2(seed, tag, x, y, salt)`（MS-10）。
/// 只依赖输入；不读地址、线程数、墙钟；负坐标按二进制补码参与混合。
pub fn hash2(seed: u64, tag: u32, x: i32, y: i32, salt: u64) -> u64 {
    let a = mix64(seed ^ ((tag as u64) << 32) ^ mix64(salt));
    let xy = ((x as u32 as u64) << 32) | (y as u32 as u64);
    let b = mix64(a ^ xy);
    mix64(b ^ (x as i64 as u64).rotate_left(17) ^ (y as i64 as u64).rotate_left(41))
}

/// SplitMix64 流式 PRNG（世界生成用；行主序固定调用次数）。
#[derive(Clone, Copy, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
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
}

/// 流式 FNV-1a 64 位哈希（跨平台确定；用于世界/摘要/细节/小地图指纹）。
#[derive(Clone, Copy, Debug)]
pub struct Hasher64 {
    h: u64,
}

impl Default for Hasher64 {
    fn default() -> Self {
        Self::new()
    }
}

impl Hasher64 {
    pub fn new() -> Self {
        Self {
            h: 0xcbf2_9ce4_8422_2325,
        }
    }

    #[inline]
    pub fn write_u8(&mut self, b: u8) {
        self.h ^= b as u64;
        self.h = self.h.wrapping_mul(0x0000_0100_0000_01b3);
    }

    #[inline]
    pub fn write_u16(&mut self, v: u16) {
        self.write_u8(v as u8);
        self.write_u8((v >> 8) as u8);
    }

    #[inline]
    pub fn write_u32(&mut self, v: u32) {
        for i in 0..4 {
            self.write_u8((v >> (8 * i)) as u8);
        }
    }

    #[inline]
    pub fn write_u64(&mut self, v: u64) {
        for i in 0..8 {
            self.write_u8((v >> (8 * i)) as u8);
        }
    }

    pub fn finish(&self) -> u64 {
        // 再混一次，避免尾部短输入的低位偏差。
        mix64(self.h ^ 0xA5A5_5A5A_1234_5678)
    }
}

/// FNV-1a 64 位（对字节切片）。
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    mix64(h)
}

/// 向下取整除法（正除数；用于定点格索引，负坐标 floor 而非向零截断）。
#[inline]
pub fn floor_div_i64(a: i64, b: i64) -> i64 {
    debug_assert!(b > 0);
    a.div_euclid(b)
}

/// 四舍五入除法（正除数，远离零方向舍入；用于定点屏幕↔世界换算）。
#[inline]
pub fn div_round_i128(num: i128, den: i128) -> i128 {
    debug_assert!(den > 0);
    if num >= 0 {
        (num + den / 2) / den
    } else {
        -((-num + den / 2) / den)
    }
}

/// 向上取整除法（正除数）。
#[inline]
pub fn ceil_div_u32(a: u32, b: u32) -> u32 {
    debug_assert!(b > 0);
    a.div_ceil(b)
}
