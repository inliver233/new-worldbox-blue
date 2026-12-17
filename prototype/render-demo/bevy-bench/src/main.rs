//! bevy-bench：Bevy 0.20.1 内置 `Sprite` 渲染对照基准（对应原型 B4）。
//! 1280×720 窗口（无 vsync，PresentMode::AutoNoVsync），相机 scale=0.5（1 虚拟像素 = 2 屏幕像素），
//! 场景 = 瓦片层（约 1180 个 sprite）+ N 个 16×24 行走精灵（单页 4 帧图集），每帧按脚点 y 排序写回 Transform.z。
//! 用法：bevy-bench --sprites 20000 --frames 600 --warmup 120 --out results/bevy_20000.json

use std::time::Instant;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::view::Msaa;
use bevy::diagnostic::LogDiagnosticsPlugin;
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use bevy::window::{PresentMode, WindowResolution};

const ENT_W: u32 = 16;
const ENT_H: u32 = 24;
const ENT_FRAMES: u32 = 4;
const ENT_KINDS: u32 = 8;
const TILE: u32 = 16;

#[derive(Resource)]
struct BenchCfg {
    n: usize,
    frames: usize,
    warmup: usize,
    out: String,
}

struct Ent {
    entity: Entity,
    x: f32,
    y: f32, // 脚点 y（排序键）
    vx: f32,
    phase: f32,
    kind: u8,
}

#[derive(Resource)]
struct Sim {
    ents: Vec<Ent>,
    order: Vec<u32>,
}

#[derive(Resource, Default)]
struct Timing {
    last: Option<Instant>,
    first: Option<Instant>,
    last_main: f64,
    frame_idx: usize,
    deltas: Vec<f64>,
    sys_ms: Vec<f64>,
    sort_ms: Vec<f64>,
    main_ms: Vec<f64>,
    rest_ms: Vec<f64>,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| -> Option<String> { args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned()) };
    let n: usize = flag("--sprites").and_then(|s| s.parse().ok()).unwrap_or(20000);
    let frames: usize = flag("--frames").and_then(|s| s.parse().ok()).unwrap_or(600);
    let warmup: usize = flag("--warmup").and_then(|s| s.parse().ok()).unwrap_or(120);
    let out = flag("--out").unwrap_or_else(|| format!("results/bevy_{n}.json"));
    println!("bevy-bench: sprites={n} frames={frames} warmup={warmup} out={out}");
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: format!("bevy-bench — {n} sprites (Bevy 0.20.1 built-in Sprite)"),
                        resolution: WindowResolution::new(1280, 720).with_scale_factor_override(1.0),
                        present_mode: PresentMode::AutoNoVsync,
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .add_plugins((RenderDiagnosticsPlugin, LogDiagnosticsPlugin::default()))
        .insert_resource(BenchCfg { n, frames, warmup, out })
        .insert_resource(Timing::default())
        .add_systems(Startup, setup)
        .add_systems(First, mark_first)
        .add_systems(Update, update_sim)
        .add_systems(Last, measure)
        .run();
}

#[inline]
fn hash2(x: u32, y: u32, seed: u32) -> u32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

fn make_tile_atlas() -> Vec<u8> {
    // 1024×1024，64×64 格 × 16×16：0..15 草、16..31 土、32..47 水、48..63 沙、64..79 装饰
    let mut px = vec![0u8; 1024 * 1024 * 4];
    let mut set = |x: u32, y: u32, c: [u8; 4]| {
        let i = ((y * 1024 + x) * 4) as usize;
        px[i..i + 4].copy_from_slice(&c);
    };
    for t in 0..(64 * 64u32) {
        let ox = (t % 64) * TILE;
        let oy = (t / 64) * TILE;
        let fam = t / 16 % 5;
        let var = t % 16;
        match fam {
            0 | 1 | 3 => {
                let base: [u8; 3] = match fam {
                    0 => [74, 124, 58],
                    1 => [132, 100, 66],
                    _ => [206, 184, 122],
                };
                for y in 0..16 {
                    for x in 0..16 {
                        let h = hash2(x, y, t ^ 0xA1);
                        let d = (h % 19) as i32 - 9;
                        set(ox + x, oy + y, [(base[0] as i32 + d).clamp(0, 255) as u8, (base[1] as i32 + d).clamp(0, 255) as u8, (base[2] as i32 + d).clamp(0, 255) as u8, 255]);
                    }
                }
            }
            2 => {
                for y in 0..16 {
                    for x in 0..16 {
                        let h = hash2(x, y, t ^ 0xC3);
                        let d = (h % 11) as i32 - 5;
                        let wave = (y == 4 + var % 4) && ((x + var) % 6) < 3;
                        let c = if wave { [84, 140, 198, 255] } else { [(42 + d).clamp(0, 255) as u8, (96 + d).clamp(0, 255) as u8, (156 + d).clamp(0, 255) as u8, 255] };
                        set(ox + x, oy + y, c);
                    }
                }
            }
            _ => {
                // 装饰：透明底 + 花/石/草簇
                if var % 3 == 0 {
                    let petal = match var % 4 { 0 => [242, 204, 64, 255], 1 => [226, 96, 96, 255], 2 => [176, 120, 224, 255], _ => [240, 240, 240, 255] };
                    for yy in 8..14 {
                        set(ox + 7, oy + yy, [58, 110, 50, 255]);
                    }
                    for yy in 4..9 {
                        for xx in 5..10 {
                            set(ox + xx, oy + yy, petal);
                        }
                    }
                } else if var % 3 == 1 {
                    for yy in 7..13 {
                        for xx in 4..12 {
                            set(ox + xx, oy + yy, [128, 130, 136, 255]);
                        }
                    }
                } else {
                    for k in 0..5 {
                        let h = hash2(k, var, t);
                        let x = 3 + (h % 9);
                        let top = 6 + ((h >> 6) % 4);
                        for yy in top..15 {
                            set(ox + x, oy + yy, [62, 116, 54, 255]);
                        }
                    }
                }
            }
        }
    }
    px
}

fn make_entity_atlas() -> Vec<u8> {
    // 64×192：4 列（帧）× 8 行（物种），每格 16×24
    let (w, h) = (64u32, 192u32);
    let mut px = vec![0u8; (w * h * 4) as usize];
    let kinds: [[[u8; 3]; 3]; 8] = [
        [[60, 90, 180], [92, 60, 40], [70, 70, 90]],
        [[190, 70, 60], [30, 28, 34], [80, 60, 50]],
        [[70, 140, 80], [220, 196, 90], [60, 84, 60]],
        [[130, 80, 170], [160, 160, 168], [70, 60, 90]],
        [[210, 180, 70], [110, 70, 40], [90, 76, 50]],
        [[60, 150, 150], [36, 34, 40], [50, 70, 80]],
        [[210, 120, 50], [70, 46, 34], [84, 60, 46]],
        [[196, 196, 208], [170, 70, 50], [80, 80, 100]],
    ];
    let skin = [232u8, 188, 148, 255];
    let outline = [28u8, 24, 34, 255];
    let shoe = [44u8, 36, 34, 255];
    let mut set = |x: u32, y: u32, c: [u8; 4]| {
        if x < w && y < h {
            let i = ((y * w + x) * 4) as usize;
            px[i..i + 4].copy_from_slice(&c);
        }
    };
    for kind in 0..8u32 {
        let p = kinds[kind as usize];
        let tunic = [p[0][0], p[0][1], p[0][2], 255];
        let hair = [p[1][0], p[1][1], p[1][2], 255];
        let pants = [p[2][0], p[2][1], p[2][2], 255];
        for frame in 0..4u32 {
            let ox = frame * 16;
            let oy = kind * 24;
            let bob: i32 = if frame % 2 == 1 { -1 } else { 0 };
            let rect = |set: &mut dyn FnMut(u32, u32, [u8; 4]), x: i32, y: i32, rw: i32, rh: i32, c: [u8; 4]| {
                for yy in y..y + rh {
                    for xx in x..x + rw {
                        if xx >= 0 && yy >= 0 {
                            set(ox + xx as u32, oy + yy as u32, c);
                        }
                    }
                }
            };
            // 腿
            let leg_x: [i32; 2] = match frame % 4 {
                0 | 2 => [5, 9],
                1 => [4, 10],
                _ => [10, 4],
            };
            for lx in leg_x {
                rect(&mut set, lx - 1, 15, 4, 7, outline);
                rect(&mut set, lx, 16, 2, 6, pants);
                rect(&mut set, lx, 21, 2, 1, shoe);
            }
            // 身体
            rect(&mut set, 3, 9 + bob - 1, 10, 9, outline);
            rect(&mut set, 4, 9 + bob, 8, 7, tunic);
            // 手臂
            rect(&mut set, 3, 10 + bob, 1, 3, skin);
            rect(&mut set, 12, 10 + bob, 1, 3, skin);
            // 头
            let hy = 2 + bob;
            rect(&mut set, 4, hy, 8, 8, outline);
            rect(&mut set, 5, hy + 1, 6, 6, skin);
            rect(&mut set, 5, hy + 1, 6, 2, hair);
            set(ox + 6, oy + (hy + 4) as u32, outline);
            set(ox + 9, oy + (hy + 4) as u32, outline);
        }
    }
    px
}

fn setup(
    mut commands: Commands,
    cfg: Res<BenchCfg>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    // 相机：scale=0.5 → 1 世界单位 = 2 屏幕像素（等价 640×360 虚拟分辨率 ×2）
    // 像素画必须关闭 MSAA（Bevy 0.20 的 Msaa 默认 Sample4；不关会 4× 填充 + 每帧 resolve）
    commands.spawn((
        Camera2d,
        Msaa::Off,
        Projection::Orthographic(OrthographicProjection { scale: 0.5, ..OrthographicProjection::default_2d() }),
    ));

    let tile_img = Image::new(
        Extent3d { width: 1024, height: 1024, depth_or_array_layers: 1 },
        TextureDimension::D2,
        make_tile_atlas(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    let tile_handle = images.add(tile_img);
    let tile_layout = layouts.add(TextureAtlasLayout::from_grid(UVec2::splat(TILE), 64, 64, None, None));

    let ent_img = Image::new(
        Extent3d { width: 64, height: 192, depth_or_array_layers: 1 },
        TextureDimension::D2,
        make_entity_atlas(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    let ent_handle = images.add(ent_img);
    let ent_layout = layouts.add(TextureAtlasLayout::from_grid(UVec2::new(ENT_W, ENT_H), ENT_FRAMES, ENT_KINDS, None, None));

    // 瓦片层：地面 41×23 + 装饰约 25%（z = -10，先于实体绘制）
    let (cols, rows) = (41u32, 23u32);
    let mut tile_n = 0u32;
    for ty in 0..rows {
        for tx in 0..cols {
            let region = hash2(tx / 4, ty / 4, 7) % 100;
            let fam = if region < 16 { 2 } else if region < 26 { 3 } else if region < 38 { 1 } else { 0 };
            let idx = fam * 16 + hash2(tx, ty, 11) % 16;
            commands.spawn((
                Sprite { image: tile_handle.clone(), texture_atlas: Some(TextureAtlas { layout: tile_layout.clone(), index: idx as usize }), ..default() },
                Transform::from_xyz(tx as f32 * 16.0 + 8.0 - 320.0, 180.0 - (ty as f32 * 16.0 + 8.0), -10.0),
            ));
            tile_n += 1;
            if hash2(tx, ty, 23) % 4 == 0 {
                let didx = 64 + hash2(tx, ty, 29) % 16;
                commands.spawn((
                    Sprite { image: tile_handle.clone(), texture_atlas: Some(TextureAtlas { layout: tile_layout.clone(), index: didx as usize }), ..default() },
                    Transform::from_xyz(tx as f32 * 16.0 + 8.0 - 320.0, 180.0 - (ty as f32 * 16.0 + 8.0), -9.9),
                ));
                tile_n += 1;
            }
        }
    }

    // 实体：网格 + 抖动
    let n = cfg.n;
    let mut rng: u64 = 0x5EED_1234_9E37_79B9;
    let mut next = move || -> u64 {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };
    let usable_w = 640.0 - 16.0;
    let usable_h = 360.0 - 28.0;
    let gcols = ((n as f32 * usable_w / usable_h).sqrt().ceil() as usize).max(1);
    let grows = n.div_ceil(gcols).max(1);
    let sx = usable_w / gcols as f32;
    let sy = usable_h / grows as f32;
    let mut ents = Vec::with_capacity(n);
    for i in 0..n {
        let col = i % gcols;
        let row = i / gcols;
        let jx = ((next() >> 40) as f32 / (1u32 << 24) as f32 - 0.5) * 0.76 * sx;
        let jy = ((next() >> 40) as f32 / (1u32 << 24) as f32 - 0.5) * 0.76 * sy;
        let x = (8.0 + (col as f32 + 0.5) * sx + jx).clamp(8.0, 632.0);
        let y = (24.0 + (row as f32 + 0.5) * sy + jy).clamp(24.0, 356.0);
        let speed = 8.0 + ((next() >> 40) as f32 / (1u32 << 24) as f32) * 8.0;
        let dir = if next() & 1 == 0 { 1.0 } else { -1.0 };
        let kind = (next() % ENT_KINDS as u64) as u8;
        let phase = ((next() >> 40) as f32 / (1u32 << 24) as f32) * 4.0;
        let entity = commands
            .spawn((
                Sprite {
                    image: ent_handle.clone(),
                    texture_atlas: Some(TextureAtlas { layout: ent_layout.clone(), index: kind as usize * 4 }),
                    ..default()
                },
                Transform::from_xyz(x - 320.0, 192.0 - y, -1.0),
            ))
            .id();
        ents.push(Ent { entity, x, y, vx: dir * speed, phase, kind });
    }
    println!("setup: tile sprites = {tile_n}, entity sprites = {n}, total = {}", tile_n as usize + n);
    commands.insert_resource(Sim { order: (0..n as u32).collect(), ents });
}

fn update_sim(time: Res<Time>, mut sim: ResMut<Sim>, mut q: Query<(&mut Transform, &mut Sprite)>) {
    let t0 = Instant::now();
    let dt = time.delta_secs();
    let sim = &mut *sim;
    for e in &mut sim.ents {
        e.x += e.vx * dt;
        if e.x < 8.0 {
            e.x = 8.0;
            e.vx = e.vx.abs();
        } else if e.x > 632.0 {
            e.x = 632.0;
            e.vx = -e.vx.abs();
        }
        e.phase += dt * 6.0;
        if e.phase >= 4.0 {
            e.phase -= 4.0;
        }
    }
    let t1 = Instant::now();
    // 按脚点 y 排序（稳定：y 相同按 id）
    let ents = &sim.ents;
    sim.order.sort_unstable_by(|&a, &b| {
        let ea = &ents[a as usize];
        let eb = &ents[b as usize];
        ea.y.total_cmp(&eb.y).then(a.cmp(&b))
    });
    let t2 = Instant::now();
    // 写回：位置 + z（名次映射到受限 z 带，蓝图 RD-04）+ 帧索引
    for (rank, &i) in sim.order.iter().enumerate() {
        let e = &ents[i as usize];
        if let Ok((mut tr, mut sp)) = q.get_mut(e.entity) {
            tr.translation.x = e.x - 320.0;
            tr.translation.z = -1.0 + rank as f32 * 1e-4;
            if let Some(atlas) = &mut sp.texture_atlas {
                let idx = e.kind as usize * 4 + (e.phase as usize % 4);
                if atlas.index != idx {
                    atlas.index = idx;
                }
            }
        }
    }
    let t3 = Instant::now();
    let _ = (t1, t2);
    // 系统耗时暂存在一个线程局部静态里，由 measure 取出（避免再加资源）
    SYS_MS.with(|c| *c.borrow_mut() = ((t1 - t0).as_secs_f64() * 1000.0, (t2 - t1).as_secs_f64() * 1000.0, (t3 - t2).as_secs_f64() * 1000.0));
}

thread_local! {
    static SYS_MS: std::cell::RefCell<(f64, f64, f64)> = const { std::cell::RefCell::new((0.0, 0.0, 0.0)) };
}

fn stat(v: &[f64]) -> (f64, f64, f64, f64, f64) {
    if v.is_empty() {
        return (0.0, 0.0, 0.0, 0.0, 0.0);
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = s.len();
    let pct = |q: f64| -> f64 {
        let k = ((q / 100.0) * n as f64).ceil() as usize;
        s[(k.max(1) - 1).min(n - 1)]
    };
    (s.iter().sum::<f64>() / n as f64, pct(50.0), pct(95.0), pct(99.0), *s.last().unwrap())
}

fn mark_first(mut timing: ResMut<Timing>) {
    timing.first = Some(Instant::now());
}

fn measure(mut timing: ResMut<Timing>, cfg: Res<BenchCfg>, window: Single<&Window>) {
    let now = Instant::now();
    let main = timing.first.map(|f| (now - f).as_secs_f64() * 1000.0).unwrap_or(0.0);
    if timing.frame_idx == cfg.warmup / 2 {
        println!("window: physical={}x{} scale_factor={} present_mode={:?}", window.physical_width(), window.physical_height(), window.scale_factor(), window.present_mode);
    }
    if let Some(last) = timing.last {
        let d = (now - last).as_secs_f64() * 1000.0;
        if timing.frame_idx > cfg.warmup {
            timing.deltas.push(d);
            let (a, b, c) = SYS_MS.with(|c| *c.borrow());
            timing.sys_ms.push(a + b + c);
            timing.sort_ms.push(b);
            timing.main_ms.push(main);
            let rest = d - timing.last_main;
            timing.rest_ms.push(rest);
        }
    }
    timing.last = Some(now);
    timing.last_main = main;
    timing.frame_idx += 1;
    let total = cfg.warmup + cfg.frames + 1;
    if timing.frame_idx >= total {
        let (mean, p50, p95, p99, max) = stat(&timing.deltas);
        let (smean, s50, s95, s99, _smax) = stat(&timing.sys_ms);
        let (_, q50, q95, q99, _) = stat(&timing.sort_ms);
        let (mm, mp50, mp95, _, _) = stat(&timing.main_ms);
        let (rm, rp50, rp95, _, _) = stat(&timing.rest_ms);
        let fps_p50 = 1000.0 / p50.max(1e-6);
        let fps_1low = 1000.0 / p99.max(1e-6);
        let json = format!(
            "{{\n  \"engine\": \"bevy 0.20.1 (built-in Sprite)\",\n  \"sprites\": {},\n  \"frames\": {},\n  \"warmup\": {},\n  \"present_mode\": \"AutoNoVsync\",\n  \"window\": \"1280x720\",\n  \"camera_scale\": 0.5,\n  \"msaa\": \"Off\",\n  \"frame_ms\": {{\"mean\": {:.4}, \"p50\": {:.4}, \"p95\": {:.4}, \"p99\": {:.4}, \"max\": {:.4}}},\n  \"fps_p50\": {:.2},\n  \"fps_1pct_low\": {:.2},\n  \"sim_system_ms\": {{\"mean\": {:.4}, \"p50\": {:.4}, \"p95\": {:.4}, \"p99\": {:.4}}},\n  \"sort_ms\": {{\"p50\": {:.4}, \"p95\": {:.4}, \"p99\": {:.4}}},\n  \"main_schedule_ms\": {{\"mean\": {:.4}, \"p50\": {:.4}, \"p95\": {:.4}}},\n  \"render_present_ms\": {{\"mean\": {:.4}, \"p50\": {:.4}, \"p95\": {:.4}}},\n  \"ok_60fps_p95\": {}\n}}\n",
            cfg.n,
            timing.deltas.len(),
            cfg.warmup,
            mean,
            p50,
            p95,
            p99,
            max,
            fps_p50,
            fps_1low,
            smean,
            s50,
            s95,
            s99,
            q50,
            q95,
            q99,
            mm,
            mp50,
            mp95,
            rm,
            rp50,
            rp95,
            p95 <= 16.667
        );
        println!("{json}");
        if let Some(parent) = std::path::Path::new(&cfg.out).parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        let _ = std::fs::write(&cfg.out, &json);
        std::process::exit(0);
    }
}
