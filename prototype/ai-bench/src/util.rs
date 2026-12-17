//! 计时与统计小工具：中位数、最近秩 P95/P99（对齐蓝图《13》§8.3）、格式化。

#[derive(Clone, Debug)]
pub struct Stats {
    pub n: usize,
    pub min: f64,
    pub median: f64,
    pub p95: f64,
    pub p99: f64,
    pub max: f64,
    pub mean: f64,
}

pub fn median_sorted(s: &[f64]) -> f64 {
    let n = s.len();
    if n == 0 {
        return 0.0;
    }
    if n % 2 == 1 {
        s[n / 2]
    } else {
        (s[n / 2 - 1] + s[n / 2]) / 2.0
    }
}

/// 最近秩百分位：排序后取第 ceil(p*n) 个（1 起）。
pub fn percentile_sorted(s: &[f64], p: f64) -> f64 {
    let n = s.len();
    if n == 0 {
        return 0.0;
    }
    let k = ((n as f64 * p).ceil() as usize).clamp(1, n);
    s[k - 1]
}

pub fn stats_full(values: &[f64]) -> Stats {
    let mut s = values.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = s.len();
    let mean = if n == 0 {
        0.0
    } else {
        s.iter().sum::<f64>() / n as f64
    };
    Stats {
        n,
        min: s.first().copied().unwrap_or(0.0),
        median: median_sorted(&s),
        p95: percentile_sorted(&s, 0.95),
        p99: percentile_sorted(&s, 0.99),
        max: s.last().copied().unwrap_or(0.0),
        mean,
    }
}

/// ns 值 → 自动单位字符串。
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
