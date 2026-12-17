//! 确定性整数随机（对齐 CONTRACTS-R0 §2.4 C-02/HASH-01 风格）。
//!
//! - 全部整数，禁止 f32/f64；
//! - `derive_seed(seed, sys, entity, tick, salt)` 逐字段 splitmix64 混合，不做线性异或拼接；
//! - `salt` 是固定标签常量，不是计数器；
//! - 经济原型只在初始化阶段（初始库存/初始价抖动）取随机，运行期 tick 不消耗随机，
//!   因此双实例逐字节一致不依赖任何 RNG 顺序假设。

pub const SYS_ECONOMY: u32 = 0x0068;
pub const SYS_TRADE: u32 = 0x0067;
pub const SYS_TAX: u32 = 0x0071;

pub const SALT_INIT_STOCK: u64 = 0x1001;
pub const SALT_INIT_PRICE: u64 = 0x1002;

#[inline]
pub fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[inline]
pub fn derive_seed(seed: u64, sys: u32, entity: u64, tick: u64, salt: u64) -> u64 {
    let z = seed ^ splitmix64(sys as u64 + 1);
    let z = splitmix64(z ^ entity.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let z = splitmix64(z ^ tick.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    splitmix64(z ^ salt.wrapping_mul(0x94D0_49BB_1331_11EB))
}

/// 小型顺序推进 RNG（SplitMix64 内核）。同一次调用内多次抽样由内部状态顺序推进。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rng {
    s: u64,
}

impl Rng {
    #[inline]
    pub fn new(seed: u64, sys: u32, entity: u64, tick: u64, salt: u64) -> Self {
        Self {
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

    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// 均匀 `[0, bound)`；`bound == 0` 返回 0。
    #[inline]
    pub fn below(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            0
        } else {
            (((self.next_u64() >> 32) * bound as u64) >> 32) as u32
        }
    }

    /// 均匀闭区间 `[lo, hi]`。
    #[inline]
    pub fn range_inclusive(&mut self, lo: i32, hi: i32) -> i32 {
        if hi <= lo {
            return lo;
        }
        lo + self.below((hi - lo + 1) as u32) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derive_seed_is_field_order_sensitive() {
        let a = derive_seed(1, SYS_ECONOMY, 2, 3, 4);
        let b = derive_seed(1, SYS_TRADE, 2, 3, 4);
        let c = derive_seed(1, SYS_ECONOMY, 3, 2, 4);
        let d = derive_seed(1, SYS_ECONOMY, 2, 3, 5);
        assert_ne!(a, b);
        assert_ne!(a, c);
        assert_ne!(a, d);
        // 确定性：同输入同输出
        assert_eq!(a, derive_seed(1, SYS_ECONOMY, 2, 3, 4));
    }

    #[test]
    fn rng_stream_is_reproducible_and_bounded() {
        let mut r1 = Rng::new(42, SYS_ECONOMY, 7, 0, SALT_INIT_PRICE);
        let mut r2 = Rng::new(42, SYS_ECONOMY, 7, 0, SALT_INIT_PRICE);
        for _ in 0..1000 {
            assert_eq!(r1.next_u64(), r2.next_u64());
        }
        let mut r = Rng::new(7, SYS_TRADE, 1, 2, 3);
        for bound in [1u32, 2, 3, 10, 1000, u32::MAX] {
            for _ in 0..100 {
                assert!(r.below(bound) < bound);
            }
        }
        for _ in 0..100 {
            let v = r.range_inclusive(-5, 5);
            assert!((-5..=5).contains(&v));
        }
    }
}
