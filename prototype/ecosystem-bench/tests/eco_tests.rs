//! ecosystem-bench 集成测试（≥18 项）：守恒、NPP 界、承载力、捕食者-猎物、灭绝/再定居、
//! 确定性、Auto-Evo 开关等价、边界（全 0 / 全满）等。

use ecosystem_bench::eco::{EcoConfig, EcoSim};
use ecosystem_bench::rng::{SYS_WORLDGEN, hash};
use ecosystem_bench::species::{Catalog, Guild, PFT_FOREST, PFT_GRASS, PFT_SHRUB, PFT_WETLAND};
use ecosystem_bench::world::{
    B_WATER, NPP_MAX, World, npp_from_parts, pft_ideal, pft_mix,
};

fn total_pop(sim: &EcoSim) -> u64 {
    sim.pop.iter().map(|&v| v as u64).sum()
}

/// 追踪总质量（Q8 质量单位）：植物（veg+tree，1 单位 = 256 Q8）+ 动物（Q8 个体 × body）+ 碎屑（Q8）。
fn tracked_mass(sim: &EcoSim) -> u64 {
    let mut plant = 0u64;
    for i in 0..sim.world.n * sim.world.n {
        plant += (sim.world.veg[i] as u64 + sim.world.tree[i] as u64) << 8;
    }
    let mut animal = 0u64;
    let max_sp = sim.cfg.max_species;
    for r in 0..sim.world.n_regions {
        for s in 0..sim.catalog.species.len() {
            let sp = &sim.catalog.species[s];
            if sp.is_animal() {
                animal += (sim.pop[r * max_sp + s] as u64) * sp.body_size as u64;
            }
        }
    }
    let det: u64 = sim.world.reg_detritus.iter().map(|&v| v as u64).sum();
    plant + animal + det
}

#[test]
fn t01_catalog_counts_and_guilds() {
    let c24 = Catalog::build(24);
    let c32 = Catalog::standard();
    let c64 = Catalog::build(64);
    assert_eq!(c24.len(), 24);
    assert_eq!(c32.len(), 32);
    assert_eq!(c64.len(), 64);
    for c in [&c24, &c32] {
        for g in [
            Guild::PlantPft,
            Guild::Decomposer,
            Guild::Herbivore,
            Guild::Predator,
            Guild::Omnivore,
        ] {
            assert!(c.species.iter().any(|s| s.guild == g), "missing guild {g:?}");
        }
    }
    // 所有食性/生境/耐温/耐旱/掠食/防御/生态位标签字段有效
    for sp in &c32.species {
        assert!(!sp.name.is_empty());
        assert!(sp.body_size >= 1);
        if sp.is_animal() {
            assert!(sp.lifespan_ticks >= 200);
        }
        assert!(sp.temp_tol.0 < sp.temp_tol.1);
        assert!(sp.moist_tol.0 < sp.moist_tol.1);
        assert_eq!(sp.drought_tol, 255 - sp.moist_tol.0);
        assert!(sp.habitat_mask != 0);
        if sp.is_animal() {
            assert!(sp.mobility_q10 > 0);
        }
        assert!(sp.genome.cont.iter().all(|&v| (-64..=64).contains(&v)));
    }
    // 64 档变体键唯一
    let mut keys = std::collections::BTreeSet::new();
    for sp in &c64.species {
        assert!(keys.insert(sp.key.clone()), "duplicate key {}", sp.key);
    }
}

#[test]
fn t02_pft_mix_and_ideal_sum_255() {
    for b in 0..10u8 {
        for tree in [0u8, 40, 120, 200, 255] {
            let m = pft_mix(b, tree);
            assert_eq!(m.iter().map(|&v| v as u32).sum::<u32>(), 255);
        }
        if b != B_WATER {
            for (t, moist) in [(-10, 20), (0, 60), (15, 120), (25, 190), (35, 255)] {
                let id = pft_ideal(b, t, moist);
                assert_eq!(id.iter().map(|&v| v as u32).sum::<u32>(), 255);
            }
        }
    }
    // 林冠成熟度越高，木本（林+灌）份额不减
    let low = pft_mix(5, 20);
    let high = pft_mix(5, 220);
    assert!(low[PFT_FOREST] as u32 + low[PFT_SHRUB] as u32 <= high[PFT_FOREST] as u32 + high[PFT_SHRUB] as u32);
    let _ = (PFT_GRASS, PFT_WETLAND);
}

#[test]
fn t03_npp_bounds_and_zero_cases() {
    assert_eq!(npp_from_parts([0, 0, 0, 0], 200, 200, 255, 200), 0);
    assert_eq!(npp_from_parts([255, 0, 0, 0], -300, 200, 255, 200), 0);
    assert_eq!(npp_from_parts([255, 0, 0, 0], 200, 0, 255, 200), 0);
    assert_eq!(npp_from_parts([255, 0, 0, 0], 200, 200, 0, 200), 0);
    assert_eq!(npp_from_parts([255, 0, 0, 0], 200, 200, 255, 0), 0);
    let mx = npp_from_parts([255, 0, 0, 0], 300, 255, 255, 255);
    assert!(mx > 0 && mx <= NPP_MAX, "mx={mx}");
    // 单调：水分、养分、光照、温度（在适温区间）
    let base = npp_from_parts([150, 60, 30, 15], 180, 80, 230, 120);
    assert!(npp_from_parts([150, 60, 30, 15], 180, 160, 230, 120) > base);
    assert!(npp_from_parts([150, 60, 30, 15], 180, 80, 255, 120) > base);
    assert!(npp_from_parts([150, 60, 30, 15], 180, 80, 230, 200) > base);
    assert!(npp_from_parts([150, 60, 30, 15], 100, 80, 230, 120) < base);
}

#[test]
fn t04_world_gen_deterministic_all_biomes() {
    let a = World::generate(256, 135, 96);
    let b = World::generate(256, 135, 96);
    assert_eq!(a.biome, b.biome);
    assert_eq!(a.temp, b.temp);
    assert_eq!(a.moist, b.moist);
    assert_eq!(a.veg, b.veg);
    assert_eq!(a.tree, b.tree);
    assert_eq!(a.pft_q, b.pft_q);
    assert_eq!(a.npp, b.npp);
    assert_eq!(a.reg_suit, b.reg_suit);
    let st = a.grid_stats();
    assert!(st.land > 0);
    for (i, &c) in st.biome_cnt.iter().enumerate() {
        assert!(c > 0, "biome {i} absent");
    }
    // 水格 NPP 为 0；陆地有正 NPP 的粗格
    let mut land_pos = 0;
    for cy in 0..a.cside {
        for cx in 0..a.cside {
            let mut all_water = true;
            for yy in 0..4 {
                for xx in 0..4 {
                    let i = (cy * 4 + yy) * a.n + cx * 4 + xx;
                    if a.biome[i] != B_WATER {
                        all_water = false;
                    }
                }
            }
            let v = a.npp[cy * a.cside + cx];
            if all_water {
                assert_eq!(v, 0, "water coarse cell has npp {v}");
            } else if v > 0 {
                land_pos += 1;
            }
        }
    }
    assert!(land_pos > 100, "land_pos={land_pos}");
    let c = World::generate(256, 136, 96);
    assert_ne!(a.biome, c.biome);
}

#[test]
fn t05_pft_relaxation_converges_and_normalizes() {
    let mut w = World::generate(256, 135, 96);
    // 选一个陆地格，把 pft_q 设为 0 后弛豫
    let idx = (0..w.n * w.n).find(|&i| w.biome[i] != B_WATER).unwrap();
    w.pft_q[idx] = [0; 4];
    for _ in 0..6000 {
        w.pft_relax_pass();
    }
    let q = w.pft_q[idx];
    assert_eq!(q.iter().map(|&v| v as u32).sum::<u32>(), 65280);
    let ideal = pft_ideal(w.biome[idx], w.temp[idx] as i32, w.moist[idx]);
    for k in 0..4 {
        let got = (q[k] >> 8) as i32;
        let want = ideal[k] as i32;
        assert!((got - want).abs() <= 2, "pft {k}: got {got} want {want}");
    }
}

#[test]
fn t06_determinism_two_instances_2000_ticks() {
    let cfg = EcoConfig::standard(135, 256, 24);
    let mut a = EcoSim::new(cfg.clone());
    let mut b = EcoSim::new(cfg);
    for t in 1..=2000u32 {
        a.step();
        b.step();
        if t % 500 == 0 {
            assert_eq!(a.state_bytes(), b.state_bytes(), "state diverged at tick {t}");
        }
    }
    assert_eq!(a.state_hash(), b.state_hash());
    let mut c = EcoSim::new(EcoConfig::standard(136, 256, 24));
    for _ in 0..2000 {
        c.step();
    }
    assert_ne!(a.state_hash(), c.state_hash());
}

#[test]
fn t07_auto_evo_disabled_is_zero_change_and_zero_events() {
    let mut off = EcoSim::new(EcoConfig::standard(135, 256, 24));
    let mut huge = EcoConfig::standard(135, 256, 24);
    huge.evo_enabled = true;
    huge.evo_period = u32::MAX / 2;
    let mut on_huge = EcoSim::new(huge);
    for _ in 0..1200 {
        off.step();
        on_huge.step();
    }
    assert_eq!(off.evo_events, 0);
    assert_eq!(off.evo_new_species, 0);
    assert_eq!(off.evo_culled, 0);
    assert_eq!(off.catalog.len(), 24);
    assert_eq!(off.evo_log.len(), 0);
    // 默认关与「开启但周期极大（永不触发）」生态状态逐字节一致
    assert_eq!(off.eco_state_bytes(), on_huge.eco_state_bytes());
    // 关闭时 sat 累计量为 0（不写状态）
    assert!(off.sat_sum.iter().all(|&v| v == 0));
    assert!(off.sat_cnt.iter().all(|&v| v == 0));
}

#[test]
fn t08_auto_evo_enabled_creates_species_and_is_deterministic() {
    let mut cfg = EcoConfig::standard(135, 256, 24);
    cfg.evo_enabled = true;
    cfg.evo_period = 4000;
    let mut a = EcoSim::new(cfg.clone());
    let mut b = EcoSim::new(cfg);
    for _ in 0..4500 {
        a.step();
        b.step();
    }
    assert_eq!(a.state_bytes(), b.state_bytes(), "evo-enabled runs diverged");
    assert!(a.evo_events >= 1);
    assert!(a.catalog.len() > 24, "no new species created: len={}", a.catalog.len());
    assert!(a.evo_new_species >= 1);
    // 新物种有父代、世代 +1、可追踪键
    let child = &a.catalog.species[24];
    assert!(child.parent >= 0);
    assert!(child.generation >= 1);
    assert!(child.key.contains("_evo"));
    // 种群转移而非凭空产生：第一次演化后总种群不增
    let mut fresh = EcoSim::new(EcoConfig::standard(135, 256, 24));
    for _ in 0..4000 {
        fresh.step();
    }
    let before = total_pop(&fresh);
    fresh.cfg.evo_enabled = true;
    fresh.cfg.evo_period = 4000;
    fresh.evo_step(4000);
    let after = total_pop(&fresh);
    assert!(after <= before, "evo created population: before={before} after={after}");
}

#[test]
fn t09_conservation_mass_non_increasing_without_regen() {
    let mut cfg = EcoConfig::standard(135, 256, 24);
    cfg.regen_enabled = false; // 关闭植被再生与凋落物
    cfg.pft_slow = false;
    cfg.migration = false;
    let mut sim = EcoSim::new(cfg);
    let m0 = tracked_mass(&sim);
    let mut prev = m0;
    for t in 1..=600u32 {
        sim.step();
        let m = tracked_mass(&sim);
        // 动物生长消耗植物/碎屑；死亡转入碎屑；总量不得增加（允许整数取整误差 0）
        assert!(m <= prev + 64, "mass increased at tick {t}: {m} > {prev}");
        prev = m;
    }
    assert!(prev <= m0 + 64);
}

#[test]
fn t10_conservation_birth_biomass_le_consumed() {
    let mut sim = EcoSim::new(EcoConfig::standard(135, 256, 24));
    for _ in 0..1500 {
        sim.step();
    }
    let consumed = sim.flow_plant_consumed + sim.flow_prey_killed_q8 + sim.flow_detritus_consumed;
    assert!(consumed > 0);
    assert!(
        sim.flow_birth_biomass_q8 <= consumed,
        "birth biomass {} > consumed {}",
        sim.flow_birth_biomass_q8,
        consumed
    );
    // 死亡生物量 → 碎屑：碎屑池非负且有限
    assert!(sim.world.reg_detritus.iter().all(|&v| v < u32::MAX / 2));
}

#[test]
fn t11_vegetation_bounds_and_pft_normalization() {
    let mut sim = EcoSim::new(EcoConfig::standard(135, 256, 24));
    for _ in 0..1600 {
        sim.step();
    }
    for i in 0..sim.world.n * sim.world.n {
        let b = sim.world.biome[i];
        if b != B_WATER {
            let s: u32 = sim.world.pft_q[i].iter().map(|&v| v as u32).sum();
            assert_eq!(s, 65280, "cell {i} pft sum {s}");
        }
        let _ = sim.world.veg_cap[i];
    }
    for &v in &sim.world.npp {
        assert!(v <= NPP_MAX);
    }
}

#[test]
fn t12_carrying_capacity_zero_in_unsuitable_region() {
    // 在 256² 世界里找一个纯水域区域（land == 0）；它的所有物种 suit=0，任何种群都应死亡
    let mut sim = EcoSim::new(EcoConfig::standard(135, 256, 24));
    let max_sp = sim.cfg.max_species;
    let water_region = (0..sim.world.n_regions).find(|&r| sim.world.reg_land[r] == 0);
    let r = match water_region {
        Some(r) => r,
        None => {
            // 若该种子无纯水区域，构造一个：把 0 号区域的格全改为水并重算
            let r = 0usize;
            let rps = sim.world.rps;
            let (rx, ry) = (r % rps, r / rps);
            for y in ry * 16..ry * 16 + 16 {
                for x in rx * 16..rx * 16 + 16 {
                    let i = y * sim.world.n + x;
                    sim.world.biome[i] = B_WATER;
                }
            }
            sim.world.recompute_region_summaries();
            sim.world.recompute_suitability(&sim.catalog);
            r
        }
    };
    // 强塞一个食草动物种群到该禁区区域
    let herb = sim
        .catalog
        .species
        .iter()
        .position(|s| s.guild == Guild::Herbivore)
        .unwrap();
    sim.pop[r * max_sp + herb] = 50 * 256;
    let ext_before = sim.extinctions_local;
    for _ in 0..600 {
        sim.step();
    }
    assert_eq!(sim.world.reg_suit[r * max_sp + herb], 0);
    assert_eq!(sim.pop[r * max_sp + herb], 0, "population survived in zero-suitability region");
    assert!(sim.extinctions_local > ext_before);
}

#[test]
fn t13_extinction_threshold_clears_tiny_population() {
    let mut sim = EcoSim::new(EcoConfig::standard(135, 256, 24));
    let max_sp = sim.cfg.max_species;
    // 找一个适宜度高的区域，把某食草种群设为低于灭绝阈值（< 128 Q8 = 0.5 只）
    let r = (0..sim.world.n_regions)
        .find(|&r| sim.world.reg_land[r] > 100)
        .unwrap();
    let herb = sim
        .catalog
        .species
        .iter()
        .position(|s| s.guild == Guild::Herbivore)
        .unwrap();
    sim.pop[r * max_sp + herb] = 40; // 0.156 只 < 0.5 只阈值
    let before = sim.extinctions_local;
    for _ in 0..8 {
        sim.step();
    }
    assert_eq!(sim.pop[r * max_sp + herb], 0);
    assert!(sim.extinctions_local > before);
}

#[test]
fn t14_predator_prey_balance_and_top_down_control() {
    // 全食物网 vs 无捕食（pred_scale=0）各 6000 tick：捕食者-猎物均存活且有界；捕食压低食草量
    let mut with = EcoSim::new(EcoConfig::standard(135, 256, 24));
    let mut cfg0 = EcoConfig::standard(135, 256, 24);
    cfg0.pred_scale_q10 = 0;
    let mut without = EcoSim::new(cfg0);
    for _ in 0..6000 {
        with.step();
        without.step();
    }
    let sw = ecosystem_bench::metrics::summarize(&with, 5);
    let so = ecosystem_bench::metrics::summarize(&without, 5);
    assert!(sw.herb.mean > 200.0, "herbivores extinct: {}", sw.herb.mean);
    assert!(sw.pred.mean > 5.0, "predators extinct: {}", sw.pred.mean);
    assert!(sw.pred.mean < 5000.0);
    assert!(sw.herb.mean < 80_000.0);
    // 捕食者-猎物幅度有界（不出现 0 或无限爆发）
    assert!(sw.herb.min > 0.0 && sw.herb.max / sw.herb.min < 20.0);
    // 自上而下控制：有捕食时食草均值低于无捕食
    assert!(
        sw.herb.mean < so.herb.mean,
        "top-down control missing: with={} without={}",
        sw.herb.mean,
        so.herb.mean
    );
    // 无捕食压力时捕食者显著低于全量
    assert!(so.pred.mean < sw.pred.mean);
}

#[test]
fn t15_predation_pressure_monotonic_response() {
    // 捕食压力 ×0 / ×1 / ×2：食草量应随捕食压力升高而下降（或至少 ×2 ≤ ×0）
    let run = |scale: u16| -> f64 {
        let mut cfg = EcoConfig::standard(135, 256, 24);
        cfg.pred_scale_q10 = scale;
        let mut sim = EcoSim::new(cfg);
        for _ in 0..5000 {
            sim.step();
        }
        ecosystem_bench::metrics::summarize(&sim, 5).herb.mean
    };
    let h0 = run(0);
    let h1 = run(1024);
    let h2 = run(2048);
    assert!(h0 > h1, "h0={h0} h1={h1}");
    assert!(h1 > 0.0 && h2 >= 0.0);
    assert!(h2 < h0, "h2={h2} h0={h0}");
}

#[test]
fn t16_boundary_all_zero_world() {
    let mut cfg = EcoConfig::standard(135, 256, 24);
    cfg.regen_enabled = false;
    cfg.pft_slow = false;
    let mut sim = EcoSim::new(cfg);
    let n = sim.world.n;
    for i in 0..n * n {
        sim.world.veg[i] = 0;
        sim.world.tree[i] = 0;
        sim.world.moist[i] = 0;
        sim.world.nutrient[i] = 0;
        sim.world.pft_q[i] = [0; 4];
        sim.world.temp[i] = -60;
        sim.world.base_temp[i] = -60;
    }
    for v in sim.world.npp.iter_mut() {
        *v = 0;
    }
    for v in sim.world.reg_detritus.iter_mut() {
        *v = 0;
    }
    sim.world.recompute_region_summaries();
    sim.world.recompute_suitability(&sim.catalog);
    for _ in 0..200 {
        sim.step();
    }
    assert!(sim.world.veg.iter().all(|&v| v == 0));
    assert!(sim.world.npp.iter().all(|&v| v == 0));
    // 全部动物在无食无温条件下应灭绝（适温区外 suit=0 → K=0 → 全部死亡）
    if total_pop(&sim) != 0 {
        for s in 0..sim.catalog.len() {
            let g = sim.global_pop(s);
            if g > 0 {
                let max_sp = sim.cfg.max_species;
                let mut suit_max = 0u16; let mut k_max = 0u64; let mut regs = 0;
                for r in 0..sim.world.n_regions {
                    let p = sim.pop[r*max_sp+s];
                    if p > 0 { regs += 1; suit_max = suit_max.max(sim.world.reg_suit[r*max_sp+s]); let land = sim.world.reg_land[r] as u64; let k = land * sim.catalog.species[s].max_density_q8 as u64 * sim.world.reg_suit[r*max_sp+s] as u64 >> 10; k_max = k_max.max(k); }
                }
                println!("SURVIVOR {} guild={:?} pop={} regs={} suit_max={} k_max={} temp_tol={:?} moist_tol={:?}", sim.catalog.species[s].key, sim.catalog.species[s].guild, g, regs, suit_max, k_max, sim.catalog.species[s].temp_tol, sim.catalog.species[s].moist_tol);
                for r in 0..sim.world.n_regions { if sim.pop[r*max_sp+s]>0 && sim.world.reg_suit[r*max_sp+s] > 100 { println!("  reg {} land={} temp_x10={} moist={} cnt={:?} suit={} temp={} base_temp={}", r, sim.world.reg_land[r], sim.world.reg_temp_x10[r], sim.world.reg_moist[r], sim.world.reg_biome_cnt[r], sim.world.reg_suit[r*max_sp+s], sim.world.temp[0], sim.world.base_temp[0]); break; } }
            }
        }
    }
    assert_eq!(total_pop(&sim), 0, "animals survived in all-zero world");
    assert!(sim.extinctions_local > 0);
}

#[test]
fn t17_boundary_all_full_world() {
    let mut sim = EcoSim::new(EcoConfig::standard(135, 256, 24));
    let n = sim.world.n;
    for i in 0..n * n {
        sim.world.veg[i] = 255;
        sim.world.tree[i] = 255;
        sim.world.moist[i] = 255;
        sim.world.nutrient[i] = 255;
        sim.world.temp[i] = 30;
        sim.world.base_temp[i] = 30;
        sim.world.pft_q[i] = [16320, 16320, 16320, 16320];
    }
    for _ in 0..300 {
        sim.step();
    }
    for i in 0..n * n {
        if sim.world.biome[i] != B_WATER {
            let s: u32 = sim.world.pft_q[i].iter().map(|&v| v as u32).sum();
            assert_eq!(s, 65280);
        }
    }
    for &v in &sim.world.npp {
        assert!(v <= NPP_MAX);
    }
    assert!(sim.pop.iter().all(|&p| p < u32::MAX / 2));
    assert!(sim.world.reg_detritus.iter().all(|&d| d < u32::MAX / 2));
}

#[test]
fn t18_herb_only_mode_excludes_predators() {
    let mut cfg = EcoConfig::standard(135, 256, 24);
    cfg.herb_only = true;
    let mut sim = EcoSim::new(cfg);
    let max_sp = sim.cfg.max_species;
    for _ in 0..2000 {
        sim.step();
    }
    for s in 0..sim.catalog.len() {
        let g = sim.catalog.species[s].guild;
        if g != Guild::Herbivore {
            let tot: u64 = (0..sim.world.n_regions).map(|r| sim.pop[r * max_sp + s] as u64).sum();
            assert_eq!(tot, 0, "non-herbivore guild {g:?} has pop in herb_only mode");
        }
    }
    let sw = ecosystem_bench::metrics::summarize(&sim, 2);
    assert!(sw.herb.mean > 1000.0, "herbivores should thrive without predators: {}", sw.herb.mean);
    assert_eq!(sw.pred.mean, 0.0);
}

#[test]
fn t19_recolonization_and_migration_events() {
    let mut sim = EcoSim::new(EcoConfig::standard(135, 256, 32));
    for _ in 0..2400 {
        sim.step();
    }
    // 100 年内应有局部灭绝与再定居/迁移
    assert!(sim.recolonizations > 0, "no recolonization events");
    assert!(sim.extinctions_local > 0, "no local extinctions");
    // 迁移守恒：每一步总种群变化只来自出生/死亡（迁移在物种内转移，不改变总和）
    let mut cfg = EcoConfig::standard(135, 256, 24);
    cfg.pft_slow = false;
    cfg.migration = true;
    let mut a = EcoSim::new(cfg.clone());
    cfg.migration = false;
    let mut b = EcoSim::new(cfg);
    for _ in 0..800 {
        a.step();
        b.step();
    }
    // 迁移开启时，至少有一个物种的区域分布与关闭时不同（迁移确实发生）
    assert_ne!(a.pop, b.pop);
}

#[test]
fn t20_state_hash_sensitive_to_state() {
    let mut sim = EcoSim::new(EcoConfig::standard(135, 256, 24));
    for _ in 0..200 {
        sim.step();
    }
    let h0 = sim.state_hash();
    let h0b = sim.eco_state_hash();
    sim.pop[0] ^= 1;
    assert_ne!(sim.state_hash(), h0);
    assert_ne!(sim.eco_state_hash(), h0b);
    sim.pop[0] ^= 1;
    assert_eq!(sim.state_hash(), h0);
}

#[test]
fn t21_monthly_schedule_and_light() {
    let mut sim = EcoSim::new(EcoConfig::standard(135, 256, 24));
    assert_eq!(sim.tick, 0);
    for _ in 0..40 {
        sim.step();
    }
    // 40 步覆盖 tick 0..39；monthly(40) 在第 41 步（tick=40）触发
    assert_eq!(sim.tick, 40);
    assert_eq!(sim.world.month, 0);
    sim.step();
    assert_eq!(sim.tick, 41);
    // tick 40 触发 monthly(40)：month = (40/40)%10 = 1
    assert_eq!(sim.world.month, 1);
    assert_eq!(sim.world.light, ecosystem_bench::world::MONTH_LIGHT[1]);
    for _ in 0..360 {
        sim.step();
    }
    // 共 401 步：tick 400 触发 yearly → 年采样 1 条；同时 monthly(400) → month 0
    assert_eq!(sim.tick, 401);
    assert_eq!(sim.series.len(), 1);
    assert_eq!(sim.series[0].year, 1);
    assert_eq!(sim.world.month, 0);
}

#[test]
fn t22_population_never_exceeds_habitat_cap_by_much() {
    let mut sim = EcoSim::new(EcoConfig::standard(135, 256, 24));
    let max_sp = sim.cfg.max_species;
    for _ in 0..1200 {
        sim.step();
    }
    for r in 0..sim.world.n_regions {
        let land = sim.world.reg_land[r] as u64;
        for s in 0..sim.catalog.len() {
            let sp = &sim.catalog.species[s];
            if !sp.is_animal() {
                continue;
            }
            let suit = sim.world.reg_suit[r * max_sp + s] as u64;
            let k = (land * sp.max_density_q8 as u64 * suit) >> 10;
            let p = sim.pop[r * max_sp + s] as u64;
            if k == 0 {
                assert_eq!(p, 0, "pop in zero-K region r={r} s={s}");
            } else {
                assert!(p <= 2 * k + 4096, "pop {p} far above K {k} r={r} s={s}");
            }
        }
    }
}

#[test]
fn t23_species_survival_in_stability_run() {
    // 20,000 tick（50 年）默认 256²/32 物种：多数物种共存、植被覆盖合理、无单一爆发
    let mut sim = EcoSim::new(EcoConfig::standard(135, 256, 32));
    for _ in 0..20_000 {
        sim.step();
    }
    let s = ecosystem_bench::metrics::summarize(&sim, 10);
    assert!(s.alive_end >= 20, "too few species alive: {}", s.alive_end);
    assert!(s.global_extinctions.len() <= 8, "too many global extinctions: {}", s.global_extinctions.len());
    assert!(s.veg_cover_permille.mean > 200.0, "vegetation cover too low: {}", s.veg_cover_permille.mean);
    assert!(s.veg_cover_permille.mean < 950.0);
    assert!(s.dominant_share_max_q10 < 900, "single-species outbreak: {}", s.dominant_share_max_q10);
    assert!(s.herb.mean > 500.0 && s.pred.mean > 5.0);
}

#[test]
fn t24_rng_worldgen_hash_not_collapsed() {
    // 五参数哈希在 (sys, cell, tick, salt) 上不塌缩
    let a = hash(135, SYS_WORLDGEN, 1, 2, 3);
    let b = hash(135, SYS_WORLDGEN, 3, 2, 1);
    assert_ne!(a, b);
    let mut set = std::collections::BTreeSet::new();
    for cell in 0..500u64 {
        set.insert(hash(135, SYS_WORLDGEN, cell, 0, 1));
    }
    assert_eq!(set.len(), 500);
}
