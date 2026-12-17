//! 生态模拟主体（D-07 三层）：
//! - ① 物种目录 + 表型变异：`Catalog`（见 `species.rs`）；
//! - ② 植被 PFT + NPP 慢层：`World`（见 `world.rs`），本文件负责调度与放牧耦合；
//! - ③ 离屏 Auto-Evo-lite：`evo_step`，默认关闭（`evo_enabled = false`）。
//!
//! 时间分频（对齐 R0 C-02/SYS 表与 04 §1.1）：
//! - `ECOLOGY`(0x0060) 每 4 tick，区域 `r % 4 == tick % 4` 错峰；
//! - `VEGETATION`(0x0061) + `GRAZE`(0x0062) 每 10 tick，区域 `r % 10 == tick % 10` 错峰；
//! - 月度慢层（NPP/气候/PFT 弛豫/适宜度/迁移）每 40 tick（10 月/年）；
//! - 年度（顶极树弛豫/年采样/账本）每 400 tick；
//! - `EVO`(0x0076) 每 `evo_period` tick（默认 4000，且 `evo_enabled = false` 时零调用）。
//!
//! 全整数/定点：种群 Q8 个体（256 = 1 只），食料/碎屑 Q8 质量，适宜度/饱腹 Q10。

use crate::rng::{
    Rng, SYS_EVO, SYS_MIGRATION, chance_permille, derive_seed, fnv1a64,
};
use crate::species::{
    Catalog, Guild, SpeciesPrototype, mutate_species, suitability_q10,
};
use crate::world::World;

#[derive(Clone, Debug)]
pub struct EcoConfig {
    pub seed: u64,
    pub n: usize,
    pub n_species: usize,
    pub max_species: usize,
    /// 月度慢层开关：气候（temp/moist/light）+ 粗格 NPP + 每格 cap + PFT 弛豫 + 区域汇总/适宜度 + 年度顶极树弛豫 + 凋落物。
    pub pft_slow: bool,
    /// 仅草食模式：只激活食草 guild（捕食/杂食/分解者清零且不参与调度）。
    pub herb_only: bool,
    /// Auto-Evo-lite 开关（默认 false）。
    pub evo_enabled: bool,
    /// Auto-Evo-lite 周期（tick；默认 4000 = 10 年）。
    pub evo_period: u32,
    pub migration: bool,
    /// 植被再生/凋落物（守恒测试关闭）。
    pub regen_enabled: bool,
    /// 区域级灭绝阈值（Q8 个体；默认 2 只 = 512；04 §6.4 为 5，见 README 偏差）。
    pub extinct_threshold_q8: u32,
    /// 初始播种量（Q8 个体/区域，suit=1024 时）。
    pub start_pop_q8: u32,
    /// 捕食压力缩放（Q10；1024 = 原始；敏感性扫描用）。
    pub pred_scale_q10: u16,
}

impl EcoConfig {
    pub fn standard(seed: u64, n: usize, n_species: usize) -> EcoConfig {
        EcoConfig {
            seed,
            n,
            n_species,
            max_species: 96,
            pft_slow: true,
            herb_only: false,
            evo_enabled: false,
            evo_period: 4000,
            migration: true,
            regen_enabled: true,
            extinct_threshold_q8: 128,
            start_pop_q8: 24 * 256,
            pred_scale_q10: 1024,
        }
    }
}

/// 年度采样（时间序列；报告用，不入 world_hash）。
#[derive(Clone, Debug)]
pub struct YearSample {
    pub year: u32,
    pub alive_species: u16,
    pub total_animals: u64,
    pub herb: u64,
    pub pred: u64,
    pub omni: u64,
    pub dec: u64,
    pub veg_mean_q8: u64,
    pub tree_mean_q8: u64,
    pub veg_cover_permille: u64,
    pub npp_sum: u64,
    pub extinctions_local: u64,
    pub extinctions_global: u64,
    pub dominant_share_q10: u16,
    pub dominant_species: u16,
    pub species_pop: Vec<u32>,
}

#[derive(Clone, Debug)]
pub struct EvoEvent {
    pub generation: u32,
    pub parent: u16,
    pub child: u16,
    pub fitness_q10: u16,
    pub tick: u32,
}

pub struct EcoSim {
    pub cfg: EcoConfig,
    pub world: World,
    pub catalog: Catalog,
    /// 区域×物种种群（Q8 个体），布局 `r * max_species + s`。
    pub pop: Vec<u32>,
    pub tick: u32,
    // guild 列表（按物种下标升序；Auto-Evo 新增物种后重建）
    pub plant_consumers: Vec<u16>,
    pub predators: Vec<u16>,
    pub decomposers: Vec<u16>,
    pub active_animals: Vec<u16>,
    // 生态步内部 scratch（非状态）
    scratch_sat: Vec<u16>,
    scratch_dg: Vec<u64>,
    scratch_db: Vec<u64>,
    // Auto-Evo 用累计量（仅 evo_enabled 时写入）
    pub sat_sum: Vec<u64>,
    pub sat_cnt: Vec<u64>,
    pub evo_pop_prev: Vec<u64>,
    pub births_acc: Vec<u64>,
    pub deaths_acc: Vec<u64>,
    // 账本/事件计数
    pub extinctions_local: u64,
    pub extinctions_global: u64,
    pub recolonizations: u64,
    pub evo_events: u64,
    pub evo_new_species: u64,
    pub evo_culled: u64,
    pub evo_log: Vec<EvoEvent>,
    // 通量累计（守恒测试/报告）
    pub flow_plant_consumed: u64,
    pub flow_prey_killed_q8: u64,
    pub flow_detritus_consumed: u64,
    pub flow_birth_biomass_q8: u64,
    pub flow_death_biomass_q8: u64,
    pub total_births_q8: u64,
    pub total_deaths_q8: u64,
    pub veg_regen_total: u64,
    pub veg_graze_applied: u64,
    // 时间序列
    pub series: Vec<YearSample>,
    pub ever_alive: Vec<bool>,
    pub year_extinct_global: Vec<(u32, u16)>,
}

impl EcoSim {
    pub fn new(cfg: EcoConfig) -> EcoSim {
        let max_sp = cfg.max_species;
        let mut world = World::generate(cfg.n, cfg.seed, max_sp);
        let catalog = Catalog::build(cfg.n_species);
        world.recompute_suitability(&catalog);
        let n_regions = world.n_regions;
        let mut sim = EcoSim {
            cfg,
            world,
            catalog,
            pop: vec![0; n_regions * max_sp],
            tick: 0,
            plant_consumers: Vec::new(),
            predators: Vec::new(),
            decomposers: Vec::new(),
            active_animals: Vec::new(),
            scratch_sat: vec![0; max_sp],
            scratch_dg: vec![0; max_sp],
            scratch_db: vec![0; max_sp],
            sat_sum: vec![0; max_sp],
            sat_cnt: vec![0; max_sp],
            evo_pop_prev: vec![0; max_sp],
            births_acc: vec![0; max_sp],
            deaths_acc: vec![0; max_sp],
            extinctions_local: 0,
            extinctions_global: 0,
            recolonizations: 0,
            evo_events: 0,
            evo_new_species: 0,
            evo_culled: 0,
            evo_log: Vec::new(),
            flow_plant_consumed: 0,
            flow_prey_killed_q8: 0,
            flow_detritus_consumed: 0,
            flow_birth_biomass_q8: 0,
            flow_death_biomass_q8: 0,
            total_births_q8: 0,
            total_deaths_q8: 0,
            veg_regen_total: 0,
            veg_graze_applied: 0,
            series: Vec::new(),
            ever_alive: vec![false; max_sp],
            year_extinct_global: Vec::new(),
        };
        sim.rebuild_guild_lists();
        sim.seed_initial();
        sim
    }

    /// 按 cfg（herb_only 等）重建 guild 列表。
    pub fn rebuild_guild_lists(&mut self) {
        self.plant_consumers.clear();
        self.predators.clear();
        self.decomposers.clear();
        self.active_animals.clear();
        for (i, sp) in self.catalog.species.iter().enumerate() {
            if !sp.is_animal() {
                continue;
            }
            if self.cfg.herb_only && sp.guild != Guild::Herbivore {
                continue;
            }
            let s = i as u16;
            self.active_animals.push(s);
            if sp.guild.eats_plants() {
                self.plant_consumers.push(s);
            }
            if sp.guild.eats_prey() && !sp.prey.is_empty() {
                self.predators.push(s);
            }
            if sp.guild == Guild::Decomposer {
                self.decomposers.push(s);
            }
        }
    }

    /// 初始播种：适宜区域按适宜度×陆地比例播种 `start_pop_q8`；不活跃物种 `alive=false`。
    fn seed_initial(&mut self) {
        let max_sp = self.cfg.max_species;
        let n_regions = self.world.n_regions;
        let n_sp = self.catalog.species.len();
        let active: Vec<bool> = (0..n_sp)
            .map(|s| self.active_animals.contains(&(s as u16)))
            .collect();
        for s in 0..n_sp {
            if !active[s] {
                self.catalog.species[s].alive = false;
            }
        }
        for r in 0..n_regions {
            let land = self.world.reg_land[r] as u64;
            if land == 0 {
                continue;
            }
            let base = r * max_sp;
            for s in 0..n_sp {
                if !active[s] {
                    continue;
                }
                let suit = self.world.reg_suit[base + s] as u64;
                if suit < 128 {
                    continue;
                }
                // 初始播种 = 该物种在该区域承载量 K 的 guild 比例（Q10）
                let sp = &self.catalog.species[s];
                let k = (land * sp.max_density_q8 as u64 * suit) >> 10;
                let frac: u64 = match sp.guild {
                    Guild::Herbivore => 600,
                    Guild::Predator => 20,
                    Guild::Omnivore => 220,
                    Guild::Decomposer => 180,
                    Guild::PlantPft => 0,
                };
                let mut v = (k * frac) >> 10;
                if sp.guild == Guild::Predator {
                    // 捕食者：仅在适宜度 ≥ 384 且每 4 个区域取 1 个的“初始核心区”播种 1 只（256 Q8），
                    // 之后靠迁移/再定居扩散（避免开局捕食者过密把猎物一次性吃崩）。
                    if suit < 384 || r % 3 != 0 {
                        continue;
                    }
                    v = v.max(256);
                }
                if v >= self.cfg.extinct_threshold_q8 as u64 {
                    self.pop[base + s] = v as u32;
                    self.ever_alive[s] = true;
                }
            }
        }
        for s in 0..n_sp {
            if active[s] {
                let tot: u64 = (0..n_regions).map(|r| self.pop[r * max_sp + s] as u64).sum();
                self.evo_pop_prev[s] = tot;
                if tot == 0 {
                    self.catalog.species[s].alive = false;
                }
            }
        }
    }

    /// 主步进：按分频调度执行一个 tick（调用后 `tick += 1`）。
    pub fn step(&mut self) {
        let tick = self.tick;
        // 1) ECOLOGY（4 tick，区域错峰）
        let p4 = (tick % 4) as usize;
        let n_regions = self.world.n_regions;
        let mut r = p4;
        while r < n_regions {
            self.ecology_region(r);
            r += 4;
        }
        // 2) VEGETATION + GRAZE（10 tick，区域错峰）
        let p10 = (tick % 10) as usize;
        let mut r = p10;
        while r < n_regions {
            if self.cfg.regen_enabled {
                let (rg, cs) = self.world.vegetation_region(r);
                self.veg_regen_total += rg;
                self.veg_graze_applied += cs;
            } else {
                // 守恒测试：无再生，但仍应用放牧债务
                self.apply_graze_only(r);
            }
            r += 10;
        }
        // 3) 月度慢层（40 tick）
        if tick > 0 && tick % 40 == 0 {
            self.monthly(tick);
        }
        // 4) 年度（400 tick）
        if tick > 0 && tick % 400 == 0 {
            self.yearly(tick);
        }
        // 5) Auto-Evo-lite（默认关：仅一次布尔判断，不消费随机、不写状态）
        if self.cfg.evo_enabled && tick > 0 && tick % self.cfg.evo_period.max(1) == 0 {
            self.evo_step(tick);
        }
        self.tick = tick + 1;
    }

    /// 守恒测试用：仅把放牧债务应用到格（无再生、无 grazed 衰减）。
    fn apply_graze_only(&mut self, r: usize) {
        let n = self.world.n;
        let rps = self.world.rps;
        let rx = r % rps;
        let ry = r / rps;
        let x0 = rx * crate::world::RS;
        let y0 = ry * crate::world::RS;
        let rs = crate::world::RS;
        let mut tot_g = 0u64;
        let mut tot_b = 0u64;
        for y in y0..y0 + rs {
            let row = y * n;
            for x in x0..x0 + rs {
                let i = row + x;
                tot_g += self.world.veg[i] as u64;
                tot_b += self.world.tree[i] as u64;
            }
        }
        let debt_g = (self.world.reg_graze_debt_g[r] as u64 >> 8).min(tot_g);
        let mut applied = 0u64;
        if debt_g > 0 && tot_g > 0 {
            for y in y0..y0 + rs {
                let row = y * n;
                for x in x0..x0 + rs {
                    let i = row + x;
                    let v = self.world.veg[i] as u64;
                    if v == 0 {
                        continue;
                    }
                    let take = (debt_g * v / tot_g).min(v);
                    self.world.veg[i] = (v - take) as u8;
                    applied += take;
                }
            }
            let mut left = debt_g - applied;
            if left > 0 {
                'g: for y in y0..y0 + rs {
                    let row = y * n;
                    for x in x0..x0 + rs {
                        let i = row + x;
                        let v = self.world.veg[i] as u64;
                        if v == 0 {
                            continue;
                        }
                        let take = v.min(left);
                        self.world.veg[i] = (v - take) as u8;
                        left -= take;
                        if left == 0 {
                            break 'g;
                        }
                    }
                }
            }
        }
        let debt_b = (self.world.reg_graze_debt_b[r] as u64 >> 8).min(tot_b);
        let mut applied_b = 0u64;
        if debt_b > 0 && tot_b > 0 {
            for y in y0..y0 + rs {
                let row = y * n;
                for x in x0..x0 + rs {
                    let i = row + x;
                    let v = self.world.tree[i] as u64;
                    if v == 0 {
                        continue;
                    }
                    let take = (debt_b * v / tot_b).min(v);
                    self.world.tree[i] = (v - take) as u8;
                    applied_b += take;
                }
            }
            let mut left = debt_b - applied_b;
            if left > 0 {
                'b: for y in y0..y0 + rs {
                    let row = y * n;
                    for x in x0..x0 + rs {
                        let i = row + x;
                        let v = self.world.tree[i] as u64;
                        if v == 0 {
                            continue;
                        }
                        let take = v.min(left);
                        self.world.tree[i] = (v - take) as u8;
                        left -= take;
                        if left == 0 {
                            break 'b;
                        }
                    }
                }
            }
        }
        self.world.reg_graze_debt_g[r] = 0;
        self.world.reg_graze_debt_b[r] = 0;
        let mut vg = 0u64;
        let mut tb = 0u64;
        for y in y0..y0 + rs {
            let row = y * n;
            for x in x0..x0 + rs {
                let i = row + x;
                vg += self.world.veg[i] as u64;
                tb += self.world.tree[i] as u64;
            }
        }
        self.world.reg_veg_q8[r] = (vg << 8) as u32;
        self.world.reg_tree_q8[r] = (tb << 8) as u32;
    }

    /// 区域生态更新（ECOLOGY，每 4 tick 每区域一次）：植物采食 → 捕食 → 分解 → 生长/死亡/灭绝。
    fn ecology_region(&mut self, r: usize) {
        let max_sp = self.cfg.max_species;
        let base = r * max_sp;
        let n_sp = self.catalog.species.len();
        let track_evo = self.cfg.evo_enabled;
        let pred_scale = self.cfg.pred_scale_q10 as u64;
        let world = &mut self.world;
        let catalog = &self.catalog;
        let pop = &mut self.pop;
        let plant_consumers = &self.plant_consumers;
        let predators = &self.predators;
        let decomposers = &self.decomposers;
        let active_animals = &self.active_animals;
        let sat_buf = &mut self.scratch_sat;
        let dg_buf = &mut self.scratch_dg;
        let db_buf = &mut self.scratch_db;
        let sat_sum = &mut self.sat_sum;
        let sat_cnt = &mut self.sat_cnt;
        let births_acc = &mut self.births_acc;
        let deaths_acc = &mut self.deaths_acc;
        let extinctions_local = &mut self.extinctions_local;
        let flow_plant_consumed = &mut self.flow_plant_consumed;
        let flow_prey_killed = &mut self.flow_prey_killed_q8;
        let flow_detritus_consumed = &mut self.flow_detritus_consumed;
        let flow_birth_biomass = &mut self.flow_birth_biomass_q8;
        let flow_death_biomass = &mut self.flow_death_biomass_q8;
        let total_births = &mut self.total_births_q8;
        let total_deaths = &mut self.total_deaths_q8;

        let land = world.reg_land[r] as u64;
        let pool_g0 = world.reg_veg_q8[r] as u64;
        let pool_b0 = world.reg_tree_q8[r] as u64;
        for s in 0..n_sp {
            sat_buf[s] = 0;
            dg_buf[s] = 0;
            db_buf[s] = 0;
        }

        // ---- Phase A：植物采食（食草 + 杂食的植物份额） ----
        let mut total_dg = 0u64;
        let mut total_db = 0u64;
        for &s in plant_consumers.iter() {
            let si = s as usize;
            let n = pop[base + si] as u64;
            if n == 0 {
                continue;
            }
            let sp = &catalog.species[si];
            let plant_share = sp.plant_share_q10 as u64;
            if plant_share == 0 {
                continue;
            }
            let demand = (n * sp.intake_q8 as u64) >> 8; // Q8 食料
            let pd = (demand * plant_share) >> 10;
            let dg = (pd * sp.graze_q10 as u64) >> 10;
            let db = pd - dg;
            dg_buf[si] = dg;
            db_buf[si] = db;
            total_dg += dg;
            total_db += db;
        }
        // Holling II 型采食饱和：`sat = pool / (pool + HALF_K × demand)`（Q10）。
        // 让采食率随standing crop 变化，植被有稳定平衡点（避免“池远大于需求时恒 sat=1 → 过牧崩溃”）。
        const HALF_K: u64 = 12;
        let sat_g = if total_dg > 0 {
            ((pool_g0 * 1024) / (pool_g0 + HALF_K * total_dg)).min(1024)
        } else {
            1024
        };
        let sat_b = if total_db > 0 {
            ((pool_b0 * 1024) / (pool_b0 + HALF_K * total_db)).min(1024)
        } else {
            1024
        };
        let mut consumed_g = 0u64;
        let mut consumed_b = 0u64;
        for &s in plant_consumers.iter() {
            let si = s as usize;
            if pop[base + si] == 0 {
                continue;
            }
            let sp = &catalog.species[si];
            if sp.plant_share_q10 == 0 {
                continue;
            }
            let g = sp.graze_q10 as u64;
            let sat_plant = (sat_g * g + sat_b * (1024 - g)) >> 10;
            sat_buf[si] = sat_plant as u16;
            consumed_g += (dg_buf[si] * sat_g) >> 10;
            consumed_b += (db_buf[si] * sat_b) >> 10;
        }
        let consumed_g = consumed_g.min(pool_g0);
        let consumed_b = consumed_b.min(pool_b0);
        world.reg_veg_q8[r] = (pool_g0 - consumed_g) as u32;
        world.reg_tree_q8[r] = (pool_b0 - consumed_b) as u32;
        world.reg_graze_debt_g[r] = world.reg_graze_debt_g[r].saturating_add(consumed_g as u32);
        world.reg_graze_debt_b[r] = world.reg_graze_debt_b[r].saturating_add(consumed_b as u32);
        *flow_plant_consumed += consumed_g + consumed_b;

        // ---- Phase B：捕食（捕食者 + 杂食的猎物份额；按物种下标顺序结算） ----
        let mut det_pred_add = 0u64;
        for &p in predators.iter() {
            let pi = p as usize;
            let n_p = pop[base + pi] as u64;
            if n_p == 0 {
                continue;
            }
            let sp_p = &catalog.species[pi];
            let demand = (n_p * sp_p.predation_q10 as u64 * pred_scale as u64) >> 20; // Q8 猎物个体（饱和需求）
            if demand == 0 {
                continue;
            }
            // Holling II 功能反应：prey_equiv = Σ 猎物 × 偏好 × (1 − 防御)；enc = attack × prey_equiv；
            // sat = enc / (enc + demand)；kills = demand × sat（低猎物密度时 ~ prey_equiv²/demand，形成避难所）。
            let mut avail = 0u64;
            for &(q, pref) in sp_p.prey.iter() {
                let qi = q as usize;
                let nq = pop[base + qi] as u64;
                if nq == 0 {
                    continue;
                }
                let def = catalog.species[qi].defense_q10 as u64;
                let eff = ((pref as u64) * (1024 - def.min(1024))) >> 10;
                avail += (nq * eff) >> 8;
            }
            let enc = (avail * sp_p.attack_q10 as u64) >> 10;
            let sat_holling = if enc + demand > 0 { ((enc * 1024) / (enc + demand)).min(1024) } else { 1024 };
            let kills = (demand * sat_holling) >> 10;
            let mut allocated = 0u64;
            if kills > 0 && avail > 0 {
                for &(q, pref) in sp_p.prey.iter() {
                    let qi = q as usize;
                    let nq = pop[base + qi] as u64;
                    if nq == 0 {
                        continue;
                    }
                    let def = catalog.species[qi].defense_q10 as u64;
                    let eff = ((pref as u64) * (1024 - def.min(1024))) >> 10;
                    let share = (nq * eff) >> 8;
                    let take = ((kills * share) / avail).min(nq);
                    if take > 0 {
                        pop[base + qi] -= take as u32;
                        allocated += take;
                        // 捕食效率损失 1/8 → 碎屑（Q8 质量）
                        det_pred_add += (take * catalog.species[qi].body_size as u64) >> 3;
                    }
                }
            }
            let sat_prey = ((allocated * 1024) / demand).min(1024);
            let ps = sp_p.plant_share_q10 as u64;
            sat_buf[pi] = if ps > 0 {
                (((sat_buf[pi] as u64) * ps + sat_prey * (1024 - ps)) >> 10) as u16
            } else {
                sat_prey as u16
            };
            *flow_prey_killed += allocated;
        }

        // ---- Phase C：分解者摄食碎屑（共享池，Holling II 饱和：`sat = pool/(pool + 8×总需求)`） ----
        {
            let pool0 = world.reg_detritus[r] as u64;
            let mut total_dd = 0u64;
            for &d in decomposers.iter() {
                let di = d as usize;
                let n = pop[base + di] as u64;
                if n == 0 {
                    continue;
                }
                let sp = &catalog.species[di];
                total_dd += (n * sp.decomp_q10 as u64) >> 10;
            }
            let sat_d = if total_dd > 0 {
                ((pool0 * 1024) / (pool0 + 8 * total_dd)).min(1024)
            } else {
                1024
            };
            let mut eaten_total = 0u64;
            for &d in decomposers.iter() {
                let di = d as usize;
                let n = pop[base + di] as u64;
                if n == 0 {
                    continue;
                }
                let sp = &catalog.species[di];
                let demand = (n * sp.decomp_q10 as u64) >> 10;
                sat_buf[di] = sat_d as u16;
                eaten_total += (demand * sat_d) >> 10;
            }
            let eaten_total = eaten_total.min(pool0);
            world.reg_detritus[r] = (pool0 - eaten_total) as u32;
            *flow_detritus_consumed += eaten_total;
        }
        // 碎屑：捕食效率损失进入 + 自然呼吸衰减 1/1024 每步
        let mut det = world.reg_detritus[r] as u64 + det_pred_add;
        det -= det / 1024;
        world.reg_detritus[r] = det.min(u32::MAX as u64) as u32;

        // ---- Phase D：生长 / 死亡 / 灭绝阈值 ----
        for &s in active_animals.iter() {
            let si = s as usize;
            let sp = &catalog.species[si];
            let n0 = pop[base + si] as u64;
            if n0 == 0 {
                continue;
            }
            let suit = world.reg_suit[r * max_sp + si] as u64;
            let k = (land * sp.max_density_q8 as u64 * suit) >> 10; // Q8 个体
            let sat = sat_buf[si] as u64;
            if track_evo {
                sat_sum[si] += sat;
                sat_cnt[si] += 1;
            }
            let repro = sp.repro_rate_q10 as u64;
            let maint = sp.maint_q10 as u64;
            let mut g: i64 = ((repro * sat) >> 10) as i64
                - ((repro * maint) >> 10) as i64
                - sp.senescence_q10 as i64;
            if k == 0 {
                g = -1024;
            } else if n0 > k {
                let over = (((n0 - k) * 1024) / k).min(1024);
                g -= ((over * 96) >> 10) as i64;
            }
            g = g.clamp(-1024, 1024);
            let body = sp.body_size as u64;
            let mut n = n0;
            if g > 0 {
                let mut births = (n * g as u64) >> 10;
                let ceil = k + k / 4;
                if n >= ceil {
                    births = 0;
                } else {
                    births = births.min(ceil - n);
                }
                if births > 0 {
                    n += births;
                    births_acc[si] += births;
                    *total_births += births;
                    *flow_birth_biomass += (births * body) >> 8;
                }
            } else if g < 0 {
                let deaths = ((n * (-g) as u64) >> 10).min(n);
                if deaths > 0 {
                    n -= deaths;
                    deaths_acc[si] += deaths;
                    *total_deaths += deaths;
                    let dm = (deaths * body) >> 8;
                    *flow_death_biomass += dm;
                    world.reg_detritus[r] = world.reg_detritus[r].saturating_add(dm as u32);
                }
            }
            if n > 0 && n < self.cfg.extinct_threshold_q8 as u64 {
                let dm = (n * body) >> 8;
                deaths_acc[si] += n;
                *total_deaths += n;
                *flow_death_biomass += dm;
                world.reg_detritus[r] = world.reg_detritus[r].saturating_add(dm as u32);
                *extinctions_local += 1;
                n = 0;
            }
            pop[base + si] = n.min(u32::MAX as u64) as u32;
        }
    }

    /// 月度慢层（每 40 tick）：气候 → NPP → 每格 cap → PFT 弛豫 → 区域汇总 → 适宜度 → 凋落物 → 迁移。
    pub fn monthly(&mut self, tick: u32) {
        if self.cfg.pft_slow {
            let month = (tick / 40) % 10;
            self.world.climate_pass(month);
            self.world.npp_pass();
            self.world.update_caps();
            self.world.pft_relax_pass();
            self.world.recompute_region_summaries();
            self.world.recompute_suitability(&self.catalog);
            if self.cfg.regen_enabled {
                let n_regions = self.world.n_regions;
                for r in 0..n_regions {
                    let ns = self.world.region_npp_sum(r);
                    let litter = ns / 2; // Q8 质量/月（≈ NPP 的 0.5‰ 进入凋落物）
                    self.world.reg_detritus[r] =
                        self.world.reg_detritus[r].saturating_add(litter);
                }
            }
        }
        if self.cfg.migration {
            self.migration_step(tick);
        }
    }

    /// 年度（每 400 tick）：顶极树弛豫 + 年度采样。
    pub fn yearly(&mut self, tick: u32) {
        if self.cfg.pft_slow {
            for r in 0..self.world.n_regions {
                self.world.tree_climax_region(r);
            }
        }
        let year = tick / 400;
        self.sample_year(year);
    }

    /// 月度迁移 + 再定居（确定性整数；每物种独立 hash 流）。
    fn migration_step(&mut self, tick: u32) {
        let rps = self.world.rps;
        let n_regions = self.world.n_regions;
        let max_sp = self.cfg.max_species;
        let seed = self.cfg.seed;
        let mut recol = 0u64;
        for &s in self.active_animals.iter() {
            let si = s as usize;
            let mobility = self.catalog.species[si].mobility_q10 as u64;
            // 月迁移率 Q10：mobility × 16 / 1024（mobility=500 → 7.8‰/月）
            let rate_q10 = (mobility * 32) >> 10;
            if rate_q10 == 0 {
                continue;
            }
            for r in 0..n_regions {
                let rx = r % rps;
                let ry = r / rps;
                let n = self.pop[r * max_sp + si] as u64;
                // 小种群不外迁（避免 <1 只的碎片流被灭绝阈值抹掉）；至少 2 只才迁移
                if n < 2 * 256 {
                    continue;
                }
                let mut neighbors = [usize::MAX; 2];
                let mut nn = 0usize;
                if rx + 1 < rps {
                    neighbors[nn] = r + 1;
                    nn += 1;
                }
                if ry + 1 < rps {
                    neighbors[nn] = r + rps;
                    nn += 1;
                }
                for k in 0..nn {
                    let nb = neighbors[k];
                    let suit_nb = self.world.reg_suit[nb * max_sp + si] as u64;
                    if suit_nb < 128 {
                        continue;
                    }
                    let flow = ((((n * rate_q10) >> 10) * suit_nb) >> 10).min(n / 2);
                    // 迁移以整只（256 Q8）为最小传播单位，碎片留在原区
                    if flow >= 256 {
                        self.pop[r * max_sp + si] -= flow as u32;
                        self.pop[nb * max_sp + si] += flow as u32;
                    }
                }
            }
            // 再定居：空白适宜区域从四邻中最大种群迁入（25‰/月）
            for r in 0..n_regions {
                let idx = r * max_sp + si;
                if self.pop[idx] != 0 {
                    continue;
                }
                let suit_r = self.world.reg_suit[idx] as u64;
                if suit_r < 256 {
                    continue;
                }
                let rx = r % rps;
                let ry = r / rps;
                let mut best_nb = usize::MAX;
                let mut best_n = 0u32;
                let mut cand = [usize::MAX; 4];
                let mut nc = 0usize;
                if rx + 1 < rps {
                    cand[nc] = r + 1;
                    nc += 1;
                }
                if rx > 0 {
                    cand[nc] = r - 1;
                    nc += 1;
                }
                if ry + 1 < rps {
                    cand[nc] = r + rps;
                    nc += 1;
                }
                if ry > 0 {
                    cand[nc] = r - rps;
                    nc += 1;
                }
                for k in 0..nc {
                    let nb = cand[k];
                    let v = self.pop[nb * max_sp + si];
                    if v > best_n {
                        best_n = v;
                        best_nb = nb;
                    }
                }
                if best_nb != usize::MAX && best_n >= 2 * 256 {
                    if chance_permille(seed, SYS_MIGRATION, r as u64, tick as u64, si as u64, 40)
                    {
                        let mut take = (best_n / 4).min(2 * 256).max(256);
                        take = take.min(best_n);
                        self.pop[best_nb * max_sp + si] -= take;
                        self.pop[idx] = take;
                        recol += 1;
                    }
                }
            }
        }
        self.recolonizations += recol;
    }

    /// 年度采样（写入 `series`；同时检测全局灭绝）。
    fn sample_year(&mut self, year: u32) {
        let max_sp = self.cfg.max_species;
        let n_regions = self.world.n_regions;
        let n_sp = self.catalog.species.len();
        let mut sp_tot = vec![0u64; n_sp];
        for r in 0..n_regions {
            let base = r * max_sp;
            for s in 0..n_sp {
                sp_tot[s] += self.pop[base + s] as u64;
            }
        }
        let mut alive = 0u16;
        let mut total = 0u64;
        let mut herb = 0u64;
        let mut pred = 0u64;
        let mut omni = 0u64;
        let mut dec = 0u64;
        let mut dom = 0u64;
        let mut dom_sp = 0u16;
        let mut species_pop = vec![0u32; n_sp];
        for s in 0..n_sp {
            let inds = ((sp_tot[s] + 128) >> 8) as u32;
            species_pop[s] = inds;
            let g = self.catalog.species[s].guild;
            if !g.is_animal() {
                continue;
            }
            if inds > 0 {
                if !self.ever_alive[s] {
                    self.ever_alive[s] = true;
                }
                if !self.catalog.species[s].alive && !self.cfg.herb_only {
                    // 防御：曾判定灭绝后又被迁入复活
                    self.catalog.species[s].alive = true;
                }
                alive += 1;
            }
            total += inds as u64;
            match g {
                Guild::Herbivore => herb += inds as u64,
                Guild::Predator => pred += inds as u64,
                Guild::Omnivore => omni += inds as u64,
                Guild::Decomposer => dec += inds as u64,
                Guild::PlantPft => {}
            }
            if inds as u64 > dom {
                dom = inds as u64;
                dom_sp = s as u16;
            }
        }
        for s in 0..n_sp {
            let g = self.catalog.species[s].guild;
            if !g.is_animal() {
                continue;
            }
            if sp_tot[s] == 0 && self.catalog.species[s].alive && self.ever_alive[s] {
                self.catalog.species[s].alive = false;
                self.extinctions_global += 1;
                self.year_extinct_global.push((year, s as u16));
            }
        }
        let gs = self.world.grid_stats();
        let npp_sum = if self.cfg.pft_slow { self.world.total_npp_sum } else { 0 };
        self.series.push(YearSample {
            year,
            alive_species: alive,
            total_animals: total,
            herb,
            pred,
            omni,
            dec,
            veg_mean_q8: gs.veg_mean_q8(),
            tree_mean_q8: gs.tree_mean_q8(),
            veg_cover_permille: gs.veg_cover_permille(),
            npp_sum,
            extinctions_local: self.extinctions_local,
            extinctions_global: self.extinctions_global,
            dominant_share_q10: if total > 0 { ((dom * 1024) / total) as u16 } else { 0 },
            dominant_species: dom_sp,
            species_pop,
        });
    }

    /// 取物种 s 种群最大的前 k 个区域（按种群降序、平局按区域号）。
    fn top_regions_for(&self, s: usize, k: usize) -> Vec<(usize, u32)> {
        let max_sp = self.cfg.max_species;
        let mut v: Vec<(usize, u32)> = Vec::new();
        for r in 0..self.world.n_regions {
            let p = self.pop[r * max_sp + s];
            if p > 0 {
                v.push((r, p));
            }
        }
        v.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(k);
        v
    }

    /// Auto-Evo-lite（离屏、默认关）：每 `evo_period` tick 对物种表型做小幅变异 + 选择。
    /// - 适应度 = 0.6×平均饱腹 + 0.4×(0.5 + 0.5×种群增长率)（Q10）；
    /// - 低适应度且种群极小 → 淘汰（清零并转碎屑）；
    /// - 高适应度且种群充足 → 每物种 ≤20 候选、递归 ≤3（本原型为单代）、留最优 1 个新物种；
    ///   新物种从亲代主要分布区转移 1/16 种群（不凭空产生），受 `max_species` 上限约束；
    /// - 随机：`derive_seed(seed, EVO, species, generation, candidate)`；不依赖 `thread_rng`。
    pub fn evo_step(&mut self, tick: u32) {
        let generation = tick / self.cfg.evo_period.max(1);
        self.evo_events += 1;
        let max_sp = self.cfg.max_species;
        let n_regions = self.world.n_regions;
        let n_sp0 = self.catalog.species.len();
        let mut totals = vec![0u64; n_sp0];
        for r in 0..n_regions {
            let base = r * max_sp;
            for s in 0..n_sp0 {
                totals[s] += self.pop[base + s] as u64;
            }
        }
        let mut created = 0usize;
        for s in 0..n_sp0 {
            if self.catalog.species[s].is_pft || !self.catalog.species[s].alive {
                continue;
            }
            let parent = self.catalog.species[s].clone();
            let pop_tot = totals[s];
            let sat_mean = if self.sat_cnt[s] > 0 {
                (self.sat_sum[s] / self.sat_cnt[s]).min(1024)
            } else {
                0
            };
            let prev = self.evo_pop_prev[s].max(1);
            let growth_q10 = (((pop_tot as i64 - prev as i64) * 1024) / prev as i64)
                .clamp(-1024, 1024);
            let fitness = ((sat_mean as i64) * 614 + (512 + growth_q10 / 2) * 410) >> 10;
            self.evo_pop_prev[s] = pop_tot;

            // 淘汰：低适应度且种群极小
            if fitness < 220 && pop_tot < 4 * 256 {
                let body = parent.body_size as u64;
                for r in 0..n_regions {
                    let idx = r * max_sp + s;
                    let v = self.pop[idx] as u64;
                    if v > 0 {
                        self.pop[idx] = 0;
                        let dm = (v * body) >> 8;
                        self.world.reg_detritus[r] =
                            self.world.reg_detritus[r].saturating_add(dm as u32);
                    }
                }
                self.catalog.species[s].alive = false;
                self.evo_culled += 1;
                self.extinctions_global += 1;
                self.year_extinct_global.push((tick / 400, s as u16));
                self.evo_log.push(EvoEvent {
                    generation,
                    parent: s as u16,
                    child: u16::MAX,
                    fitness_q10: fitness.max(0) as u16,
                    tick,
                });
                continue;
            }
            // 变异 + 选择：高适应度且种群足够
            if fitness > 560
                && pop_tot > 200 * 256
                && created < 8
                && self.catalog.species.len() < max_sp
            {
                let top_regions = self.top_regions_for(s, 8);
                if top_regions.is_empty() {
                    continue;
                }
                let mut best: Option<(i64, SpeciesPrototype)> = None;
                for cand in 0..20u64 {
                    let mut rng =
                        Rng::new(derive_seed(self.cfg.seed, SYS_EVO, s as u64, generation as u64, cand));
                    let mut child = parent.clone();
                    if !mutate_species(&mut child, &mut rng) {
                        continue;
                    }
                    let mut score: i64 = 0;
                    for &(r, w) in top_regions.iter() {
                        let suit = suitability_q10(
                            &child,
                            self.world.reg_land[r],
                            self.world.reg_temp_x10[r],
                            self.world.reg_moist[r],
                            &self.world.reg_biome_cnt[r],
                        ) as i64;
                        score += (suit * (w as i64)) >> 8;
                    }
                    // 生态位分化：与亲代耐温差异越大略加分
                    let diff = (child.temp_tol.0 as i64 - parent.temp_tol.0 as i64).abs()
                        + (child.temp_tol.1 as i64 - parent.temp_tol.1 as i64).abs();
                    score += diff * 5000;
                    if best.as_ref().map_or(true, |(bs, _)| score > *bs) {
                        best = Some((score, child));
                    }
                }
                if let Some((_, mut child)) = best {
                    let new_idx = self.catalog.species.len();
                    child.id = new_idx as u16;
                    child.parent = s as i16;
                    child.generation = parent.generation.saturating_add(1);
                    child.alive = true;
                    child.key = format!("{}_evo{}_{}", parent.key, generation, new_idx);
                    child.name = format!("{}·演化{}", parent.name, generation);
                    let mut seeded = 0u64;
                    for &(r, _) in top_regions.iter() {
                        let base = r * max_sp;
                        let pv = self.pop[base + s];
                        if pv < 16 {
                            continue;
                        }
                        let take = pv / 16;
                        self.pop[base + s] -= take;
                        self.pop[base + new_idx] = take;
                        seeded += take as u64;
                    }
                    if seeded == 0 {
                        continue;
                    }
                    self.catalog.species.push(child);
                    self.sat_sum.push(0);
                    self.sat_cnt.push(0);
                    self.births_acc.push(0);
                    self.deaths_acc.push(0);
                    self.evo_pop_prev.push(seeded);
                    self.ever_alive.push(true);
                    created += 1;
                    self.evo_new_species += 1;
                    self.evo_log.push(EvoEvent {
                        generation,
                        parent: s as u16,
                        child: new_idx as u16,
                        fitness_q10: fitness.min(1024) as u16,
                        tick,
                    });
                }
            }
        }
        if created > 0 {
            self.rebuild_guild_lists();
        }
        let n_sp = self.catalog.species.len();
        for s in 0..n_sp {
            self.sat_sum[s] = 0;
            self.sat_cnt[s] = 0;
        }
    }

    // ---------------- 基准/测试用单阶段整图入口 ----------------

    /// 整图 ECOLOGY 一遍（所有区域，模拟 4 tick 内累计工作量）。
    pub fn run_ecology_all(&mut self) {
        for r in 0..self.world.n_regions {
            self.ecology_region(r);
        }
    }

    /// 整图 VEGETATION 一遍（所有区域，模拟 10 tick 内累计工作量）。
    pub fn run_vegetation_all(&mut self) {
        for r in 0..self.world.n_regions {
            self.world.vegetation_region(r);
        }
    }

    /// 仅月度 NPP 粗格场（基准）。
    pub fn run_npp_only(&mut self) {
        self.world.npp_pass();
    }

    /// 完整月度慢层（气候 + NPP + caps + PFT 弛豫 + 区域汇总 + 适宜度）。
    pub fn run_monthly_slow_layer(&mut self) {
        let month = (self.tick / 40) % 10;
        self.world.climate_pass(month);
        self.world.npp_pass();
        self.world.update_caps();
        self.world.pft_relax_pass();
        self.world.recompute_region_summaries();
        self.world.recompute_suitability(&self.catalog);
    }

    // ---------------- 状态哈希 / 字节快照 ----------------

    /// 生态状态字节（不含 Auto-Evo 专用累加量）；用于「开关等价」对照。
    pub fn eco_state_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(1 << 20);
        let mut push_u32 = |v: u32, out: &mut Vec<u8>| out.extend_from_slice(&v.to_le_bytes());
        push_u32(self.tick, &mut out);
        push_u32(self.extinctions_local as u32, &mut out);
        push_u32(self.extinctions_global as u32, &mut out);
        push_u32(self.recolonizations as u32, &mut out);
        push_u32(self.total_births_q8 as u32, &mut out);
        push_u32(self.total_deaths_q8 as u32, &mut out);
        let w = &self.world;
        out.extend_from_slice(&w.biome);
        for &v in &w.temp {
            out.push(v as u8);
        }
        out.extend_from_slice(&w.moist);
        out.extend_from_slice(&w.veg);
        out.extend_from_slice(&w.tree);
        out.extend_from_slice(&w.grazed);
        for q in &w.pft_q {
            for &v in q {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        out.extend_from_slice(&w.veg_cap);
        out.extend_from_slice(&w.tree_cap);
        for &v in &w.npp {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for &v in &w.reg_land {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for c in &w.reg_biome_cnt {
            for &v in c {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        for &v in &w.reg_temp_x10 {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for &v in &w.reg_moist {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for &v in &w.reg_veg_q8 {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for &v in &w.reg_tree_q8 {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for &v in &w.reg_graze_debt_g {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for &v in &w.reg_graze_debt_b {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for &v in &w.reg_detritus {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for &v in &w.reg_suit {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for &v in &self.pop {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&(self.catalog.species.len() as u32).to_le_bytes());
        for sp in &self.catalog.species {
            out.extend_from_slice(sp.key.as_bytes());
            out.push(0);
            out.extend_from_slice(&sp.body_size.to_le_bytes());
            out.extend_from_slice(&sp.repro_rate_q10.to_le_bytes());
            out.extend_from_slice(&[sp.temp_tol.0 as u8, sp.temp_tol.1 as u8, sp.moist_tol.0, sp.moist_tol.1, sp.drought_tol]);
            out.extend_from_slice(&sp.predation_q10.to_le_bytes());
            out.extend_from_slice(&sp.defense_q10.to_le_bytes());
            out.extend_from_slice(&sp.mobility_q10.to_le_bytes());
            out.extend_from_slice(&sp.intake_q8.to_le_bytes());
            out.extend_from_slice(&sp.senescence_q10.to_le_bytes());
            out.extend_from_slice(&sp.maint_q10.to_le_bytes());
            for v in sp.genome.cont {
                out.push(v as u8);
            }
            out.extend_from_slice(&sp.genome.bits.to_le_bytes());
            out.extend_from_slice(&sp.generation.to_le_bytes());
            out.extend_from_slice(&sp.parent.to_le_bytes());
            out.push(sp.alive as u8);
        }
        out
    }

    /// 完整状态字节（含 Auto-Evo 累加量与计数）。
    pub fn state_bytes(&self) -> Vec<u8> {
        let mut out = self.eco_state_bytes();
        out.extend_from_slice(&self.evo_events.to_le_bytes());
        out.extend_from_slice(&self.evo_new_species.to_le_bytes());
        out.extend_from_slice(&self.evo_culled.to_le_bytes());
        let n = self.catalog.species.len();
        for s in 0..n {
            out.extend_from_slice(&self.sat_sum[s].to_le_bytes());
            out.extend_from_slice(&self.sat_cnt[s].to_le_bytes());
            out.extend_from_slice(&self.evo_pop_prev[s].to_le_bytes());
            out.push(self.ever_alive[s] as u8);
        }
        out
    }

    pub fn state_hash(&self) -> u64 {
        fnv1a64(&self.state_bytes())
    }

    pub fn eco_state_hash(&self) -> u64 {
        fnv1a64(&self.eco_state_bytes())
    }

    /// 全局各物种个体数（四舍五入到整数）。
    pub fn global_pop(&self, s: usize) -> u64 {
        let max_sp = self.cfg.max_species;
        let mut t = 0u64;
        for r in 0..self.world.n_regions {
            t += self.pop[r * max_sp + s] as u64;
        }
        (t + 128) >> 8
    }
}
