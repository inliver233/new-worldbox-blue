//! T0 配方表：`Recipe { inputs: GoodMap, outputs: GoodMap, labor_ticks: u16 }`。
//!
//! 13 条样例配方覆盖任务要求的 8 类（食物/木材/石料/工具/布/药/酒/铁）及中间链：
//! 采集类（Grain/Fish/Meat+Hide/Wood/Stone/Ore）、加工类（Flour/Bread/Plank/Ingot/Tool/Cloth/Wine/Medicine）。
//! 数量为整数件；劳动 `labor_ticks` 为单批所需工人-tick。

use crate::goods::{
    BREAD, CLOTH, FISH, FLOUR, GRAIN, HIDE, INGOT, MEAT, MEDICINE, ORE, PLANK, STONE, TOOL, WINE,
    WOOD, gm,
};
use crate::goods::{GoodId, GoodMap};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub id: u16,
    pub name: &'static str,
    pub inputs: GoodMap<i32>,
    pub outputs: GoodMap<i32>,
    pub labor_ticks: u16,
    /// 主产出商品（用于“最低库存派单”映射与专精加成）。
    pub output_good: GoodId,
}

pub const RECIPE_COUNT: usize = 14;

/// 配方表（固定顺序，确定性遍历）。
pub static RECIPES: [Recipe; RECIPE_COUNT] = [
    Recipe {
        id: 0,
        name: "FarmGrain",
        inputs: gm(&[]),
        outputs: gm(&[(GRAIN, 2)]),
        labor_ticks: 8,
        output_good: GRAIN,
    },
    Recipe {
        id: 1,
        name: "GatherFish",
        inputs: gm(&[]),
        outputs: gm(&[(FISH, 1)]),
        labor_ticks: 6,
        output_good: FISH,
    },
    Recipe {
        id: 2,
        name: "HuntMeat",
        inputs: gm(&[]),
        outputs: gm(&[(MEAT, 1), (HIDE, 1)]),
        labor_ticks: 8,
        output_good: MEAT,
    },
    Recipe {
        id: 3,
        name: "GatherWood",
        inputs: gm(&[]),
        outputs: gm(&[(WOOD, 1)]),
        labor_ticks: 6,
        output_good: WOOD,
    },
    Recipe {
        id: 4,
        name: "QuarryStone",
        inputs: gm(&[]),
        outputs: gm(&[(STONE, 1)]),
        labor_ticks: 8,
        output_good: STONE,
    },
    Recipe {
        id: 5,
        name: "GatherOre",
        inputs: gm(&[]),
        outputs: gm(&[(ORE, 1)]),
        labor_ticks: 8,
        output_good: ORE,
    },
    Recipe {
        id: 6,
        name: "MillFlour",
        inputs: gm(&[(GRAIN, 2)]),
        outputs: gm(&[(FLOUR, 1)]),
        labor_ticks: 4,
        output_good: FLOUR,
    },
    Recipe {
        id: 7,
        name: "BakeBread",
        inputs: gm(&[(FLOUR, 1), (WOOD, 1)]),
        outputs: gm(&[(BREAD, 2)]),
        labor_ticks: 8,
        output_good: BREAD,
    },
    Recipe {
        id: 8,
        name: "SawPlank",
        inputs: gm(&[(WOOD, 1)]),
        outputs: gm(&[(PLANK, 1)]),
        labor_ticks: 6,
        output_good: PLANK,
    },
    Recipe {
        id: 9,
        name: "SmeltIngot",
        inputs: gm(&[(ORE, 2), (WOOD, 1)]),
        outputs: gm(&[(INGOT, 1)]),
        labor_ticks: 10,
        output_good: INGOT,
    },
    Recipe {
        id: 10,
        name: "ForgeTool",
        inputs: gm(&[(INGOT, 1), (PLANK, 1)]),
        outputs: gm(&[(TOOL, 1)]),
        labor_ticks: 12,
        output_good: TOOL,
    },
    Recipe {
        id: 11,
        name: "WeaveCloth",
        inputs: gm(&[(HIDE, 2)]),
        outputs: gm(&[(CLOTH, 1)]),
        labor_ticks: 8,
        output_good: CLOTH,
    },
    Recipe {
        id: 12,
        name: "BrewWine",
        inputs: gm(&[(GRAIN, 2)]),
        outputs: gm(&[(WINE, 1)]),
        labor_ticks: 8,
        output_good: WINE,
    },
    Recipe {
        id: 13,
        name: "BrewMedicine",
        inputs: gm(&[(WINE, 1), (GRAIN, 1)]),
        outputs: gm(&[(MEDICINE, 1)]),
        labor_ticks: 10,
        output_good: MEDICINE,
    },
];

/// 每种商品的主生产配方下标（无生产者为 `None`，如 Coin）。
pub const PRODUCER_RECIPE: [Option<u8>; 16] = [
    Some(0),  // Grain ← FarmGrain
    Some(6),  // Flour ← MillFlour
    Some(7),  // Bread ← BakeBread
    Some(2),  // Meat ← HuntMeat
    Some(1),  // Fish ← GatherFish
    None,     // Hide 为 HuntMeat 副产物（由 Meat 政策驱动，不单独派单，避免双驱动过产）
    Some(3),  // Wood ← GatherWood
    Some(8),  // Plank ← SawPlank
    Some(4),  // Stone ← QuarryStone
    Some(5),  // Ore ← GatherOre
    Some(9),  // Ingot ← SmeltIngot
    Some(10), // Tool ← ForgeTool
    Some(11), // Cloth ← WeaveCloth
    None,     // Coin（T2 预留）
    Some(13), // Medicine ← BrewMedicine
    Some(12), // Wine ← BrewWine
];

/// 配方的输入商品稀疏列表（最多 2 项，供热路径快速检查可领取性）。
#[derive(Clone, Copy, Debug)]
pub struct RecipeInputs {
    pub len: u8,
    pub goods: [GoodId; 4],
    pub qty: [i32; 4],
}

const fn build_inputs(r: &Recipe) -> RecipeInputs {
    let mut goods = [0u8; 4];
    let mut qty = [0i32; 4];
    let mut len = 0u8;
    let mut i = 0usize;
    while i < 16 {
        let q = r.inputs.as_array()[i];
        if q > 0 {
            goods[len as usize] = i as u8;
            qty[len as usize] = q;
            len += 1;
        }
        i += 1;
    }
    RecipeInputs { len, goods, qty }
}

pub const RECIPE_INPUTS: [RecipeInputs; RECIPE_COUNT] = [
    build_inputs(&RECIPES[0]),
    build_inputs(&RECIPES[1]),
    build_inputs(&RECIPES[2]),
    build_inputs(&RECIPES[3]),
    build_inputs(&RECIPES[4]),
    build_inputs(&RECIPES[5]),
    build_inputs(&RECIPES[6]),
    build_inputs(&RECIPES[7]),
    build_inputs(&RECIPES[8]),
    build_inputs(&RECIPES[9]),
    build_inputs(&RECIPES[10]),
    build_inputs(&RECIPES[11]),
    build_inputs(&RECIPES[12]),
    build_inputs(&RECIPES[13]),
];

/// 配方的输出商品稀疏列表（最多 2 项，供热路径完成入库）。
#[derive(Clone, Copy, Debug)]
pub struct RecipeOutputs {
    pub len: u8,
    pub goods: [GoodId; 4],
    pub qty: [i32; 4],
}

const fn build_outputs(r: &Recipe) -> RecipeOutputs {
    let mut goods = [0u8; 4];
    let mut qty = [0i32; 4];
    let mut len = 0u8;
    let mut i = 0usize;
    while i < 16 {
        let q = r.outputs.as_array()[i];
        if q > 0 {
            goods[len as usize] = i as u8;
            qty[len as usize] = q;
            len += 1;
        }
        i += 1;
    }
    RecipeOutputs { len, goods, qty }
}

pub const RECIPE_OUTPUTS: [RecipeOutputs; RECIPE_COUNT] = [
    build_outputs(&RECIPES[0]),
    build_outputs(&RECIPES[1]),
    build_outputs(&RECIPES[2]),
    build_outputs(&RECIPES[3]),
    build_outputs(&RECIPES[4]),
    build_outputs(&RECIPES[5]),
    build_outputs(&RECIPES[6]),
    build_outputs(&RECIPES[7]),
    build_outputs(&RECIPES[8]),
    build_outputs(&RECIPES[9]),
    build_outputs(&RECIPES[10]),
    build_outputs(&RECIPES[11]),
    build_outputs(&RECIPES[12]),
    build_outputs(&RECIPES[13]),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goods::{ACTIVE_GOOD, COIN, GOOD_COUNT};

    #[test]
    fn recipe_table_is_valid() {
        assert!(RECIPE_COUNT >= 8);
        let mut names = std::collections::BTreeSet::new();
        for (i, r) in RECIPES.iter().enumerate() {
            assert_eq!(r.id as usize, i);
            assert!(names.insert(r.name), "duplicate recipe name {}", r.name);
            assert!(r.labor_ticks > 0);
            let out_sum: i32 = r.outputs.iter().sum();
            assert!(out_sum > 0, "recipe {} has no outputs", r.name);
            assert!(r.outputs[r.output_good] > 0, "{} primary output missing", r.name);
            // 输入/输出数量非负
            assert!(r.inputs.iter().all(|&v| v >= 0));
            assert!(r.outputs.iter().all(|&v| v >= 0));
            // 稀疏列表与 GoodMap 一致
            let ins = &RECIPE_INPUTS[i];
            let outs = &RECIPE_OUTPUTS[i];
            let mut in_sum = 0;
            for k in 0..ins.len as usize {
                assert_eq!(r.inputs[ins.goods[k]], ins.qty[k]);
                in_sum += ins.qty[k];
            }
            assert_eq!(in_sum, r.inputs.iter().sum::<i32>());
            let mut out_check = 0;
            for k in 0..outs.len as usize {
                assert_eq!(r.outputs[outs.goods[k]], outs.qty[k]);
                out_check += outs.qty[k];
            }
            assert_eq!(out_check, out_sum);
        }
    }

    #[test]
    fn every_active_good_has_a_producer() {
        for g in 0..GOOD_COUNT {
            // 每种活跃商品至少被一条配方产出（主产出或副产物）
            let produced_by_some = RECIPES.iter().any(|r| r.outputs[g as GoodId] > 0);
            if ACTIVE_GOOD[g] {
                assert!(produced_by_some, "active good {g} has no producing recipe");
            }
            if let Some(ridx) = PRODUCER_RECIPE[g] {
                let r = &RECIPES[ridx as usize];
                assert!(r.outputs[g as GoodId] > 0, "producer for {g} does not output it");
            }
        }
        // Hide 为副产物，不单独派单（避免与 Meat 双驱动过产）
        assert!(PRODUCER_RECIPE[crate::goods::HIDE as usize].is_none());
        // 任务要求的 8 类配方全部存在
        let names: Vec<&str> = RECIPES.iter().map(|r| r.name).collect();
        for need in [
            "BakeBread",
            "SawPlank",
            "QuarryStone",
            "ForgeTool",
            "WeaveCloth",
            "BrewMedicine",
            "BrewWine",
            "SmeltIngot",
        ] {
            assert!(names.contains(&need), "missing recipe {need}");
        }
        // Coin 为 T2 预留槽：无配方产出
        assert!(PRODUCER_RECIPE[COIN as usize].is_none());
    }
}
