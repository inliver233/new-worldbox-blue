//! Deterministic RNG / hash derivation / value noise.
//!
//! Follows `CONTRACTS-R0.md` §2.4 (C-02/HASH-01) and draft 03 §3.2–§3.3:
//! * integer-only derivation `derive_seed(seed, sys, entity, tick, salt)`
//! * frozen `StageSeeds[0..32]` slots (0..15 named) via `SystemId::WORLDGEN`
//! * generation-time `f64` value noise using only `+ - * / floor round sqrt`
//!   (no sin/cos/pow/exp/log) so `content_hash` is platform-stable in principle.
#![forbid(unsafe_code)]

/// `SystemId::WORLDGEN` (C-02/SYS-0001).
pub const SYSTEM_WORLDGEN: u16 = 0x0001;
/// Frozen generation stage salt ("WBGEN1").
pub const GEN_STAGE_SALT: u64 = 0x5742_4745_4E31;
/// Any change to generation output must bump this (goes into header + content_hash).
pub const GEN_VERSION: u32 = 1;

const GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;
const M1: u64 = 0xBF58_476D_1CE4_E5B9;
const M2: u64 = 0x94D0_49BB_1331_11EB;
const M_ENTITY: u64 = 0x9E37_79B9_7F4A_7C15;
const M_TICK: u64 = 0xBF58_476D_1CE4_E5B9;
const M_SALT: u64 = 0x94D0_49BB_1331_11EB;

/// Stateless SplitMix64 finalizer.
#[inline]
pub fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(M1);
    z = (z ^ (z >> 27)).wrapping_mul(M2);
    z ^ (z >> 31)
}

/// One SplitMix64 step: `x -> mix64(x + GAMMA)`.
#[inline]
pub fn splitmix64(x: u64) -> u64 {
    mix64(x.wrapping_add(GAMMA))
}

/// SplitMix64 stateful stream.
#[derive(Clone, Copy, Debug)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(GAMMA);
        mix64(self.state)
    }
    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }
    /// Integer permille chance: `n / d`.
    #[inline]
    pub fn chance(&mut self, n: u32, d: u32) -> bool {
        (self.next_u64() % d as u64) < n as u64
    }
}

/// `Rng` alias (R0 `stream()` returns an `Rng` whose state advances per draw).
pub type Rng = SplitMix64;

/// C-02/HASH-01 canonical derivation (integer only).
#[inline]
pub fn derive_seed(seed: u64, sys: u16, entity: u64, tick: u64, salt: u64) -> u64 {
    let z = seed ^ splitmix64(sys as u64 + 1);
    let z = splitmix64(z ^ entity.wrapping_mul(M_ENTITY));
    let z = splitmix64(z ^ tick.wrapping_mul(M_TICK));
    splitmix64(z ^ salt.wrapping_mul(M_SALT))
}

/// `stream(seed, sys, entity, tick, salt)`.
#[inline]
pub fn stream(seed: u64, sys: u16, entity: u64, tick: u64, salt: u64) -> Rng {
    Rng::new(derive_seed(seed, sys, entity, tick, salt))
}

/// Frozen stage slots 0..15; 16..31 reserved (new stages may only take unused slots).
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageSlot {
    Mask = 0,
    Detail = 1,
    Erosion = 2,
    HydroErosion = 3,
    Flood = 4,
    Flux = 5,
    Rivers = 6,
    Coast = 7,
    Climate = 8,
    Moist = 9,
    Biome = 10,
    Transition = 11,
    Resource = 12,
    Fresh = 13,
    Sites = 14,
    Roads = 15,
}

pub const STAGE_SLOT_NAMES: [&str; 16] = [
    "MASK",
    "DETAIL",
    "EROSION",
    "HYDRO_EROSION",
    "FLOOD",
    "FLUX",
    "RIVERS",
    "COAST",
    "CLIMATE",
    "MOIST",
    "BIOME",
    "TRANSITION",
    "RESOURCE",
    "FRESH",
    "SITES",
    "ROADS",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StageSeeds(pub [u64; 32]);

impl StageSeeds {
    /// `StageSeeds[slot] = derive_seed(seed, WORLDGEN, slot, 0, GEN_STAGE_SALT)`.
    pub fn derive(seed: u64) -> Self {
        let mut s = [0u64; 32];
        for (slot, v) in s.iter_mut().enumerate() {
            *v = derive_seed(seed, SYSTEM_WORLDGEN, slot as u64, 0, GEN_STAGE_SALT);
        }
        StageSeeds(s)
    }
    #[inline]
    pub fn get(&self, slot: StageSlot) -> u64 {
        self.0[slot as usize]
    }
}

/// Per-cell stateless hash for step-local randomness (draft 03 §3.2).
#[inline]
pub fn hash_local(stage_seed: u64, cell: u32, purpose: u64) -> u64 {
    splitmix64(stage_seed ^ (cell as u64).wrapping_mul(M_ENTITY) ^ purpose)
}

/// `roll_permille(seed, cell, purpose) < n` in 0..1000.
#[inline]
pub fn roll_permille(stage_seed: u64, cell: u32, purpose: u64) -> u64 {
    hash_local(stage_seed, cell, purpose) % 1000
}

/// Lattice hash -> [-1, 1) using only mul/add/shift.
#[inline]
pub fn lattice(i: i32, j: i32, salt: u64) -> f64 {
    let mut z = (i as u64)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (j as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ salt;
    z = (z ^ (z >> 30)).wrapping_mul(M1);
    z = (z ^ (z >> 27)).wrapping_mul(M2);
    z ^= z >> 31;
    ((z >> 11) as f64) * (2.0 / ((1u64 << 53) as f64)) - 1.0
}

/// Value noise with smoothstep interpolation, range (-1, 1). Whitelist ops only.
pub fn noise(x: f64, y: f64, salt: u64) -> f64 {
    let i = x.floor();
    let j = y.floor();
    let u = x - i;
    let v = y - j;
    let su = u * u * (3.0 - 2.0 * u);
    let sv = v * v * (3.0 - 2.0 * v);
    let c = |a: f64, b: f64| lattice(a as i32, b as i32, salt);
    let r0 = c(i, j) * (1.0 - su) + c(i + 1.0, j) * su;
    let r1 = c(i, j + 1.0) * (1.0 - su) + c(i + 1.0, j + 1.0) * su;
    r0 * (1.0 - sv) + r1 * sv
}

/// Fractal Brownian motion, lacunarity 2, gain 0.5, normalized to ~[-1, 1].
pub fn fbm(x: f64, y: f64, salt: u64, octaves: u32) -> f64 {
    let mut s = 0.0f64;
    let mut a = 1.0f64;
    let mut f = 1.0f64;
    let mut norm = 0.0f64;
    for o in 0..octaves {
        s += a * noise(x * f, y * f, salt.wrapping_add(o as u64 * 0x9E37));
        norm += a;
        a *= 0.5;
        f *= 2.0;
    }
    s / norm
}
