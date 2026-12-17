//! 截图容差比较器（B10 跨 GPU/驱动截图容差方案）。
//!
//! 口径：忽略 alpha，只比较 RGB；统计
//! - 逐通道最大差、MAD（全图平均绝对通道差，0..255）、严格差异像素（任一通道差 ≠ 0）
//! - 超阈值像素：任一通道差 > channel_thr 的像素数与占比
//! - CIEDE2000 前身的 ΔE76（sRGB→线性→XYZ(D65)→Lab 欧氏距离）：mean / max / 超阈值像素占比
//! 通过判据（默认，对齐蓝图 14 §7.2）：超阈值像素占比 ≤ ratio_thr（0.5%）、MAD ≤ mad_thr（2.0/255）、
//! 且 max ΔE ≤ de_max_thr（4.0，建议新增的感知上限）；ΔE 只作诊断/辅助，不改变通道阈值语义。

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ToleranceSpec {
    pub channel_thr: u8,
    pub ratio_thr: f64,
    pub mad_thr: f64,
    pub de_thr: f64,
    pub de_max_thr: f64,
    pub ignore_alpha: bool,
}

impl Default for ToleranceSpec {
    fn default() -> Self {
        Self { channel_thr: 2, ratio_thr: 0.005, mad_thr: 2.0, de_thr: 2.0, de_max_thr: 4.0, ignore_alpha: true }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ToleranceReport {
    pub width: u32,
    pub height: u32,
    pub total_pixels: u64,
    pub exact_diff_pixels: u64,
    pub exact_diff_ratio: f64,
    pub over_thr_pixels: u64,
    pub over_thr_ratio: f64,
    pub max_channel_diff: u32,
    pub mean_channel_diff: f64,
    pub mad_rgb: f64,
    pub mean_de76: f64,
    pub max_de76: f64,
    pub over_de_pixels: u64,
    pub over_de_ratio: f64,
    pub spec: ToleranceSpec,
    pub pass: bool,
    pub verdict: String,
}

#[inline]
fn srgb_to_linear(c: u8) -> f64 {
    let v = c as f64 / 255.0;
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

#[inline]
fn lab_f(t: f64) -> f64 {
    if t > 216.0 / 24389.0 { t.cbrt() } else { (24389.0 / 27.0 * t + 16.0) / 116.0 }
}

/// sRGB8 → CIELAB (D65)
pub fn rgb_to_lab(r: u8, g: u8, b: u8) -> [f64; 3] {
    let rl = srgb_to_linear(r);
    let gl = srgb_to_linear(g);
    let bl = srgb_to_linear(b);
    let x = 0.4124564 * rl + 0.3575761 * gl + 0.1804375 * bl;
    let y = 0.2126729 * rl + 0.7151522 * gl + 0.0721750 * bl;
    let z = 0.0193339 * rl + 0.1191920 * gl + 0.9503041 * bl;
    let fx = lab_f(x / 0.95047);
    let fy = lab_f(y / 1.0);
    let fz = lab_f(z / 1.08883);
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

#[inline]
pub fn de76(a: [u8; 3], b: [u8; 3]) -> f64 {
    let la = rgb_to_lab(a[0], a[1], a[2]);
    let lb = rgb_to_lab(b[0], b[1], b[2]);
    let d0 = la[0] - lb[0];
    let d1 = la[1] - lb[1];
    let d2 = la[2] - lb[2];
    (d0 * d0 + d1 * d1 + d2 * d2).sqrt()
}

/// 比较两张同尺寸 RGBA8 图像（忽略 alpha）
pub fn compare_rgba(a: &[u8], b: &[u8], w: u32, h: u32, spec: &ToleranceSpec) -> Result<ToleranceReport, String> {
    let expect = (w as usize) * (h as usize) * 4;
    if a.len() != expect || b.len() != expect {
        return Err(format!("尺寸不匹配: a={} b={} 期望={} ({w}x{h} RGBA8)", a.len(), b.len(), expect));
    }
    let n = (w as u64) * (h as u64);
    let mut exact = 0u64;
    let mut over_thr = 0u64;
    let mut max_ch = 0u32;
    let mut sum_ch = 0u64;
    let mut sum_de = 0.0f64;
    let mut max_de = 0.0f64;
    let mut over_de = 0u64;
    for i in 0..n as usize {
        let o = i * 4;
        let dr = (a[o] as i32 - b[o] as i32).unsigned_abs();
        let dg = (a[o + 1] as i32 - b[o + 1] as i32).unsigned_abs();
        let db = (a[o + 2] as i32 - b[o + 2] as i32).unsigned_abs();
        let m = dr.max(dg).max(db);
        if m > 0 {
            exact += 1;
        }
        if m > spec.channel_thr as u32 {
            over_thr += 1;
        }
        if m > max_ch {
            max_ch = m;
        }
        sum_ch += (dr + dg + db) as u64;
        let de = de76([a[o], a[o + 1], a[o + 2]], [b[o], b[o + 1], b[o + 2]]);
        sum_de += de;
        if de > max_de {
            max_de = de;
        }
        if de > spec.de_thr {
            over_de += 1;
        }
    }
    let total_pixels = n;
    let exact_diff_ratio = exact as f64 / n as f64;
    let over_thr_ratio = over_thr as f64 / n as f64;
    let mad_rgb = sum_ch as f64 / (n as f64 * 3.0);
    let mean_de76 = sum_de / n as f64;
    let over_de_ratio = over_de as f64 / n as f64;
    let mut fails: Vec<String> = Vec::new();
    if over_thr_ratio > spec.ratio_thr {
        fails.push(format!("over_thr_ratio {:.4}% > {:.4}%", over_thr_ratio * 100.0, spec.ratio_thr * 100.0));
    }
    if mad_rgb > spec.mad_thr {
        fails.push(format!("mad {:.3} > {:.3}", mad_rgb, spec.mad_thr));
    }
    if spec.de_max_thr > 0.0 && max_de > spec.de_max_thr {
        fails.push(format!("max_de76 {:.2} > {:.2}", max_de, spec.de_max_thr));
    }
    let pass = fails.is_empty();
    let verdict = if pass {
        format!("PASS（超阈值像素 {:.3}% ≤ {:.2}%，MAD {:.3} ≤ {:.2}，max ΔE76 {:.2} ≤ {:.2}）", over_thr_ratio * 100.0, spec.ratio_thr * 100.0, mad_rgb, spec.mad_thr, max_de, spec.de_max_thr)
    } else {
        format!("FAIL（{}）", fails.join("; "))
    };
    Ok(ToleranceReport {
        width: w,
        height: h,
        total_pixels,
        exact_diff_pixels: exact,
        exact_diff_ratio,
        over_thr_pixels: over_thr,
        over_thr_ratio,
        max_channel_diff: max_ch,
        mean_channel_diff: mad_rgb,
        mad_rgb,
        mean_de76,
        max_de76: max_de,
        over_de_pixels: over_de,
        over_de_ratio,
        spec: spec.clone(),
        pass,
        verdict,
    })
}

/// 读取 PNG 为 RGBA8（支持 RGB8/RGBA8/灰度；其它位深拒绝）
pub fn load_png_rgba(path: &Path) -> Result<(u32, u32, Vec<u8>), String> {
    let file = std::fs::File::open(path).map_err(|e| format!("打开 {} 失败: {e}", path.display()))?;
    let mut dec = png::Decoder::new(std::io::BufReader::new(file));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().map_err(|e| format!("解析 PNG 头失败: {e}"))?;
    let mut buf = vec![0u8; reader.output_buffer_size().ok_or("PNG 缓冲尺寸溢出")?];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("解码 PNG 失败: {e}"))?;
    let (w, h) = (info.width, info.height);
    let px = &buf[..info.buffer_size()];
    let out = match info.color_type {
        png::ColorType::Rgba => px.to_vec(),
        png::ColorType::Rgb => {
            let mut o = Vec::with_capacity((w * h * 4) as usize);
            for p in px.chunks_exact(3) {
                o.extend_from_slice(&[p[0], p[1], p[2], 255]);
            }
            o
        }
        png::ColorType::Grayscale => {
            let mut o = Vec::with_capacity((w * h * 4) as usize);
            for &g in px {
                o.extend_from_slice(&[g, g, g, 255]);
            }
            o
        }
        png::ColorType::GrayscaleAlpha => {
            let mut o = Vec::with_capacity((w * h * 4) as usize);
            for p in px.chunks_exact(2) {
                o.extend_from_slice(&[p[0], p[0], p[0], p[1]]);
            }
            o
        }
        other => return Err(format!("不支持的 PNG 颜色类型: {other:?}")),
    };
    Ok((w, h, out))
}

pub fn compare_files(a: &Path, b: &Path, spec: &ToleranceSpec) -> Result<ToleranceReport, String> {
    let (wa, ha, pa) = load_png_rgba(a)?;
    let (wb, hb, pb) = load_png_rgba(b)?;
    if wa != wb || ha != hb {
        return Err(format!("尺寸不一致: {}x{} vs {}x{}", wa, ha, wb, hb));
    }
    compare_rgba(&pa, &pb, wa, ha, spec)
}

/// 合成扰动图像：给指定像素的 RGB 加 delta（clamp 0..255）；alpha 可单独扰动
pub fn perturb(src: &[u8], w: u32, h: u32, delta_rgb: i32, every_nth_pixel: usize, alpha_delta: i32) -> Vec<u8> {
    let mut out = src.to_vec();
    let n = (w as usize) * (h as usize);
    for i in 0..n {
        let o = i * 4;
        if every_nth_pixel <= 1 || i % every_nth_pixel == 0 {
            for c in 0..3 {
                out[o + c] = (out[o + c] as i32 + delta_rgb).clamp(0, 255) as u8;
            }
        }
        if alpha_delta != 0 {
            out[o + 3] = (out[o + 3] as i32 + alpha_delta).clamp(0, 255) as u8;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn de76_basics() {
        assert!(de76([0, 0, 0], [0, 0, 0]).abs() < 1e-9);
        assert!((de76([255, 255, 255], [0, 0, 0]) - 100.0).abs() < 0.05);
        let d1 = de76([128, 128, 128], [130, 128, 128]);
        assert!(d1 > 0.0 && d1 < 3.0, "相邻灰阶 ΔE76 应很小，实际 {d1}");
    }

    #[test]
    fn comparator_verdicts() {
        let (w, h) = (64u32, 36u32);
        let mut img = vec![0u8; (w * h * 4) as usize];
        for (i, p) in img.chunks_exact_mut(4).enumerate() {
            p[0] = (i % 251) as u8;
            p[1] = ((i * 7) % 251) as u8;
            p[2] = ((i * 13) % 251) as u8;
            p[3] = 255;
        }
        let spec = ToleranceSpec::default();
        let same = compare_rgba(&img, &img, w, h, &spec).unwrap();
        assert!(same.pass && same.exact_diff_pixels == 0);
        let plus1 = perturb(&img, w, h, 1, 1, 0);
        let r1 = compare_rgba(&img, &plus1, w, h, &spec).unwrap();
        assert!(r1.pass && r1.max_channel_diff <= 1 && r1.over_thr_pixels == 0);
        let plus3_all = perturb(&img, w, h, 3, 1, 0);
        let r3 = compare_rgba(&img, &plus3_all, w, h, &spec).unwrap();
        assert!(!r3.pass, "全图 +3 必须 FAIL");
        // 0.2% 像素 +3：超阈值像素占比 0.2% ≤ 0.5%，MAD 极小 → PASS（允许零星差异）
        let sparse = perturb(&img, w, h, 3, 500, 0);
        let rs = compare_rgba(&img, &sparse, w, h, &spec).unwrap();
        assert!(rs.pass, "0.2% 稀疏 +3 应 PASS: {}", rs.verdict);
        // 1% 像素 +3 → FAIL
        let dense = perturb(&img, w, h, 3, 100, 0);
        let rd = compare_rgba(&img, &dense, w, h, &spec).unwrap();
        assert!(!rd.pass, "1% 像素 +3 必须 FAIL");
        // alpha 扰动忽略
        let alpha = perturb(&img, w, h, 0, 1, -77);
        let ra = compare_rgba(&img, &alpha, w, h, &spec).unwrap();
        assert!(ra.pass && ra.exact_diff_pixels == 0, "alpha 变化必须被忽略");
    }
}
