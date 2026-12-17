//! 程序化像素图集（无外部素材依赖，确定性生成）：
//! - 瓦片图集：64×64 格 × 16×16 px = 1024×1024 RGBA8 = 4 MiB
//! - 实体图集：512×512 RGBA8 = 1 MiB（8 物种 × 4 帧行走，2 px gutter），另有 4 页调色板变体（4 MiB）

pub const TILE_SIZE: u32 = 16;
pub const TILE_ATLAS_DIM: u32 = 1024; // 64×64 tiles
pub const TILE_ATLAS_TILES: u32 = 64;

pub const ENT_W: u32 = 16;
pub const ENT_H: u32 = 24;
pub const ENT_FRAMES: u32 = 4;
pub const ENT_KINDS: u32 = 8;
pub const ENT_GUTTER: u32 = 2;
pub const ENT_CELL_W: u32 = ENT_W + ENT_GUTTER * 2; // 20
pub const ENT_CELL_H: u32 = ENT_H + ENT_GUTTER * 2; // 28
pub const ENT_PAGE_DIM: u32 = 512;
pub const ENT_PAGES: usize = 4;

// 瓦片族（tile id 区间）
pub const TILE_GRASS: u32 = 0; // 0..15
pub const TILE_DIRT: u32 = 16; // 16..31
pub const TILE_WATER: u32 = 32; // 32..47
pub const TILE_SAND: u32 = 48; // 48..63
pub const TILE_DECOR: u32 = 64; // 64..79（透明底装饰）
pub const TILE_OVERLAY: u32 = 80; // 80..95（半透明覆盖层）

#[derive(Clone)]
pub struct Image {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>, // RGBA8
}

impl Image {
    pub fn new(w: u32, h: u32) -> Self {
        Self { w, h, px: vec![0u8; (w * h * 4) as usize] }
    }
    #[inline]
    pub fn set(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let i = ((y as u32 * self.w + x as u32) * 4) as usize;
        self.px[i..i + 4].copy_from_slice(&c);
    }
    #[inline]
    pub fn get(&self, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * self.w + x) * 4) as usize;
        [self.px[i], self.px[i + 1], self.px[i + 2], self.px[i + 3]]
    }
    #[inline]
    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: [u8; 4]) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }
    pub fn bytes(&self) -> usize {
        self.px.len()
    }
    /// 统计不透明像素占比（alpha ≥ 128）
    pub fn opaque_ratio(&self) -> f64 {
        let mut n = 0usize;
        for p in self.px.chunks_exact(4) {
            if p[3] >= 128 {
                n += 1;
            }
        }
        n as f64 / (self.w * self.h) as f64
    }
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

#[inline]
fn jitter(c: [u8; 3], h: u32, amp: i32) -> [u8; 4] {
    let d = (h % (2 * amp as u32 + 1)) as i32 - amp;
    [
        (c[0] as i32 + d).clamp(0, 255) as u8,
        (c[1] as i32 + d).clamp(0, 255) as u8,
        (c[2] as i32 + d).clamp(0, 255) as u8,
        255,
    ]
}

/// 生成 1024×1024 瓦片图集（64×64 格）。前 96 格是实际使用的族，其余按族循环填满整个图集。
pub fn build_tile_atlas() -> Image {
    let mut img = Image::new(TILE_ATLAS_DIM, TILE_ATLAS_DIM);
    for t in 0..(TILE_ATLAS_TILES * TILE_ATLAS_TILES) {
        let tx = t % TILE_ATLAS_TILES;
        let ty = t / TILE_ATLAS_TILES;
        let ox = (tx * TILE_SIZE) as i32;
        let oy = (ty * TILE_SIZE) as i32;
        let seed = t.wrapping_mul(2654435761) ^ 0x51ED_270B;
        if t < 96 {
            paint_tile(&mut img, ox, oy, t, seed);
        } else {
            // 占位：按 6 个族循环，保证图集满载（4096 格）
            let fam = [TILE_GRASS, TILE_DIRT, TILE_WATER, TILE_SAND, TILE_DECOR, TILE_OVERLAY][(t as usize) % 6];
            let id = fam + (t % 16);
            paint_tile(&mut img, ox, oy, id, seed);
        }
    }
    img
}

fn paint_tile(img: &mut Image, ox: i32, oy: i32, id: u32, seed: u32) {
    let fam = id / 16;
    let var = id % 16;
    match fam {
        0 => {
            // 草地
            let base = [74u8, 124, 58];
            for y in 0..16 {
                for x in 0..16 {
                    let h = hash2(x, y, seed ^ 0xA1);
                    let mut c = jitter(base, h, 9);
                    if h % 23 == 0 {
                        c = [52, 98, 44, 255];
                    } else if h % 31 == 0 {
                        c = [104, 156, 74, 255];
                    }
                    img.set(ox + x as i32, oy + y as i32, c);
                }
            }
            // 草叶
            for k in 0..3 {
                let h = hash2(k, var, seed);
                let x = (h % 13) as i32 + 1;
                let y = ((h >> 8) % 12) as i32 + 2;
                img.set(ox + x, oy + y, [128, 176, 88, 255]);
                img.set(ox + x, oy + y + 1, [56, 100, 46, 255]);
            }
        }
        1 => {
            // 泥土 / 道路
            let base = [132u8, 100, 66];
            for y in 0..16 {
                for x in 0..16 {
                    let h = hash2(x, y, seed ^ 0xB2);
                    let mut c = jitter(base, h, 10);
                    if h % 19 == 0 {
                        c = [104, 78, 52, 255];
                    } else if h % 29 == 0 {
                        c = [158, 126, 88, 255];
                    }
                    img.set(ox + x as i32, oy + y as i32, c);
                }
            }
        }
        2 => {
            // 水面
            let base = [42u8, 96, 156];
            for y in 0..16 {
                for x in 0..16 {
                    let h = hash2(x, y, seed ^ 0xC3);
                    let mut c = jitter(base, h, 6);
                    let wave_row = (4 + var % 4) as i32;
                    if (y as i32) == wave_row && ((x as i32 + var as i32) % 6) < 3 {
                        c = [84, 140, 198, 255];
                    }
                    if (y as i32) == wave_row + 6 && ((x as i32 + var as i32 + 2) % 7) < 2 {
                        c = [70, 124, 184, 255];
                    }
                    img.set(ox + x as i32, oy + y as i32, c);
                }
            }
        }
        3 => {
            // 沙地
            let base = [206u8, 184, 122];
            for y in 0..16 {
                for x in 0..16 {
                    let h = hash2(x, y, seed ^ 0xD4);
                    let mut c = jitter(base, h, 8);
                    if h % 27 == 0 {
                        c = [176, 152, 96, 255];
                    }
                    img.set(ox + x as i32, oy + y as i32, c);
                }
            }
        }
        4 => {
            // 装饰（透明底）：花 / 石头 / 草簇
            match var % 3 {
                0 => {
                    // 花
                    let petal = match var % 4 {
                        0 => [242, 204, 64, 255],
                        1 => [226, 96, 96, 255],
                        2 => [176, 120, 224, 255],
                        _ => [240, 240, 240, 255],
                    };
                    img.fill_rect(ox + 7, oy + 8, 1, 6, [58, 110, 50, 255]);
                    img.fill_rect(ox + 5, oy + 4, 5, 5, petal);
                    img.set(ox + 7, oy + 6, [250, 226, 120, 255]);
                    img.set(ox + 6, oy + 5, [30, 26, 36, 255]);
                    img.set(ox + 10, oy + 5, [30, 26, 36, 255]);
                    img.set(ox + 6, oy + 8, [30, 26, 36, 255]);
                    img.set(ox + 10, oy + 8, [30, 26, 36, 255]);
                }
                1 => {
                    // 石头
                    let g = [128u8 + (var * 3) as u8 % 30, 130, 136];
                    img.fill_rect(ox + 3, oy + 8, 10, 6, [40, 40, 48, 255]);
                    img.fill_rect(ox + 4, oy + 7, 8, 6, [g[0], g[1], g[2], 255]);
                    img.fill_rect(ox + 5, oy + 8, 4, 2, [g[0] + 28, g[1] + 28, g[2] + 28, 255]);
                    img.fill_rect(ox + 4, oy + 12, 8, 1, [86, 88, 94, 255]);
                }
                _ => {
                    // 草簇
                    for k in 0..5 {
                        let h = hash2(k, var, seed);
                        let x = 3 + (h % 9) as i32;
                        let top = 6 + ((h >> 6) % 4) as i32;
                        img.fill_rect(ox + x, oy + top, 1, 15 - top, [62, 116, 54, 255]);
                        img.set(ox + x, oy + top, [124, 172, 86, 255]);
                    }
                }
            }
        }
        5 => {
            // 半透明覆盖层（田垄 / 石板）
            let base = if var % 2 == 0 { [150u8, 120, 70, 120] } else { [120, 120, 130, 110] };
            for y in 0..16 {
                for x in 0..16 {
                    if var % 2 == 0 {
                        if y % 4 < 2 {
                            img.set(ox + x as i32, oy + y as i32, base);
                        }
                    } else if (x + y) % 8 < 2 || (x + y) % 8 == 7 {
                        img.set(ox + x as i32, oy + y as i32, base);
                    }
                }
            }
        }
        _ => {}
    }
}

/// 8 个物种 × 4 套调色板系列（对应美术基线“5 阶色系”，这里用 4 套）
const KINDS: [[[u8; 3]; 4]; 8] = [
    // tunic, hair, skin, pants
    [[60, 90, 180], [92, 60, 40], [236, 190, 150], [70, 70, 90]],
    [[190, 70, 60], [30, 28, 34], [224, 176, 132], [80, 60, 50]],
    [[70, 140, 80], [220, 196, 90], [240, 200, 160], [60, 84, 60]],
    [[130, 80, 170], [160, 160, 168], [228, 184, 144], [70, 60, 90]],
    [[210, 180, 70], [110, 70, 40], [232, 186, 146], [90, 76, 50]],
    [[60, 150, 150], [36, 34, 40], [216, 170, 128], [50, 70, 80]],
    [[210, 120, 50], [70, 46, 34], [238, 194, 154], [84, 60, 46]],
    [[196, 196, 208], [170, 70, 50], [230, 188, 148], [80, 80, 100]],
];

fn shift_palette(c: [u8; 3], series: u32) -> [u8; 3] {
    // 调色板 swap：对每个系列旋转色相（简化：通道置换 + 提亮/压暗）
    match series {
        0 => c,
        1 => [c[2], c[0], c[1]],
        2 => [(c[1] as u16 * 3 / 4) as u8, (c[2] as u16 * 3 / 4 + 30) as u8, (c[0] as u16 * 3 / 4 + 20) as u8],
        _ => [(c[0] as u16 / 2 + 90) as u8, (c[1] as u16 / 2 + 50) as u8, (c[2] as u16 / 2 + 60) as u8],
    }
}

/// 生成一页实体图集（8 物种 × 4 帧行走）。series 选择调色板系列。
pub fn build_entity_page(series: u32) -> Image {
    let mut img = Image::new(ENT_PAGE_DIM, ENT_PAGE_DIM);
    for kind in 0..ENT_KINDS {
        for frame in 0..ENT_FRAMES {
            let ox = (ENT_GUTTER + frame * ENT_CELL_W) as i32;
            let oy = (ENT_GUTTER + kind * ENT_CELL_H) as i32;
            paint_entity(&mut img, ox, oy, kind as usize, frame, series);
        }
    }
    img
}

fn paint_entity(img: &mut Image, ox: i32, oy: i32, kind: usize, frame: u32, series: u32) {
    let p = KINDS[kind];
    let tunic = shift_palette(p[0], series);
    let hair = shift_palette(p[1], series);
    let skin = p[2];
    let pants = shift_palette(p[3], series);
    let outline = [28u8, 24, 34, 255];
    let shoe = [44, 36, 34, 255];
    let eye = [26u8, 22, 30];
    let a4 = |c: [u8; 3]| [c[0], c[1], c[2], 255];

    let bob: i32 = if frame % 2 == 1 { -1 } else { 0 };
    let set = |img: &mut Image, x: i32, y: i32, c: [u8; 3]| img.set(ox + x, oy + y, [c[0], c[1], c[2], 255]);

    // --- 腿（先画，身体压在上面）---
    // frame 0/2：双腿并立；frame 1：左前右后；frame 3：右前左后
    let leg = |img: &mut Image, x: i32, y: i32, h: i32, c: [u8; 3]| {
        img.fill_rect(ox + x - 1, oy + y - 1, 4, h + 1, outline);
        img.fill_rect(ox + x, oy + y, 2, h, a4(c));
        img.fill_rect(ox + x, oy + y + h - 1, 2, 1, shoe);
    };
    match frame % 4 {
        0 | 2 => {
            leg(img, 5, 16, 6, pants);
            leg(img, 9, 16, 6, pants);
        }
        1 => {
            leg(img, 4, 16, 6, pants);
            leg(img, 10, 16, 5, pants);
        }
        _ => {
            leg(img, 10, 16, 6, pants);
            leg(img, 4, 16, 5, pants);
        }
    }

    // --- 身体（外轮廓 + 束腰外衣）---
    let by = 9 + bob;
    img.fill_rect(ox + 3, oy + by - 1, 10, 9, outline); // 轮廓
    img.fill_rect(ox + 4, oy + by, 8, 7, a4(tunic));
    img.fill_rect(ox + 4, oy + by + 5, 8, 1, [tunic[0] / 2 + 10, tunic[1] / 2 + 10, tunic[2] / 2 + 10, 255]); // 腰带
    // 手臂
    set(img, 3, by + 1, skin);
    set(img, 3, by + 2, skin);
    set(img, 3, by + 3, skin);
    set(img, 12, by + 1, skin);
    set(img, 12, by + 2, skin);
    set(img, 12, by + 3, skin);

    // --- 头（外轮廓 + 肤色 + 头发 + 眼睛）---
    let hy = 2 + bob;
    img.fill_rect(ox + 4, oy + hy, 8, 8, outline);
    img.fill_rect(ox + 5, oy + hy + 1, 6, 6, a4(skin));
    // 头发
    img.fill_rect(ox + 5, oy + hy + 1, 6, 2, a4(hair));
    set(img, 5, hy + 3, hair);
    set(img, 10, hy + 3, hair);
    // 眼睛
    set(img, 6, hy + 4, eye);
    set(img, 9, hy + 4, eye);
    // 嘴/下巴阴影
    set(img, 7, hy + 6, [skin[0].saturating_sub(36), skin[1].saturating_sub(36), skin[2].saturating_sub(30)]);
    set(img, 8, hy + 6, [skin[0].saturating_sub(36), skin[1].saturating_sub(36), skin[2].saturating_sub(30)]);
}

/// 帧矩形（像素坐标 x, y, w, h）在 512×512 页内的位置
pub fn entity_frame_rect(kind: u32, frame: u32) -> (u32, u32, u32, u32) {
    let x = ENT_GUTTER + (frame % ENT_FRAMES) * ENT_CELL_W;
    let y = ENT_GUTTER + (kind % ENT_KINDS) * ENT_CELL_H;
    (x, y, ENT_W, ENT_H)
}

/// 瓦片在 1024×1024 图集中的像素矩形
pub fn tile_rect(tile_id: u32) -> (u32, u32, u32, u32) {
    let t = tile_id % (TILE_ATLAS_TILES * TILE_ATLAS_TILES);
    let col = t % TILE_ATLAS_TILES;
    let row = t / TILE_ATLAS_TILES;
    (col * TILE_SIZE, row * TILE_SIZE, TILE_SIZE, TILE_SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atlas_sizes_and_determinism() {
        let t1 = build_tile_atlas();
        let t2 = build_tile_atlas();
        assert_eq!(t1.bytes(), 1024 * 1024 * 4);
        assert_eq!(t1.px, t2.px, "瓦片图集必须确定性生成");
        let e1 = build_entity_page(0);
        let e2 = build_entity_page(0);
        assert_eq!(e1.bytes(), 512 * 512 * 4);
        assert_eq!(e1.px, e2.px, "实体图集必须确定性生成");
        // 图集 2 px gutter 内必须全透明
        for (x, y, w, h) in [entity_frame_rect(0, 0), entity_frame_rect(7, 3)] {
            for yy in y - 2..y + h + 2 {
                for xx in x - 2..x + w + 2 {
                    if xx < x || xx >= x + w || yy < y || yy >= y + h {
                        assert_eq!(e1.get(xx, yy)[3], 0, "gutter 必须透明 @({xx},{yy})");
                    }
                }
            }
        }
    }
}
