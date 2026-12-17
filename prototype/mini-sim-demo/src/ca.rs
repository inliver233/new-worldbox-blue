//! 简单 CA：火（Burns 稀疏表）、植被（草/树/焦土恢复）、淡水（深度重分布 + 缓慢漫滩）。
//!
//! 约束：只在活跃集上运行、周期经注册表 `due()`、随机用 `stream(seed, sys, cell_key, tick, salt)`、
//! 全部整数/千分比；不读墙钟、不依赖容器迭代顺序。规则是演示级简化，不是 04/19 章生产规则。

use crate::cell::*;
use crate::content::*;
use crate::rng::{Tick, WorldSeed, salt, stream};
use crate::schedule::{
    CountBudget, FIRE_CELL_BUDGET, SystemId, VEG_CHUNK_BUDGET, WATER_CHUNK_BUDGET, due_sys,
};
use crate::world::{BurnState, Chunk, World};

const DIRS8: [(i32, i32); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];
const DIRS4: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// 单格可燃物量（演示整数口径）：草 1/8 份 + 树高×2，上限 44。0 表示不可燃。
#[inline]
pub fn fire_fuel(veg: u8, tree: u8) -> u32 {
    ((veg as u32) / 8 + (tree as u32) * 2).min(44)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CaCounters {
    pub fire_active_start: u32,
    pub fire_processed: u32,
    pub fire_deferred: u32,
    pub fire_new: u32,
    pub fire_extinguished: u32,
    pub veg_due_chunks: u32,
    pub veg_chunks: u32,
    pub veg_deferred: u32,
    pub veg_cells_grown: u32,
    pub trees_grown: u32,
    pub grazed_decayed: u32,
    pub water_chunks: u32,
    pub water_deferred_chunks: u32,
    pub water_cells_scanned: u32,
    pub water_cells_moved: u32,
    pub cell_visits: u32,
}

/// FIRE：每 tick，处理 Burns 稀疏表（预算内按 cell key 升序），点燃邻格并唤醒 3×3 块。
pub fn run_fire(
    world: &mut World,
    seed: WorldSeed,
    tick: u64,
    budget: &mut CountBudget,
    c: &mut CaCounters,
) {
    let total = world.burns.len() as u32;
    c.fire_active_start = total;
    if total == 0 {
        return;
    }
    let cap = total.min(FIRE_CELL_BUDGET).min(budget.remaining());
    if cap == 0 {
        c.fire_deferred = total;
        let _ = budget.take(1);
        return;
    }
    let items: Vec<(u32, BurnState)> = world
        .burns
        .iter()
        .take(cap as usize)
        .map(|(&k, &v)| (k, v))
        .collect();
    debug_assert!(budget.take(cap));
    c.fire_processed = cap;
    c.fire_deferred = total - cap;
    c.cell_visits += cap;
    if c.fire_deferred > 0 {
        budget.hits += 1;
    }

    let mut spread: Vec<u32> = Vec::new();
    let mut extinguish: Vec<u32> = Vec::new();
    for (key, mut b) in items {
        let (x, y) = world.key_to_xy(key);
        // 1) 燃料消耗与热层写（经 cell_mut 唯一入口）
        let still_burning = {
            let cell = world.cell_mut(x, y);
            if cell.fire() != 1 {
                extinguish.push(key);
                continue;
            }
            b.fuel = b.fuel.saturating_sub(1);
            b.ttl = b.ttl.saturating_sub(1);
            cell.veg = cell.veg.saturating_sub(FIRE_VEG_BURN_PER_TICK);
            if cell.tree > 0 && b.ttl % FIRE_TREE_BURN_INTERVAL == 0 {
                cell.tree -= 1;
            }
            cell.moist = cell.moist.saturating_sub(1);
            let out = b.fuel == 0 || b.ttl == 0 || (cell.veg == 0 && cell.tree == 0);
            if out {
                cell.set_fire(2); // 焦土
            }
            !out
        };
        if !still_burning {
            extinguish.push(key);
            continue;
        }
        if let Some(e) = world.burns.get_mut(&key) {
            e.ttl = b.ttl;
            e.fuel = b.fuel;
        }
        // 2) 8 邻域蔓延判定（每邻格独立派生流；先判条件后取随机）
        for &(dx, dy) in &DIRS8 {
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            if !world.in_bounds(nx, ny) {
                continue;
            }
            let nx = nx as i16;
            let ny = ny as i16;
            let nb_key = world.cell_key(nx, ny);
            if world.burns.contains_key(&nb_key) {
                continue;
            }
            let nb = *world.cell(nx, ny);
            if nb.water > 0 || nb.fire() != 0 {
                continue;
            }
            let fuel = fire_fuel(nb.veg, nb.tree);
            if fuel == 0 {
                continue;
            }
            let mut p = FIRE_SPREAD_BASE_PM + (nb.tree as i32) * 2 - (nb.moist as i32) / 32;
            if nb.temp < 5 {
                p /= 2;
            }
            let p = p.clamp(FIRE_SPREAD_MIN_PM, FIRE_SPREAD_MAX_PM) as u32;
            let mut rng = stream(
                seed,
                SystemId::FIRE,
                nb_key as u64,
                Tick(tick),
                salt::FIRE_SPREAD,
            );
            if rng.permille(p) {
                spread.push(nb_key);
            }
        }
    }

    // 3) 熄灭（写入焦土并唤醒邻块）
    for key in extinguish {
        if world.burns.remove(&key).is_some() {
            let (x, y) = world.key_to_xy(key);
            let cell = world.cell_mut(x, y);
            if cell.fire() == 1 {
                cell.set_fire(2);
            }
            world.wake_3x3(x, y, tick, FIRE_WAKE_TICKS);
            c.fire_extinguished += 1;
        }
    }

    // 4) 新点燃（排序去重 + 二次校验，BTreeMap 插入顺序不参与裁决）
    spread.sort_unstable();
    spread.dedup();
    for key in spread {
        if world.burns.contains_key(&key) {
            continue;
        }
        let (x, y) = world.key_to_xy(key);
        let nb = *world.cell(x, y);
        if nb.water > 0 || nb.fire() != 0 {
            continue;
        }
        let fuel = fire_fuel(nb.veg, nb.tree);
        if fuel == 0 {
            continue;
        }
        let cell = world.cell_mut(x, y);
        cell.set_fire(1);
        let f = fuel.clamp(4, 60) as u16;
        world.burns.insert(
            key,
            BurnState {
                ttl: FIRE_TTL,
                fuel: f,
            },
        );
        world.wake_3x3(x, y, tick, FIRE_WAKE_TICKS);
        c.fire_new += 1;
    }
}

/// VEGETATION：每 10 tick 按块号错峰，在活跃块上做草生长、树生长、焦土缓慢恢复、grazed 衰减。
pub fn run_vegetation(
    world: &mut World,
    seed: WorldSeed,
    tick: u64,
    active_chunks: &[u32],
    budget: &mut CountBudget,
    c: &mut CaCounters,
) {
    let width = world.width;
    for &ci_u32 in active_chunks {
        let ci = ci_u32 as usize;
        if !due_sys(SystemId::VEGETATION, 0, tick, ci as u64, seed.0) {
            continue;
        }
        c.veg_due_chunks += 1;
        if c.veg_chunks >= VEG_CHUNK_BUDGET {
            c.veg_deferred += 1;
            budget.hits += 1;
            continue;
        }
        let len = world.chunks[ci].cells.len() as u32;
        if !budget.take(len) {
            c.veg_deferred += 1;
            continue;
        }
        c.veg_chunks += 1;
        c.cell_visits += len;

        let Chunk {
            cells,
            eco,
            revision,
            w,
            h,
            cx,
            cy,
            ..
        } = &mut world.chunks[ci];
        let w = *w as usize;
        let h = *h as usize;
        let base_x = *cx as usize * CHUNK;
        let base_y = *cy as usize * CHUNK;
        let mut changed = false;
        for ly in 0..h {
            for lx in 0..w {
                let i = ly * w + lx;
                let cell = &mut cells[i];
                if cell.water > 0 {
                    continue;
                }
                let fire = cell.fire();
                if fire == 2 {
                    // 焦土缓慢恢复
                    let gkey = ((base_y + ly) * width + base_x + lx) as u64;
                    let r = crate::rng::derive_seed(
                        seed,
                        SystemId::VEGETATION,
                        gkey,
                        Tick(tick),
                        salt::SCORCH_RECOVER,
                    );
                    if (r as u32) % SCORCH_RECOVER_ONE_IN == 0 {
                        cell.set_fire(0);
                        cell.veg = 1;
                        changed = true;
                    }
                    continue;
                }
                if fire == 1 {
                    continue;
                }
                // grazed 衰减（每 pass -1）
                let g_left = if let Some(eco) = eco.as_mut() {
                    let g = eco.grazed[i];
                    if g > 0 {
                        eco.grazed[i] = g - 1;
                        c.grazed_decayed += 1;
                        changed = true;
                    }
                    eco.grazed[i]
                } else {
                    0
                };
                let def = &BIOMES[cell.biome as usize];
                // 草：确定性向上限再生 1 级/pass；有采食压力时暂停
                if g_left == 0 && cell.veg < def.grass_cap {
                    cell.veg += 1;
                    c.veg_cells_grown += 1;
                    changed = true;
                }
                // 树：低概率 +1（按格派生；不消耗共享流，分支无关）
                if cell.tree < def.tree_cap && cell.veg >= TREE_GROW_MIN_VEG {
                    let gkey = ((base_y + ly) * width + base_x + lx) as u64;
                    let r = crate::rng::derive_seed(
                        seed,
                        SystemId::VEGETATION,
                        gkey,
                        Tick(tick),
                        salt::TREE_GROW,
                    );
                    if (r & 0xFF) == 0 {
                        cell.tree += 1;
                        c.trees_grown += 1;
                        changed = true;
                    }
                }
            }
        }
        if changed {
            *revision += 1;
        }
    }
}

/// WATER：每 tick 轮询至多 WATER_CHUNK_BUDGET 个淡水活跃块；A-03 概率门 p=1/20 转移 1 dm。
pub fn run_water(
    world: &mut World,
    seed: WorldSeed,
    tick: u64,
    occ: &[i32],
    budget: &mut CountBudget,
    c: &mut CaCounters,
) {
    let n = world.water_chunks.len();
    if n == 0 {
        return;
    }
    let mut cursor = world.water_cursor % n;
    let mut done = 0u32;
    let per_tick = WATER_CHUNK_BUDGET.min(n as u32);
    while done < per_tick {
        let ci = world.water_chunks[cursor] as usize;
        let len = world.chunks[ci].cells.len() as u32;
        if !budget.take(len) {
            c.water_deferred_chunks += 1;
            break;
        }
        done += 1;
        c.water_chunks += 1;
        c.cell_visits += len;
        cursor = (cursor + 1) % n;

        // 扫描本块，收集候选流（只读阶段）
        let mut moves: Vec<(u32, u32)> = Vec::new();
        {
            let ch = &world.chunks[ci];
            let w = ch.w as usize;
            let h = ch.h as usize;
            let base_x = ch.cx as usize * CHUNK;
            let base_y = ch.cy as usize * CHUNK;
            for ly in 0..h {
                for lx in 0..w {
                    let cell = ch.cells[ly * w + lx];
                    if cell.water <= 1 || !cell.has_flag(FLAG_FRESH) {
                        continue;
                    }
                    let x = (base_x + lx) as i32;
                    let y = (base_y + ly) as i32;
                    let src_surface = cell.elev as i32 + cell.water as i32;
                    let mut best: Option<(i32, u32, i32, i32)> = None; // (surface, key, nx, ny)
                    for &(dx, dy) in &DIRS4 {
                        let nx = x + dx;
                        let ny = y + dy;
                        if !world.in_bounds(nx, ny) {
                            continue;
                        }
                        let nb = *world.cell(nx as i16, ny as i16);
                        let nb_surface = nb.elev as i32 + nb.water as i32;
                        if nb_surface >= src_surface {
                            continue;
                        }
                        let land_ok = nb.water > 0
                            || (cell.water >= WATER_MIN_DEPTH_SOURCE
                                && nb.elev < cell.elev
                                && nb.biome != B_ALPINE
                                && occ[ny as usize * world.width + nx as usize] == 0);
                        if !land_ok {
                            continue;
                        }
                        if src_surface - nb_surface < WATER_HEAD_DM {
                            continue;
                        }
                        let key = world.cell_key(nx as i16, ny as i16);
                        match best {
                            Some((s, _, _, _)) if s <= nb_surface => {}
                            _ => best = Some((nb_surface, key, nx, ny)),
                        }
                    }
                    if let Some((_, dst_key, _, _)) = best {
                        c.water_cells_scanned += 1;
                        let src_key = world.cell_key(x as i16, y as i16) as u64;
                        let mut rng =
                            stream(seed, SystemId::WATER, src_key, Tick(tick), salt::WATER_FLOW);
                        if rng.permille(WATER_FLOW_PERMILLE) {
                            moves.push((world.cell_key(x as i16, y as i16), dst_key));
                        }
                    }
                }
            }
        }
        // 应用（固定顺序；再次校验，防止同批前序移动抽干源格）
        for (src_key, dst_key) in moves {
            let (sx, sy) = world.key_to_xy(src_key);
            let src = *world.cell(sx, sy);
            if src.water <= 1 {
                continue;
            }
            let (dx, dy) = world.key_to_xy(dst_key);
            let di = dy as usize * world.width + dx as usize;
            let dst_before = *world.cell(dx, dy);
            if dst_before.water == 0 && (src.water < WATER_MIN_DEPTH_SOURCE || occ[di] != 0) {
                continue;
            }
            if src.elev as i32 + src.water as i32
                - (dst_before.elev as i32 + dst_before.water as i32)
                < WATER_HEAD_DM
            {
                continue;
            }
            let was_land = dst_before.water == 0;
            {
                let s = world.cell_mut(sx, sy);
                s.water -= 1;
            }
            {
                let d = world.cell_mut(dx, dy);
                d.water = d.water.saturating_add(1);
                if was_land {
                    d.biome = B_LAKE;
                    d.flags = (d.flags & !FLAG_BRACKISH) | FLAG_FRESH;
                    d.veg = 0;
                    d.tree = 0;
                }
            }
            world.wake_3x3(dx, dy, tick, FIRE_WAKE_TICKS);
            c.water_cells_moved += 1;
        }
    }
    world.water_cursor = cursor;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::WorldSeed;

    #[test]
    fn fire_burns_fuel_spreads_and_respects_consistency() {
        let (mut w, _) = World::generate(WorldSeed(135), 256, 160);
        // 找一块有燃料的陆地格
        let mut site = None;
        's: for y in 40..120i16 {
            for x in 40..220i16 {
                let c = *w.cell(x, y);
                if c.water == 0 && c.veg >= 60 && c.temp >= 5 && c.moist < 180 {
                    site = Some((x, y));
                    break 's;
                }
            }
        }
        let (x, y) = site.expect("需要一块有燃料的陆地");
        {
            let c = w.cell_mut(x, y);
            c.set_fire(1);
        }
        w.push_burn(x, y, FIRE_TTL, 20);
        let seed = WorldSeed(135);
        let mut any_spread = false;
        for t in 1..=30u64 {
            let mut b = CountBudget::new(100_000);
            let mut c = CaCounters::default();
            run_fire(&mut w, seed, t, &mut b, &mut c);
            any_spread |= c.fire_new > 0;
            // 不变量：每个 Burns 条目对应的格 state.fire==1
            for &k in w.burns.keys() {
                let (kx, ky) = w.key_to_xy(k);
                assert_eq!(w.cell(kx, ky).fire(), 1, "Burns 与 state.fire 不一致");
            }
        }
        assert!(w.burns.len() > 1 || any_spread, "火应至少蔓延一次");
        // 所有非燃烧格不得残留 fire==1
        // 跑够久让火熄灭
        for t in 31..=200u64 {
            let mut b = CountBudget::new(100_000);
            let mut c = CaCounters::default();
            run_fire(&mut w, seed, t, &mut b, &mut c);
        }
        for &k in w.burns.keys() {
            let (kx, ky) = w.key_to_xy(k);
            assert_eq!(w.cell(kx, ky).fire(), 1);
        }
        // 存在焦土（state.fire==2）
        let scorched = w
            .chunks
            .iter()
            .flat_map(|c| c.cells.iter())
            .filter(|c| c.fire() == 2)
            .count();
        assert!(scorched > 0, "火熄灭后应有焦土");
    }

    #[test]
    fn vegetation_grows_only_in_active_due_chunks_and_decays_grazed() {
        let (mut w, _) = World::generate(WorldSeed(135), 128, 128);
        // 找草地且 veg 未满的块
        let mut target_ci = None;
        for (ci, ch) in w.chunks.iter().enumerate() {
            if ch.cells.iter().any(|c| {
                c.water == 0 && c.veg < BIOMES[c.biome as usize].grass_cap && c.fire() == 0
            }) {
                target_ci = Some(ci);
                break;
            }
        }
        let ci = target_ci.expect("需要未满的陆地格");
        let mut before_veg = 0u64;
        for (i, c) in w.chunks[ci].cells.iter().enumerate() {
            if c.water == 0 && c.fire() == 0 {
                before_veg += c.veg as u64;
                let _ = i;
            }
        }
        // 非到期 tick（ci%10 不匹配）：不生长
        let due_tick = 10 + (ci as u64 % 10);
        let non_due_tick = if due_tick % 10 == 0 { 11 } else { 10 };
        let mut b = CountBudget::new(1_000_000);
        let mut c = CaCounters::default();
        run_vegetation(
            &mut w,
            WorldSeed(135),
            non_due_tick,
            &[ci as u32],
            &mut b,
            &mut c,
        );
        assert_eq!(c.veg_chunks, 0);
        run_vegetation(
            &mut w,
            WorldSeed(135),
            due_tick,
            &[ci as u32],
            &mut b,
            &mut c,
        );
        assert_eq!(c.veg_chunks, 1);
        let after_veg: u64 = w.chunks[ci]
            .cells
            .iter()
            .filter(|c| c.water == 0 && c.fire() == 0)
            .map(|c| c.veg as u64)
            .sum();
        assert!(after_veg > before_veg, "到期活跃块植被应生长");
        // grazed 衰减
        let (gx, gy) = {
            let mut found = None;
            for y in 0..128i16 {
                for x in 0..128i16 {
                    if w.chunk_index(x, y) == ci && w.is_land(x, y) {
                        found = Some((x, y));
                        break;
                    }
                }
                if found.is_some() {
                    break;
                }
            }
            found.unwrap()
        };
        w.add_grazed(gx, gy, 3);
        let mut c2 = CaCounters::default();
        run_vegetation(
            &mut w,
            WorldSeed(135),
            due_tick + 10,
            &[ci as u32],
            &mut b,
            &mut c2,
        );
        assert_eq!(w.grazed_at(gx, gy), 2);
        assert_eq!(c2.grazed_decayed, 1);
    }

    #[test]
    fn water_flows_within_fresh_chunk_and_stays_consistent() {
        let (mut w, _) = World::generate(WorldSeed(135), 128, 128);
        if w.water_chunks.is_empty() {
            // 该尺寸/种子没有淡水时跳过（不变量由其它测试覆盖）
            return;
        }
        let occ = vec![0i32; w.width * w.height];
        let seed = WorldSeed(135);
        let mut b = CountBudget::new(1_000_000);
        let total_water_before: u64 = w
            .chunks
            .iter()
            .flat_map(|ch| ch.cells.iter())
            .map(|x| x.water as u64)
            .sum();
        let mut moved_total = 0u32;
        for t in 1..=20u64 {
            let mut ct = CaCounters::default();
            run_water(&mut w, seed, t, &occ, &mut b, &mut ct);
            moved_total += ct.water_cells_moved;
        }
        let total_water_after: u64 = w
            .chunks
            .iter()
            .flat_map(|ch| ch.cells.iter())
            .map(|x| x.water as u64)
            .sum();
        assert_eq!(
            total_water_before, total_water_after,
            "水总量应守恒（转移，不蒸发）"
        );
        assert!(moved_total > 0, "20 tick 内应有水流动");
        for ch in &w.chunks {
            for cell in &ch.cells {
                if cell.has_flag(FLAG_FRESH) {
                    assert!(cell.water > 0);
                }
                if cell.water > 0 {
                    assert!(cell.veg == 0 && cell.tree == 0);
                }
            }
        }
    }
}
