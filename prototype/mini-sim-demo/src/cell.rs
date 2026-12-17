//! C-01 每格字段注册表（演示用子集）：热层 `TerrainBase` 固定 16 B/格、零填充、自然对齐。
//!
//! 权威来源：`synthesis/blueprint/CONTRACTS-R0.md` §1.2（C-01/H-01..H-12）。
//! 说明：演示原型只使用 BiomeId 0..12（v0.1 预留 0..25），字段偏移与契约逐字节一致。
//! 任务书要求“Chunk 64×64”；契约 C-01/K-01 的 `CHUNK=32×32`、`ECO_BLOCK=64×64`。
//! 本原型把 64×64 同时用作分块与暖层 `EcoDynamic` 单元，差异已在 README/结果中登记。

use std::mem::{align_of, offset_of, size_of};

/// 块边长（本原型取契约的 ECO_BLOCK=64；契约 CHUNK=32 的差异见模块注释）。
pub const CHUNK: usize = 64;
pub const CHUNK_SHIFT: usize = 6;
pub const CHUNK_CELLS: usize = CHUNK * CHUNK;

/// 本原型实现的群系数量（v0.1 上限 26）。
pub const BIOME_COUNT: u8 = 13;

// BiomeId 子集（不是 v0.1 的完整 26 群系编号映射，仅原型内部一致）
pub const B_DEEP_SEA: u8 = 0;
pub const B_SHALLOW_SEA: u8 = 1;
pub const B_LAKE: u8 = 2;
pub const B_BEACH: u8 = 3;
pub const B_GRASSLAND: u8 = 4;
pub const B_SAVANNA: u8 = 5;
pub const B_DESERT: u8 = 6;
pub const B_FOREST: u8 = 7;
pub const B_PINE_FOREST: u8 = 8;
pub const B_SWAMP: u8 = 9;
pub const B_TUNDRA: u8 = 10;
pub const B_MOUNTAIN: u8 = 11;
pub const B_ALPINE: u8 = 12;

/// C-01/H-01..H-12 热层注册表（16 B，零填充）。逻辑字段与 D-01 一致，偏移是 R0 唯一权威。
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct TerrainBase {
    pub biome: u8,    // offset 0   H-01
    pub resource: u8, // offset 1   H-02 高 4 位资源码、低 4 位丰度
    pub elev: i16,    // offset 2   H-03 床面高程，分米，海平面=0
    pub water: u8,    // offset 4   H-04 基准水深，分米
    pub moist: u8,    // offset 5   H-05 湿度 0..255
    pub temp: i8,     // offset 6   H-06 基准温度 °C
    pub veg: u8,      // offset 7   H-07 植被量/草被 0..255
    pub tree: u8,     // offset 8   H-08 树高（米）
    pub flags: u8,    // offset 9   H-09 位域
    pub flow_dir: u8, // offset 10  H-10 高 3 位下游方向、低 5 位河流等级
    pub state: u8,    // offset 11  H-11 火 2 bit + 冰 2 bit + 演替 4 bit
    pub owner: u32,   // offset 12  H-12 领土实际控制者
}

// C-01/INV-01 / C-04/GATE-01：编译期尺寸、对齐与偏移断言。
const _: () = assert!(size_of::<TerrainBase>() == 16);
const _: () = assert!(align_of::<TerrainBase>() == 4);
const _: () = assert!(offset_of!(TerrainBase, biome) == 0);
const _: () = assert!(offset_of!(TerrainBase, resource) == 1);
const _: () = assert!(offset_of!(TerrainBase, elev) == 2);
const _: () = assert!(offset_of!(TerrainBase, water) == 4);
const _: () = assert!(offset_of!(TerrainBase, moist) == 5);
const _: () = assert!(offset_of!(TerrainBase, temp) == 6);
const _: () = assert!(offset_of!(TerrainBase, veg) == 7);
const _: () = assert!(offset_of!(TerrainBase, tree) == 8);
const _: () = assert!(offset_of!(TerrainBase, flags) == 9);
const _: () = assert!(offset_of!(TerrainBase, flow_dir) == 10);
const _: () = assert!(offset_of!(TerrainBase, state) == 11);
const _: () = assert!(offset_of!(TerrainBase, owner) == 12);

// C-01/FLAG 位定义
pub const FLAG_FRESH: u8 = 1 << 0;
pub const FLAG_BRACKISH: u8 = 1 << 1;
pub const FLAG_SNOW: u8 = 1 << 2;
#[allow(dead_code)]
pub const FLAG_BRIDGE: u8 = 1 << 3;
#[allow(dead_code)]
pub const FLAG_SPARE4: u8 = 1 << 4;
#[allow(dead_code)]
pub const FLAG_ROAD: u8 = 1 << 5;
#[allow(dead_code)]
pub const FLAG_LAKE_OUTLET: u8 = 1 << 6;
#[allow(dead_code)]
pub const FLAG_SPARE7: u8 = 1 << 7;

// C-01/STATE 位定义
pub const FIRE_BITS: u8 = 0b0000_0011;
pub const ICE_BITS: u8 = 0b0000_1100;
pub const STAGE_BITS: u8 = 0b1111_0000;

impl TerrainBase {
    #[inline]
    pub fn fire(&self) -> u8 {
        self.state & FIRE_BITS
    }

    #[inline]
    pub fn set_fire(&mut self, v: u8) {
        debug_assert!(v <= 2, "C-01/STATE-01 保留码 3 禁止写入");
        self.state = (self.state & !FIRE_BITS) | (v & FIRE_BITS);
    }

    #[inline]
    pub fn has_flag(&self, f: u8) -> bool {
        self.flags & f != 0
    }

    /// 资源码：高 4 位类型、低 4 位丰度（C-01/H-02A）。
    #[inline]
    pub fn set_resource(&mut self, code: u8, abundance: u8) {
        debug_assert!(code <= 15 && abundance <= 15);
        self.resource = (code << 4) | (abundance & 0x0F);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_base_is_16_bytes_with_contract_offsets() {
        assert_eq!(size_of::<TerrainBase>(), 16);
        assert_eq!(align_of::<TerrainBase>(), 4);
        let t = TerrainBase::default();
        let base = (&t as *const TerrainBase) as usize;
        assert_eq!((&t.biome as *const u8) as usize - base, 0);
        assert_eq!((&t.elev as *const i16) as usize - base, 2);
        assert_eq!((&t.water as *const u8) as usize - base, 4);
        assert_eq!((&t.state as *const u8) as usize - base, 11);
        assert_eq!((&t.owner as *const u32) as usize - base, 12);
    }

    #[test]
    fn state_bitfield_preserves_other_bits() {
        let mut t = TerrainBase::default();
        t.state = 0b1010_1100;
        t.set_fire(1);
        assert_eq!(t.fire(), 1);
        assert_eq!(t.state & !FIRE_BITS, 0b1010_1100);
        t.set_fire(2);
        assert_eq!(t.state & !FIRE_BITS, 0b1010_1100);
        assert_eq!(t.state & FIRE_BITS, 2);
    }
}
