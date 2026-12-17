//! 商品定义与定长表 `GoodMap`（16 商品，零堆分配、可 memcpy 存档）。
//!
//! 商品清单对照蓝图 08 §2B：`Grain, Flour, Bread, Meat, Fish, Hide, Wood, Plank,
//! Stone, Ore, Ingot, Tool, Cloth, Coin, Medicine, Wine`。
//! 与 08 §2B 草案的 16 项相比，本原型把 T2/M12+ 预留的 `Weapon`/`Luxury` 两槽
//! 换成 `Medicine`/`Wine`，以覆盖任务要求的 8 条样例配方（食物/木材/石料/工具/布/药/酒/铁）；
//! `Coin` 保留为 T2 预留槽（不参与 T1 价格更新与贸易）。

use std::ops::{Index, IndexMut};

pub const GOOD_COUNT: usize = 16;
pub type GoodId = u8;

pub const GRAIN: GoodId = 0;
pub const FLOUR: GoodId = 1;
pub const BREAD: GoodId = 2;
pub const MEAT: GoodId = 3;
pub const FISH: GoodId = 4;
pub const HIDE: GoodId = 5;
pub const WOOD: GoodId = 6;
pub const PLANK: GoodId = 7;
pub const STONE: GoodId = 8;
pub const ORE: GoodId = 9;
pub const INGOT: GoodId = 10;
pub const TOOL: GoodId = 11;
pub const CLOTH: GoodId = 12;
pub const COIN: GoodId = 13;
pub const MEDICINE: GoodId = 14;
pub const WINE: GoodId = 15;

pub const GOOD_NAMES: [&str; GOOD_COUNT] = [
    "Grain", "Flour", "Bread", "Meat", "Fish", "Hide", "Wood", "Plank", "Stone", "Ore", "Ingot",
    "Tool", "Cloth", "Coin", "Medicine", "Wine",
];

/// Q12 定点：4096 = 1.0。价格、供需系数、置信度、概率全部为 Q12 整数。
pub const Q12: i64 = 4096;

/// 参考/均衡价（Q12，4096 = 1.0 粮当量）。用于初始价、价格弹性补货锚点与相对偏差指标分母。
pub const BASE_PRICE_Q12: [i32; GOOD_COUNT] = [
    4096,  // Grain 1.0
    6144,  // Flour 1.5
    10240, // Bread 2.5
    8192,  // Meat 2.0
    6144,  // Fish 1.5
    4096,  // Hide 1.0
    4096,  // Wood 1.0
    8192,  // Plank 2.0
    4096,  // Stone 1.0
    6144,  // Ore 1.5
    16384, // Ingot 4.0
    32768, // Tool 8.0
    16384, // Cloth 4.0
    4096,  // Coin 1.0（预留，不参与 T1 更新）
    24576, // Medicine 6.0
    12288, // Wine 3.0
];

/// 参与 T1 价格更新的活跃商品（Coin 为 T2 预留，不参与）。
pub const ACTIVE_GOOD: [bool; GOOD_COUNT] = [
    true, true, true, true, true, true, true, true, true, true, true, true, true, false, true, true,
];

/// 可跨聚落贸易的商品（Coin 不参与）。
pub const TRADEABLE: [bool; GOOD_COUNT] = ACTIVE_GOOD;

/// 食物商品及需求份额（千分比，合计 1000）。
/// Meat 份额下调至 100‰ 与 Hide 副产物平衡（HuntMeat 1 Meat + 1 Hide；Hide 由人口皮革磨损 + 织布消耗）。
pub const FOOD_GOODS: [(GoodId, i32); 4] = [(BREAD, 300), (GRAIN, 350), (FISH, 250), (MEAT, 100)];

/// 每 1000 人口的目标库存（单位：件；floor = target（订货点），ceiling = target×2）。
/// 食物按约 2–4 个经济周期的消费量备货；中间品/工具按生产链节拍备货。
pub const TARGET_PER_1000_POP: [i32; GOOD_COUNT] = [
    2000, // Grain
    300,  // Flour
    1000, // Bread
    400,  // Meat
    800,  // Fish
    500,  // Hide（副产物：由 HuntMeat 产出，不单独派单）
    1500, // Wood
    400,  // Plank
    400,  // Stone
    500,  // Ore
    200,  // Ingot
    600,  // Tool
    400,  // Cloth
    0,    // Coin
    150,  // Medicine
    250,  // Wine
];

/// 每周期每 1000 人口的最终消费（食物见 `FOOD_GOODS`；此处为非食物磨损/消费，单位：件/周期）。
pub const CONSUME_PER_1000_POP: [i32; GOOD_COUNT] = [
    0,   // Grain（由 FOOD_GOODS 计）
    0,   // Flour
    0,   // Bread
    0,   // Meat
    0,   // Fish
    10,  // Hide：皮革磨损 1 件/100 人/周期（与 HuntMeat 副产物平衡：0.05P = 0.01P + 2×0.02P）
    0,   // Wood
    0,   // Plank
    20,  // Stone：建筑/维护磨损 2 件/100 人/周期（使石料有稳定需求与基准价均衡）
    0,   // Ore
    0,   // Ingot
    10,  // Tool：1 件/100 人/周期
    20,  // Cloth：2 件/100 人/周期
    0,   // Coin
    10,  // Medicine：1 件/100 人/周期
    20,  // Wine：2 件/100 人/周期
];

/// 定长商品表：`[T; 16]`，零堆分配。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct GoodMap<T>([T; GOOD_COUNT]);

impl<T: Copy + Default> Default for GoodMap<T> {
    #[inline]
    fn default() -> Self {
        Self(std::array::from_fn(|_| T::default()))
    }
}

impl<T: Copy> GoodMap<T> {
    #[inline]
    pub const fn new(arr: [T; GOOD_COUNT]) -> Self {
        Self(arr)
    }

    #[inline]
    pub const fn as_array(&self) -> &[T; GOOD_COUNT] {
        &self.0
    }

    #[inline]
    pub fn as_array_mut(&mut self) -> &mut [T; GOOD_COUNT] {
        &mut self.0
    }

    #[inline]
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.0.iter()
    }

    #[inline]
    pub fn from_fn(f: impl FnMut(usize) -> T) -> Self {
        Self(std::array::from_fn(f))
    }
}

impl<T> Index<GoodId> for GoodMap<T> {
    type Output = T;
    #[inline]
    fn index(&self, i: GoodId) -> &T {
        &self.0[i as usize]
    }
}

impl<T> IndexMut<GoodId> for GoodMap<T> {
    #[inline]
    fn index_mut(&mut self, i: GoodId) -> &mut T {
        &mut self.0[i as usize]
    }
}

/// 以 `(GoodId, i32)` 稀疏列表构造 `GoodMap<i32>` 的 const 辅助函数（配方表用）。
pub const fn gm(pairs: &[(GoodId, i32)]) -> GoodMap<i32> {
    let mut arr = [0i32; GOOD_COUNT];
    let mut i = 0;
    while i < pairs.len() {
        arr[pairs[i].0 as usize] = pairs[i].1;
        i += 1;
    }
    GoodMap::new(arr)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goodmap_basics() {
        let m = GoodMap::<i32>::default();
        assert_eq!(m.as_array().len(), 16);
        assert!(m.iter().all(|&v| v == 0));
        let mut m2 = m;
        m2[GRAIN] = 7;
        assert_eq!(m2[GRAIN], 7);
        assert_eq!(m2[WINE], 0);
        let sparse = gm(&[(WOOD, 2), (PLANK, 1)]);
        assert_eq!(sparse[WOOD], 2);
        assert_eq!(sparse[PLANK], 1);
        assert_eq!(sparse[GRAIN], 0);
    }

    #[test]
    fn tables_are_consistent() {
        assert_eq!(BASE_PRICE_Q12.len(), GOOD_COUNT);
        assert_eq!(TARGET_PER_1000_POP.len(), GOOD_COUNT);
        assert_eq!(CONSUME_PER_1000_POP.len(), GOOD_COUNT);
        assert_eq!(GOOD_NAMES.len(), GOOD_COUNT);
        assert!(BASE_PRICE_Q12.iter().all(|&p| p > 0));
        // Coin 预留：无目标库存、不参与价格更新/贸易
        assert_eq!(TARGET_PER_1000_POP[COIN as usize], 0);
        assert!(!ACTIVE_GOOD[COIN as usize]);
        // 食物份额合计 1000
        let sum: i32 = FOOD_GOODS.iter().map(|&(_, s)| s).sum();
        assert_eq!(sum, 1000);
    }
}
