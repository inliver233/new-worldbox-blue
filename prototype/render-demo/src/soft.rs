//! CPU 软渲染基准（无 GPU 时的降级方案 / 填充率参照）：
//! 单线程 RGBA8 最近邻光栅化：全屏瓦片 3 层 + N 个 Y 排序精灵（alpha 混合 + 受击闪白）+ 2× 最近邻放大。

use std::time::Instant;

use crate::atlas::{self, Image};
use crate::bench::{stat, SoftResult};
use crate::scene::{build_tile_layers, BatchMode, Scene, SortMode, TileLayers};

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn put_px(fb: &mut [u8], fw: u32, fh: u32, x: i32, y: i32, r: u8, g: u8, b: u8, a: u8, flash: u8, touched: &mut u64) {
    if a == 0 || x < 0 || y < 0 || x >= fw as i32 || y >= fh as i32 {
        return;
    }
    let i = ((y as u32 * fw + x as u32) * 4) as usize;
    let (r, g, b) = if flash > 0 {
        let f = flash as u32;
        let mix = |c: u8| ((c as u32 * (255 - f) + 255 * f) / 255) as u8;
        (mix(r), mix(g), mix(b))
    } else {
        (r, g, b)
    };
    let d = &mut fb[i..i + 4];
    if a == 255 {
        d[0] = r;
        d[1] = g;
        d[2] = b;
        d[3] = 255;
    } else {
        let ia = 255 - a as u32;
        let a32 = a as u32;
        d[0] = ((r as u32 * a32 + d[0] as u32 * ia) / 255) as u8;
        d[1] = ((g as u32 * a32 + d[1] as u32 * ia) / 255) as u8;
        d[2] = ((b as u32 * a32 + d[2] as u32 * ia) / 255) as u8;
        d[3] = 255;
    }
    *touched += 1;
}

/// 最近邻 blit（整数倍缩放），返回覆盖的目标像素数
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn blit(
    fb: &mut [u8],
    fw: u32,
    fh: u32,
    atlas: &Image,
    sx: u32,
    sy: u32,
    w: u32,
    h: u32,
    dx: i32,
    dy: i32,
    scale: u32,
    flash: u8,
    flip: bool,
    touched: &mut u64,
) {
    let apx = &atlas.px;
    let aw = atlas.w;
    let dw = (w * scale) as i32;
    let dh = (h * scale) as i32;
    for yy in 0..dh {
        let py = dy + yy;
        if py < 0 || py >= fh as i32 {
            continue;
        }
        let src_y = sy + (yy as u32 / scale);
        for xx in 0..dw {
            let px = dx + xx;
            if px < 0 || px >= fw as i32 {
                continue;
            }
            let mut src_x = xx as u32 / scale;
            if flip {
                src_x = w - 1 - src_x;
            }
            let si = ((src_y * aw + sx + src_x) * 4) as usize;
            let (r, g, b, a) = (apx[si], apx[si + 1], apx[si + 2], apx[si + 3]);
            if a == 0 {
                continue;
            }
            if a == 255 && flash == 0 {
                let di = ((py as u32 * fw + px as u32) * 4) as usize;
                fb[di] = r;
                fb[di + 1] = g;
                fb[di + 2] = b;
                fb[di + 3] = 255;
                *touched += 1;
            } else {
                put_px(fb, fw, fh, px, py, r, g, b, a, flash, touched);
            }
        }
    }
}

fn tile_from_instance(inst: &crate::scene::Instance) -> (u32, u32) {
    let inv = 1.0 / atlas::TILE_ATLAS_DIM as f32;
    ((inst.uv[0] / inv).round() as u32, (inst.uv[1] / inv).round() as u32)
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn soft_render(
    fb: &mut [u8],
    w: u32,
    h: u32,
    scale: u32,
    tile_atlas: &Image,
    ent_atlas: &Image,
    layers: &TileLayers,
    sc: &Scene,
    order: &[u32],
    touched: &mut u64,
) {
    // 清屏
    for p in fb.chunks_exact_mut(4) {
        p[0] = 10;
        p[1] = 13;
        p[2] = 20;
        p[3] = 255;
    }
    // 地面（不透明）
    for inst in &layers.ground {
        let (sx, sy) = tile_from_instance(inst);
        blit(fb, w, h, tile_atlas, sx, sy, 16, 16, (inst.pos[0] as i32) * scale as i32, (inst.pos[1] as i32) * scale as i32, scale, 0, false, touched);
    }
    for inst in &layers.decor {
        let (sx, sy) = tile_from_instance(inst);
        blit(fb, w, h, tile_atlas, sx, sy, 16, 16, (inst.pos[0] as i32) * scale as i32, (inst.pos[1] as i32) * scale as i32, scale, 0, false, touched);
    }
    for inst in &layers.overlay {
        let (sx, sy) = tile_from_instance(inst);
        blit(fb, w, h, tile_atlas, sx, sy, 16, 16, (inst.pos[0] as i32) * scale as i32, (inst.pos[1] as i32) * scale as i32, scale, 0, false, touched);
    }
    // 精灵（按 Y 序）
    for &ei in order {
        let e = &sc.entities[ei as usize];
        let frame = (e.phase as u32) % atlas::ENT_FRAMES;
        let (rx, ry, rw, rh) = atlas::entity_frame_rect(e.kind as u32, frame);
        let dx = ((e.x - 8.0).round() as i32) * scale as i32;
        let dy = ((e.y - 24.0).round() as i32) * scale as i32;
        let flash = (e.flash * 255.0).clamp(0.0, 255.0) as u8;
        blit(fb, w, h, ent_atlas, rx, ry, rw, rh, dx, dy, scale, flash, e.vx < 0.0, touched);
    }
}

#[inline(never)]
fn upscale_2x(src: &[u8], sw: u32, sh: u32) -> Vec<u8> {
    let dw = sw * 2;
    let dh = sh * 2;
    let mut out = vec![0u8; (dw * dh * 4) as usize];
    let row_bytes = (dw * 4) as usize;
    let mut row = vec![0u8; row_bytes];
    for sy in 0..sh {
        let srow = (sy * sw * 4) as usize;
        for sx in 0..sw {
            let si = srow + (sx * 4) as usize;
            let di = (sx * 2 * 4) as usize;
            row[di..di + 4].copy_from_slice(&src[si..si + 4]);
            row[di + 4..di + 8].copy_from_slice(&src[si..si + 4]);
        }
        let drow0 = (sy * 2 * dw * 4) as usize;
        out[drow0..drow0 + row_bytes].copy_from_slice(&row);
        out[drow0 + row_bytes..drow0 + 2 * row_bytes].copy_from_slice(&row);
    }
    out
}

pub fn run_soft(seed: u64) -> Vec<SoftResult> {
    let tile_atlas = atlas::build_tile_atlas();
    let ent_atlas = atlas::build_entity_page(0);
    let mut out = Vec::new();
    // (虚拟宽, 虚拟高, 输出宽, 输出高, 缩放)
    // 用 Vec 存放配置并 black_box，避免 LLVM 对常量配置做循环展开/特化导致 IR 爆炸（rustc 1.100.1 LLVM OOM）
    let modes: Vec<(u32, u32, u32, u32, u32)> = std::hint::black_box(vec![(640, 360, 640, 360, 1), (640, 360, 1280, 720, 2)]);
    for &(vw, vh, w, h, scale) in &modes {
        let layers = build_tile_layers(vw, vh);
        for &n in std::hint::black_box(&[1000usize, 5000, 20000][..]) {
            let mut sc = Scene::new(n, seed, vw as f32, vh as f32);
            let mut fb = vec![0u8; (w * h * 4) as usize];
            let mut up: Vec<u8> = if scale == 2 { vec![0u8; (w * h * 4) as usize] } else { Vec::new() };
            let frames = if n >= 20000 && scale == 2 { 5 } else { 9 };
            let warmup = 2;
            let mut scene_t = Vec::new();
            let mut up_t = Vec::new();
            let mut touched_last = 0u64;
            for f in 0..warmup + frames {
                sc.update(1.0 / 60.0);
                sc.fill_keys(SortMode::Y);
                sc.sort_radix();
                let mut touched = 0u64;
                let t0 = Instant::now();
                soft_render(&mut fb, w, h, scale, &tile_atlas, &ent_atlas, &layers, &sc, &sc.order, &mut touched);
                let t1 = Instant::now();
                let t2 = if scale == 2 {
                    up = upscale_2x(&fb, vw, vh);
                    Instant::now()
                } else {
                    t1
                };
                if f >= warmup {
                    scene_t.push((t1 - t0).as_secs_f64() * 1000.0);
                    up_t.push((t2 - t1).as_secs_f64() * 1000.0);
                    touched_last = touched;
                }
            }
            std::hint::black_box(&up);
            let total: Vec<f64> = scene_t.iter().zip(up_t.iter()).map(|(a, b)| a + b).collect();
            let st = stat(&scene_t);
            let ut = stat(&up_t);
            let tt = stat(&total);
            let mpix = touched_last as f64 / 1e6;
            out.push(SoftResult {
                n_sprites: n as u32,
                width: w,
                height: h,
                scale,
                frames: frames as u32,
                scene_ms: st,
                upscale_ms: ut,
                total_ms: tt.clone(),
                mpix_blended_per_frame: mpix,
                mpix_total_per_frame: (w * h) as f64 / 1e6,
                gpix_per_s: if tt.p50 > 0.0 { mpix / (tt.p50 / 1000.0) / 1000.0 } else { 0.0 },
                overdraw_screen_x: mpix / ((w * h) as f64 / 1e6),
            });
        }
    }
    out
}

/// 供自测使用的软渲染单帧（与 GPU 帧对照）
pub fn soft_tiles_only(vw: u32, vh: u32, layers: &TileLayers) -> Vec<u8> {
    let tile_atlas = atlas::build_tile_atlas();
    let mut fb = vec![0u8; (vw * vh * 4) as usize];
    for inst in &layers.ground {
        let (sx, sy) = tile_from_instance(inst);
        let mut touched = 0u64;
        blit(&mut fb, vw, vh, &tile_atlas, sx, sy, 16, 16, inst.pos[0] as i32, inst.pos[1] as i32, 1, 0, false, &mut touched);
    }
    fb
}

/// 供自测使用的场景辅助
pub fn make_scene_two_sprites() -> Scene {
    let mut sc = Scene::new(0, 1, 640.0, 360.0);
    sc.entities.push(crate::scene::Entity { x: 100.0, y: 100.0, vx: 1.0, phase: 0.0, flash: 0.0, kind: 0, page: 0, id: 0 });
    sc.entities.push(crate::scene::Entity { x: 100.0, y: 108.0, vx: 1.0, phase: 0.0, flash: 0.0, kind: 0, page: 0, id: 1 });
    sc
}

pub fn _unused(_: BatchMode) {}

pub fn test_soft_render(fb: &mut [u8], w: u32, h: u32, scale: u32, ta: &Image, ea: &Image, l: &TileLayers, sc: &Scene, order: &[u32], touched: &mut u64) {
    soft_render(fb, w, h, scale, ta, ea, l, sc, order, touched)
}
pub fn test_upscale(src: &[u8], sw: u32, sh: u32) -> Vec<u8> {
    upscale_2x(src, sw, sh)
}

pub fn test_blit(fb: &mut [u8], w: u32, h: u32, ta: &Image, sx: u32, sy: u32, dx: i32, dy: i32, scale: u32, flash: u8, flip: bool, touched: &mut u64) {
    blit(fb, w, h, ta, sx, sy, 16, 16, dx, dy, scale, flash, flip, touched)
}

#[inline(never)]
pub fn test_part_clear(fb: &mut [u8]) {
    for p in fb.chunks_exact_mut(4) { p[0] = 10; p[1] = 13; p[2] = 20; p[3] = 255; }
}
#[inline(never)]
pub fn test_part_tiles(fb: &mut [u8], w: u32, h: u32, scale: u32, tile_atlas: &Image, layers: &TileLayers, touched: &mut u64) {
    for inst in &layers.ground {
        let (sx, sy) = tile_from_instance(inst);
        blit(fb, w, h, tile_atlas, sx, sy, 16, 16, (inst.pos[0] as i32) * scale as i32, (inst.pos[1] as i32) * scale as i32, scale, 0, false, touched);
    }
    for inst in &layers.decor {
        let (sx, sy) = tile_from_instance(inst);
        blit(fb, w, h, tile_atlas, sx, sy, 16, 16, (inst.pos[0] as i32) * scale as i32, (inst.pos[1] as i32) * scale as i32, scale, 0, false, touched);
    }
    for inst in &layers.overlay {
        let (sx, sy) = tile_from_instance(inst);
        blit(fb, w, h, tile_atlas, sx, sy, 16, 16, (inst.pos[0] as i32) * scale as i32, (inst.pos[1] as i32) * scale as i32, scale, 0, false, touched);
    }
}
#[inline(never)]
pub fn test_part_sprites(fb: &mut [u8], w: u32, h: u32, scale: u32, ent_atlas: &Image, sc: &Scene, order: &[u32], touched: &mut u64) {
    for &ei in order {
        let e = &sc.entities[ei as usize];
        let frame = (e.phase as u32) % atlas::ENT_FRAMES;
        let (rx, ry, rw, rh) = atlas::entity_frame_rect(e.kind as u32, frame);
        let dx = ((e.x - 8.0).round() as i32) * scale as i32;
        let dy = ((e.y - 24.0).round() as i32) * scale as i32;
        let flash = (e.flash * 255.0).clamp(0.0, 255.0) as u8;
        blit(fb, w, h, ent_atlas, rx, ry, rw, rh, dx, dy, scale, flash, e.vx < 0.0, touched);
    }
}

#[inline(never)]
pub fn test_part_sprites2(fb: &mut [u8], w: u32, h: u32, scale: u32, ent_atlas: &Image, sc: &Scene, order: &[u32], touched: &mut u64) {
    for &ei in order {
        let e = &sc.entities[ei as usize];
        let frame = (e.phase as u32) % atlas::ENT_FRAMES;
        let (rx, ry, _rw, _rh) = atlas::entity_frame_rect(e.kind as u32, frame);
        let dx = ((e.x - 8.0).round() as i32) * scale as i32;
        let dy = ((e.y - 24.0).round() as i32) * scale as i32;
        blit(fb, w, h, ent_atlas, rx, ry, 16, 16, dx, dy, scale, 0, false, touched);
    }
}
#[inline(never)]
pub fn test_part_sprites3(fb: &mut [u8], w: u32, h: u32, scale: u32, ent_atlas: &Image, sc: &Scene, order: &[u32], touched: &mut u64) {
    for &ei in order {
        let e = &sc.entities[ei as usize];
        let dx = ((e.x - 8.0).round() as i32) * scale as i32;
        let dy = ((e.y - 24.0).round() as i32) * scale as i32;
        let flash = (e.flash * 255.0).clamp(0.0, 255.0) as u8;
        blit(fb, w, h, ent_atlas, 0, 0, 16, 24, dx, dy, scale, flash, e.vx < 0.0, touched);
    }
}

/// 精灵专用 blit：固定 16×24，避免通用 blit 被 LLVM 特化/展开导致 OOM（rustc 1.100.1 实测）
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn blit_entity(fb: &mut [u8], fw: u32, fh: u32, atlas: &Image, sx: u32, sy: u32, dx: i32, dy: i32, scale: u32, flash: u8, flip: bool, touched: &mut u64) {
    let apx = &atlas.px;
    let aw = atlas.w;
    let dw = (atlas::ENT_W * scale) as i32;
    let dh = (atlas::ENT_H * scale) as i32;
    for yy in 0..dh {
        let py = dy + yy;
        if py < 0 || py >= fh as i32 { continue; }
        let src_y = sy + (yy as u32 / scale);
        for xx in 0..dw {
            let px = dx + xx;
            if px < 0 || px >= fw as i32 { continue; }
            let mut src_x = xx as u32 / scale;
            if flip { src_x = atlas::ENT_W - 1 - src_x; }
            let si = ((src_y * aw + sx + src_x) * 4) as usize;
            let (r, g, b, a) = (apx[si], apx[si + 1], apx[si + 2], apx[si + 3]);
            if a == 0 { continue; }
            if a == 255 && flash == 0 {
                let di = ((py as u32 * fw + px as u32) * 4) as usize;
                fb[di] = r; fb[di + 1] = g; fb[di + 2] = b; fb[di + 3] = 255;
                *touched += 1;
            } else {
                put_px(fb, fw, fh, px, py, r, g, b, a, flash, touched);
            }
        }
    }
}
#[inline(never)]
pub fn test_part_sprites4(fb: &mut [u8], w: u32, h: u32, scale: u32, ent_atlas: &Image, sc: &Scene, order: &[u32], touched: &mut u64) {
    for &ei in order {
        let e = &sc.entities[ei as usize];
        let frame = (e.phase as u32) % atlas::ENT_FRAMES;
        let (rx, ry, _, _) = atlas::entity_frame_rect(e.kind as u32, frame);
        let dx = ((e.x - 8.0).round() as i32) * scale as i32;
        let dy = ((e.y - 24.0).round() as i32) * scale as i32;
        let flash = (e.flash * 255.0).clamp(0.0, 255.0) as u8;
        blit_entity(fb, w, h, ent_atlas, rx, ry, dx, dy, scale, flash, e.vx < 0.0, touched);
    }
}

#[inline(never)]
pub fn test_part_sprites5(fb: &mut [u8], w: u32, h: u32, scale: u32, ent_atlas: &Image, sc: &Scene, order: &[u32], touched: &mut u64) {
    for &ei in order {
        let e = &sc.entities[ei as usize];
        let frame = (e.phase as u32) % 4;
        let sx = (e.kind as u32 % 8) * 20 + 2;
        let sy = frame * 28 + 2;
        let dx = ((e.x - 8.0).round() as i32) * scale as i32;
        let dy = ((e.y - 24.0).round() as i32) * scale as i32;
        let flash = (e.flash * 255.0).clamp(0.0, 255.0) as u8;
        blit(fb, w, h, ent_atlas, sx, sy, 16, 24, dx, dy, scale, flash, e.vx < 0.0, touched);
    }
}
#[inline(never)]
pub fn test_part_sprites6(fb: &mut [u8], w: u32, h: u32, scale: u32, ent_atlas: &Image, sc: &Scene, order: &[u32], touched: &mut u64) {
    for &ei in order {
        let e = &sc.entities[ei as usize];
        let frame = (e.phase as u32) % atlas::ENT_FRAMES;
        let (rx, ry, rw, rh) = atlas::entity_frame_rect(e.kind as u32, frame);
        let dx = ((e.x - 8.0).round() as i32) * scale as i32;
        let dy = ((e.y - 24.0).round() as i32) * scale as i32;
        blit(fb, w, h, ent_atlas, rx, ry, rw, rh, dx, dy, scale, 0, false, touched);
    }
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn blit_entity_v2(fb: &mut [u8], fw: u32, fh: u32, atlas: &Image, sx: u32, sy: u32, dx: i32, dy: i32, scale: u32, flash: u8, flip: bool, touched: &mut u64) {
    let apx = &atlas.px;
    let aw = atlas.w as i32;
    let dw = (atlas::ENT_W * scale) as i32;
    let dh = (atlas::ENT_H * scale) as i32;
    let x0 = if flip { sx as i32 + atlas::ENT_W as i32 - 1 } else { sx as i32 };
    let xstep = if flip { -1 } else { 1 };
    let f = flash as u32;
    let fi = 255 - f;
    for yy in 0..dh {
        let py = dy + yy;
        if py < 0 || py >= fh as i32 { continue; }
        let src_y = sy as i32 + (yy as u32 / scale) as i32;
        let row_base = src_y * aw;
        let frow = py as u32 * fw;
        for xx in 0..dw {
            let px = dx + xx;
            if px < 0 || px >= fw as i32 { continue; }
            let src_x = x0 + (xx as u32 / scale) as i32 * xstep;
            let si = ((row_base + src_x) as u32 * 4) as usize;
            let a = apx[si + 3];
            if a == 0 { continue; }
            let r = ((apx[si] as u32 * fi + 255 * f) / 255) as u8;
            let g = ((apx[si + 1] as u32 * fi + 255 * f) / 255) as u8;
            let b = ((apx[si + 2] as u32 * fi + 255 * f) / 255) as u8;
            let di = ((frow + px as u32) * 4) as usize;
            if a == 255 {
                fb[di] = r; fb[di + 1] = g; fb[di + 2] = b; fb[di + 3] = 255;
            } else {
                let ia = 255 - a as u32;
                let a32 = a as u32;
                fb[di] = ((r as u32 * a32 + fb[di] as u32 * ia) / 255) as u8;
                fb[di + 1] = ((g as u32 * a32 + fb[di + 1] as u32 * ia) / 255) as u8;
                fb[di + 2] = ((b as u32 * a32 + fb[di + 2] as u32 * ia) / 255) as u8;
                fb[di + 3] = 255;
            }
            *touched += 1;
        }
    }
}
#[inline(never)]
pub fn test_part_sprites7(fb: &mut [u8], w: u32, h: u32, scale: u32, ent_atlas: &Image, sc: &Scene, order: &[u32], touched: &mut u64) {
    for &ei in order {
        let e = &sc.entities[ei as usize];
        let frame = (e.phase as u32) % atlas::ENT_FRAMES;
        let (rx, ry, _, _) = atlas::entity_frame_rect(e.kind as u32, frame);
        let dx = ((e.x - 8.0).round() as i32) * scale as i32;
        let dy = ((e.y - 24.0).round() as i32) * scale as i32;
        let flash = (e.flash * 255.0).clamp(0.0, 255.0) as u8;
        blit_entity_v2(fb, w, h, ent_atlas, rx, ry, dx, dy, scale, flash, e.vx < 0.0, touched);
    }
}

#[inline(never)]
pub fn test_part_sprites8(fb: &mut [u8], w: u32, h: u32, scale: u32, ent_atlas: &Image, sc: &Scene, order: &[u32], touched: &mut u64) {
    let mut acc = 0u32;
    for &ei in order {
        let e = &sc.entities[ei as usize];
        let frame = (e.phase as u32) % atlas::ENT_FRAMES;
        let (rx, ry, _, _) = atlas::entity_frame_rect(e.kind as u32, frame);
        let dx = ((e.x - 8.0).round() as i32) * scale as i32;
        let dy = ((e.y - 24.0).round() as i32) * scale as i32;
        let flash = (e.flash * 255.0).clamp(0.0, 255.0) as u8;
        let flip = e.vx < 0.0;
        acc = acc.wrapping_add(rx ^ ry ^ dx as u32 ^ dy as u32 ^ flash as u32 ^ flip as u32);
    }
    let _ = (fb, w, h, ent_atlas);
    *touched = acc as u64;
}
#[inline(never)]
pub fn test_part_sprites9(fb: &mut [u8], w: u32, h: u32, scale: u32, ent_atlas: &Image, sc: &Scene, order: &[u32], touched: &mut u64) {
    // 两段式：先算参数表，再统一 blit
    let mut params: Vec<(u32, u32, i32, i32, u8, bool)> = Vec::with_capacity(order.len());
    for &ei in order {
        let e = &sc.entities[ei as usize];
        let frame = (e.phase as u32) % atlas::ENT_FRAMES;
        let (rx, ry, _, _) = atlas::entity_frame_rect(e.kind as u32, frame);
        let dx = ((e.x - 8.0).round() as i32) * scale as i32;
        let dy = ((e.y - 24.0).round() as i32) * scale as i32;
        let flash = (e.flash * 255.0).clamp(0.0, 255.0) as u8;
        params.push((rx, ry, dx, dy, flash, e.vx < 0.0));
    }
    for &(rx, ry, dx, dy, flash, flip) in &params {
        blit(fb, w, h, ent_atlas, rx, ry, 16, 24, dx, dy, scale, flash, flip, touched);
    }
}
