//! render-demo：《新世界盒》像素渲染原型（Rust + wgpu 31；Bevy 0.20.1 内置 Sprite 对照见 bevy-bench/）。
//!
//! 用法：
//!   render-demo bench [--out results/bench.json] [--frames 200] [--quick] [--no-soft]
//!   render-demo selftest [--out-dir results]
//!   render-demo soft
//!   render-demo window [--sprites 5000] [--lights 64]

mod atlas;
mod bench;
mod ext;
mod ext_suite;
mod font;
mod renderer;
mod scene;
mod soft;
mod tolerance;

use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

use bench::*;
use renderer::*;
use scene::*;

const SEED: u64 = 0x5EED_1234;

fn print_help() {
    println!(
        "render-demo — 像素渲染原型（虚拟分辨率 RT + 最近邻整数放大 / 瓦片 3 层 / 实例化精灵 Y 排序 / 受击闪白 / 点光）\n\
         子命令：\n\
         \x20 bench     跑完整基准矩阵，输出 JSON + 控制台表格\n\
         \x20 selftest  GPU 像素级自测（整数放大、Y 排序、闪白、瓦片逐像素、确定性）并保存截图\n\
         \x20 soft      CPU 软渲染填充率基准（无 GPU 降级方案）\n\
         \x20 window    打开 1280×720 窗口交互演示（1/2/3 切换精灵数，L 光照，Esc 退出）\n\
         \x20 ext       扩展验证套件（B5 48B 实例 / B8 640×360 完整档 / B9 字体 UI / B10 截图容差 / B11 光照 / B12 特效）\n\
         \x20 ext-zoom  缩放/相机阶梯基准（0.25×–8×，640×360 RT vs 1280×720 native，4096² 世界像素/256² 格）\n\
         \x20 ext-selftest  扩展验证自测（48B 布局/像素一致/光照/特效/UI/确定性/容差比较器/缩放锚点）\n\
         \x20 tolerance <a.png> <b.png> [--channel 2] [--ratio 0.005] [--mad 2] [--de 2] [--de-max 4] [--out report.json]\n\
         \x20 adapters  列出 wgpu 可见的全部适配器（含集显/软适配器）\n"
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("help");
    let flag = |name: &str| -> Option<String> {
        args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned())
    };
    let has = |name: &str| args.iter().any(|a| a == name);
    let res = match cmd {
        "bench" => cmd_bench(&flag, &has),
        "selftest" => cmd_selftest(&flag),
        "soft" => cmd_soft(&flag),
        "window" => cmd_window(&args, &flag),
        "ext" => cmd_ext(&flag, &has),
        "ext-zoom" => cmd_ext_zoom(&flag, &has),
        "ext-selftest" => cmd_ext_selftest(&flag),
        "tolerance" => cmd_tolerance(&args, &flag),
        "adapters" => cmd_adapters(),
        _ => {
            print_help();
            Ok(())
        }
    };
    if let Err(e) = res {
        eprintln!("错误: {e}");
        std::process::exit(1);
    }
}

fn ms(d: std::time::Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

fn cmd_stdout(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn host_info(gpu: &GpuCtx) -> HostInfo {
    let ps = cmd_stdout(
        "powershell",
        &[
            "-NoProfile",
            "-Command",
            "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $c = Get-CimInstance Win32_Processor | Select-Object -First 1; $cs = Get-CimInstance Win32_ComputerSystem; $os = Get-CimInstance Win32_OperatingSystem; \"CPU=\" + $c.Name.Trim() + \"|\" + $c.NumberOfCores + \"|\" + $c.NumberOfLogicalProcessors + \"|\" + [math]::Round($cs.TotalPhysicalMemory/1GB,1) + \"|\" + $os.Caption + \" \" + $os.Version",
        ],
    );
    let mut hi = HostInfo::default();
    if let Some(s) = ps {
        let parts: Vec<&str> = s.split('|').collect();
        if parts.len() >= 5 {
            hi.cpu = parts[0].trim_start_matches("CPU=").to_string();
            hi.cores = parts[1].parse().unwrap_or(0);
            hi.logical = parts[2].parse().unwrap_or(0);
            hi.ram_gib = parts[3].parse().unwrap_or(0.0);
            hi.os = parts[4].to_string();
        }
    }
    // GPU 驱动版本（nvidia-smi）
    if let Some(smi) = cmd_stdout("nvidia-smi", &["--query-gpu=name,driver_version", "--format=csv,noheader"]) {
        if let Some(line) = smi.lines().next() {
            let p: Vec<&str> = line.split(',').map(|x| x.trim()).collect();
            if p.len() >= 2 {
                hi.gpu_driver = format!("{} (driver {})", p[0], p[1]);
            }
        }
    }
    hi.gpu_name = gpu.info.name.clone();
    hi.backend = format!("{:?}", gpu.info.backend);
    hi.adapter_type = format!("{:?}", gpu.info.device_type);
    hi.timestamp_query = gpu.has_timestamps;
    hi
}

fn build_info() -> BuildInfo {
    let exe_bytes = std::env::current_exe().ok().and_then(|p| std::fs::metadata(p).ok()).map(|m| m.len()).unwrap_or(0);
    let rustc = cmd_stdout("rustc", &["--version"]).unwrap_or_else(|| "unknown".into());
    let compile_ms = std::env::var("RENDER_DEMO_BUILD_MS").ok().and_then(|s| s.parse().ok());
    BuildInfo {
        crate_version: env!("CARGO_PKG_VERSION").to_string(),
        wgpu_version: "31.0.1".to_string(),
        rustc,
        exe_bytes,
        compile_ms,
    }
}

fn base_cfg(mode: RenderMode, vres_w: u32, vres_h: u32, zoom: u32, lighting: bool, light_count: u32) -> RenderConfig {
    RenderConfig { out_w: 1280, out_h: 720, vres_w, vres_h, mode, zoom, lighting, light_count }
}

#[allow(clippy::too_many_arguments)]
fn run_one(
    gpu: &GpuCtx,
    rcfg: RenderConfig,
    n: usize,
    batch: BatchMode,
    sort: SortMode,
    frames: usize,
    warmup: usize,
    name: &str,
    seed: u64,
) -> Result<BenchResult, String> {
    let layers = build_tile_layers(rcfg.vres_w, rcfg.vres_h);
    let mut tiles = Vec::with_capacity(layers.ground.len() + layers.decor.len() + layers.overlay.len());
    tiles.extend_from_slice(&layers.ground);
    tiles.extend_from_slice(&layers.decor);
    tiles.extend_from_slice(&layers.overlay);
    let tile_n = tiles.len() as u32;
    let mut r = Renderer::new(gpu, rcfg, &tiles, layers.ground.len() as u32, layers.decor.len() as u32, layers.overlay.len() as u32);
    let mut sc = Scene::new(n, seed, rcfg.vres_w as f32, rcfg.vres_h as f32);
    let mut sprites: Vec<Instance> = Vec::with_capacity(n);
    let mut plan = FramePlan { sprite_count: n as u32, use_pages: batch.uses_pages(), per_sprite: matches!(batch, BatchMode::PerSprite), runs_len: 0 };
    let dt = 1.0 / 60.0;

    let mut upd = Vec::with_capacity(frames);
    let mut sort_t = Vec::with_capacity(frames);
    let mut build_t = Vec::with_capacity(frames);
    let mut submit_t = Vec::with_capacity(frames);
    let mut total_t = Vec::with_capacity(frames);
    let mut frame_t = Vec::with_capacity(frames);
    let mut wait_t = Vec::with_capacity(frames);
    let mut draws_last = 0u32;
    let mut upload_last = 0u64;

    // --- 串行循环：每帧 submit 后 poll(wait)，模拟有呈现同步的游戏循环 ---
    for f in 0..(warmup + frames) {
        let t0 = Instant::now();
        sc.update(dt);
        let t1 = Instant::now();
        match sort {
            SortMode::None => {
                sc.order.clear();
                sc.order.extend(0..n as u32);
            }
            _ => {
                sc.fill_keys(sort);
                sc.sort_radix();
            }
        }
        let t2 = Instant::now();
        sc.build_instances(batch, &mut sprites);
        let t3 = Instant::now();
        let up = r.upload_sprites(&sprites);
        plan.sprite_count = sprites.len() as u32;
        plan.runs_len = sc.runs.len() as u32;
        let mut enc = r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });
        let draws = r.encode_frame(&mut enc, &plan, &sc.runs, None);
        let t4 = Instant::now();
        r.queue.submit([enc.finish()]);
        let t5 = Instant::now();
        let _ = r.device.poll(wgpu::PollType::wait_indefinitely());
        let t6 = Instant::now();
        if f >= warmup {
            upd.push(ms(t1 - t0));
            sort_t.push(ms(t2 - t1));
            build_t.push(ms(t3 - t2));
            submit_t.push(ms(t5 - t3));
            total_t.push(ms(t5 - t0));
            frame_t.push(ms(t6 - t0));
            wait_t.push(ms(t6 - t5));
            draws_last = draws;
            upload_last = up;
        }
        let _ = t4;
    }

    // --- 批量提交 + GPU 时间戳（无逐帧同步，测 GPU 各 pass 时间与流水线吞吐） ---
    let mut gpu_scene = Stat::default();
    let mut gpu_light = Stat::default();
    let mut gpu_up = Stat::default();
    let mut gpu_total = Stat::default();
    let mut pipelined_wall = 0.0;
    if gpu.has_timestamps {
        let f = (frames.min(MAX_TS_FRAMES as usize)).max(1) as u32;
        let start = Instant::now();
        for i in 0..f {
            let mut enc = r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("batch") });
            r.encode_frame(&mut enc, &plan, &sc.runs, Some(i * 6));
            r.queue.submit([enc.finish()]);
        }
        let mut enc = r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ts") });
        r.encode_ts_resolve(&mut enc, f * 6);
        r.queue.submit([enc.finish()]);
        let _ = r.device.poll(wgpu::PollType::wait_indefinitely());
        pipelined_wall = start.elapsed().as_secs_f64() * 1000.0 / f as f64;
        let ts = r.read_ts(f * 6);
        let period = r.ts_period_ns as f64 / 1e6; // ticks → ms
        let mut vs = Vec::with_capacity(f as usize);
        let mut vl = Vec::new();
        let mut vu = Vec::new();
        let mut vt = Vec::with_capacity(f as usize);
        for i in 0..f as usize {
            let b = i * 6;
            let sc_ms = ts[b + 1].saturating_sub(ts[b]) as f64 * period;
            vs.push(sc_ms);
            let mut tot = sc_ms;
            if rcfg.lighting {
                let l = ts[b + 3].saturating_sub(ts[b + 2]) as f64 * period;
                vl.push(l);
                tot += l;
            }
            if rcfg.mode == RenderMode::Rt {
                let u = ts[b + 5].saturating_sub(ts[b + 4]) as f64 * period;
                vu.push(u);
                tot += u;
            }
            vt.push(tot);
        }
        gpu_scene = stat(&vs);
        gpu_light = stat(&vl);
        gpu_up = stat(&vu);
        gpu_total = stat(&vt);
    }

    let frame_serial = stat(&frame_t);
    let fps_serial_p50 = 1000.0 / frame_serial.p50.max(1e-6);
    let fps_1pct_low = 1000.0 / frame_serial.p99.max(1e-6);
    let virtual_screen_mpix = (rcfg.vres_w * rcfg.vres_h) as f64 / 1e6;
    let covered_virtual_mpix = (n as f64 * 384.0
        + layers.ground.len() as f64 * 256.0
        + (layers.decor.len() + layers.overlay.len()) as f64 * 90.0)
        / 1e6;
    let target_factor = if rcfg.mode == RenderMode::Native { (rcfg.zoom * rcfg.zoom) as f64 } else { 1.0 };

    Ok(BenchResult {
        name: name.to_string(),
        n_sprites: n as u32,
        mode: rcfg.mode.name().to_string(),
        strategy: batch.name().to_string(),
        sort: format!("{sort:?}"),
        lighting: rcfg.lighting,
        lights: rcfg.light_count,
        vres: format!("{}x{}", rcfg.vres_w, rcfg.vres_h),
        out: format!("{}x{}", rcfg.out_w, rcfg.out_h),
        frames: frames as u32,
        draw_calls: draws_last,
        tile_instances: tile_n,
        sprite_instances: n as u32,
        upload_bytes_per_frame: upload_last,
        atlas_mib: r.atlas_bytes as f64 / (1024.0 * 1024.0),
        overdraw_screen_x: covered_virtual_mpix / virtual_screen_mpix,
        covered_mpix: covered_virtual_mpix * target_factor,
        cpu_update_ms: stat(&upd),
        cpu_sort_ms: stat(&sort_t),
        cpu_build_ms: stat(&build_t),
        cpu_submit_ms: stat(&submit_t),
        cpu_total_ms: stat(&total_t),
        frame_serial_ms: frame_serial.clone(),
        gpu_wait_ms: stat(&wait_t),
        fps_serial_p50,
        fps_1pct_low,
        gpu_scene_ms: gpu_scene,
        gpu_lighting_ms: gpu_light,
        gpu_upscale_ms: gpu_up,
        gpu_total_ms: gpu_total.clone(),
        pipelined_wall_ms: pipelined_wall,
        pipelined_fps: if pipelined_wall > 0.0 { 1000.0 / pipelined_wall } else { 0.0 },
        ok_60fps_serial: frame_serial.p95 <= 16.667,
        ok_60fps_gpu: gpu_total.p95 <= 16.667 && gpu.has_timestamps,
        note: String::new(),
    })
}

fn sort_compare(seed: u64) -> Vec<SortResult> {
    let dt = 1.0 / 60.0;
    let mut out = Vec::new();
    for &n in &[1000usize, 5000, 20000] {
        let iters = 200usize;
        let mut sc = Scene::new(n, seed, 640.0, 360.0);
        let mut sprites = Vec::with_capacity(n);
        for _ in 0..10 {
            sc.update(dt);
            sc.fill_keys(SortMode::Y);
            sc.sort_radix();
            sc.build_instances(BatchMode::Instanced, &mut sprites);
        }
        let mut fill = Vec::with_capacity(iters);
        let mut radix = Vec::with_capacity(iters);
        let mut stdt = Vec::with_capacity(iters);
        let mut build = Vec::with_capacity(iters);
        for _ in 0..iters {
            sc.update(dt);
            let t0 = Instant::now();
            sc.fill_keys(SortMode::Y);
            let t1 = Instant::now();
            sc.sort_radix();
            let t2 = Instant::now();
            sc.fill_keys(SortMode::Y);
            let t3 = Instant::now();
            sc.sort_std();
            let t4 = Instant::now();
            sc.fill_keys(SortMode::Y);
            sc.sort_radix();
            let t5 = Instant::now();
            sc.build_instances(BatchMode::Instanced, &mut sprites);
            let t6 = Instant::now();
            fill.push(ms(t1 - t0));
            radix.push(ms(t2 - t1));
            stdt.push(ms(t4 - t3));
            build.push(ms(t6 - t5));
        }
        out.push(SortResult {
            n: n as u32,
            iters: iters as u32,
            fill_keys_ms: stat(&fill).mean,
            radix_ms: stat(&radix).mean,
            std_ms: stat(&stdt).mean,
            build_ms: stat(&build).mean,
        });
    }
    out
}

fn cmd_bench(flag: &dyn Fn(&str) -> Option<String>, has: &dyn Fn(&str) -> bool) -> Result<(), String> {
    let out_path = PathBuf::from(flag("--out").unwrap_or_else(|| "results/bench.json".into()));
    let quick = has("--quick");
    let frames: usize = flag("--frames").and_then(|s| s.parse().ok()).unwrap_or(if quick { 60 } else { 200 });
    let warmup = 60usize;
    let gpu = init_gpu()?;
    let host = host_info(&gpu);
    let build = build_info();
    println!("=== render-demo 基准（wgpu 31.0.1）===");
    println!("host: CPU={} cores={} logical={} RAM={}GiB OS={}", host.cpu, host.cores, host.logical, host.ram_gib, host.os);
    println!("gpu: {} | backend={} type={} | TIMESTAMP_QUERY={}", host.gpu_name, host.backend, host.adapter_type, host.timestamp_query);
    println!("driver: {}", host.gpu_driver);
    println!("frames={frames} warmup={warmup} (串行每帧 submit+poll；GPU 时间为批量提交时间戳查询)");
    println!();

    let mut results = Vec::new();
    let mut push = |r: BenchResult| {
        println!(
            "[{:38}] N={:5} draws={:5} | CPU(upd/sort/build/sub) P95={:6.3}/{:6.3}/{:6.3}/{:6.3} ms | 串行 P50={:6.3} P95={:6.3} P99={:6.3} ms 1%low={:5.1} FPS | GPU P95={:6.3} ms (scene {:5.3} light {:5.3} up {:5.3}) | pipe={:6.3} ms | 60fps(serial/gpu)={}/{}",
            r.name, r.n_sprites, r.draw_calls,
            r.cpu_update_ms.p95, r.cpu_sort_ms.p95, r.cpu_build_ms.p95, r.cpu_submit_ms.p95,
            r.frame_serial_ms.p50, r.frame_serial_ms.p95, r.frame_serial_ms.p99, r.fps_1pct_low,
            r.gpu_total_ms.p95, r.gpu_scene_ms.p95, r.gpu_lighting_ms.p95, r.gpu_upscale_ms.p95,
            r.pipelined_wall_ms, r.ok_60fps_serial, r.ok_60fps_gpu
        );
        results.push(r);
    };

    let rt = |lighting: bool, lights: u32| base_cfg(RenderMode::Rt, 640, 360, 2, lighting, lights);
    let rt480 = |lighting: bool, lights: u32| base_cfg(RenderMode::Rt, 480, 270, 2, lighting, lights);
    let native = |lighting: bool, lights: u32| base_cfg(RenderMode::Native, 640, 360, 2, lighting, lights);

    for &n in &[1000usize, 5000, 20000] {
        let f = frames;
        let r = run_one(&gpu, rt(false, 0), n, BatchMode::Instanced, SortMode::Y, f, warmup, "rt640-instanced-merged-ysort", SEED)?;
        push(r);
        let r = run_one(&gpu, rt(false, 0), n, BatchMode::Instanced, SortMode::None, f, warmup, "rt640-instanced-merged-unsorted", SEED)?;
        push(r);
        let r = run_one(&gpu, rt(false, 0), n, BatchMode::MultiPageYSort, SortMode::Y, f, warmup, "rt640-instanced-4page-ysort", SEED)?;
        push(r);
        let r = run_one(&gpu, rt(false, 0), n, BatchMode::MultiPageBucketed, SortMode::PageY, f, warmup, "rt640-instanced-4page-bucketed", SEED)?;
        push(r);
        let fp = if n >= 20000 { f.min(80) } else { f.min(120) };
        let r = run_one(&gpu, rt(false, 0), n, BatchMode::PerSprite, SortMode::Y, fp, 10, "rt640-per-sprite-draw", SEED)?;
        push(r);
        let r = run_one(&gpu, native(false, 0), n, BatchMode::Instanced, SortMode::Y, f, warmup, "native1280-instanced-merged-ysort", SEED)?;
        push(r);
        let r = run_one(&gpu, rt480(false, 0), n, BatchMode::Instanced, SortMode::Y, f, warmup, "rt480x270-instanced-merged-ysort", SEED)?;
        push(r);
        let r = run_one(&gpu, rt(true, 64), n, BatchMode::Instanced, SortMode::Y, f, warmup, "rt640-instanced-merged-ysort-L64", SEED)?;
        push(r);
    }
    // 光照 128 点光 + 原生分辨率光照对照（仅 20k）
    push(run_one(&gpu, rt(true, 128), 20000, BatchMode::Instanced, SortMode::Y, frames, warmup, "rt640-instanced-merged-ysort-L128", SEED)?);
    push(run_one(&gpu, native(true, 64), 20000, BatchMode::Instanced, SortMode::Y, frames, warmup, "native1280-instanced-merged-ysort-L64", SEED)?);
    // 空场景基线（0 精灵，仅瓦片层）
    push(run_one(&gpu, rt(false, 0), 0, BatchMode::Instanced, SortMode::Y, frames, warmup, "rt640-tiles-only-N0", SEED)?);

    println!();
    let sort_cmp = sort_compare(SEED);
    println!("## 排序/实例构建微基准（200 次均值）");
    for s in &sort_cmp {
        println!("N={:5} | fill_keys={:.4} ms | 16-bit 基数排序={:.4} ms | std sort_unstable={:.4} ms | 构建 48B 实例={:.4} ms", s.n, s.fill_keys_ms, s.radix_ms, s.std_ms, s.build_ms);
    }

    let soft_res = if has("--no-soft") {
        Vec::new()
    } else {
        println!();
        println!("## CPU 软渲染填充率基准（单线程 RGBA8）");
        let sr = soft::run_soft(SEED);
        for s in &sr {
            println!(
                "N={:5} {:4}x{:4} x{} | scene P50={:7.2} P95={:7.2} ms | upscale={:5.2} ms | total P50={:7.2} ms ({:5.1} FPS) | 混合 {:5.1} Mpix/帧 ({:4.1}x 屏) | {:.3} Gpix/s",
                s.n_sprites, s.width, s.height, s.scale, s.scene_ms.p50, s.scene_ms.p95, s.upscale_ms.p50, s.total_ms.p50, 1000.0 / s.total_ms.p50.max(1e-6), s.mpix_blended_per_frame, s.overdraw_screen_x, s.gpix_per_s
            );
        }
        sr
    };

    let report = BenchReport {
        title: "render-demo 像素渲染原型基准（《新世界盒》）".into(),
        date: "2026-12-17".into(),
        host,
        build,
        results,
        sort_compare: sort_cmp,
        soft: soft_res,
        notes: vec![
            "CPU 时间 = 主线程分段计时（update=模拟位移+动画+闪白；sort=Y 排序；build=构建 48B 实例；submit=write_buffer+encode+submit）。".into(),
            "串行帧时间 = 每帧 submit 后 device.poll(wait) 的墙钟时间（含 GPU 执行与同步，无呈现/交换链）。".into(),
            "GPU 时间 = 批量提交 200 帧并用 TIMESTAMP_QUERY 测量各 render pass 的 GPU 时间戳（不含呈现）；流水线吞吐 = 批量提交墙钟/帧数。".into(),
            "虚拟屏幕 = 640×360（230,400 px）；native 模式直接在 1280×720 上按 2× 绘制（每虚拟像素 2×2 屏幕像素）。".into(),
            "过绘 = (精灵 16×24 px × N + 地面 16×16 × 格数 + 装饰/覆盖按 90 px 估算) / 虚拟屏幕像素。".into(),
        ],
    };
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    std::fs::write(&out_path, serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    println!();
    println!("已写出 {}", out_path.display());
    Ok(())
}

fn cmd_soft(flag: &dyn Fn(&str) -> Option<String>) -> Result<(), String> {
    let out_path = PathBuf::from(flag("--out").unwrap_or_else(|| "results/soft.json".into()));
    println!("=== CPU 软渲染填充率基准（单线程 RGBA8，最近邻 + alpha 混合）===");
    let res = soft::run_soft(SEED);
    for s in &res {
        println!(
            "N={:5} {:4}x{:4} x{} | scene P50={:7.2} P95={:7.2} ms | upscale={:5.2} ms | total P50={:7.2} P95={:7.2} ms ({:5.1} FPS) | 混合 {:5.1} Mpix/帧 ({:4.1}x 屏) | {:.3} Gpix/s",
            s.n_sprites, s.width, s.height, s.scale, s.scene_ms.p50, s.scene_ms.p95, s.upscale_ms.p50, s.total_ms.p50, s.total_ms.p95, 1000.0 / s.total_ms.p50.max(1e-6), s.mpix_blended_per_frame, s.overdraw_screen_x, s.gpix_per_s
        );
    }
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    std::fs::write(&out_path, serde_json::to_string_pretty(&res).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    println!("已写出 {}", out_path.display());
    Ok(())
}

// ------------------------------ 自测 ------------------------------

fn render_scene(
    gpu: &GpuCtx,
    cfg: RenderConfig,
    sc: &mut Scene,
    batch: BatchMode,
    sort: SortMode,
    reverse_order: bool,
) -> Result<(Vec<u8>, Vec<u8>), String> {
    let layers = build_tile_layers(cfg.vres_w, cfg.vres_h);
    let mut tiles = Vec::with_capacity(layers.ground.len() + layers.decor.len() + layers.overlay.len());
    tiles.extend_from_slice(&layers.ground);
    tiles.extend_from_slice(&layers.decor);
    tiles.extend_from_slice(&layers.overlay);
    let mut r = Renderer::new(gpu, cfg, &tiles, layers.ground.len() as u32, layers.decor.len() as u32, layers.overlay.len() as u32);
    let n = sc.entities.len();
    if n > 0 {
        sc.fill_keys(sort);
        sc.sort_radix();
        if reverse_order {
            sc.order.reverse();
        }
    }
    let mut sprites = Vec::with_capacity(n);
    sc.build_instances(batch, &mut sprites);
    r.upload_sprites(&sprites);
    let plan = FramePlan { sprite_count: n as u32, use_pages: batch.uses_pages(), per_sprite: false, runs_len: sc.runs.len() as u32 };
    let mut enc = r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("selftest") });
    r.encode_frame(&mut enc, &plan, &sc.runs, None);
    r.submit_and_wait(enc);
    let virt = if cfg.mode == RenderMode::Rt { r.read_texture(Texel::Scene, cfg.vres_w, cfg.vres_h) } else { Vec::new() };
    let out = r.read_texture(Texel::Output, cfg.out_w, cfg.out_h);
    Ok((virt, out))
}

fn cmd_selftest(flag: &dyn Fn(&str) -> Option<String>) -> Result<(), String> {
    let out_dir = PathBuf::from(flag("--out-dir").unwrap_or_else(|| "results".into()));
    std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let gpu = init_gpu()?;
    println!("=== render-demo 像素级自测 === gpu={} backend={:?} ts={}", gpu.info.name, gpu.info.backend, gpu.has_timestamps);
    let mut tests: Vec<(String, bool, String)> = Vec::new();
    let mut add = |name: &str, pass: bool, detail: String| {
        println!("[{}] {} — {}", if pass { "PASS" } else { "FAIL" }, name, detail);
        tests.push((name.to_string(), pass, detail));
    };

    // 1) 640×360 → 1280×720 整数 2× 放大逐像素 + 确定性
    let cfg640 = base_cfg(RenderMode::Rt, 640, 360, 2, false, 0);
    let make_scene = || {
        let mut sc = Scene::new(300, SEED, 640.0, 360.0);
        for _ in 0..30 {
            sc.update(1.0 / 60.0);
        }
        sc
    };
    let mut sc1 = make_scene();
    let (virt1, out1) = render_scene(&gpu, cfg640, &mut sc1, BatchMode::Instanced, SortMode::Y, false)?;
    let mut mism = 0u64;
    for y in 0..720u32 {
        for x in 0..1280u32 {
            let oi = ((y * 1280 + x) * 4) as usize;
            let vi = (((y / 2) * 640 + (x / 2)) * 4) as usize;
            if out1[oi..oi + 4] != virt1[vi..vi + 4] {
                mism += 1;
            }
        }
    }
    add("upscale-2x-exact-640x360", mism == 0, format!("1280×720 与 640×360 最近邻 2× 放大逐像素不一致数 = {mism} / 921600"));
    let mut sc2 = make_scene();
    let (virt2, out2) = render_scene(&gpu, cfg640, &mut sc2, BatchMode::Instanced, SortMode::Y, false)?;
    add("determinism-twice", virt1 == virt2 && out1 == out2, format!("两次独立渲染：虚拟帧一致={} 输出帧一致={}", virt1 == virt2, out1 == out2));
    save_png(&out_dir.join("screenshot_640x360.png"), 640, 360, &virt1)?;
    save_png(&out_dir.join("screenshot_1280x720.png"), 1280, 720, &out1)?;

    // 2) 480×270 模式 B：整数 2× 放大居中（offset 160,90）+ 黑边
    let cfg480 = base_cfg(RenderMode::Rt, 480, 270, 2, false, 0);
    let mut sc3 = Scene::new(300, SEED, 480.0, 270.0);
    for _ in 0..30 {
        sc3.update(1.0 / 60.0);
    }
    let (virt480, out480) = render_scene(&gpu, cfg480, &mut sc3, BatchMode::Instanced, SortMode::Y, false)?;
    let (ox, oy, s) = (160u32, 90u32, 2u32);
    let mut mism480 = 0u64;
    let mut bar_bad = 0u64;
    for y in 0..720u32 {
        for x in 0..1280u32 {
            let oi = ((y * 1280 + x) * 4) as usize;
            let inside = x >= ox && x < ox + 480 * s && y >= oy && y < oy + 270 * s;
            if inside {
                let vx = (x - ox) / s;
                let vy = (y - oy) / s;
                let vi = ((vy * 480 + vx) * 4) as usize;
                if out480[oi..oi + 4] != virt480[vi..vi + 4] {
                    mism480 += 1;
                }
            } else if out480[oi..oi + 4] != [0, 0, 0, 255] {
                bar_bad += 1;
            }
        }
    }
    add("modeB-480x270-scale2-letterbox", mism480 == 0 && bar_bad == 0, format!("scale=2 offset=(160,90)；内部不一致={mism480}；黑边非黑像素={bar_bad}"));
    save_png(&out_dir.join("screenshot_480x270_modeB_1280x720.png"), 1280, 720, &out480)?;
    save_png(&out_dir.join("screenshot_480x270_virtual.png"), 480, 270, &virt480)?;

    // 3) 仅地面瓦片：GPU 虚拟帧 vs CPU 软渲染逐像素一致（验证 UV/最近邻/无渗色）
    {
        let layers = build_tile_layers(640, 360);
        let mut r = Renderer::new(&gpu, cfg640, &layers.ground, layers.ground.len() as u32, 0, 0);
        let plan = FramePlan { sprite_count: 0, use_pages: false, per_sprite: false, runs_len: 0 };
        let mut enc = r.device.create_command_encoder(&Default::default());
        r.encode_frame(&mut enc, &plan, &[], None);
        r.submit_and_wait(enc);
        let virt = r.read_texture(Texel::Scene, 640, 360);
        let cpu = soft::soft_tiles_only(640, 360, &layers);
        let diff = virt.chunks_exact(4).zip(cpu.chunks_exact(4)).filter(|(a, b)| a != b).count();
        add("tiles-gpu-vs-cpu-exact", diff == 0, format!("地面 {} 格（{}×{} tiles）GPU 与 CPU 软渲染差异像素 = {} / 230400", layers.ground.len(), 41, 23, diff));
        save_png(&out_dir.join("screenshot_tiles_only.png"), 640, 360, &virt)?;
    }

    // 4) Y 排序：脚点 y 大的后画（在上）
    {
        let mut sc = soft::make_scene_two_sprites();
        let (virt, _) = render_scene(&gpu, cfg640, &mut sc, BatchMode::Instanced, SortMode::Y, false)?;
        let px = |x: u32, y: u32| -> [u8; 4] {
            let i = ((y * 640 + x) * 4) as usize;
            [virt[i], virt[i + 1], virt[i + 2], virt[i + 3]]
        };
        let sorted_px = px(100, 96);
        let mut sc_r = soft::make_scene_two_sprites();
        let (virt_r, _) = render_scene(&gpu, cfg640, &mut sc_r, BatchMode::Instanced, SortMode::Y, true)?;
        let ri = ((96 * 640 + 100) * 4) as usize;
        let reversed_px = [virt_r[ri], virt_r[ri + 1], virt_r[ri + 2], virt_r[ri + 3]];
        let ok = sorted_px == [60, 90, 180, 255] && reversed_px == [28, 24, 34, 255];
        add("ysort-foot-order", ok, format!("重叠点(100,96)：Y 序后画者(B,脚点 y=108)={sorted_px:?}（期望蓝色外衣[60,90,180,255]）；反序={reversed_px:?}（期望描边[28,24,34,255]）"));
    }

    // 5) 受击闪白：flash=1 的精灵不透明像素变为纯白
    {
        let mut sc = Scene::new(50, 777, 640.0, 360.0);
        sc.update(0.0);
        for e in &mut sc.entities {
            e.flash = 1.0;
        }
        let (vf, _) = render_scene(&gpu, cfg640, &mut sc, BatchMode::Instanced, SortMode::Y, false)?;
        for e in &mut sc.entities {
            e.flash = 0.0;
        }
        let (vn, _) = render_scene(&gpu, cfg640, &mut sc, BatchMode::Instanced, SortMode::Y, false)?;
        let mut changed = 0u64;
        let mut white = 0u64;
        for (a, b) in vf.chunks_exact(4).zip(vn.chunks_exact(4)) {
            if a != b {
                changed += 1;
                if a[0] >= 250 && a[1] >= 250 && a[2] >= 250 {
                    white += 1;
                }
            }
        }
        add("hit-flash-white", changed > 1000 && changed == white, format!("flash=1 vs flash=0 变化像素={changed}，其中变为纯白(≥250)={white}"));
    }

    // 6) 光照 pass：夜晚环境色压暗 + 点光提亮；保存截图
    {
        let cfg_l = base_cfg(RenderMode::Rt, 640, 360, 2, true, 64);
        let mut sc = Scene::new(2000, SEED, 640.0, 360.0);
        for _ in 0..30 {
            sc.update(1.0 / 60.0);
        }
        let (_, out_lit) = render_scene(&gpu, cfg_l, &mut sc, BatchMode::Instanced, SortMode::Y, false)?;
        let mut sc_u = Scene::new(2000, SEED, 640.0, 360.0);
        for _ in 0..30 {
            sc_u.update(1.0 / 60.0);
        }
        let (_, out_unlit) = render_scene(&gpu, cfg640, &mut sc_u, BatchMode::Instanced, SortMode::Y, false)?;
        let lum = |b: &[u8]| -> f64 {
            let mut s = 0.0f64;
            for p in b.chunks_exact(4) {
                s += 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64;
            }
            s / (b.len() / 4) as f64
        };
        let l1 = lum(&out_lit);
        let l0 = lum(&out_unlit);
        let ratio = l1 / l0.max(1e-6);
        add("lighting-night-pass", ratio < 0.95 && ratio > 0.15, format!("平均亮度 无光照={l0:.1} → 64 点光夜晚={l1:.1}（比值 {ratio:.2}，期望 0.15–0.95）"));
        save_png(&out_dir.join("screenshot_lighting_1280x720.png"), 1280, 720, &out_lit)?;
    }

    let passed = tests.iter().filter(|t| t.1).count();
    let total = tests.len();
    let mut txt = String::new();
    txt.push_str(&format!("render-demo selftest: {passed}/{total} passed | gpu={} backend={:?}\n", gpu.info.name, gpu.info.backend));
    for (name, pass, detail) in &tests {
        txt.push_str(&format!("[{}] {} — {}\n", if *pass { "PASS" } else { "FAIL" }, name, detail));
    }
    std::fs::write(out_dir.join("selftest.txt"), &txt).map_err(|e| e.to_string())?;
    let json: Vec<serde_json::Value> = tests
        .iter()
        .map(|(n, p, d)| serde_json::json!({"name": n, "pass": p, "detail": d}))
        .collect();
    std::fs::write(out_dir.join("selftest.json"), serde_json::to_string_pretty(&json).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    println!("{passed}/{total} 通过；已写出 {}", out_dir.join("selftest.txt").display());
    if passed != total {
        return Err(format!("自测失败 {}/{}", total - passed, total));
    }
    Ok(())
}

fn cmd_window(_args: &[String], _flag: &dyn Fn(&str) -> Option<String>) -> Result<(), String> {
    Err("窗口模式未编译（见 README：使用 `--features window` 或运行 render-demo-window；无显示环境时用 bench/selftest/soft）".into())
}

// ------------------------------ 扩展验证（B5/B8/B9/B10/B11/B12） ------------------------------

fn cmd_ext(flag: &dyn Fn(&str) -> Option<String>, has: &dyn Fn(&str) -> bool) -> Result<(), String> {
    let out_path = PathBuf::from(flag("--out").unwrap_or_else(|| "results/render-ext.json".into()));
    let shot_dir = PathBuf::from(flag("--shot-dir").unwrap_or_else(|| "results/ext_shots".into()));
    let tag = flag("--tag").unwrap_or_else(|| "run".into());
    let quick = has("--quick");
    let frames: usize = flag("--frames").and_then(|s| s.parse().ok()).unwrap_or(if quick { 60 } else { 150 });
    let warmup: usize = flag("--warmup").and_then(|s| s.parse().ok()).unwrap_or(40);
    let try_secondary = !has("--skip-secondary");
    let gpu = init_gpu()?;
    let host = host_info(&gpu);
    let build = build_info();
    println!("=== render-demo 扩展验证（B5/B8/B9/B10/B11/B12）===");
    println!("host: CPU={} cores={} logical={} RAM={}GiB OS={}", host.cpu, host.cores, host.logical, host.ram_gib, host.os);
    println!("gpu: {} | backend={} type={} | TIMESTAMP_QUERY={}", host.gpu_name, host.backend, host.adapter_type, host.timestamp_query);
    println!("driver: {}", host.gpu_driver);
    println!("frames={frames} warmup={warmup} tag={tag} secondary={try_secondary}");
    println!();
    let report = ext_suite::run_ext_suite(&gpu, host, build, frames, warmup, &shot_dir, &tag, try_secondary)?;
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    std::fs::write(&out_path, serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    println!();
    println!("已写出 {}", out_path.display());
    Ok(())
}

fn cmd_ext_zoom(flag: &dyn Fn(&str) -> Option<String>, has: &dyn Fn(&str) -> bool) -> Result<(), String> {
    let out_path = PathBuf::from(flag("--out").unwrap_or_else(|| "results/render-ext-zoom.json".into()));
    let tag = flag("--tag").unwrap_or_else(|| "run".into());
    let quick = has("--quick");
    let frames: usize = flag("--frames").and_then(|s| s.parse().ok()).unwrap_or(if quick { 40 } else { 100 });
    let warmup: usize = flag("--warmup").and_then(|s| s.parse().ok()).unwrap_or(25);
    let gpu = init_gpu()?;
    let host = host_info(&gpu);
    println!("=== render-demo 缩放/相机阶梯（U24/M-10 补充）===");
    println!("gpu: {} | backend={} | frames={frames} warmup={warmup}", host.gpu_name, host.backend);
    let report = ext_suite::run_zoom_suite(&gpu, host, frames, warmup, &tag)?;
    let a = &report.anchor;
    println!("[anchor] 不吸附漂移 {:.6} 世界px | 吸附漂移 {:.3} 世界px = {:.3} 虚拟px | 整数档对齐={} | 相机更新 {:.3} µs/次", a.unsnapped_drift_world_px, a.snapped_drift_world_px, a.snapped_drift_screen_px, a.integer_zoom_alignment_ok, a.cpu_cam_update_us);
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    std::fs::write(&out_path, serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    println!("已写出 {}", out_path.display());
    Ok(())
}

fn cmd_ext_selftest(flag: &dyn Fn(&str) -> Option<String>) -> Result<(), String> {
    let out_dir = PathBuf::from(flag("--out-dir").unwrap_or_else(|| "results".into()));
    std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let gpu = init_gpu()?;
    println!("=== render-demo 扩展验证自测 === gpu={} backend={:?} ts={}", gpu.info.name, gpu.info.backend, gpu.has_timestamps);
    let tests = ext_suite::run_ext_selftest(&gpu, &out_dir)?;
    let passed = tests.iter().filter(|t| t.1).count();
    let total = tests.len();
    let mut txt = String::new();
    txt.push_str(&format!("render-demo ext-selftest: {passed}/{total} passed | gpu={} backend={:?}\n", gpu.info.name, gpu.info.backend));
    for (name, pass, detail) in &tests {
        txt.push_str(&format!("[{}] {} — {}\n", if *pass { "PASS" } else { "FAIL" }, name, detail));
    }
    std::fs::write(out_dir.join("ext_selftest.txt"), &txt).map_err(|e| e.to_string())?;
    let json: Vec<serde_json::Value> = tests.iter().map(|(n, p, d)| serde_json::json!({"name": n, "pass": p, "detail": d})).collect();
    std::fs::write(out_dir.join("ext_selftest.json"), serde_json::to_string_pretty(&json).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    println!("{passed}/{total} 通过；已写出 {}", out_dir.join("ext_selftest.txt").display());
    if passed != total {
        return Err(format!("扩展自测失败 {}/{}", total - passed, total));
    }
    Ok(())
}

fn cmd_tolerance(args: &[String], flag: &dyn Fn(&str) -> Option<String>) -> Result<(), String> {
    let pngs: Vec<&String> = args.iter().skip(1).filter(|a| a.ends_with(".png")).collect();
    if pngs.len() < 2 {
        return Err("用法: render-demo tolerance <a.png> <b.png> [--channel 2] [--ratio 0.005] [--mad 2] [--de 2] [--de-max 4] [--out report.json]".into());
    }
    let mut spec = tolerance::ToleranceSpec::default();
    if let Some(v) = flag("--channel").and_then(|s| s.parse::<u8>().ok()) {
        spec.channel_thr = v;
    }
    if let Some(v) = flag("--ratio").and_then(|s| s.parse::<f64>().ok()) {
        spec.ratio_thr = v;
    }
    if let Some(v) = flag("--mad").and_then(|s| s.parse::<f64>().ok()) {
        spec.mad_thr = v;
    }
    if let Some(v) = flag("--de").and_then(|s| s.parse::<f64>().ok()) {
        spec.de_thr = v;
    }
    if let Some(v) = flag("--de-max").and_then(|s| s.parse::<f64>().ok()) {
        spec.de_max_thr = v;
    }
    let rep = tolerance::compare_files(std::path::Path::new(pngs[0]), std::path::Path::new(pngs[1]), &spec)?;
    let js = serde_json::to_string_pretty(&rep).map_err(|e| e.to_string())?;
    println!("{js}");
    if let Some(out) = flag("--out") {
        std::fs::write(&out, &js).map_err(|e| e.to_string())?;
    }
    if !rep.pass {
        return Err(format!("容差比较 FAIL: {}", rep.verdict));
    }
    Ok(())
}

fn cmd_adapters() -> Result<(), String> {
    let adapters = ext::list_adapters();
    println!("wgpu 可见适配器（{} 个）:", adapters.len());
    for (i, a) in adapters.iter().enumerate() {
        println!("  [{i}] {} | backend={:?} type={:?} vendor={:#x} device={:#x} driver={} ({})", a.name, a.backend, a.device_type, a.vendor, a.device, a.driver, a.driver_info);
    }
    Ok(())
}
