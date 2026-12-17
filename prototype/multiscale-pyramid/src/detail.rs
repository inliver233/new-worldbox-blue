//! `DetailProvider` / `ChunkDelta` 最小实现（MS-14/MS-15；三层真实性契约的可重建层）。
//!
//! 三层契约（与 `ext-research-multiscale-world-zoom.md` §5.2 一致）：
//! 1. **事实层**：`world::World` 的格字段与模拟写回（必须精确保存或确定性重建；不入本模块）；
//! 2. **派生层**：`pyramid::SummaryPyramid`（只读派生、可重算、不入档/不入 `world_hash`）；
//! 3. **可重建层**：本模块 `DetailProvider::materialize_chunk` 的格级细节
//!    `hash2(seed, TAG_DETAIL, x, y, salt)` 占位生成 + 稀疏 `ChunkDelta`（只存偏离基线的格字段）。
//!
//! 纯函数约束：只依赖 `GenCtx`（seed / gen_version / content_hash / world_size）、块键与 delta；
//! 不读相机、墙钟、线程数、HashMap 序；同输入逐字节一致；物化幂等可缓存。

use crate::rng::{Hasher64, hash2};
use crate::world::{CHUNK, CHUNK_CELLS};

pub const TAG_DETAIL: u32 = 0x4445_5441; // "DETA"
pub const DETAIL_CHUNK: u32 = CHUNK; // 32

/// 生成上下文（`GenCtx` 最小版）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GenCtx {
    pub world_seed: u64,
    pub gen_version: u32,
    pub content_hash: u64,
    pub world_w: u32,
    pub world_h: u32,
}

impl GenCtx {
    pub fn new(
        world_seed: u64,
        gen_version: u32,
        content_hash: u64,
        world_w: u32,
        world_h: u32,
    ) -> Self {
        Self {
            world_seed,
            gen_version,
            content_hash,
            world_w,
            world_h,
        }
    }

    fn detail_seed(&self) -> u64 {
        self.world_seed
            ^ (self.gen_version as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ self.content_hash.rotate_left(23)
    }
}

/// 块键：高 32 位 chunk_x、低 32 位 chunk_y（整数、可哈希、可全序）。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct ChunkKey(pub u64);

impl ChunkKey {
    pub fn new(cx: u32, cy: u32) -> Self {
        Self(((cx as u64) << 32) | (cy as u64))
    }

    pub fn cx(self) -> u32 {
        (self.0 >> 32) as u32
    }

    pub fn cy(self) -> u32 {
        self.0 as u32
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GenError {
    OutOfBounds,
    BadDelta,
}

/// 可重建细节格（4 B 占位：地形变体 + 装饰变体）。
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct DetailCell {
    pub variant: u16,
    pub decor: u16,
}

/// 物化后的块视图（32×32 格 = 1024 格 = 4 KiB）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ChunkView {
    pub key: ChunkKey,
    pub cells: [DetailCell; CHUNK_CELLS],
}

/// 稀疏偏离：只记录被改过的 (格, 字段, 值)，按 (格, 字段) 全序规范化。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CellDelta {
    pub cell: u16,
    pub field: u8, // 0 = variant, 1 = decor
    pub value: u16,
}

/// 块级稀疏差分（`ChunkDelta` 最小版）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ChunkDelta {
    pub key: ChunkKey,
    /// 1024 bit 修改格位图（16 × u64）。
    pub cell_mask: [u64; 16],
    /// 按 (cell, field) 严格升序；无重复。
    pub fields: Vec<CellDelta>,
    /// 引用 EditLog 区间（可选审计；原型仅透传）。
    pub edit_range: (u64, u64),
}

impl ChunkDelta {
    pub fn new(key: ChunkKey) -> Self {
        Self {
            key,
            cell_mask: [0u64; 16],
            fields: Vec::new(),
            edit_range: (0, 0),
        }
    }

    /// 设置某格某字段的偏离值（保持 fields 全序与 mask 一致）。
    pub fn set(&mut self, cell: u16, field: u8, value: u16) {
        assert!((cell as usize) < CHUNK_CELLS, "cell out of range");
        assert!(field < 2, "field out of range");
        self.cell_mask[(cell as usize) / 64] |= 1u64 << ((cell as usize) % 64);
        let pos = self
            .fields
            .binary_search_by(|d| (d.cell, d.field).cmp(&(cell, field)));
        match pos {
            Ok(i) => self.fields[i].value = value,
            Err(i) => self.fields.insert(i, CellDelta { cell, field, value }),
        }
    }

    pub fn is_cell_modified(&self, cell: u16) -> bool {
        let c = cell as usize;
        (self.cell_mask[c / 64] >> (c % 64)) & 1 != 0
    }

    /// 应用差分到已物化的基线视图。
    pub fn apply_to(&self, view: &mut ChunkView) -> Result<(), GenError> {
        if view.key != self.key {
            return Err(GenError::BadDelta);
        }
        for d in &self.fields {
            let idx = d.cell as usize;
            if idx >= CHUNK_CELLS {
                return Err(GenError::BadDelta);
            }
            match d.field {
                0 => view.cells[idx].variant = d.value,
                1 => view.cells[idx].decor = d.value,
                _ => return Err(GenError::BadDelta),
            }
        }
        Ok(())
    }

    /// 规范化编码：`CD1\0` + key + edit_range + mask[16] + count + fields[count]（全小端）。
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(4 + 8 + 16 + 128 + 4 + self.fields.len() * 5);
        out.extend_from_slice(b"CD1\0");
        out.extend_from_slice(&self.key.0.to_le_bytes());
        out.extend_from_slice(&self.edit_range.0.to_le_bytes());
        out.extend_from_slice(&self.edit_range.1.to_le_bytes());
        for m in &self.cell_mask {
            out.extend_from_slice(&m.to_le_bytes());
        }
        out.extend_from_slice(&(self.fields.len() as u32).to_le_bytes());
        for d in &self.fields {
            out.extend_from_slice(&d.cell.to_le_bytes());
            out.push(d.field);
            out.extend_from_slice(&d.value.to_le_bytes());
        }
        out
    }

    /// 解码并校验规范性（magic / 长度 / 排序 / 重复 / mask 一致）。
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 4 + 8 + 16 + 128 + 4 {
            return None;
        }
        if &bytes[0..4] != b"CD1\0" {
            return None;
        }
        let mut p = 4usize;
        let rd_u64 = |b: &[u8], p: &mut usize| -> u64 {
            let v = u64::from_le_bytes(b[*p..*p + 8].try_into().unwrap());
            *p += 8;
            v
        };
        let key = ChunkKey(rd_u64(bytes, &mut p));
        let lo = rd_u64(bytes, &mut p);
        let hi = rd_u64(bytes, &mut p);
        let mut mask = [0u64; 16];
        for m in &mut mask {
            *m = rd_u64(bytes, &mut p);
        }
        let count = u32::from_le_bytes(bytes[p..p + 4].try_into().unwrap()) as usize;
        p += 4;
        if count > CHUNK_CELLS * 2 || bytes.len() != p + count * 5 {
            return None;
        }
        let mut fields = Vec::with_capacity(count);
        let mut prev: Option<(u16, u8)> = None;
        for _ in 0..count {
            let cell = u16::from_le_bytes(bytes[p..p + 2].try_into().unwrap());
            let field = bytes[p + 2];
            let value = u16::from_le_bytes(bytes[p + 3..p + 5].try_into().unwrap());
            p += 5;
            if (cell as usize) >= CHUNK_CELLS || field >= 2 {
                return None;
            }
            if let Some(pv) = prev
                && (cell, field) <= pv
            {
                return None; // 非严格升序 / 重复
            }
            prev = Some((cell, field));
            let bit = (mask[(cell as usize) / 64] >> ((cell as usize) % 64)) & 1;
            if bit == 0 {
                return None; // mask 与 fields 不一致
            }
            fields.push(CellDelta { cell, field, value });
        }
        Some(Self {
            key,
            cell_mask: mask,
            fields,
            edit_range: (lo, hi),
        })
    }
}

/// 块级摘要（概览/中景可不物化完整块，仅取指纹与统计）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ChunkSummary {
    pub key: ChunkKey,
    pub variant_hash: u64,
    pub decor_hash: u64,
    pub cells: u16,
}

/// 按需物化接口（MS-14）。
pub trait DetailProvider {
    /// 纯函数：生成基线 + 可选 delta；同输入逐字节一致。
    fn materialize_chunk(
        &self,
        ctx: &GenCtx,
        key: ChunkKey,
        delta: Option<&ChunkDelta>,
    ) -> Result<ChunkView, GenError>;

    /// 只取块级摘要（不返回完整块视图）。
    fn summarize_chunk(&self, ctx: &GenCtx, key: ChunkKey) -> Result<ChunkSummary, GenError>;

    /// 块级生成指纹（由 seed/gen_version/content_hash/coord 推导），用于抽样校验与稀疏存档。
    fn gen_hash(&self, ctx: &GenCtx, key: ChunkKey) -> Result<u64, GenError>;
}

/// 位置哈希驱动的确定性占位实现。
#[derive(Clone, Copy, Debug, Default)]
pub struct HashDetailProvider;

impl HashDetailProvider {
    #[inline]
    fn cell_hash(ctx: &GenCtx, wx: u32, wy: u32) -> u64 {
        hash2(ctx.detail_seed(), TAG_DETAIL, wx as i32, wy as i32, 0)
    }

    fn check_bounds(ctx: &GenCtx, key: ChunkKey) -> Result<(), GenError> {
        let x0 = key
            .cx()
            .checked_mul(DETAIL_CHUNK)
            .ok_or(GenError::OutOfBounds)?;
        let y0 = key
            .cy()
            .checked_mul(DETAIL_CHUNK)
            .ok_or(GenError::OutOfBounds)?;
        if x0 >= ctx.world_w || y0 >= ctx.world_h {
            return Err(GenError::OutOfBounds);
        }
        Ok(())
    }
}

impl DetailProvider for HashDetailProvider {
    fn materialize_chunk(
        &self,
        ctx: &GenCtx,
        key: ChunkKey,
        delta: Option<&ChunkDelta>,
    ) -> Result<ChunkView, GenError> {
        Self::check_bounds(ctx, key)?;
        let x0 = key.cx() * DETAIL_CHUNK;
        let y0 = key.cy() * DETAIL_CHUNK;
        let mut cells = [DetailCell::default(); CHUNK_CELLS];
        let mut i = 0usize;
        for ly in 0..DETAIL_CHUNK {
            let wy = y0 + ly;
            for lx in 0..DETAIL_CHUNK {
                let wx = x0 + lx;
                if wx < ctx.world_w && wy < ctx.world_h {
                    let h = Self::cell_hash(ctx, wx, wy);
                    cells[i] = DetailCell {
                        variant: (h & 0xFFFF) as u16,
                        decor: ((h >> 16) & 0xFFFF) as u16,
                    };
                }
                i += 1;
            }
        }
        let mut view = ChunkView { key, cells };
        if let Some(d) = delta {
            d.apply_to(&mut view)?;
        }
        Ok(view)
    }

    fn summarize_chunk(&self, ctx: &GenCtx, key: ChunkKey) -> Result<ChunkSummary, GenError> {
        Self::check_bounds(ctx, key)?;
        let x0 = key.cx() * DETAIL_CHUNK;
        let y0 = key.cy() * DETAIL_CHUNK;
        let mut vh = Hasher64::new();
        let mut dh = Hasher64::new();
        let mut cells = 0u16;
        for ly in 0..DETAIL_CHUNK {
            let wy = y0 + ly;
            for lx in 0..DETAIL_CHUNK {
                let wx = x0 + lx;
                if wx < ctx.world_w && wy < ctx.world_h {
                    let h = Self::cell_hash(ctx, wx, wy);
                    vh.write_u16((h & 0xFFFF) as u16);
                    dh.write_u16(((h >> 16) & 0xFFFF) as u16);
                    cells += 1;
                }
            }
        }
        Ok(ChunkSummary {
            key,
            variant_hash: vh.finish(),
            decor_hash: dh.finish(),
            cells,
        })
    }

    fn gen_hash(&self, ctx: &GenCtx, key: ChunkKey) -> Result<u64, GenError> {
        let view = self.materialize_chunk(ctx, key, None)?;
        Ok(view_hash(&view))
    }
}

/// 块视图字节级指纹（variant/decor 行主序 LE）。
pub fn view_hash(view: &ChunkView) -> u64 {
    let mut h = Hasher64::new();
    h.write_u64(view.key.0);
    for c in &view.cells {
        h.write_u16(c.variant);
        h.write_u16(c.decor);
    }
    h.finish()
}
