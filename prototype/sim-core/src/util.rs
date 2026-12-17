//! 计时与统计小工具：中位数、P95（最近秩，对齐蓝图《13》§8.3）、格式化。

pub fn median(mut v: Vec<f64>) -> f64 {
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
    let mut s = values.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = s.len();
    let k = ((n as f64 * p).ceil() as usize).clamp(1, n);
    s[k - 1]
}

/// 返回 (中位数, P95, 最大值, 均值)。
pub fn stats(values: &[f64]) -> (f64, f64, f64, f64) {
    let mean = values.iter().sum::<f64>() / values.len().max(1) as f64;
    let max = values.iter().cloned().fold(f64::MIN, f64::max);
    (median(values.to_vec()), percentile(values, 0.95), max, mean)
}

pub fn fmt_ms(ns: f64) -> String {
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

/// ns/op → 自动单位。`per` 单位是 ns/个。
pub fn fmt_ns_per(per: f64) -> String {
    if per >= 1e6 {
        format!("{:.2} ms/个", per / 1e6)
    } else if per >= 1e3 {
        format!("{:.2} µs/个", per / 1e3)
    } else {
        format!("{:.2} ns/个", per)
    }
}
