//! 确定性随机与哈希派生（对齐 CONTRACTS-R0 C-02/HASH-01；全部整数，无浮点）。
//!
//! - `derive_seed(seed, sys, entity, tick, salt)`：唯一派生入口（与 R0 §2.4 同式）。
//! - `Rng`：splitmix64 流；`below(n)` 用 128 位乘移位（无除法偏差、无取模）。
//! - `Hasher`：FNV-1a 64 位，仅用于状态哈希/校验（不参与模拟逻辑）。

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct WorldSeed(pub u64);

#[inline]
pub fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[inline]
pub fn derive_seed(seed: WorldSeed, sys: u16, entity: u64, tick: u64, salt: u64) -> u64 {
    let z = seed.0 ^ splitmix64(sys as u64 + 1);
    let z = splitmix64(z ^ entity.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let z = splitmix64(z ^ tick.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    splitmix64(z ^ salt.wrapping_mul(0x94D0_49BB_1331_11EB))
}

/// 确定性流（splitmix64 状态推进）。
#[derive(Clone, Debug)]
pub struct Rng {
    s: u64,
}

impl Rng {
    #[inline]
    pub fn new(seed: WorldSeed, sys: u16, entity: u64, tick: u64, salt: u64) -> Self {
        Rng {
            s: derive_seed(seed, sys, entity, tick, salt),
        }
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.s = self.s.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// 均匀返回 `[0, n)`；n==0 返回 0。用 128 位乘移位，无取模偏差。
    #[inline]
    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            return 0;
        }
        ((self.next_u64() as u128 * n as u128) >> 64) as u64
    }

    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    #[inline]
    pub fn state(&self) -> u64 {
        self.s
    }
}

/// FNV-1a 64 位状态哈希（只用于校验/确定性比对；逐 8 字节 LE 写入）。
#[derive(Clone, Debug)]
pub struct Hasher {
    h: u64,
}

impl Hasher {
    #[inline]
    pub fn new() -> Self {
        Hasher {
            h: 0xcbf2_9ce4_8422_2325,
        }
    }

    #[inline]
    pub fn write_u64(&mut self, v: u64) {
        let bytes = v.to_le_bytes();
        for b in bytes {
            self.h ^= b as u64;
            self.h = self.h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    #[inline]
    pub fn write_u32(&mut self, v: u32) {
        self.write_u64(v as u64);
    }

    #[inline]
    pub fn write_u16(&mut self, v: u16) {
        self.write_u64(v as u64);
    }

    #[inline]
    pub fn write_u8(&mut self, v: u8) {
        self.write_u64(v as u64);
    }

    #[inline]
    pub fn finish(&self) -> u64 {
        self.h
    }
}

impl Default for Hasher {
    fn default() -> Self {
        Self::new()
    }
}
