//! 确定性哈希/RNG：纯整数 SplitMix64 终结器 + FNV-1a 校验和。无浮点、无外部依赖。

/// SplitMix64 终结器（纯函数，无状态）。
#[inline]
pub fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

/// 三输入稳定哈希 `hash3(seed, a, b)`：用于积分相位、离散事件抽样（等价于 `stream(seed, sys, entity, due_tick, salt)` 的最小形态）。
#[inline]
pub fn hash3(seed: u64, a: u64, b: u64) -> u64 {
    mix64(seed ^ mix64(a.wrapping_mul(0x9E3779B97F4A7C15) ^ b))
}

/// SplitMix64 状态式 RNG（仅用于世界初始化与测试夹具）。
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng { state: seed }
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E3779B97F4A7C15);
        mix64(self.state)
    }

    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// 返回 `[0, n)`；`n == 0` 返回 0。
    #[inline]
    pub fn range(&mut self, n: u64) -> u64 {
        if n == 0 { 0 } else { self.next_u64() % n }
    }
}

/// FNV-1a 64-bit（用于序列化/状态校验和）。
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}
