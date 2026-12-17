//! 确定性 RNG / 种子派生 / FNV-1a 哈希（纯 std，自实现）。
//!
//! 权威来源：`CONTRACTS-R0.md` §2.4（C-02/HASH-01）。全部整数运算，无浮点。

use crate::schedule::SystemId;

/// 无状态 SplitMix64 混合函数（与标准 SplitMix64 `next()` 的输出函数一致）。
#[inline]
pub fn splitmix64(z0: u64) -> u64 {
    let mut z = z0.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// 有状态 SplitMix64（仅用于原型测试/生成器批量抽样；世界裁决走 `derive_seed`/`stream`）。
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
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
}

/// PCG32（XSH-RR），与 pcg32_srandom_r / pcg32_random_r 参考实现逐位一致。
#[derive(Clone, Debug)]
pub struct Pcg32 {
    state: u64,
    inc: u64,
}

pub const PCG_DEFAULT_STREAM: u64 = 0xDA3E_39CB_94B9_5BDB;

impl Pcg32 {
    pub fn new(seed: u64, seq: u64) -> Self {
        let mut rng = Self {
            state: 0,
            inc: (seq << 1) | 1,
        };
        let _ = rng.next_u32();
        rng.state = rng.state.wrapping_add(seed);
        let _ = rng.next_u32();
        rng
    }

    /// 从 `derive_seed` 构造固定流的 PCG32。
    #[inline]
    pub fn from_seed(seed: u64) -> Self {
        Self::new(seed, PCG_DEFAULT_STREAM)
    }

    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(6364136223846793005).wrapping_add(self.inc);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xorshifted.rotate_right(rot)
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        let hi = self.next_u32() as u64;
        let lo = self.next_u32() as u64;
        (hi << 32) | lo
    }

    /// 无偏取模到 `[0, bound)`（拒绝采样，整数）。
    #[inline]
    pub fn below(&mut self, bound: u32) -> u32 {
        if bound <= 1 {
            return 0;
        }
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let r = self.next_u32();
            if r >= threshold {
                return r % bound;
            }
        }
    }

    /// 千分比概率门：`p` 在 0..=1000。
    #[inline]
    pub fn permille(&mut self, p: u32) -> bool {
        if p == 0 {
            return false;
        }
        if p >= 1000 {
            return true;
        }
        self.below(1000) < p
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldSeed(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tick(pub u64);

/// C-02/HASH-01 唯一派生入口（逐字照契约公式）。
#[inline]
pub fn derive_seed(seed: WorldSeed, sys: SystemId, entity: u64, tick: Tick, salt: u64) -> u64 {
    let z = seed.0 ^ splitmix64(sys.0 as u64 + 1);
    let z = splitmix64(z ^ entity.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let z = splitmix64(z ^ tick.0.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    splitmix64(z ^ salt.wrapping_mul(0x94D0_49BB_1331_11EB))
}

/// 每次调用点的固定标签（不是计数器）。同 (sys, entity, tick) 的多个独立调用点用不同标签。
pub mod salt {
    pub const GEN_STAGE: u64 = 0x4745_4E5F_5354_4550; // "GEN_STEP"
    pub const SPAWN: u64 = 0x5350_4157_4E5F_3031;
    pub const WANDER: u64 = 0x5741_4E44_4552_3031;
    pub const FLEE: u64 = 0x464C_4545_5F5F_3031;
    pub const FIRE_SPREAD: u64 = 0x4649_5245_5350_3031;
    pub const WATER_FLOW: u64 = 0x5741_5445_5246_3031;
    pub const TREE_GROW: u64 = 0x5452_4545_4752_3031;
    pub const SCORCH_RECOVER: u64 = 0x5343_4F52_4348_3031;
    pub const BIRTH: u64 = 0x4249_5254_485F_3031;
    pub const ATTACK: u64 = 0x4154_5441_434B_3031;
}

#[inline]
pub fn stream(seed: WorldSeed, sys: SystemId, entity: u64, tick: Tick, salt: u64) -> Pcg32 {
    Pcg32::from_seed(derive_seed(seed, sys, entity, tick, salt))
}

/// FNV-1a 64 位。仅用于原型 StateHash（任务书指定）；非密码学哈希，不得用于防作弊/存档校验。
pub struct Fnv1a64 {
    h: u64,
}

impl Fnv1a64 {
    pub const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    pub const PRIME: u64 = 0x0000_0100_0000_01b3;

    #[inline]
    pub fn new() -> Self {
        Self { h: Self::OFFSET }
    }

    #[inline]
    pub fn write_u8(&mut self, v: u8) {
        self.h ^= v as u64;
        self.h = self.h.wrapping_mul(Self::PRIME);
    }

    #[inline]
    pub fn write_i8(&mut self, v: i8) {
        self.write_u8(v as u8);
    }

    #[inline]
    pub fn write_u16(&mut self, v: u16) {
        self.write_bytes(&v.to_le_bytes());
    }

    #[inline]
    pub fn write_i16(&mut self, v: i16) {
        self.write_bytes(&(v as u16).to_le_bytes());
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
    pub fn write_i32(&mut self, v: i32) {
        self.write_bytes(&(v as u32).to_le_bytes());
    }

    #[inline]
    pub fn write_bytes(&mut self, bytes: &[u8]) {
        let mut h = self.h;
        for &b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(Self::PRIME);
        }
        self.h = h;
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
        let mut sm = SplitMix64::new(0);
        assert_eq!(sm.next_u64(), 0xE220_A839_7B1D_CDAF);
        assert_eq!(sm.next_u64(), 0x6E78_9E6A_A1B9_65F4);
        assert_eq!(sm.next_u64(), 0x06C4_5D18_8009_454F);
        assert_eq!(splitmix64(0), 0xE220_A839_7B1D_CDAF);
    }

    #[test]
    fn pcg32_reference_vector_seed42_seq54() {
        // pcg32-demo: pcg32_srandom_r(&rng, 42u, 54u)
        let mut r = Pcg32::new(42, 54);
        let expect = [
            0xa15c_02b7,
            0x7b47_f409,
            0xba1d_3330,
            0x83d2_f293,
            0xbfa4_784b,
            0xcbed_606e,
        ];
        let got: Vec<u32> = (0..6).map(|_| r.next_u32()).collect();
        assert_eq!(got, expect);
    }

    #[test]
    fn derive_seed_is_order_independent_and_sensitive() {
        let seed = WorldSeed(135);
        let s1 = derive_seed(seed, SystemId::PERCEPTION, 7, Tick(50), salt::WANDER);
        let s2 = derive_seed(seed, SystemId::PERCEPTION, 7, Tick(50), salt::WANDER);
        assert_eq!(s1, s2);
        assert_ne!(
            s1,
            derive_seed(
                WorldSeed(136),
                SystemId::PERCEPTION,
                7,
                Tick(50),
                salt::WANDER
            )
        );
        assert_ne!(
            s1,
            derive_seed(seed, SystemId::PLANNING, 7, Tick(50), salt::WANDER)
        );
        assert_ne!(
            s1,
            derive_seed(seed, SystemId::PERCEPTION, 8, Tick(50), salt::WANDER)
        );
        assert_ne!(
            s1,
            derive_seed(seed, SystemId::PERCEPTION, 7, Tick(51), salt::WANDER)
        );
        assert_ne!(
            s1,
            derive_seed(seed, SystemId::PERCEPTION, 7, Tick(50), salt::BIRTH)
        );
    }

    #[test]
    fn fnv1a_known_vectors() {
        let mut h = Fnv1a64::new();
        h.write_bytes(b"");
        assert_eq!(h.finish(), 0xcbf2_9ce4_8422_2325);
        let mut h = Fnv1a64::new();
        h.write_bytes(b"a");
        assert_eq!(h.finish(), 0xaf63_dc4c_8601_ec8c);
        let mut h = Fnv1a64::new();
        h.write_bytes(b"foobar");
        assert_eq!(h.finish(), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn pcg_below_bounds_and_permille() {
        let mut r = Pcg32::from_seed(12345);
        for _ in 0..10_000 {
            let v = r.below(7);
            assert!(v < 7);
        }
        let mut r = Pcg32::from_seed(12345);
        let mut hits = 0;
        for _ in 0..10_000 {
            if r.permille(200) {
                hits += 1;
            }
        }
        assert!((1700..=2300).contains(&hits), "hits={hits}");
    }
}
