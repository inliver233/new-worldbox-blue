//! 确定性整数随机：SplitMix64 + 无状态 `hash(seed, sys, cell, tick, salt)` + FNV-1a 状态哈希。
//! 全程无浮点、无全局可变状态。

/// R0 C-02/SYS-* 系统编号（十六进制，与 `CONTRACTS-R0.md` §2.2 一致）。
pub const SYS_ELEM: u16 = 0x0012;
pub const SYS_AIR: u16 = 0x0013;
pub const SYS_HEAT: u16 = 0x0014;
pub const SYS_WEATHER: u16 = 0x0015;
pub const SYS_HAZARD: u16 = 0x0016;

/// SplitMix64 输出混合函数（2 乘 + 3 移/异或）。
#[inline(always)]
pub fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// SplitMix64 状态流（用于天气/灾害等低频调用点；热路径用 [`hash`]）。
#[derive(Clone, Copy, Debug)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    #[inline]
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        mix64(self.state)
    }

    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// 均匀取 `0..n`（n==0 返回 0）。取模偏置对原型可忽略。
    #[inline]
    pub fn below(&mut self, n: u32) -> u32 {
        if n == 0 {
            0
        } else {
            (self.next_u64() % n as u64) as u32
        }
    }

    /// 均匀取 `lo..=hi`。
    #[inline]
    pub fn range(&mut self, lo: u32, hi: u32) -> u32 {
        if hi <= lo {
            lo
        } else {
            lo + self.below(hi - lo + 1)
        }
    }
}

/// `derive_seed(seed, sys, entity, tick, salt)`：4 级 mix 链，避免线性异或碰撞（原型内部用）。
#[inline]
pub fn derive_seed(seed: u64, sys: u16, entity: u64, tick: u64, salt: u64) -> u64 {
    let mut h = mix64(seed ^ 0x243f_6a88_85a3_08d3);
    h = mix64(h ^ ((sys as u64) << 48) ^ entity);
    h = mix64(h ^ tick.rotate_left(17));
    mix64(h ^ salt.wrapping_mul(0x9e37_79b9_7f4a_7c15))
}

/// `stream(seed, sys, entity, tick, salt)`：无状态随机流（每次调用从同一派生种子开始）。
#[inline]
pub fn stream(seed: u64, sys: u16, entity: u64, tick: u64, salt: u64) -> SplitMix64 {
    SplitMix64::new(derive_seed(seed, sys, entity, tick, salt))
}

/// 热路径用无状态 `hash(seed, sys, cell, tick, salt)`（R-WG §4.3 / R-WX §7.2 约定）。
/// 实现为 1 次 `mix64` + 3 次奇数常量乘：不同 salt 得到独立输出；比 4 级链快约 4×。
#[inline(always)]
pub fn hash(seed: u64, sys: u16, cell: u64, tick: u64, salt: u64) -> u64 {
    let h = seed
        ^ ((sys as u64) << 48)
        ^ cell.wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ tick.wrapping_mul(0xbf58_476d_1ce4_e5b9)
        ^ salt.wrapping_mul(0x94d0_49bb_1331_11eb);
    mix64(h)
}

/// 格坐标 → 稳定 64 位键 `(y<<32)|x`（与遍历序号无关）。
#[inline(always)]
pub fn cell_key(x: u32, y: u32) -> u64 {
    ((y as u64) << 32) | x as u64
}

/// FNV-1a 64 位状态哈希（确定性；仅用于 `world_hash` 原型口径）。
#[derive(Clone, Copy, Debug)]
pub struct Fnv1a64 {
    h: u64,
}

impl Fnv1a64 {
    #[inline]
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
    pub fn write_bytes(&mut self, bs: &[u8]) {
        for &b in bs {
            self.write_u8(b);
        }
    }
    #[inline]
    pub fn write_u16(&mut self, v: u16) {
        self.write_bytes(&v.to_le_bytes());
    }
    #[inline]
    pub fn write_u32(&mut self, v: u32) {
        self.write_bytes(&v.to_le_bytes());
    }
    #[inline]
    pub fn write_u64(&mut self, v: u64) {
        self.write_bytes(&v.to_le_bytes());
    }
    #[inline]
    pub fn write_i16(&mut self, v: i16) {
        self.write_bytes(&v.to_le_bytes());
    }
    #[inline]
    pub fn write_i32(&mut self, v: i32) {
        self.write_bytes(&v.to_le_bytes());
    }
    #[inline]
    pub fn finish(&self) -> u64 {
        self.h
    }
}

impl Default for Fnv1a64 {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix64_reference_vector() {
        // SplitMix64 标准参考向量（seed = 0）
        let mut s = SplitMix64::new(0);
        assert_eq!(s.next_u64(), 0xe220_a839_7b1d_cdaf);
        assert_eq!(s.next_u64(), 0x6e78_9e6a_a1b9_65f4);
        assert_eq!(s.next_u64(), 0x06c4_5d18_8009_454f);
    }

    #[test]
    fn hash_is_stateless_and_salt_sensitive() {
        let a = hash(42, SYS_ELEM, cell_key(3, 4), 10, 1);
        let b = hash(42, SYS_ELEM, cell_key(3, 4), 10, 1);
        assert_eq!(a, b);
        assert_ne!(a, hash(42, SYS_ELEM, cell_key(3, 4), 10, 2));
        assert_ne!(a, hash(42, SYS_ELEM, cell_key(3, 4), 11, 1));
        assert_ne!(a, hash(42, SYS_ELEM, cell_key(4, 3), 10, 1));
        assert_ne!(a, hash(42, SYS_WEATHER, cell_key(3, 4), 10, 1));
    }

    #[test]
    fn fnv_changes_with_input() {
        let mut h1 = Fnv1a64::new();
        h1.write_u32(1);
        let mut h2 = Fnv1a64::new();
        h2.write_u32(2);
        assert_ne!(h1.finish(), h2.finish());
    }
}
