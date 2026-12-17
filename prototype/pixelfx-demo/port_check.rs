// Minimal Rust parity check for pixelfx's two-buffer composite formula + 4x4 Bayer dither.
// Mirrors src/core/fx.js:100-130 (composite) and src/core/painter.js:9-10,46-53 (put / BAYER).
// Build: E:/rust/cargo/bin/rustc.exe -O port_check.rs -o port_check.exe

const BAYER: [f32; 16] = [0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0];

fn bayer_threshold(x: i32, y: i32) -> f32 {
    let idx = (((y & 3) << 2) | (x & 3)) as usize;
    (BAYER[idx] + 0.5) / 16.0
}

// color 0xAABBGGRR (R,G,B,A bytes little-endian), light 0x00BBGGRR, returns [R,G,B,A]
fn composite_px(c: u32, l: u32, bg: Option<u32>, light_k: f32) -> [u8; 4] {
    let ca = (c >> 24) & 255;
    let (mut r, mut g, mut b, mut a): (f32, f32, f32, f32);
    if ca == 255 {
        r = (c & 255) as f32;
        g = ((c >> 8) & 255) as f32;
        b = ((c >> 16) & 255) as f32;
        a = 255.0;
    } else if bg.is_none() {
        r = (c & 255) as f32;
        g = ((c >> 8) & 255) as f32;
        b = ((c >> 16) & 255) as f32;
        a = ca as f32;
    } else {
        let k = bg.unwrap();
        let f = ca as f32 / 255.0;
        r = (c & 255) as f32 * f + (k & 255) as f32 * (1.0 - f);
        g = ((c >> 8) & 255) as f32 * f + ((k >> 8) & 255) as f32 * (1.0 - f);
        b = ((c >> 16) & 255) as f32 * f + ((k >> 16) & 255) as f32 * (1.0 - f);
        a = 255.0;
    }
    let l = l & 0xffffff;
    if l != 0 {
        let lr = (l & 255) as f32 * light_k;
        let lg = ((l >> 8) & 255) as f32 * light_k;
        let lb = ((l >> 16) & 255) as f32 * light_k;
        if a < 255.0 {
            let pa = a / 255.0;
            let pr = r * pa + lr;
            let pg = g * pa + lg;
            let pb = b * pa + lb;
            let na = 1.0_f32.max(pa).max(lr.max(lg).max(lb) / 255.0).min(1.0);
            if na > 0.0 {
                r = (pr / na).min(255.0);
                g = (pg / na).min(255.0);
                b = (pb / na).min(255.0);
                a = na * 255.0;
            }
        } else {
            r = (r + lr).min(255.0);
            g = (g + lg).min(255.0);
            b = (b + lb).min(255.0);
        }
    }
    [r as u8, g as u8, b as u8, a as u8]
}

fn main() {
    // Same sample as bench.mjs: color 0xff336699 (R=0x99,G=0x66,B=0x33,A=0xff), light 0x000000ff * 0.5
    let px = composite_px(0xff336699, 0x000000ff, None, 1.0);
    println!("COMPOSITE_SAMPLE {:?}", px); // JS: [255, 102, 51, 255]
    // 50% dithered row on 4x4 Bayer: draw when a > threshold
    let row: String = (0..4).map(|x| if 0.5 > bayer_threshold(x, 0) { '1' } else { '0' }).collect();
    println!("BAYER_ROW {}", row); // JS: 1010
}
