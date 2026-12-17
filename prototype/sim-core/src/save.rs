//! 存档往返微基准：10 万实体 SoA 结构体
//!   - 纯 std 手写二进制（魔数 + 版本 + 列式 LE 字节 + FNV-1a 校验）
//!   - serde + bincode 1.3（对照）
//! 记录字节数、编码/解码耗时，校验往返逐字段一致。

use std::hint::black_box;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::rng::Pcg32;
use crate::util::{fmt_ms, stats};

pub const N: usize = 100_000;
const RUNS: usize = 11;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct EntitiesSoa {
    pub ids: Vec<u64>,        // 永久 ID（稳定，不随槽位变）
    pub generation: Vec<u32>, // generational 索引
    pub alive: Vec<u8>,
    pub layer: Vec<u8>,
    pub sex: Vec<u8>,
    pub action: Vec<u8>,
    pub home: Vec<u32>,
    pub birth: Vec<u64>,
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub hunger: Vec<f32>,
    pub energy: Vec<f32>,
    pub health: Vec<f32>,
    pub job: Vec<u64>, // 0 = 无
}

pub fn make_entities(n: usize, seed: u64) -> EntitiesSoa {
    let mut rng = Pcg32::new(seed, 0x5A7E);
    let mut s = EntitiesSoa {
        ids: Vec::with_capacity(n),
        generation: Vec::with_capacity(n),
        alive: Vec::with_capacity(n),
        layer: Vec::with_capacity(n),
        sex: Vec::with_capacity(n),
        action: Vec::with_capacity(n),
        home: Vec::with_capacity(n),
        birth: Vec::with_capacity(n),
        x: Vec::with_capacity(n),
        y: Vec::with_capacity(n),
        hunger: Vec::with_capacity(n),
        energy: Vec::with_capacity(n),
        health: Vec::with_capacity(n),
        job: Vec::with_capacity(n),
    };
    for i in 0..n {
        s.ids.push(i as u64 * 3 + 1);
        s.generation.push((i as u32) & 0xFF);
        s.alive.push((rng.below(10) != 0) as u8);
        s.layer.push(rng.below(4) as u8);
        s.sex.push(rng.below(2) as u8);
        s.action.push(rng.below(12) as u8);
        s.home.push(if rng.below(5) == 0 { 0 } else { 1 + rng.below(2500) });
        s.birth.push(rng.below(40_000) as u64);
        s.x.push(rng.f32() * 1024.0);
        s.y.push(rng.f32() * 1024.0);
        s.hunger.push(rng.f32());
        s.energy.push(rng.f32());
        s.health.push(0.5 + rng.f32() * 0.5);
        s.job.push(if rng.below(3) == 0 { 1 + rng.below(100_000) as u64 } else { 0 });
    }
    s
}

// ---------------------------------------------------------------------------
// 纯 std 手写二进制
// ---------------------------------------------------------------------------

const MAGIC: &[u8; 4] = b"WBSV";
const VERSION: u32 = 1;
const COLS: u32 = 14;

fn fnv1a(data: &[u8]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[inline]
fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

#[inline]
fn put_col_u8(out: &mut Vec<u8>, tag: u8, v: &[u8]) {
    out.push(tag);
    put_u32(out, v.len() as u32);
    out.extend_from_slice(v);
}

/// 小端平台零拷贝写出原始字节（u8/u32/u64/f32 的 LE 内存表示与 LE 字节序一致）。
#[cfg(target_endian = "little")]
#[inline]
fn put_col_u32(out: &mut Vec<u8>, tag: u8, v: &[u32]) {
    out.push(tag);
    put_u32(out, v.len() as u32);
    let bytes = unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) };
    out.extend_from_slice(bytes);
}
#[cfg(not(target_endian = "little"))]
#[inline]
fn put_col_u32(out: &mut Vec<u8>, tag: u8, v: &[u32]) {
    out.push(tag);
    put_u32(out, v.len() as u32);
    for &x in v {
        out.extend_from_slice(&x.to_le_bytes());
    }
}

#[cfg(target_endian = "little")]
#[inline]
fn put_col_u64(out: &mut Vec<u8>, tag: u8, v: &[u64]) {
    out.push(tag);
    put_u32(out, v.len() as u32);
    let bytes = unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) };
    out.extend_from_slice(bytes);
}
#[cfg(not(target_endian = "little"))]
#[inline]
fn put_col_u64(out: &mut Vec<u8>, tag: u8, v: &[u64]) {
    out.push(tag);
    put_u32(out, v.len() as u32);
    for &x in v {
        out.extend_from_slice(&x.to_le_bytes());
    }
}

#[cfg(target_endian = "little")]
#[inline]
fn put_col_f32(out: &mut Vec<u8>, tag: u8, v: &[f32]) {
    out.push(tag);
    put_u32(out, v.len() as u32);
    let bytes = unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) };
    out.extend_from_slice(bytes);
}
#[cfg(not(target_endian = "little"))]
#[inline]
fn put_col_f32(out: &mut Vec<u8>, tag: u8, v: &[f32]) {
    out.push(tag);
    put_u32(out, v.len() as u32);
    for &x in v {
        out.extend_from_slice(&x.to_le_bytes());
    }
}

/// 小端平台：把字节块直接拷成 Vec<T>（一次 memcpy，无逐元素解码）。
#[cfg(target_endian = "little")]
#[inline]
fn raw_to_vec<T: Copy>(s: &[u8]) -> Vec<T> {
    let n = s.len() / std::mem::size_of::<T>();
    let mut v = Vec::<T>::with_capacity(n);
    unsafe {
        std::ptr::copy_nonoverlapping(s.as_ptr(), v.as_mut_ptr() as *mut u8, s.len());
        v.set_len(n);
    }
    v
}

pub fn encode_manual(s: &EntitiesSoa) -> Vec<u8> {
    let n = s.ids.len();
    let mut out = Vec::with_capacity(4 + 4 + 4 + n * 60 + 64);
    out.extend_from_slice(MAGIC);
    put_u32(&mut out, VERSION);
    put_u32(&mut out, COLS);
    put_col_u64(&mut out, 3, &s.ids);
    put_col_u32(&mut out, 2, &s.generation);
    put_col_u8(&mut out, 1, &s.alive);
    put_col_u8(&mut out, 1, &s.layer);
    put_col_u8(&mut out, 1, &s.sex);
    put_col_u8(&mut out, 1, &s.action);
    put_col_u32(&mut out, 2, &s.home);
    put_col_u64(&mut out, 3, &s.birth);
    put_col_f32(&mut out, 4, &s.x);
    put_col_f32(&mut out, 4, &s.y);
    put_col_f32(&mut out, 4, &s.hunger);
    put_col_f32(&mut out, 4, &s.energy);
    put_col_f32(&mut out, 4, &s.health);
    put_col_u64(&mut out, 3, &s.job);
    let h = fnv1a(&out);
    out.extend_from_slice(&h.to_le_bytes());
    out
}

struct Reader<'a> {
    b: &'a [u8],
    p: usize,
}
impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.p + n > self.b.len() {
            return Err("意外 EOF".into());
        }
        let s = &self.b[self.p..self.p + n];
        self.p += n;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.bytes(1)?[0])
    }
    fn u32(&mut self) -> Result<u32, String> {
        let s = self.bytes(4)?;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn col_len(&mut self, tag: u8) -> Result<usize, String> {
        let t = self.u8()?;
        if t != tag {
            return Err(format!("列类型不匹配: 期望 {tag}, 实际 {t}"));
        }
        Ok(self.u32()? as usize)
    }
    fn col_u8(&mut self) -> Result<Vec<u8>, String> {
        let n = self.col_len(1)?;
        Ok(self.bytes(n)?.to_vec())
    }
    #[cfg(target_endian = "little")]
    fn col_u32(&mut self) -> Result<Vec<u32>, String> {
        let n = self.col_len(2)?;
        let s = self.bytes(n * 4)?;
        Ok(raw_to_vec(s))
    }
    #[cfg(not(target_endian = "little"))]
    fn col_u32(&mut self) -> Result<Vec<u32>, String> {
        let n = self.col_len(2)?;
        let s = self.bytes(n * 4)?;
        let mut v = Vec::with_capacity(n);
        for c in s.chunks_exact(4) {
            v.push(u32::from_le_bytes([c[0], c[1], c[2], c[3]]));
        }
        Ok(v)
    }
    #[cfg(target_endian = "little")]
    fn col_u64(&mut self) -> Result<Vec<u64>, String> {
        let n = self.col_len(3)?;
        let s = self.bytes(n * 8)?;
        Ok(raw_to_vec(s))
    }
    #[cfg(not(target_endian = "little"))]
    fn col_u64(&mut self) -> Result<Vec<u64>, String> {
        let n = self.col_len(3)?;
        let s = self.bytes(n * 8)?;
        let mut v = Vec::with_capacity(n);
        for c in s.chunks_exact(8) {
            v.push(u64::from_le_bytes(c.try_into().unwrap()));
        }
        Ok(v)
    }
    #[cfg(target_endian = "little")]
    fn col_f32(&mut self) -> Result<Vec<f32>, String> {
        let n = self.col_len(4)?;
        let s = self.bytes(n * 4)?;
        Ok(raw_to_vec(s))
    }
    #[cfg(not(target_endian = "little"))]
    fn col_f32(&mut self) -> Result<Vec<f32>, String> {
        let n = self.col_len(4)?;
        let s = self.bytes(n * 4)?;
        let mut v = Vec::with_capacity(n);
        for c in s.chunks_exact(4) {
            v.push(f32::from_le_bytes([c[0], c[1], c[2], c[3]]));
        }
        Ok(v)
    }
}

pub fn decode_manual(b: &[u8]) -> Result<EntitiesSoa, String> {
    if b.len() < 20 {
        return Err("文件过短".into());
    }
    let body = &b[..b.len() - 8];
    let stored = u64::from_le_bytes(b[b.len() - 8..].try_into().unwrap());
    if fnv1a(body) != stored {
        return Err("校验和不匹配".into());
    }
    let mut r = Reader { b: body, p: 0 };
    if r.bytes(4)? != MAGIC {
        return Err("魔数不匹配".into());
    }
    let ver = r.u32()?;
    if ver != VERSION {
        return Err(format!("不支持的版本 {ver}"));
    }
    let cols = r.u32()?;
    if cols != COLS {
        return Err(format!("列数不匹配 {cols}"));
    }
    let s = EntitiesSoa {
        ids: r.col_u64()?,
        generation: r.col_u32()?,
        alive: r.col_u8()?,
        layer: r.col_u8()?,
        sex: r.col_u8()?,
        action: r.col_u8()?,
        home: r.col_u32()?,
        birth: r.col_u64()?,
        x: r.col_f32()?,
        y: r.col_f32()?,
        hunger: r.col_f32()?,
        energy: r.col_f32()?,
        health: r.col_f32()?,
        job: r.col_u64()?,
    };
    if r.p != body.len() {
        return Err(format!("尾随字节: {} != {}", r.p, body.len()));
    }
    Ok(s)
}

pub fn run() {
    let soa = make_entities(N, 0x3271);
    println!("[save] 实体数 {} (SoA 14 列, 理论负载 {} B/实体)", N, {
        let mut n = 0;
        n += 8 + 4 + 1 + 1 + 1 + 1 + 4 + 8 + 4 * 5 + 8;
        n
    });

    // ---- 手写二进制 ----
    let bytes_manual = encode_manual(&soa);
    assert_eq!(bytes_manual.len(), {
        // 精确核对：头 12 + 每列 (tag 1 + len 4) + 负载 + 校验 8
        let payload = N * (8 + 4 + 1 + 1 + 1 + 1 + 4 + 8 + 4 * 5 + 8);
        4 + 4 + 4 + 14 * 5 + payload + 8
    });
    let back = decode_manual(&bytes_manual).expect("手写二进制解码失败");
    assert_eq!(back, soa, "手写二进制往返不一致");
    assert_eq!(encode_manual(&back), bytes_manual, "手写二进制重编码字节不一致");
    let hash_manual = fnv1a(&bytes_manual[..bytes_manual.len() - 8]);

    let mut enc_ns = Vec::with_capacity(RUNS);
    let mut dec_ns = Vec::with_capacity(RUNS);
    let mut hash_ns = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let t0 = Instant::now();
        let b = encode_manual(&soa);
        let dt = t0.elapsed().as_secs_f64() * 1e9;
        enc_ns.push(dt);
        assert_eq!(b.len(), bytes_manual.len());
        let t0 = Instant::now();
        let h = fnv1a(&b[..b.len() - 8]);
        let dt_h = t0.elapsed().as_secs_f64() * 1e9;
        black_box(h);
        hash_ns.push(dt_h);
        let t0 = Instant::now();
        let s = decode_manual(&b).unwrap();
        let dt = t0.elapsed().as_secs_f64() * 1e9;
        dec_ns.push(dt);
        assert!(s == soa);
    }
    let (enc_med, enc_p95, _, _) = stats(&enc_ns);
    let (dec_med, dec_p95, _, _) = stats(&dec_ns);
    let (hash_med, hash_p95, _, _) = stats(&hash_ns);
    let mb = bytes_manual.len() as f64 / (1024.0 * 1024.0);
    let enc_pure = enc_med - hash_med;
    let dec_pure = dec_med - hash_med;
    println!(
        "[save] 手写二进制 (std): 字节={} ({:.2} MiB, {:.1} B/实体) | 编码(含 8B FNV-1a 校验) median={} p95={} | 解码(含校验) median={} p95={} | 往返一致=yes hash={:016x}",
        bytes_manual.len(),
        mb,
        bytes_manual.len() as f64 / N as f64,
        fmt_ms(enc_med),
        fmt_ms(enc_p95),
        fmt_ms(dec_med),
        fmt_ms(dec_p95),
        hash_manual
    );
    println!(
        "[save] 手写二进制拆分: FNV-1a 字节逐位校验 median={} p95={} ({:.0} MiB/s) | 纯编码 ≈{} ({:.0} MiB/s) | 纯解码 ≈{} ({:.0} MiB/s)",
        fmt_ms(hash_med),
        fmt_ms(hash_p95),
        mb / (hash_med / 1e9),
        fmt_ms(enc_pure),
        mb / (enc_pure / 1e9),
        fmt_ms(dec_pure),
        mb / (dec_pure / 1e9)
    );

    // ---- serde + bincode ----
    let bytes_bin = bincode::serialize(&soa).expect("bincode 序列化失败");
    let back_bin: EntitiesSoa = bincode::deserialize(&bytes_bin).expect("bincode 反序列化失败");
    assert_eq!(back_bin, soa, "bincode 往返不一致");
    let mut benc_ns = Vec::with_capacity(RUNS);
    let mut bdec_ns = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let t0 = Instant::now();
        let b = bincode::serialize(&soa).unwrap();
        let dt = t0.elapsed().as_secs_f64() * 1e9;
        benc_ns.push(dt);
        black_box(b.len());
        let t0 = Instant::now();
        let s: EntitiesSoa = bincode::deserialize(&b).unwrap();
        let dt = t0.elapsed().as_secs_f64() * 1e9;
        bdec_ns.push(dt);
        assert!(s == soa);
    }
    let (enc_med_b, enc_p95_b, _, _) = stats(&benc_ns);
    let (dec_med_b, dec_p95_b, _, _) = stats(&bdec_ns);
    let mb_b = bytes_bin.len() as f64 / (1024.0 * 1024.0);
    println!(
        "[save] serde+bincode 1.3: 字节={} ({:.2} MiB, {:.1} B/实体) | 编码 median={} p95={} ({:.0} MiB/s) | 解码 median={} p95={} ({:.0} MiB/s) | 往返一致=yes hash={:016x}",
        bytes_bin.len(),
        mb_b,
        bytes_bin.len() as f64 / N as f64,
        fmt_ms(enc_med_b),
        fmt_ms(enc_p95_b),
        mb_b / (enc_med_b / 1e9),
        fmt_ms(dec_med_b),
        fmt_ms(dec_p95_b),
        mb_b / (dec_med_b / 1e9),
        fnv1a(&bytes_bin)
    );
    println!(
        "[save] 对比: bincode 比手写多 {} 字节 (+{:.2}%); bincode 无校验: 编码 {:.2}x 于手写(含校验)/{:.2}x 于手写(纯编码), 解码 {:.2}x / {:.2}x",
        bytes_bin.len() as i64 - bytes_manual.len() as i64,
        100.0 * (bytes_bin.len() as f64 - bytes_manual.len() as f64) / bytes_manual.len() as f64,
        enc_med_b / enc_med,
        enc_med_b / enc_pure,
        dec_med_b / dec_med,
        dec_med_b / dec_pure
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_roundtrip_and_tamper() {
        let s = make_entities(1000, 42);
        let b = encode_manual(&s);
        assert_eq!(decode_manual(&b).unwrap(), s);
        let mut bad = b.clone();
        bad[30] ^= 0x01;
        assert!(decode_manual(&bad).is_err(), "篡改应被校验和检出");
        // 截断
        assert!(decode_manual(&b[..b.len() - 3]).is_err());
    }

    #[test]
    fn bincode_roundtrip() {
        let s = make_entities(1000, 43);
        let b = bincode::serialize(&s).unwrap();
        let back: EntitiesSoa = bincode::deserialize(&b).unwrap();
        assert_eq!(back, s);
    }
}
