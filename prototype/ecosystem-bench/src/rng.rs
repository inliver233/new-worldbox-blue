//! 确定性随机：与 CONTRACTS-R0 §2.4 C-02/HASH-01 同风格（SplitMix64 终混 + 五参数哈希）。
//! 全整数；不使用 `rand()` / `thread_rng()` / `time()` / `HashMap` 迭代序。

pub const SYS_ECOLOGY: u32 = 0x0060;
pub const SYS_VEGETATION: u32 = 0x0061;
pub const SYS_GRAZE: u32 = 0x0062;
pub const SYS_CLIMATE: u32 = 0x0017;
pub const SYS_SEASON: u32 = 0x0074;
pub const SYS_YEAR_LEDGER: u32 = 0x0075;
pub const SYS_EVO: u32 = 0x0076;
pub const SYS_MIGRATION: u32 = 0x0077;
/// 原型内部：世界生成（不属于 R0 表，仅原型用）。
pub const SYS_WORLDGEN: u32 = 0x7E01;

/// SplitMix64 终混函数（标准参考向量见测试）。
#[inline]
pub fn mix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E3779B97F4A7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB);
    x ^ (x >> 31)
}

/// 五参数确定性哈希 `hash(seed, sys, cell, tick, salt)`：热路径用；无状态、无浮点。
#[inline]
pub fn hash(seed: u64, sys: u32, cell: u64, tick: u64, salt: u64) -> u64 {
    let mut h = mix64(seed ^ (sys as u64).wrapping_mul(0xBF58476D1CE4E5B9));
    h = mix64(h ^ cell.wrapping_mul(0x94D049BB133111EB));
    h = mix64(h ^ tick.wrapping_mul(0xD6E8FEB86659FD93));
    mix64(h ^ salt.wrapping_mul(0xA0761D6478BD642F))
}

/// `derive_seed(world_seed, sys, entity, tick, salt)`：R0 五参数派生。
#[inline]
pub fn derive_seed(seed: u64, sys: u32, entity: u64, tick: u64, salt: u64) -> u64 {
    hash(seed, sys, entity, tick, salt)
}

/// SplitMix64 状态流：仅用于需要顺序抽样的地方（Auto-Evo 候选、迁移抽样）。
#[derive(Clone, Copy, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    #[inline]
    pub fn new(seed: u64) -> Self {
        Rng { state: seed }
    }
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    /// `[0, n)`；n == 0 返回 0。
    #[inline]
    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            0
        } else {
            self.next_u64() % n
        }
    }
}

/// 千分比概率门：`p ≥ 1000` 恒真，`p == 0` 恒假。
#[inline]
pub fn chance_permille(seed: u64, sys: u32, entity: u64, tick: u64, salt: u64, p: u32) -> bool {
    if p == 0 {
        return false;
    }
    if p >= 1000 {
        return true;
    }
    (hash(seed, sys, entity, tick, salt) % 1000) < p as u64
}

/// FNV-1a 64 位状态哈希（逐字节）。
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix64_reference_vector() {
        // 标准 SplitMix64 输出（state 初值 0，递增 0x9E3779B97F4A7C15）。
        let mut r = Rng::new(0);
        assert_eq!(r.next_u64(), 0xE220A8397B1DCDAF);
        assert_eq!(r.next_u64(), 0x6E789E6AA1B965F4);
        assert_eq!(r.next_u64(), 0x06C45D188009454F);
    }

    #[test]
    fn hash_is_deterministic_and_parameter_sensitive() {
        let a = hash(135, SYS_ECOLOGY, 7, 100, 1);
        assert_eq!(a, hash(135, SYS_ECOLOGY, 7, 100, 1));
        assert_ne!(a, hash(136, SYS_ECOLOGY, 7, 100, 1));
        assert_ne!(a, hash(135, SYS_VEGETATION, 7, 100, 1));
        assert_ne!(a, hash(135, SYS_ECOLOGY, 8, 100, 1));
        assert_ne!(a, hash(135, SYS_ECOLOGY, 7, 101, 1));
        assert_ne!(a, hash(135, SYS_ECOLOGY, 7, 100, 2));
        // derive_seed 与 hash 同口径
        assert_eq!(derive_seed(135, SYS_ECOLOGY, 7, 100, 1), a);
    }

    #[test]
    fn chance_permille_bounds() {
        assert!(!chance_permille(1, SYS_EVO, 0, 0, 0, 0));
        assert!(chance_permille(1, SYS_EVO, 0, 0, 0, 1000));
        assert!(chance_permille(1, SYS_EVO, 0, 0, 0, 5000));
        // 统计：p=500 约一半
        let mut hits = 0;
        for t in 0..2000u64 {
            if chance_permille(42, SYS_EVO, 3, t, 9, 500) {
                hits += 1;
            }
        }
        assert!((850..=1150).contains(&hits), "hits={hits}");
    }

    #[test]
    fn fnv1a64_known_vector() {
        assert_eq!(fnv1a64(b""), 0xcbf29ce484222325);
        assert_eq!(fnv1a64(b"a"), 0xaf63dc4c8601ec8c);
        assert_eq!(fnv1a64(b"foobar"), 0x85944171f73967e8);
    }
}
