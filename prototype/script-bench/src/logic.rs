//! 公共输入、参考实现（Rust 真值）、统计工具与进程内存读取。

use std::time::Instant;

/// 预生成输入条数（2^17 = 131072；批量模拟按下标回绕复用）。
pub const N_INPUTS: usize = 1 << 17;
pub const INPUT_MASK: usize = N_INPUTS - 1;

/// 事实块：[i32; 24] = 8 个事实 + 8 组邻居 (kind, dist)。
pub type RawInput = [i32; 24];
/// WASM 线性内存编码（小端 24×4 = 96 字节）。
pub type EncInput = [u8; 96];

pub const RHAI_SRC: &str = include_str!("logic.rhai");
pub const WAT_SRC: &str = include_str!("logic.wat");

fn xorshift64(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

/// 固定种子生成输入，覆盖全部四个动作分支与 8 邻域循环。
pub fn gen_inputs(n: usize) -> Vec<RawInput> {
    let mut s: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let mut x = [0i32; 24];
        x[0] = (xorshift64(&mut s) % 1001) as i32; // hunger
        x[1] = (xorshift64(&mut s) % 1001) as i32; // health
        let mut near_prey = 0i32;
        let mut near_pred = 0i32;
        let mut prey_dist = 255i32;
        let mut pred_dist = 255i32;
        for i in 0..8 {
            let r = xorshift64(&mut s);
            // 0..4；让 0(空) 略多、1/2 各约 20%
            let kind = match r % 10 {
                0..=2 => 0,
                3..=5 => 1,
                6..=7 => 2,
                8 => 3,
                _ => 4,
            } as i32;
            let dist = if kind == 0 {
                255
            } else {
                (xorshift64(&mut s) % 256) as i32
            };
            x[8 + 2 * i] = kind;
            x[9 + 2 * i] = dist;
            match kind {
                1 => {
                    near_prey += 1;
                    prey_dist = prey_dist.min(dist);
                }
                2 => {
                    near_pred += 1;
                    pred_dist = pred_dist.min(dist);
                }
                _ => {}
            }
        }
        x[2] = near_prey;
        x[3] = near_pred;
        x[4] = prey_dist;
        x[5] = pred_dist;
        x[6] = (xorshift64(&mut s) % 4097) as i32; // energy 0..4096
        x[7] = (xorshift64(&mut s) % 240) as i32; // tick_phase 0..239
        out.push(x);
    }
    out
}

/// Rust 参考实现（真值）。
pub fn reference_think(x: &RawInput) -> i32 {
    let mut threat = 0i32;
    let mut prey_score = 0i32;
    let mut best_dir = 0i32;
    let mut best_score = -1_000_000i32;
    let mut flee_w = 0i32;
    let mut flee_dir = 0i32;
    for i in 0..8i32 {
        let kind = x[(8 + 2 * i) as usize];
        let mut d = x[(9 + 2 * i) as usize];
        if d > 255 {
            d = 255;
        }
        let closeness = 256 - d;
        if kind == 1 {
            prey_score += closeness * 3;
        }
        if kind == 4 {
            prey_score += closeness;
        }
        if kind == 2 {
            threat += closeness;
            if closeness > flee_w {
                flee_w = closeness;
                flee_dir = i;
            }
        }
        let w = match kind {
            1 => 3,
            2 => -2,
            3 => 1,
            4 => 2,
            _ => 0,
        };
        let s = w * closeness + (i * 37) % 13;
        if s > best_score {
            best_score = s;
            best_dir = i;
        }
    }
    let (hunger, health, near_pred, pred_dist, energy, phase) =
        (x[0], x[1], x[3], x[5], x[6], x[7]);
    let mut action = 0i32;
    let mut dir = best_dir;
    if health < 200 {
        action = 3;
        dir = flee_dir;
    } else if threat > 1200 {
        action = 3;
        dir = flee_dir;
    } else if hunger > 700 && prey_score > 500 {
        action = 1;
        dir = best_dir;
    } else if phase < 120 && energy > 2048 {
        action = 2;
        dir = (phase * 7 + hunger) % 8;
    } else if near_pred > 0 && pred_dist < 32 {
        action = 3;
        dir = flee_dir;
    }
    ((action & 7) << 3) | dir
}

pub fn encode(x: &RawInput) -> EncInput {
    let mut b = [0u8; 96];
    for i in 0..24 {
        b[i * 4..i * 4 + 4].copy_from_slice(&x[i].to_le_bytes());
    }
    b
}

// ---------- 统计 ----------

pub fn median_f64(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

pub fn pct_f64(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

/// 单次调用分布（每次调用单独取 Instant；含约 20–40 ns 的计时器开销，仅作分布参考）。
pub struct Dist {
    pub min_ns: f64,
    pub median_ns: f64,
    pub p95_ns: f64,
    pub p99_ns: f64,
    pub max_ns: f64,
    pub checksum: i64,
}

pub fn measure_dist(n: usize, mut call: impl FnMut(usize) -> i64) -> Dist {
    let mut v = Vec::with_capacity(n);
    let mut checksum: i64 = 0;
    for i in 0..n {
        let t0 = Instant::now();
        let r = call(i);
        let dt = t0.elapsed().as_nanos() as f64;
        v.push(dt);
        checksum = checksum.wrapping_add(r);
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    Dist {
        min_ns: v[0],
        median_ns: v[v.len() / 2],
        p95_ns: pct_f64(&v, 0.95),
        p99_ns: pct_f64(&v, 0.99),
        max_ns: v[v.len() - 1],
        checksum,
    }
}

/// 批量均值：重复 `reps` 次 n 次连续调用，取每次「总耗时/n」的中位数（不含逐次计时开销）。
pub fn measure_mean_ns(n: usize, reps: usize, mut call: impl FnMut(usize) -> i64) -> (f64, i64) {
    let mut means = Vec::with_capacity(reps);
    let mut checksum: i64 = 0;
    for r in 0..reps {
        let base = r * n;
        let t0 = Instant::now();
        let mut acc: i64 = 0;
        for i in 0..n {
            acc = acc.wrapping_add(call(base + i));
        }
        let dt_ns = t0.elapsed().as_nanos() as f64;
        means.push(dt_ns / n as f64);
        checksum ^= acc;
    }
    (median_f64(&mut means), checksum)
}

/// 每 tick 批量调用：返回每个 tick 的耗时（ms）。
pub fn measure_batch(
    n_per_tick: usize,
    ticks: usize,
    mut call: impl FnMut(usize) -> i64,
) -> (f64, f64, f64, i64) {
    let mut per_tick = Vec::with_capacity(ticks);
    let mut checksum: i64 = 0;
    for t in 0..ticks {
        let base = t * n_per_tick;
        let t0 = Instant::now();
        let mut acc: i64 = 0;
        for i in 0..n_per_tick {
            acc = acc.wrapping_add(call(base + i));
        }
        let ms = t0.elapsed().as_nanos() as f64 / 1e6;
        per_tick.push(ms);
        checksum = checksum.wrapping_add(acc & 0xff);
    }
    per_tick.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (
        median_f64(&mut per_tick),
        pct_f64(&per_tick, 0.95),
        pct_f64(&per_tick, 0.99),
        checksum,
    )
}

// ---------- 进程内存（Windows PrivateUsage / 其它平台 0） ----------

#[cfg(windows)]
pub fn private_bytes() -> u64 {
    use windows_sys::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut c: PROCESS_MEMORY_COUNTERS_EX = unsafe { std::mem::zeroed() };
    c.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
    let ok = unsafe {
        GetProcessMemoryInfo(
            GetCurrentProcess(),
            &mut c as *mut PROCESS_MEMORY_COUNTERS_EX as *mut _,
            c.cb,
        )
    };
    if ok != 0 { c.PrivateUsage as u64 } else { 0 }
}

#[cfg(not(windows))]
pub fn private_bytes() -> u64 {
    0
}
