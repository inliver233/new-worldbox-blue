//! 扩展验证套件（B5/B8/B9/B10/B11/B12）：基准编排、集显/软适配器尝试、跨 GPU 容差、自测。

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::atlas;
use crate::bench::{BuildInfo, HostInfo};
use crate::ext::*;
use crate::font;
use crate::renderer::{save_png, FramePlan, GpuCtx, RenderConfig, RenderMode, Renderer, Texel};
use crate::scene::{self, BatchMode, Scene, SortMode};
use crate::tolerance::{self, ToleranceSpec};

fn lum_mean(rgba: &[u8]) -> f64 {
    let mut s = 0.0f64;
    let n = rgba.len() / 4;
    for p in rgba.chunks_exact(4) {
        s += 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64;
    }
    s / n as f64
}

fn lum_region(rgba: &[u8], w: u32, x0: u32, y0: u32, x1: u32, y1: u32) -> f64 {
    let mut s = 0.0f64;
    let mut n = 0u64;
    for y in y0..y1.min(w) {
        for x in x0..x1 {
            let i = ((y * w + x) * 4) as usize;
            if i + 3 < rgba.len() {
                s += 0.2126 * rgba[i] as f64 + 0.7152 * rgba[i + 1] as f64 + 0.0722 * rgba[i + 2] as f64;
                n += 1;
            }
        }
    }
    s / n.max(1) as f64
}

fn changed_pixels(a: &[u8], b: &[u8]) -> (u64, u64) {
    let n = a.len() / 4;
    let mut c = 0u64;
    for i in 0..n {
        let o = i * 4;
        if a[o..o + 4] != b[o..o + 4] {
            c += 1;
        }
    }
    (c, n as u64)
}

// ---------------------------------------------------------------------------
// 基准套件
// ---------------------------------------------------------------------------

pub fn run_ext_suite(
    gpu: &GpuCtx,
    host: HostInfo,
    build: BuildInfo,
    frames: usize,
    warmup: usize,
    shot_dir: &Path,
    tag: &str,
    try_secondary: bool,
) -> Result<ExtReport, String> {
    std::fs::create_dir_all(shot_dir).map_err(|e| e.to_string())?;
    let base = ExtConfig::rt640();
    // 套件级预热：GPU 频率/驱动路径爬坡（避免第一项配置吃冷启动；结果丢弃）
    let _ = run_ext_bench(gpu, base, 20000, 300, 100, "warmup", SEED, "");
    let mut results: Vec<ExtResult> = Vec::new();
    let mut run = |cfg: ExtConfig, n: usize, name: &str, note: &str| -> Result<(), String> {
        let r = run_ext_bench(gpu, cfg, n, frames, warmup, name, SEED, note)?;
        println!(
            "[{:30}] N={:5} draws={:4} | CPU(upd/sort/build/ui/sub) P95={:5.3}/{:5.3}/{:5.3}/{:5.3}/{:5.3} | 串行 P50={:6.3} P95={:6.3} P99={:6.3} ms 1%low={:5.1} | GPU P95={:5.3} (scene {:5.3} light {:5.3} weather {:5.3} up {:5.3} ui {:5.3}) | pipe={:5.3} | 60fps={}/{}",
            r.name, r.n_sprites, r.draw_calls,
            r.cpu_update_ms.p95, r.cpu_sort_ms.p95, r.cpu_build_ms.p95, r.cpu_ui_ms.p95, r.cpu_submit_ms.p95,
            r.frame_serial_ms.p50, r.frame_serial_ms.p95, r.frame_serial_ms.p99, r.fps_1pct_low,
            r.gpu_total_ms.p95, r.gpu_scene_ms.p95, r.gpu_lighting_ms.p95, r.gpu_weather_ms.p95, r.gpu_upscale_ms.p95, r.gpu_ui_ms.p95,
            r.pipelined_wall_ms, r.ok_60fps_serial, r.ok_60fps_gpu
        );
        results.push(r);
        Ok(())
    };

    // --- B5：48 B 实例批次（20k/50k，单批 vs 4096 拆批，+ 风摆对照） ---
    let chunk = ExtConfig { chunk: BATCH_CAP, ..base };
    run(base, 20000, "b5-20k-1batch", "WbInstance 48B 单批 1 draw")?;
    run(chunk, 20000, "b5-20k-chunk4096", "WbInstance 48B 按 4096 单批上限拆批")?;
    run(base, 50000, "b5-50k-1batch", "WbInstance 48B 50k 单批")?;
    run(chunk, 50000, "b5-50k-chunk4096", "WbInstance 48B 50k 按 4096 拆批")?;
    run(ExtConfig { sway: true, ..base }, 20000, "b5-20k-1batch-sway", "B12 风摆顶点位移增量（vs b5-20k-1batch）")?;

    // --- B8：640×360 RT → 1280×720 完整场景（逐项叠加：仅场景 → +光照 → +天气 → +UI） ---
    let scene20 = ExtConfig { chunk: BATCH_CAP, sway: true, ..base };
    let light20 = ExtConfig { lighting: true, lights: 2, ..scene20 };
    let lw20 = ExtConfig { weather: true, dither: true, water: true, rain: true, ..light20 };
    let full20 = ExtConfig { ui: true, ui_labels: 120, ..lw20 };
    run(scene20, 20000, "b8-scene-only-20k", "仅场景（瓦片+48B 精灵+放大）")?;
    run(light20, 20000, "b8-scene-light-20k", "B11 +单 pass 法线光照（太阳+2 点光+环境）")?;
    run(lw20, 20000, "b8-scene-light-weather-20k", "B12 +天气/特效 pass（雨+雾+Bayer 抖动+水面扭曲）")?;
    run(full20, 20000, "b8-full-20k", "B8 完整场景（20k 精灵+3 层瓦片+光照+天气+UI 120 标签）")?;
    run(full20, 5000, "b8-full-5k", "B8 完整场景（5k 可见实体上限口径）")?;

    // --- B9：500 条文本/标签（位图字体 8/16 px 双档） ---
    let ui500 = ExtConfig { ui: true, ui_labels: 500, ui_two_tier: true, chunk: BATCH_CAP, ..base };
    run(ui500, 0, "b9-ui-500-labels", "500 条标签（位图字体 8/16px 双档；无世界精灵）")?;

    // --- B10：固定场景 PNG + 同适配器两次渲染逐像素一致 ---
    let full_cfg = full_cfg();
    let frame_a = render_fixed_scene(gpu, full_cfg, 5000, SEED, 0.5)?;
    let frame_b = render_fixed_scene(gpu, full_cfg, 5000, SEED, 0.5)?;
    let same = compare_frames(&frame_a, &frame_b, full_cfg.out_w, full_cfg.out_h)?;
    let full_png = shot_dir.join(format!("fullscene_{tag}.png"));
    save_png(&full_png, full_cfg.out_w, full_cfg.out_h, &frame_a)?;
    println!("[B10 固定场景] {} → {}（同适配器两次渲染逐像素一致: {}）", full_png.display(), same.verdict, same.exact_diff_pixels == 0);

    // --- 集显 / 软适配器（B8 + 跨 GPU 容差） ---
    let mut cross: Vec<CrossAdapter> = Vec::new();
    let mut adapters_seen: Vec<AdapterSummary> = Vec::new();
    let primary = adapter_summary(&gpu.info, gpu.has_timestamps);
    adapters_seen.push(primary.clone());
    // 分阶段固定帧（主适配器），用于定位跨适配器差异来源
    let stage_cfgs: Vec<(&str, ExtConfig)> = vec![
        ("scene-only", ExtConfig { chunk: BATCH_CAP, ..base }),
        ("lighting", ExtConfig { lighting: true, lights: 2, chunk: BATCH_CAP, ..base }),
        ("light+weather", ExtConfig { lighting: true, lights: 2, weather: true, dither: true, water: true, rain: true, chunk: BATCH_CAP, ..base }),
        ("full+ui", full_cfg),
    ];
    let mut primary_stage_frames: Vec<(&str, Vec<u8>)> = Vec::new();
    if try_secondary {
        for (stage, cfg) in &stage_cfgs {
            let f = render_fixed_scene(gpu, *cfg, 5000, SEED, 0.5)?;
            primary_stage_frames.push((stage, f));
        }
    }
    if try_secondary {
        // (1) 集显（IntegratedGpu） (2) 同 GPU 跨后端 DX12 (3) 软适配器（Cpu/WARP）
        let mut candidates: Vec<(Result<GpuCtx, String>, &str, usize)> = vec![
            (gpu_select(wgpu::DeviceType::IntegratedGpu), "igpu", frames.min(60).max(20)),
            (gpu_select_backend(wgpu::Backend::Dx12), "dx12", frames.min(80).max(20)),
            (gpu_select(wgpu::DeviceType::Cpu), "soft", frames.min(24).max(8)),
        ];
        for (res, kind, f_sec) in candidates.drain(..) {
            match res {
                Ok(g) => {
                    let sum = adapter_summary(&g.info, g.has_timestamps);
                    println!("[secondary:{kind}] {} | backend={} type={} | timestamps={}", sum.name, sum.backend, sum.device_type, sum.timestamps);
                    adapters_seen.push(sum.clone());
                    // B8 完整场景（20k）
                    match run_ext_bench(&g, full20, 20000, f_sec, (f_sec / 4).max(2), &format!("b8-full-20k-{kind}"), SEED, "B8 完整场景（非主适配器，诚实标注）") {
                        Ok(r) => {
                            println!(
                                "[{:30}] N={:5} draws={:4} | 串行 P50={:6.3} P95={:6.3} P99={:6.3} ms 1%low={:5.1} | GPU P95={:5.3} (ts={})",
                                r.name, r.n_sprites, r.draw_calls, r.frame_serial_ms.p50, r.frame_serial_ms.p95, r.frame_serial_ms.p99, r.fps_1pct_low, r.gpu_total_ms.p95, g.has_timestamps
                            );
                            results.push(r);
                        }
                        Err(e) => println!("[secondary:{kind}] B8 基准失败: {e}"),
                    }
                    // 跨适配器容差：固定场景
                    match render_fixed_scene(&g, full_cfg, 5000, SEED, 0.5) {
                        Ok(frame_s) => {
                            let sec_png = shot_dir.join(format!("fullscene_{kind}_{tag}.png"));
                            save_png(&sec_png, full_cfg.out_w, full_cfg.out_h, &frame_s)?;
                            let tol = tolerance::compare_rgba(&frame_a, &frame_s, full_cfg.out_w, full_cfg.out_h, &ToleranceSpec::default())?;
                            println!("[跨适配器容差 primary vs {kind}] {} | 超阈值像素 {:.4}% | maxCh {} | MAD {:.3} | meanΔE {:.2} maxΔE {:.2}", tol.verdict, tol.over_thr_ratio * 100.0, tol.max_channel_diff, tol.mad_rgb, tol.mean_de76, tol.max_de76);
                            // 分阶段比较（定位差异来源）
                            let mut stages: Vec<StageTolerance> = Vec::new();
                            for (stage, cfg) in &stage_cfgs {
                                if let Some((_, pf)) = primary_stage_frames.iter().find(|(s, _)| s == stage) {
                                    match render_fixed_scene(&g, *cfg, 5000, SEED, 0.5) {
                                        Ok(sf) => {
                                            let st = tolerance::compare_rgba(pf, &sf, cfg.out_w, cfg.out_h, &ToleranceSpec::default())?;
                                            println!("  [stage {stage:14}] overThr={:.4}% maxCh={} MAD={:.4} meanΔE={:.3} maxΔE={:.2}", st.over_thr_ratio * 100.0, st.max_channel_diff, st.mad_rgb, st.mean_de76, st.max_de76);
                                            stages.push(StageTolerance { stage: stage.to_string(), tolerance: st });
                                        }
                                        Err(e) => println!("  [stage {stage}] 渲染失败: {e}"),
                                    }
                                }
                            }
                            cross.push(CrossAdapter { secondary: sum, tolerance: tol, stages, png_primary: full_png.display().to_string(), png_secondary: sec_png.display().to_string() });
                        }
                        Err(e) => println!("[secondary:{kind}] 固定场景渲染失败: {e}"),
                    }
                }
                Err(e) => println!("[secondary:{kind}] 不可用: {e}"),
            }
        }
    }

    let notes = vec![
        "CPU 分段 = 主线程 Instant：update / sort（写键+16-bit 基数排序）/ build（WbInstance 48 B 构建 + write_buffer）/ ui（标签排版+构建+write_buffer）/ submit（encode+queue.submit）。".into(),
        "串行帧 = 每帧 submit 后 device.poll(wait) 的墙钟（含 GPU 执行与同步，无呈现/交换链）。".into(),
        "GPU 时间 = 连续批量提交（≤256 帧）用 TIMESTAMP_QUERY 测每个 pass 起止时间戳（scene/lighting/weather/upscale/ui），合计为各启用 pass 之和；流水线 = 批量提交墙钟/帧数。".into(),
        "WbInstance 布局：pos8+size8+uv16+palette[series,intensity,flash,layer]4+page2+flags2+key8 = 48 B（size_of==48 编译断言）。".into(),
        "WbInstance 着色器 palette.x（色系索引）为 stub（未接染色 LUT）；palette.y 为亮度乘子（255=1.0）；palette.z 为受击闪白。".into(),
        "B11 光照为单 pass：环境光 + 太阳方向光 + 2 点光，法线图由 albedo 的 alpha×亮度自动 Sobel 生成（RG8，与 10 §5.2 / M-03① 同思路），无阴影。".into(),
        "B12 天气/特效：雨丝/雾/水面扭曲/4×4 Bayer 抖动均在 1 个全屏 WGSL pass 内；时间来自显示时钟（帧序号×1/60 s），随机来自 hash(列/坐标)，不占模拟 RNG。".into(),
        "B9 字体为代码生成的 5×7 点阵（8×8 与 16×16 两档，合成单页 256×192 RGBA8 = 196,608 B = 0.1875 MiB，原创 CC0）；非 Fusion Pixel CJK 字体。".into(),
    ];

    Ok(ExtReport {
        title: "render-demo 扩展验证（B5 48B 实例 / B8 640×360 完整档 / B9 字体 UI / B10 截图容差 / B11 光照 / B12 特效）".into(),
        date: "2026-12-17".into(),
        tag: tag.to_string(),
        host,
        primary,
        adapters_seen,
        build,
        results,
        cross_adapter: cross,
        same_adapter_determinism: Some(same),
        fullscene_png: full_png.display().to_string(),
        notes,
    })
}

// ---------------------------------------------------------------------------
// 自测
// ---------------------------------------------------------------------------

pub fn run_ext_selftest(gpu: &GpuCtx, out_dir: &Path) -> Result<Vec<(String, bool, String)>, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let mut tests: Vec<(String, bool, String)> = Vec::new();
    let mut add = |name: &str, pass: bool, detail: String| {
        println!("[{}] {} — {}", if pass { "PASS" } else { "FAIL" }, name, detail);
        tests.push((name.to_string(), pass, detail));
    };

    // 1) 48 B 布局
    add(
        "wb48-layout-48b",
        std::mem::size_of::<WbInstance>() == 48
            && std::mem::offset_of!(WbInstance, pos) == 0
            && std::mem::offset_of!(WbInstance, size) == 8
            && std::mem::offset_of!(WbInstance, uv) == 16
            && std::mem::offset_of!(WbInstance, palette) == 32
            && std::mem::offset_of!(WbInstance, page) == 36
            && std::mem::offset_of!(WbInstance, flags) == 38
            && std::mem::offset_of!(WbInstance, key) == 40,
        format!(
            "size_of::<WbInstance>()={} offsets: pos={} size={} uv={} palette={} page={} flags={} key={}（编译期断言通过）",
            std::mem::size_of::<WbInstance>(),
            std::mem::offset_of!(WbInstance, pos),
            std::mem::offset_of!(WbInstance, size),
            std::mem::offset_of!(WbInstance, uv),
            std::mem::offset_of!(WbInstance, palette),
            std::mem::offset_of!(WbInstance, page),
            std::mem::offset_of!(WbInstance, flags),
            std::mem::offset_of!(WbInstance, key),
        ),
    );

    // 2) WbInstance 管线 vs 现有 48 B Instance 管线逐像素一致（300 精灵 + 3 层瓦片 + 2× 放大）
    {
        let cfg640 = RenderConfig { out_w: 1280, out_h: 720, vres_w: 640, vres_h: 360, mode: RenderMode::Rt, zoom: 2, lighting: false, light_count: 0 };
        let layers = scene::build_tile_layers(640, 360);
        let mut tiles: Vec<scene::Instance> = Vec::with_capacity(layers.ground.len() + layers.decor.len() + layers.overlay.len());
        tiles.extend_from_slice(&layers.ground);
        tiles.extend_from_slice(&layers.decor);
        tiles.extend_from_slice(&layers.overlay);
        let mut r = Renderer::new(gpu, cfg640, &tiles, layers.ground.len() as u32, layers.decor.len() as u32, layers.overlay.len() as u32);
        let mut sc = Scene::new(300, SEED, 640.0, 360.0);
        for _ in 0..30 {
            sc.update(1.0 / 60.0);
        }
        sc.fill_keys(SortMode::Y);
        sc.sort_radix();
        let mut sprites: Vec<scene::Instance> = Vec::with_capacity(300);
        sc.build_instances(BatchMode::Instanced, &mut sprites);
        r.upload_sprites(&sprites);
        let plan = FramePlan { sprite_count: sprites.len() as u32, use_pages: false, per_sprite: false, runs_len: 0 };
        let mut enc = r.device.create_command_encoder(&Default::default());
        r.encode_frame(&mut enc, &plan, &sc.runs, None);
        r.submit_and_wait(enc);
        let legacy = r.read_texture(Texel::Output, 1280, 720);
        let ext_proper = render_fixed_scene(gpu, ExtConfig::rt640(), 300, SEED, 0.5)?;
        let ext_legacyflip = render_fixed_scene_ex(gpu, ExtConfig::rt640(), 300, SEED, 0.5, true)?;
        let (chg_legacy, n) = changed_pixels(&legacy, &ext_legacyflip);
        let (chg_proper, _) = changed_pixels(&legacy, &ext_proper);
        let ok = chg_legacy == 0 && chg_proper > 0;
        add(
            "wb48-pixel-parity-vs-legacy",
            ok,
            format!("同一 300 精灵+瓦片场景：WbInstance 48B 管线（复现旧管线 flip=id&1）vs 旧 Instance 管线输出差异像素 = {chg_legacy} / {n}；正确 flags（flip=vx<0）与旧管线差异 = {chg_proper}（暴露旧管线 flags 字段未接线、着色器把 sort_key 低位当 flip 的缺陷）"),
        );
    }

    // 3) 4096 拆批 vs 单批逐像素一致（5000 精灵 → 2 批）
    {
        let a = render_fixed_scene(gpu, ExtConfig { chunk: 0, ..ExtConfig::rt640() }, 5000, SEED, 0.5)?;
        let b = render_fixed_scene(gpu, ExtConfig { chunk: BATCH_CAP, ..ExtConfig::rt640() }, 5000, SEED, 0.5)?;
        let (chg, n) = changed_pixels(&a, &b);
        add("wb48-chunk4096-parity", chg == 0, format!("5000 精灵：单批 1 draw vs 4096 拆批 2 draw 输出差异像素 = {chg} / {n}"));
    }

    // 4) 法线贴图 + 单 pass 光照
    {
        let tile_img = atlas::build_tile_atlas();
        let tile_norm = build_normal_map(&tile_img);
        let mut nonflat = 0u64;
        let total = (tile_img.w * tile_img.h) as u64;
        for p in tile_norm.chunks_exact(2) {
            if (p[0] as i32 - 128).abs() > 6 || (p[1] as i32 - 128).abs() > 6 {
                nonflat += 1;
            }
        }
        let cfg_base = ExtConfig { chunk: BATCH_CAP, ..ExtConfig::rt640() };
        let cfg_l2 = ExtConfig { lighting: true, lights: 2, ..cfg_base };
        let cfg_l0 = ExtConfig { lighting: true, lights: 0, ..cfg_base };
        let unlit = render_fixed_scene(gpu, cfg_base, 2000, SEED, 0.5)?;
        let lit2 = render_fixed_scene(gpu, cfg_l2, 2000, SEED, 0.5)?;
        let lit0 = render_fixed_scene(gpu, cfg_l0, 2000, SEED, 0.5)?;
        let (chg, n) = changed_pixels(&unlit, &lit2);
        let l_unlit = lum_mean(&unlit);
        let l_lit2 = lum_mean(&lit2);
        let ratio = l_lit2 / l_unlit.max(1e-6);
        // 点光 0 在虚拟 (160,110) → 输出 (320,220)；取半径 50 输出像素区域
        let reg2 = lum_region(&lit2, 1280, 270, 170, 370, 270);
        let reg0 = lum_region(&lit0, 1280, 270, 170, 370, 270);
        let reg_ratio = reg2 / reg0.max(1e-6);
        let ok = nonflat as f64 / total as f64 > 0.05 && (chg as f64 / n as f64) > 0.30 && ratio > 0.4 && ratio < 1.3 && reg_ratio > 1.05;
        let nonflat_pct = nonflat as f64 / total as f64 * 100.0;
        let chg_pct = chg as f64 / n as f64 * 100.0;
        add(
            "lighting-single-pass-normal",
            ok,
            format!("法线图非平坦像素 {nonflat_pct:.1}%（{nonflat}/{total}）；光照变化像素 {chg_pct:.1}%；平均亮度 无光照={l_unlit:.1} → 光照={l_lit2:.1}（比值 {ratio:.2}）；点光中心区亮度 0 光={reg0:.1} → 2 光={reg2:.1}（比值 {reg_ratio:.2}，期望 >1.05）"),
        );
        save_png(&out_dir.join("screenshot_pbr_lighting.png"), 1280, 720, &lit2)?;
    }

    // 5) B12 特效：天气/抖动/水面/雨/风摆 各自可测 + 确定性
    {
        let cfg_base = ExtConfig { lighting: true, lights: 2, chunk: BATCH_CAP, ..ExtConfig::rt640() };
        let base = render_fixed_scene(gpu, cfg_base, 2000, SEED, 0.5)?;
        let all_cfg = ExtConfig { weather: true, dither: true, water: true, rain: true, sway: true, ..cfg_base };
        let all = render_fixed_scene(gpu, all_cfg, 2000, SEED, 0.5)?;
        let all2 = render_fixed_scene(gpu, all_cfg, 2000, SEED, 0.5)?;
        let (chg_all, n) = changed_pixels(&base, &all);
        let (det, _) = changed_pixels(&all, &all2);
        let w_none = render_fixed_scene(gpu, ExtConfig { weather: true, ..cfg_base }, 2000, SEED, 0.5)?;
        let w_dither = render_fixed_scene(gpu, ExtConfig { weather: true, dither: true, ..cfg_base }, 2000, SEED, 0.5)?;
        let w_water = render_fixed_scene(gpu, ExtConfig { weather: true, water: true, ..cfg_base }, 2000, SEED, 0.5)?;
        let w_rain = render_fixed_scene(gpu, ExtConfig { weather: true, rain: true, ..cfg_base }, 2000, SEED, 0.5)?;
        let sway_cfg = ExtConfig { sway: true, ..cfg_base };
        let sway = render_fixed_scene(gpu, sway_cfg, 2000, SEED, 0.5)?;
        let (cd, _) = changed_pixels(&w_none, &w_dither);
        let (cw, _) = changed_pixels(&w_none, &w_water);
        let (cr, _) = changed_pixels(&w_none, &w_rain);
        let (cs, _) = changed_pixels(&base, &sway);
        let ok = (chg_all as f64 / n as f64) > 0.20 && det == 0 && cd > 1000 && cw > 1000 && cr > 1000 && cs > 100;
        let chg_all_pct = chg_all as f64 / n as f64 * 100.0;
        add(
            "fx-weather-dither-water-rain-sway",
            ok,
            format!("全特效 vs 基础变化 {chg_all_pct:.1}%；重复渲染差异 {det}；单独启用变化像素：Bayer 抖动={cd} 水面扭曲={cw} 雨丝/雾={cr} 风摆={cs}（均 >1000/100）"),
        );
        save_png(&out_dir.join("screenshot_weather_fx.png"), 1280, 720, &all)?;
    }

    // 6) B9 UI 500 标签：可见像素 + 确定性 + 字体图集
    {
        let ui_cfg = ExtConfig { ui: true, ui_labels: 500, ui_two_tier: true, chunk: BATCH_CAP, ..ExtConfig::rt640() };
        let ui_none_cfg = ExtConfig { ui: false, chunk: BATCH_CAP, ..ExtConfig::rt640() };
        let ui_frame = render_fixed_scene(gpu, ui_cfg, 0, SEED, 0.5)?;
        let ui_frame2 = render_fixed_scene(gpu, ui_cfg, 0, SEED, 0.5)?;
        let bg = render_fixed_scene(gpu, ui_none_cfg, 0, SEED, 0.5)?;
        let (chg, n) = changed_pixels(&bg, &ui_frame);
        let (det, _) = changed_pixels(&ui_frame, &ui_frame2);
        let fa = font::build_font_atlas();
        let fb = font::build_font_atlas();
        let atlas_bytes = fa.bytes() as u64;
        let ok = (chg as f64 / n as f64) > 0.02 && det == 0 && fa.px == fb.px && atlas_bytes == 196_608;
        let ui_pct = chg as f64 / n as f64 * 100.0;
        add(
            "ui-bitmap-font-500-labels",
            ok,
            format!("500 标签 UI 覆盖像素 {chg} / {n}（{ui_pct:.2}%）；重复渲染差异 {det}；字体图集 {}×{} = {atlas_bytes} B（{:.3} MiB，1 页，2 字号档 8/16 px，确定性={}）", fa.w, fa.h, atlas_bytes as f64 / 1048576.0, fa.px == fb.px),
        );
        save_png(&out_dir.join("screenshot_ui_500.png"), 1280, 720, &ui_frame)?;
    }

    // 7) 完整场景确定性 + 容差比较器自测
    {
        let cfg = full_cfg();
        let a = render_fixed_scene(gpu, cfg, 2000, SEED, 0.5)?;
        let b = render_fixed_scene(gpu, cfg, 2000, SEED, 0.5)?;
        let spec = ToleranceSpec::default();
        let rep_same = tolerance::compare_rgba(&a, &b, 1280, 720, &spec)?;
        save_png(&out_dir.join("screenshot_fullscene.png"), 1280, 720, &a)?;
        add("fullscene-determinism-twice", rep_same.exact_diff_pixels == 0 && rep_same.pass, format!("完整场景（光照+天气+抖动+水面+雨+UI 120 标签+2000 精灵）两次渲染：{}", rep_same.verdict));

        // 容差比较器合成扰动验证
        let (w, h) = (1280u32, 720u32);
        let p1 = tolerance::perturb(&a, w, h, 1, 1, 0);
        let p2 = tolerance::perturb(&a, w, h, 2, 1, 0);
        let p3all = tolerance::perturb(&a, w, h, 3, 1, 0);
        let p3sparse = tolerance::perturb(&a, w, h, 3, 500, 0); // 0.2% 像素
        let p3dense = tolerance::perturb(&a, w, h, 3, 100, 0); // 1% 像素
        let alpha = tolerance::perturb(&a, w, h, 0, 1, -99);
        let r_same = tolerance::compare_rgba(&a, &a, w, h, &spec)?;
        let r_p1 = tolerance::compare_rgba(&a, &p1, w, h, &spec)?;
        let r_p2 = tolerance::compare_rgba(&a, &p2, w, h, &spec)?;
        let r_p3all = tolerance::compare_rgba(&a, &p3all, w, h, &spec)?;
        let r_sparse = tolerance::compare_rgba(&a, &p3sparse, w, h, &spec)?;
        let r_dense = tolerance::compare_rgba(&a, &p3dense, w, h, &spec)?;
        let r_alpha = tolerance::compare_rgba(&a, &alpha, w, h, &spec)?;
        let ok = r_same.pass && r_p1.pass && r_p2.pass && !r_p3all.pass && r_sparse.pass && !r_dense.pass && r_alpha.pass && r_alpha.exact_diff_pixels == 0;
        add(
            "tolerance-comparator-selftest",
            ok,
            format!(
                "same={} | +1={} | +2={} | +3all={} | 0.2%像素+3={} (maxCh={}, overThr={:.3}%, MAD={:.3}, maxΔE={:.2}) | 1%像素+3={} | alpha-only={} (exact diff={})",
                r_same.pass, r_p1.pass, r_p2.pass, r_p3all.pass, r_sparse.pass, r_sparse.max_channel_diff, r_sparse.over_thr_ratio * 100.0, r_sparse.mad_rgb, r_sparse.max_de76, r_dense.pass, r_alpha.pass, r_alpha.exact_diff_pixels
            ),
        );
    }

    // 8) U24/M-10：缩放锚点保持 + 整数缩放像素对齐
    {
        let ar = anchor_report();
        let ok = ar.unsnapped_drift_world_px < 1e-3 && ar.snapped_drift_screen_px <= 1.5 && ar.integer_zoom_alignment_ok;
        add(
            "zoom-anchor-and-integer-alignment",
            ok,
            format!(
                "锚点(412.3,198.7) 1×→各档：不吸附漂移 {:.6} 世界像素；吸附(1/zoom) 漂移 {:.3} 世界像素 = {:.3} 虚拟像素（每轴 ≤1.0、欧氏 ≤√2≈1.414）；整数档 1/2/3/4/6/8 世界像素→虚拟像素严格整数对齐={}；相机更新 {:.3} µs/次",
                ar.unsnapped_drift_world_px, ar.snapped_drift_world_px, ar.snapped_drift_screen_px, ar.integer_zoom_alignment_ok, ar.cpu_cam_update_us
            ),
        );
    }

    Ok(tests)
}

// ---------------------------------------------------------------------------
// U24/M-10 缩放/相机基准（补充）
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AnchorReport {
    pub unsnapped_drift_world_px: f64,
    pub unsnapped_drift_screen_px: f64,
    pub snapped_drift_world_px: f64,
    pub snapped_drift_screen_px: f64,
    pub integer_zoom_alignment_ok: bool,
    pub integer_zoom_world_origin_screen: Vec<f32>,
    pub cpu_cam_update_us: f64,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ZoomReport {
    pub title: String,
    pub date: String,
    pub tag: String,
    pub host: HostInfo,
    pub results: Vec<ZoomResult>,
    pub anchor: AnchorReport,
    pub notes: Vec<String>,
}

pub const ZOOM_LADDER: [f32; 10] = [0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0];

pub fn anchor_report() -> AnchorReport {
    let cam0 = [100.3f32, 50.7];
    let anchor = [412.3f32, 198.7];
    let z0 = 1.0f32;
    let w0 = screen_to_world(anchor, cam0, z0);
    let mut uns_w = 0.0f64;
    let mut snap_w = 0.0f64;
    let mut snap_s = 0.0f64;
    for &z in &ZOOM_LADDER {
        let c = zoom_about_anchor(cam0, anchor, z0, z, false);
        let w = screen_to_world(anchor, c, z);
        let dw = (((w[0] - w0[0]).powi(2) + (w[1] - w0[1]).powi(2)) as f64).sqrt();
        uns_w = uns_w.max(dw);
        let cs = zoom_about_anchor(cam0, anchor, z0, z, true);
        let ws = screen_to_world(anchor, cs, z);
        let dws = (((ws[0] - w0[0]).powi(2) + (ws[1] - w0[1]).powi(2)) as f64).sqrt();
        snap_w = snap_w.max(dws);
        snap_s = snap_s.max(dws * z as f64);
    }
    let mut align_ok = true;
    let mut origins = Vec::new();
    for &z in &[1.0f32, 2.0, 3.0, 4.0, 6.0, 8.0] {
        let cam = snap_cam(cam_for_center([2048.0, 2048.0], 640.0, 360.0, z), z);
        let p = world_to_screen([1000.0, 700.0], cam, z);
        let o = world_to_screen([0.0, 0.0], cam, z);
        origins.push(o[0]);
        if (p[0].fract()).abs() > 1e-3 || (p[1].fract()).abs() > 1e-3 {
            align_ok = false;
        }
    }
    // 相机更新 CPU 开销：100k 次「居中 + 吸附 + 锚点缩放」
    let iters = 100_000u32;
    let t0 = std::time::Instant::now();
    let mut acc = 0.0f32;
    for i in 0..iters {
        let z = ZOOM_LADDER[(i as usize) % ZOOM_LADDER.len()];
        let c = cam_for_center([2048.0, 2048.0], 640.0, 360.0, z);
        let c2 = zoom_about_anchor(c, [412.3, 198.7], z, ZOOM_LADDER[((i as usize) + 1) % ZOOM_LADDER.len()], true);
        acc += c2[0] + c2[1];
    }
    let el = t0.elapsed().as_secs_f64() * 1e6 / iters as f64;
    std::hint::black_box(acc);
    AnchorReport {
        unsnapped_drift_world_px: uns_w,
        unsnapped_drift_screen_px: uns_w * 8.0,
        snapped_drift_world_px: snap_w,
        snapped_drift_screen_px: snap_s,
        integer_zoom_alignment_ok: align_ok,
        integer_zoom_world_origin_screen: origins,
        cpu_cam_update_us: el,
        notes: vec![
            "锚点保持：world = cam + screen/zoom；缩放后 cam' = world - screen/zoom'（不吸附误差为浮点舍入级）。".into(),
            "像素完美模式：cam 吸附到 1/zoom 虚拟像素格（(cam*zoom).floor()/zoom），每轴锚点漂移 ≤1 虚拟像素、欧氏 ≤√2≈1.414 虚拟像素（世界像素 ≤1/zoom）。".into(),
            "整数缩放档（1/2/3/4/6/8）：世界像素边严格落在虚拟像素边界；非整数档（0.25/0.5/0.75/1.5）最近邻重采样导致纹素宽窄交替（1/2 px），不渗色但非均匀。".into(),
        ],
    }
}

pub fn run_zoom_suite(gpu: &GpuCtx, host: HostInfo, frames: usize, warmup: usize, tag: &str) -> Result<ZoomReport, String> {
    let mut results = Vec::new();
    for native in [false, true] {
        for &z in &ZOOM_LADDER {
            let mode = if native { "native1280" } else { "rt640x2" };
            let name = format!("zoom-{mode}-x{:.2}", z);
            let r = run_zoom_bench(gpu, native, z, 20000, frames, warmup, &name, SEED)?;
            println!(
                "[{:24}] vis sprites={:5} tiles={:5} (g{:5}/d{:4}/o{:4}) tris={:6} draws={:3} | CPU(upd/sort/cull/sub) P95={:5.3}/{:5.3}/{:5.3}/{:5.3} | 串行 P50={:6.3} P95={:6.3} P99={:6.3} 1%low={:5.1} | GPU P95={:5.3} (scene {:5.3} up {:5.3})",
                r.name, r.visible_sprites, r.visible_tiles, r.visible_ground, r.visible_decor, r.visible_overlay, r.triangles, r.draw_calls,
                r.cpu_update_ms.p95, r.cpu_sort_ms.p95, r.cpu_cull_ms.p95, r.cpu_submit_ms.p95,
                r.frame_serial_ms.p50, r.frame_serial_ms.p95, r.frame_serial_ms.p99, r.fps_1pct_low,
                r.gpu_total_ms.p95, r.gpu_scene_ms.p95, r.gpu_upscale_ms.p95
            );
            results.push(r);
        }
    }
    Ok(ZoomReport {
        title: "render-demo 缩放/相机阶梯（U24/M-10 补充：0.25×–8×，640×360 RT vs 1280×720 native，4096² 世界像素/256² 格，20k 精灵）".into(),
        date: "2026-12-17".into(),
        tag: tag.to_string(),
        host,
        results,
        anchor: anchor_report(),
        notes: vec![
            "世界：4096×4096 世界像素 = 256×256 格（16 px/格），全图瓦片 3 层（地面 65,536 + 装饰 ~16,384 + 覆盖 ~6,554 = 88,474 实例）预生成，逐帧按相机 AABB 线性剔除；20k 精灵分布全图，逐帧 update+Y 基数排序后按 AABB 剔除再构建实例。".into(),
            "rt640x2：640×360 RT + 最近邻 2× → 1280×720（world_scale=zoom）；native1280：直接 1280×720（world_scale=zoom*2，无 upscale pass）。".into(),
            "相机：cam = center - vp/2/zoom，吸附到 1/zoom 虚拟像素格；可见世界宽=640/zoom 世界像素=40/zoom 格。".into(),
            "剔除为朴素线性扫描（未做 32×32 块索引/可见集缓存）；生产应改块级 AABB 索引，见 README 扩展节 ③。".into(),
        ],
    })
}
