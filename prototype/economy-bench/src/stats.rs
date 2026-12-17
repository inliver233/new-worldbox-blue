//! 统计工具：最近秩分位数（整数实现，报告层才做 µs/ms 格式化）。

#[derive(Clone, Debug, Default)]
pub struct TimingSummary {
    pub n: usize,
    pub total_ns: u128,
    pub min_ns: u64,
    pub avg_ns: f64,
    pub p50_ns: u64,
    pub p95_ns: u64,
    pub p99_ns: u64,
    pub max_ns: u64,
}

/// 最近秩分位数：`rank = ceil(pct/100 × n)`，下标 `rank-1`；`pct ∈ [0,100]`。
pub fn percentile_nearest_rank(sorted: &[u64], pct: u32) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let n = sorted.len();
    let pct = pct.min(100) as usize;
    let rank = (pct * n + 99) / 100;
    let idx = rank.saturating_sub(1).min(n - 1);
    sorted[idx]
}

/// 对纳秒样本排序并汇总（会原地排序）。
pub fn summarize_ns(samples: &mut [u64]) -> TimingSummary {
    let n = samples.len();
    if n == 0 {
        return TimingSummary::default();
    }
    samples.sort_unstable();
    let total_ns: u128 = samples.iter().map(|&v| v as u128).sum();
    TimingSummary {
        n,
        total_ns,
        min_ns: samples[0],
        avg_ns: total_ns as f64 / n as f64,
        p50_ns: percentile_nearest_rank(samples, 50),
        p95_ns: percentile_nearest_rank(samples, 95),
        p99_ns: percentile_nearest_rank(samples, 99),
        max_ns: samples[n - 1],
    }
}

impl TimingSummary {
    pub fn avg_us(&self) -> f64 {
        self.avg_ns / 1000.0
    }
    pub fn p50_us(&self) -> f64 {
        self.p50_ns as f64 / 1000.0
    }
    pub fn p95_us(&self) -> f64 {
        self.p95_ns as f64 / 1000.0
    }
    pub fn p99_us(&self) -> f64 {
        self.p99_ns as f64 / 1000.0
    }
    pub fn max_us(&self) -> f64 {
        self.max_ns as f64 / 1000.0
    }
    pub fn total_ms(&self) -> f64 {
        self.total_ns as f64 / 1_000_000.0
    }
}

/// FNV-1a 64（对任意字节切片）。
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
    fn percentile_nearest_rank_basics() {
        let v = [1u64, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        assert_eq!(percentile_nearest_rank(&v, 50), 5);
        assert_eq!(percentile_nearest_rank(&v, 95), 10);
        assert_eq!(percentile_nearest_rank(&v, 100), 10);
        assert_eq!(percentile_nearest_rank(&v, 0), 1);
        let one = [42u64];
        assert_eq!(percentile_nearest_rank(&one, 95), 42);
        assert_eq!(percentile_nearest_rank(&[], 50), 0);
    }

    #[test]
    fn summarize_basic() {
        let mut v = vec![300u64, 100, 200, 400, 500];
        let s = summarize_ns(&mut v);
        assert_eq!(s.n, 5);
        assert_eq!(s.min_ns, 100);
        assert_eq!(s.max_ns, 500);
        assert_eq!(s.p50_ns, 300);
        assert_eq!(s.p95_ns, 500);
        assert_eq!(s.total_ns, 1500);
        assert!((s.avg_ns - 300.0).abs() < 1e-9);
    }
}
