//! 统计与报告数据结构（分位数口径与蓝图 13 §8 一致：排序后向上取整第 k 个）。

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Stat {
    pub mean: f64,
    pub p50: f64,
    pub p95: f64,
    pub p99: f64,
    pub max: f64,
}

pub fn stat(v: &[f64]) -> Stat {
    if v.is_empty() {
        return Stat::default();
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = s.len();
    let pct = |q: f64| -> f64 {
        let k = ((q / 100.0) * n as f64).ceil() as usize;
        s[(k.max(1) - 1).min(n - 1)]
    };
    Stat {
        mean: s.iter().sum::<f64>() / n as f64,
        p50: pct(50.0),
        p95: pct(95.0),
        p99: pct(99.0),
        max: *s.last().unwrap(),
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HostInfo {
    pub cpu: String,
    pub cores: u32,
    pub logical: u32,
    pub ram_gib: f64,
    pub os: String,
    pub gpu_name: String,
    pub gpu_driver: String,
    pub backend: String,
    pub adapter_type: String,
    pub timestamp_query: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BuildInfo {
    pub crate_version: String,
    pub wgpu_version: String,
    pub rustc: String,
    pub exe_bytes: u64,
    pub compile_ms: Option<u64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BenchResult {
    pub name: String,
    pub n_sprites: u32,
    pub mode: String,
    pub strategy: String,
    pub sort: String,
    pub lighting: bool,
    pub lights: u32,
    pub vres: String,
    pub out: String,
    pub frames: u32,
    pub draw_calls: u32,
    pub tile_instances: u32,
    pub sprite_instances: u32,
    pub upload_bytes_per_frame: u64,
    pub atlas_mib: f64,
    pub overdraw_screen_x: f64,
    pub covered_mpix: f64,
    pub cpu_update_ms: Stat,
    pub cpu_sort_ms: Stat,
    pub cpu_build_ms: Stat,
    pub cpu_submit_ms: Stat,
    pub cpu_total_ms: Stat,
    pub frame_serial_ms: Stat,
    pub gpu_wait_ms: Stat,
    pub fps_serial_p50: f64,
    pub fps_1pct_low: f64,
    pub gpu_scene_ms: Stat,
    pub gpu_lighting_ms: Stat,
    pub gpu_upscale_ms: Stat,
    pub gpu_total_ms: Stat,
    pub pipelined_wall_ms: f64,
    pub pipelined_fps: f64,
    pub ok_60fps_serial: bool,
    pub ok_60fps_gpu: bool,
    pub note: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SortResult {
    pub n: u32,
    pub iters: u32,
    pub fill_keys_ms: f64,
    pub radix_ms: f64,
    pub std_ms: f64,
    pub build_ms: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SoftResult {
    pub n_sprites: u32,
    pub width: u32,
    pub height: u32,
    pub scale: u32,
    pub frames: u32,
    pub scene_ms: Stat,
    pub upscale_ms: Stat,
    pub total_ms: Stat,
    pub mpix_blended_per_frame: f64,
    pub mpix_total_per_frame: f64,
    pub gpix_per_s: f64,
    pub overdraw_screen_x: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BenchReport {
    pub title: String,
    pub date: String,
    pub host: HostInfo,
    pub build: BuildInfo,
    pub results: Vec<BenchResult>,
    pub sort_compare: Vec<SortResult>,
    pub soft: Vec<SoftResult>,
    pub notes: Vec<String>,
}
