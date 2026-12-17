//! std-only 128-bit hash used for `content_hash` / `world_hash` in the prototype.
//!
//! NOTE: R0 / 03 §4.14 specify blake3 (32 B) for the real implementation. The
//! prototype is std-only (no external crates), so this is a deterministic
//! two-lane 64-bit word hash (16 B output) with the same *structure*:
//! header fields + 12 hot columns in fixed byte-plane order, nothing derived.
#![forbid(unsafe_code)]

use crate::rng::mix64;

#[derive(Clone, Debug)]
pub struct Hasher128 {
    a: u64,
    b: u64,
    bytes: u64,
}

impl Default for Hasher128 {
    fn default() -> Self {
        Self::new()
    }
}

impl Hasher128 {
    pub fn new() -> Self {
        Self {
            a: 0xcbf2_9ce4_8422_2325,
            b: 0x9E37_79B9_7F4A_7C15,
            bytes: 0,
        }
    }

    #[inline]
    pub fn word(&mut self, v: u64) {
        self.a ^= v.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.a = self.a.rotate_left(31).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        self.b = (self.b ^ v.rotate_left(23)).wrapping_mul(0x94D0_49BB_1331_11EB);
        self.b ^= self.b >> 29;
        self.bytes = self.bytes.wrapping_add(8);
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) {
        let mut it = bytes.chunks_exact(8);
        for c in &mut it {
            self.word(u64::from_le_bytes([
                c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7],
            ]));
        }
        for &x in it.remainder() {
            self.word(x as u64 | 0x100);
        }
    }

    #[inline]
    pub fn write_u8(&mut self, v: u8) {
        self.word(v as u64 | 0x100);
    }
    #[inline]
    pub fn write_u32(&mut self, v: u32) {
        self.word(v as u64 | 0x1_0000_0000);
    }
    #[inline]
    pub fn write_u64(&mut self, v: u64) {
        self.word(v);
    }
    #[inline]
    pub fn write_i16(&mut self, v: i16) {
        self.word(v as u16 as u64 | 0x1_0000);
    }
    #[inline]
    pub fn write_i8(&mut self, v: i8) {
        self.word(v as u8 as u64 | 0x100);
    }

    /// Byte-plane hash of a u8 column (8 bytes per mix word).
    pub fn write_u8_slice(&mut self, s: &[u8]) {
        self.write_bytes(s);
    }

    /// Byte-plane hash of an i8 column, packed 8 values per u64 word.
    pub fn write_i8_slice(&mut self, s: &[i8]) {
        let mut it = s.chunks_exact(8);
        for c in &mut it {
            let mut w = 0u64;
            for (k, &v) in c.iter().enumerate() {
                w |= ((v as u8) as u64) << (k * 8);
            }
            self.word(w);
        }
        for &v in it.remainder() {
            self.write_i8(v);
        }
    }

    /// i16 column, little-endian, packed 4 values per u64 word.
    pub fn write_i16_slice(&mut self, s: &[i16]) {
        let mut it = s.chunks_exact(4);
        for c in &mut it {
            let mut w = 0u64;
            for (k, &v) in c.iter().enumerate() {
                w |= (v as u16 as u64) << (k * 16);
            }
            self.word(w);
        }
        for &v in it.remainder() {
            self.write_i16(v);
        }
    }

    /// u32 column, little-endian, packed 2 values per u64 word.
    pub fn write_u32_slice(&mut self, s: &[u32]) {
        let mut it = s.chunks_exact(2);
        for c in &mut it {
            self.word((c[0] as u64) | ((c[1] as u64) << 32));
        }
        for &v in it.remainder() {
            self.write_u32(v);
        }
    }

    pub fn finish(&self) -> [u8; 16] {
        let mut a = self.a ^ self.b.rotate_left(13) ^ self.bytes.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut b = self.b ^ self.a.rotate_left(29) ^ self.bytes;
        a = mix64(a);
        b = mix64(b ^ a.rotate_left(7));
        let mut out = [0u8; 16];
        out[..8].copy_from_slice(&a.to_le_bytes());
        out[8..].copy_from_slice(&b.to_le_bytes());
        out
    }
}

pub fn hex16(h: &[u8; 16]) -> String {
    let mut s = String::with_capacity(32);
    for &b in h {
        s.push(char::from_digit((b >> 4) as u32, 16).unwrap());
        s.push(char::from_digit((b & 0xF) as u32, 16).unwrap());
    }
    s
}

/// Generic byte hash of an arbitrary slice (for determinism self-checks).
pub fn hash_slice(bytes: &[u8]) -> [u8; 16] {
    let mut h = Hasher128::new();
    h.write_bytes(bytes);
    h.finish()
}
