//! 计时与统计小工具：中位数、最近秩 P50/P95/P99（对齐蓝图《13》§8.3）、格式化、FNV-1a 哈希。

pub fn median(values: &[f64]) -> f64 {
    if values.is_empty() {
        return f64::NAN;
    }
    let mut v = values.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

/// 最近秩百分位：排序后取第 ceil(p*n) 个（1 起）。
pub fn percentile(values: &[f64], p: f64) -> f64 {
    if values.is_empty() {
        return f64::NAN;
    }
    let mut s = values.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = s.len();
    let k = ((n as f64 * p).ceil() as usize).clamp(1, n);
    s[k - 1]
}

/// (中位数, P95, P99, 最大值, 均值)
pub fn stats(values: &[f64]) -> (f64, f64, f64, f64, f64) {
    let mean = values.iter().sum::<f64>() / values.len().max(1) as f64;
    let max = values.iter().cloned().fold(f64::MIN, f64::max);
    (
        median(values),
        percentile(values, 0.95),
        percentile(values, 0.99),
        max,
        mean,
    )
}

/// 输入单位 ns。
pub fn fmt_ns(ns: f64) -> String {
    if ns >= 1e9 {
        format!("{:.2} s", ns / 1e9)
    } else if ns >= 1e6 {
        format!("{:.2} ms", ns / 1e6)
    } else if ns >= 1e3 {
        format!("{:.2} µs", ns / 1e3)
    } else {
        format!("{:.1} ns", ns)
    }
}

pub fn fmt_per(ns_per: f64) -> String {
    if ns_per >= 1e6 {
        format!("{:.2} ms/个", ns_per / 1e6)
    } else if ns_per >= 1e3 {
        format!("{:.2} µs/个", ns_per / 1e3)
    } else {
        format!("{:.2} ns/个", ns_per)
    }
}

/// FNV-1a 64 位（仅用于原型输出校验/确定性哈希；非生产校验，EV-P14 已证其慢）。
#[derive(Clone, Copy)]
pub struct Fnv1a64(pub u64);

impl Fnv1a64 {
    pub fn new() -> Self {
        Fnv1a64(0xcbf2_9ce4_8422_2325)
    }
    #[inline]
    pub fn write_bytes(&mut self, bytes: &[u8]) {
        let mut h = self.0;
        for &b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        self.0 = h;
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
    pub fn write_u16(&mut self, v: u16) {
        self.write_bytes(&v.to_le_bytes());
    }
    pub fn finish(&self) -> u64 {
        self.0
    }
}
