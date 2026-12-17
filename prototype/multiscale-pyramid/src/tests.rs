//! 单元测试（≥22 项）：金字塔守恒/幂等/dirty、ZoomLadder 级别/锚点/最近邻、小地图、
//! DetailProvider/ChunkDelta、CatchUpBatcher 分片等价、确定性双实例。

use crate::catchup::*;
use crate::detail::*;
use crate::minimap::*;
use crate::pyramid::*;
use crate::rng::*;
use crate::world::*;
use crate::zoom::*;

const SEED: u64 = 0x5EED_1234_ABCD_0001;

fn build_pyr(world: &World) -> SummaryPyramid {
    let mut p = SummaryPyramid::new(world.w, world.h);
    p.rebuild_full(world);
    p
}

// ---------- 1. 布局与尺寸 ----------

#[test]
fn layout_sizes_match_contract() {
    assert_eq!(std::mem::size_of::<Cell>(), 16);
    assert_eq!(std::mem::size_of::<Summary>(), 40);
    assert_eq!(std::mem::size_of::<MinimapPixel>(), 16);
    assert_eq!(std::mem::size_of::<DetailCell>(), 4);
    assert!(std::mem::size_of::<ChunkView>() <= 4112);
    assert_eq!(std::mem::size_of::<MacroSummary>(), 24);
}

// ---------- 2. 世界生成与真值 ----------

#[test]
fn world_generation_deterministic_and_seed_sensitive() {
    let a = World::generate(256, 256, SEED);
    let b = World::generate(256, 256, SEED);
    let c = World::generate(256, 256, SEED ^ 1);
    assert_eq!(a, b);
    assert_eq!(a.hash(), b.hash());
    assert_ne!(a.hash(), c.hash());
    assert_ne!(a.cells, c.cells);
    // 字段范围
    for cell in &a.cells {
        assert!(cell.biome < 8);
        assert!(cell.owner < 16);
        assert!(cell.pop < 40);
    }
}

#[test]
fn truth_rect_matches_full_and_subrects() {
    let w = World::generate(256, 256, SEED);
    let total = w.truth_total();
    assert_eq!(total.cells, 256 * 256);
    assert_eq!(total, w.truth_rect(0, 0, 256, 256));
    // 子矩形拆分可加
    let a = w.truth_rect(0, 0, 100, 50);
    let b = w.truth_rect(100, 0, 256, 50);
    let c = w.truth_rect(0, 50, 256, 256);
    assert_eq!(a.pop + b.pop + c.pop, total.pop);
    assert_eq!(a.food + b.food + c.food, total.food);
    assert_eq!(a.biomass + b.biomass + c.biomass, total.biomass);
    // 越界裁剪 / 空矩形
    assert_eq!(
        w.truth_rect(250, 250, 999, 999),
        w.truth_rect(250, 250, 256, 256)
    );
    assert_eq!(w.truth_rect(10, 10, 10, 20), Totals::default());
    assert_eq!(w.truth_rect(20, 10, 10, 20), Totals::default());
}

// ---------- 3. 金字塔结构与守恒 ----------

#[test]
fn pyramid_level_structure_for_all_sizes() {
    for &(w, expected_sizes, l1_grid) in &[
        (256u32, &[32u32, 128, 512][..], 8u32),
        (512, &[32, 128, 512][..], 16),
        (1024, &[32, 128, 512, 2048][..], 32),
    ] {
        let p = SummaryPyramid::new(w, w);
        assert_eq!(p.top_level() as usize, expected_sizes.len());
        for (i, &cs) in expected_sizes.iter().enumerate() {
            let l = p.level((i + 1) as u8);
            assert_eq!(l.cell_size, cs);
            assert_eq!(l.cells.len(), (l.gw as usize) * (l.gh as usize));
        }
        let l1 = p.level(1);
        assert_eq!((l1.gw, l1.gh), (l1_grid, l1_grid));
        let top = p.level(p.top_level());
        assert_eq!((top.gw, top.gh), (1, 1));
    }
}

#[test]
fn pyramid_conservation_against_truth_all_levels() {
    for &size in &[256u32, 512] {
        let world = World::generate(size, size, SEED);
        let pyr = build_pyr(&world);
        pyr.verify_conservation(&world).expect("conservation");
        let truth = world.truth_total();
        let top = pyr.top();
        assert_eq!(top.sum_pop, truth.pop);
        assert_eq!(top.sum_food, truth.food);
        assert_eq!(top.sum_biomass, truth.biomass);
        assert_eq!(top.cell_count as u64, truth.cells);
        // 顶层之外：每个 L1 摘要与任意对齐子矩形一致
        for &(gx, gy) in &[(0u32, 0u32), (1, 2), (3, 1)] {
            let s = pyr.summary_at(1, gx, gy);
            let t = world.truth_rect(gx * 32, gy * 32, gx * 32 + 32, gy * 32 + 32);
            assert_eq!(s.sum_pop, t.pop);
            assert_eq!(s.sum_food, t.food);
            assert_eq!(s.sum_biomass, t.biomass);
            assert_eq!(s.cell_count as u64, t.cells);
        }
    }
}

#[test]
fn pyramid_rebuild_idempotent_no_source_change() {
    let world = World::generate(256, 256, SEED);
    let mut pyr = build_pyr(&world);
    let h1 = pyr.content_hash();
    let snapshot = pyr.clone();
    let stats = pyr.rebuild_full(&world);
    assert_eq!(stats.changed, 0);
    assert_eq!(stats.nodes as usize, pyr.node_count());
    assert_eq!(pyr.content_hash(), h1);
    assert_eq!(pyr, snapshot);
}

#[test]
fn pyramid_modify_source_then_rebuild_consistent() {
    let mut world = World::generate(256, 256, SEED);
    let mut pyr = build_pyr(&world);
    let edits = [
        (3u32, 7u32, 111u32, 2u8, 5u16),
        (40, 70, 222, 6, 9),
        (100, 130, 333, 1, 12),
        (255, 255, 444, 7, 15),
        (33, 200, 555, 0, 0),
    ];
    for &(x, y, pop, biome, owner) in &edits {
        let c = world.get_mut(x, y);
        c.pop = pop;
        c.food = c.food.wrapping_add(17);
        c.biomass = c.biomass.wrapping_add(5);
        c.biome = biome;
        c.owner = owner;
        pyr.mark_cell_dirty(x, y);
    }
    assert!(pyr.has_dirty());
    let (calls, nodes) = pyr.flush_dirty(&world, 8);
    assert!(calls >= 1 && nodes >= 1);
    assert!(!pyr.has_dirty());
    // 与“同一副本全量重建”逐字段相等（含 rev）
    let mut full = pyr.clone();
    full.rebuild_full(&world);
    assert_eq!(pyr, full);
    assert_eq!(pyr.content_hash(), full.content_hash());
    pyr.verify_conservation(&world)
        .expect("conservation after edit");
    assert_eq!(pyr.top().sum_pop, world.truth_total().pop);
}

#[test]
fn pyramid_dirty_matches_full_with_small_budget() {
    let mut world = World::generate(256, 256, SEED);
    let mut pyr = build_pyr(&world);
    for i in 0..10u32 {
        let x = (i * 23 + 5) % 256;
        let y = (i * 41 + 9) % 256;
        world.get_mut(x, y).pop += 100 + i;
        world.get_mut(x, y).owner = (i % 16) as u16;
        pyr.mark_cell_dirty(x, y);
    }
    let (calls, nodes) = pyr.flush_dirty(&world, 1);
    assert_eq!(calls, nodes); // budget=1 → 每调用 1 节点
    let mut full = pyr.clone();
    full.rebuild_full(&world);
    assert_eq!(pyr, full);
    pyr.verify_conservation(&world).expect("conservation");
}

#[test]
fn pyramid_dirty_single_chunk_propagates_to_root() {
    let mut world = World::generate(256, 256, SEED);
    let mut pyr = build_pyr(&world);
    let before = pyr.clone();
    // 改 chunk (3,5) 内一格
    world.get_mut(3 * 32 + 4, 5 * 32 + 7).pop += 1;
    pyr.mark_chunk_dirty(3, 5);
    assert_eq!(pyr.dirty_count, 1);
    let n = pyr.rebuild_dirty(&world, 16);
    // 256²：L1 → L2 → L3 共 3 个节点
    assert_eq!(n, 3);
    assert!(!pyr.has_dirty());
    assert_eq!(
        pyr.summary_at(1, 3, 5).rev,
        before.summary_at(1, 3, 5).rev + 1
    );
    assert_eq!(
        pyr.summary_at(2, 0, 1).rev,
        before.summary_at(2, 0, 1).rev + 1
    );
    assert_eq!(pyr.top().rev, before.top().rev + 1);
    // 未受影响的 L1 块 rev 不变
    assert_eq!(pyr.summary_at(1, 0, 0).rev, before.summary_at(1, 0, 0).rev);
    assert_eq!(pyr.top().sum_pop, before.top().sum_pop + 1);
}

#[test]
fn pyramid_rev_monotonic_and_content_change_only() {
    let mut world = World::generate(256, 256, SEED);
    let mut pyr = build_pyr(&world);
    let top_rev = pyr.top().rev;
    let l1_rev = pyr.summary_at(1, 2, 2).rev;
    // 仅标脏、不改源 → 重算但内容不变 → rev 不变
    pyr.mark_chunk_dirty(2, 2);
    let n = pyr.rebuild_dirty(&world, 16);
    assert_eq!(n, 1);
    assert_eq!(pyr.summary_at(1, 2, 2).rev, l1_rev);
    assert_eq!(pyr.top().rev, top_rev);
    // 改源 → rev 递增
    world.get_mut(2 * 32, 2 * 32).food += 1;
    pyr.mark_chunk_dirty(2, 2);
    pyr.flush_dirty(&world, 16);
    assert_eq!(pyr.top().rev, top_rev + 1);
    assert!(pyr.top().rev >= top_rev);
}

#[test]
fn pyramid_hash_changes_on_edit_and_dirty_rebuild_matches_full_hash() {
    let mut world = World::generate(256, 256, SEED);
    let mut pyr = build_pyr(&world);
    let h0 = pyr.content_hash();
    world.get_mut(77, 99).pop += 999;
    pyr.mark_cell_dirty(77, 99);
    pyr.flush_dirty(&world, 4);
    let h1 = pyr.content_hash();
    assert_ne!(h0, h1);
    let mut full = pyr.clone();
    full.rebuild_full(&world);
    assert_eq!(h1, full.content_hash());
    // 再全量重建一次幂等
    full.rebuild_full(&world);
    assert_eq!(full.content_hash(), h1);
}

// ---------- 4. ZoomLadder ----------

#[test]
fn zoom_level_boundaries() {
    let pyr = SummaryPyramid::new(1024, 1024);
    let one = PPC_ONE;
    assert_eq!(select_level(one, &pyr), 0); // ppc = 1.0 → 格级
    assert_eq!(select_level(one * 4, &pyr), 0);
    assert_eq!(select_level(one * 999 / 1000, &pyr), 1); // 刚低于 1 → L1
    assert_eq!(select_level(one / 2, &pyr), 1); // 0.5
    assert_eq!(select_level(one / 4, &pyr), 1); // 0.25
    assert_eq!(select_level(one / 16, &pyr), 1);
    assert_eq!(select_level(one / 64, &pyr), 1); // 1/ppc=64：32 与 128 对数平局 → 取更细 L1
    assert_eq!(select_level(one / 64 - 1, &pyr), 2); // 刚过平局 → L2
    assert_eq!(select_level(one / 128, &pyr), 2); // 1/ppc=128 → L2
    assert_eq!(select_level(one / 256, &pyr), 2); // 128/512 平局 → 更细 L2
    assert_eq!(select_level(one / 512, &pyr), 3); // 512 → L3
    assert_eq!(select_level(one / 2048, &pyr), 4); // 2048 → L4（top）
}

#[test]
fn zoom_band_thresholds() {
    assert_eq!(band_for(PPC_ONE / 2), RenderBand::Overview);
    assert_eq!(band_for(PPC_ONE - 1), RenderBand::Overview);
    assert_eq!(band_for(PPC_ONE), RenderBand::Far);
    assert_eq!(band_for(4 * PPC_ONE - 1), RenderBand::Far);
    assert_eq!(band_for(4 * PPC_ONE), RenderBand::Mid);
    assert_eq!(band_for(16 * PPC_ONE - 1), RenderBand::Mid);
    assert_eq!(band_for(16 * PPC_ONE), RenderBand::Near);
    assert_eq!(band_for(48 * PPC_ONE), RenderBand::Near);
    let l = ZoomLadder::new(PPC_ONE, 0, 0);
    assert_eq!(l.band(), RenderBand::Far);
}

#[test]
fn zoom_screen_to_world_exact_at_ppc1_no_half_pixel_drift() {
    let world = World::generate(1024, 1024, SEED);
    let pyr = build_pyr(&world);
    let l = ZoomLadder::new(PPC_ONE, 320 * 65536, 180 * 65536);
    // 640×360 视口恰好覆盖格 (0,0)..(639,359)；像素中心 = (sx+0.5, sy+0.5)
    for sy in 0..360 {
        for sx in 0..640 {
            let (wx, wy) = l.screen_to_world_q16(sx, sy);
            assert_eq!(wx, sx * 65536 + 32768);
            assert_eq!(wy, sy * 65536 + 32768);
            let (cx, cy) = ZoomLadder::cell_at_world_q16(&world, wx, wy);
            assert_eq!((cx, cy), (sx as u32, sy as u32));
            // 逆映射回到同一像素
            assert_eq!(l.world_q16_to_screen_px(wx, wy), (sx, sy));
        }
    }
    // 采样结果等于该格真值（最近邻，无半像素漂移）
    match l.sample_screen(&world, &pyr, 17, 42) {
        Sample::Cell { x, y, cell } => {
            assert_eq!((x, y), (17, 42));
            assert_eq!(cell, world.get(17, 42));
        }
        _ => panic!("ppc=1 should sample cell level"),
    }
}

#[test]
fn zoom_nearest_sampling_pixel_centers_and_summary_mapping() {
    let world = World::generate(1024, 1024, SEED);
    let pyr = build_pyr(&world);
    // ppc=2：640×360 像素覆盖 320×180 格
    let l2 = ZoomLadder::new(2 * PPC_ONE, 160 * 65536, 90 * 65536);
    match l2.sample_screen(&world, &pyr, 0, 0) {
        Sample::Cell { x, y, .. } => assert_eq!((x, y), (0, 0)),
        _ => panic!(),
    }
    match l2.sample_screen(&world, &pyr, 639, 359) {
        Sample::Cell { x, y, .. } => assert_eq!((x, y), (319, 179)),
        _ => panic!(),
    }
    // ppc=0.5（Overview）：中心像素 → 格 (513,513) → L1 (16,16)
    let l05 = ZoomLadder::new(PPC_ONE / 2, 512 * 65536, 512 * 65536);
    match l05.sample_screen(&world, &pyr, 320, 180) {
        Sample::Summary {
            level,
            gx,
            gy,
            summary,
        } => {
            assert_eq!(level, 1);
            assert_eq!((gx, gy), (16, 16));
            assert_eq!(summary, pyr.summary_at(1, 16, 16));
        }
        _ => panic!("ppc=0.5 should sample summary level"),
    }
    // 预选级别接口与内部选级一致
    assert_eq!(
        l05.sample_screen(&world, &pyr, 321, 181),
        l05.sample_screen_at_level(&world, &pyr, 321, 181, 1)
    );
    assert_eq!(
        l2.sample_screen(&world, &pyr, 10, 20),
        l2.sample_screen_at_level(&world, &pyr, 10, 20, 0)
    );
    // 角落像素：x 越界钳制到格 0；y 为 153 → L1 (0,4)
    match l05.sample_screen(&world, &pyr, 0, 0) {
        Sample::Summary { level, gx, gy, .. } => {
            assert_eq!(level, 1);
            assert_eq!((gx, gy), (0, 4));
        }
        _ => panic!(),
    }
}

#[test]
fn zoom_anchor_hold_zoom_in_and_out() {
    let anchors = [(0i64, 0i64), (320, 180), (639, 359), (123, 45), (511, 7)];
    let zooms = [
        PPC_ONE / 4,
        PPC_ONE / 2,
        PPC_ONE,
        2 * PPC_ONE,
        4 * PPC_ONE,
        16 * PPC_ONE,
        48 * PPC_ONE,
    ];
    for &(ax, ay) in &anchors {
        let mut l = ZoomLadder::new(PPC_ONE, 512 * 65536, 512 * 65536);
        let (w0x, w0y) = l.screen_to_world_q16(ax, ay);
        for &q in &zooms {
            l.apply_zoom(q, ax, ay);
            let (dx, dy) = l.anchor_drift_q16(w0x, w0y, ax, ay);
            let vp = virtual_px_q16(q);
            assert!(
                dx.abs() <= 1 && dy.abs() <= 1,
                "drift {dx},{dy} Q16 at ppc_q16={q}"
            );
            assert!(dx.abs() <= vp && dy.abs() <= vp);
            // 锚点下世界点仍落在同一格（缩放前后像素中心语义一致）
            let (wx, wy) = l.screen_to_world_q16(ax, ay);
            assert_eq!(wx, w0x);
            assert_eq!(wy, w0y);
        }
    }
}

#[test]
fn zoom_world_to_screen_inverse_across_ppc() {
    for &q in &[
        PPC_ONE / 4,
        PPC_ONE / 2,
        PPC_ONE,
        2 * PPC_ONE,
        4 * PPC_ONE,
        16 * PPC_ONE,
        48 * PPC_ONE,
    ] {
        let l = ZoomLadder::new(q, 512 * 65536, 512 * 65536);
        for &(sx, sy) in &[(0i64, 0i64), (1, 1), (320, 180), (638, 358), (639, 359)] {
            let (wx, wy) = l.screen_to_world_q16(sx, sy);
            let (px, py) = l.world_q16_to_screen_px(wx, wy);
            // 定点舍入误差 ≤1 Q16 单位 → 像素逆映射误差 ≤1 px（实际应精确相等）
            assert!(
                (px - sx).abs() <= 1 && (py - sy).abs() <= 1,
                "ppc_q16={q} sx={sx} px={px}"
            );
            assert_eq!((px, py), (sx, sy), "ppc_q16={q} sx={sx} sy={sy}");
        }
    }
}

#[test]
fn zoom_boundary_clamp_no_panic() {
    let world = World::generate(256, 256, SEED);
    let pyr = build_pyr(&world);
    // 相机远在左上角外 → 全部钳制到 (0,0)
    let l = ZoomLadder::new(PPC_ONE, -5000 * 65536, -5000 * 65536);
    match l.sample_screen(&world, &pyr, 0, 0) {
        Sample::Cell { x, y, .. } => assert_eq!((x, y), (0, 0)),
        _ => panic!(),
    }
    // 相机远在右下角外 → 全部钳制到 (255,255)
    let l = ZoomLadder::new(PPC_ONE, 5000 * 65536, 5000 * 65536);
    match l.sample_screen(&world, &pyr, 639, 359) {
        Sample::Cell { x, y, .. } => assert_eq!((x, y), (255, 255)),
        _ => panic!(),
    }
    // 摘要层同样钳制
    let l = ZoomLadder::new(PPC_ONE / 2, 9000 * 65536, 9000 * 65536);
    match l.sample_screen(&world, &pyr, 0, 0) {
        Sample::Summary { level, gx, gy, .. } => {
            assert_eq!(level, 1);
            let lvl = pyr.level(1);
            assert_eq!((gx, gy), (lvl.gw - 1, lvl.gh - 1));
        }
        _ => panic!(),
    }
    let l = ZoomLadder::new(PPC_ONE / 2, -9000 * 65536, -9000 * 65536);
    match l.sample_screen(&world, &pyr, 639, 359) {
        Sample::Summary { gx, gy, .. } => assert_eq!((gx, gy), (0, 0)),
        _ => panic!(),
    }
}

// ---------- 5. 小地图 ----------

#[test]
fn minimap_level_choice() {
    let p1024 = SummaryPyramid::new(1024, 1024);
    assert_eq!(choose_minimap_level(1024, 1024, 320, 180, &p1024), 1);
    assert_eq!(choose_minimap_level(1024, 1024, 128, 72, &p1024), 1);
    assert_eq!(choose_minimap_level(1024, 1024, 2048, 1152, &p1024), 0);
    let p256 = SummaryPyramid::new(256, 256);
    assert_eq!(choose_minimap_level(256, 256, 64, 36, &p256), 1);
    assert_eq!(choose_minimap_level(256, 256, 256, 256, &p256), 0);
    let p4096 = SummaryPyramid::new(4096, 4096);
    assert_eq!(choose_minimap_level(4096, 4096, 128, 72, &p4096), 1);
    assert_eq!(choose_minimap_level(4096, 4096, 32, 18, &p4096), 2); // 1/ppc≈128 → L2
}

#[test]
fn minimap_pyramid_pixels_match_summary() {
    let world = World::generate(256, 256, SEED);
    let pyr = build_pyr(&world);
    for &(mw, mh) in &[(128u32, 72u32), (320, 180)] {
        let (mm, level) = render_minimap_pyramid(&world, &pyr, mw, mh);
        assert_eq!(level, 1);
        assert_eq!(mm.len(), (mw * mh) as usize);
        for py in 0..mh {
            let y = ((py as u64 * 256) / mh as u64) as u32;
            for px in 0..mw {
                let x = ((px as u64 * 256) / mw as u64) as u32;
                let s = pyr.summary_at(level, x / 32, y / 32);
                let p = mm[(py * mw + px) as usize];
                assert_eq!(p.biome, s.mode_biome);
                assert_eq!(p.owner, s.mode_owner);
                assert_eq!(p.pop, s.sum_pop as u32);
                assert_eq!(p.food, s.sum_food as u32);
                assert_eq!(p.biomass, s.sum_biomass as u32);
            }
        }
        // 确定性
        let (mm2, _) = render_minimap_pyramid(&world, &pyr, mw, mh);
        assert_eq!(mm, mm2);
    }
}

#[test]
fn minimap_direct_totals_match_world_and_area_average() {
    let world = World::generate(256, 256, SEED);
    let truth = world.truth_total();
    // 64×64 → 每像素 4×4 格，与真值矩形一一对应
    let mm = render_minimap_direct(&world, 64, 64);
    assert_eq!(mm.len(), 64 * 64);
    let mut sp = 0u64;
    let mut sf = 0u64;
    let mut sb = 0u64;
    for py in 0..64u32 {
        for px in 0..64u32 {
            let p = mm[(py * 64 + px) as usize];
            let t = world.truth_rect(px * 4, py * 4, px * 4 + 4, py * 4 + 4);
            assert_eq!(p.pop as u64, t.pop);
            assert_eq!(p.food as u64, t.food);
            assert_eq!(p.biomass as u64, t.biomass);
            sp += p.pop as u64;
            sf += p.food as u64;
            sb += p.biomass as u64;
        }
    }
    assert_eq!(sp, truth.pop);
    assert_eq!(sf, truth.food);
    assert_eq!(sb, truth.biomass);
    // 非整除尺寸也不丢总量
    let mm2 = render_minimap_direct(&world, 64, 36);
    let sum_pop: u64 = mm2.iter().map(|p| p.pop as u64).sum();
    assert_eq!(sum_pop, truth.pop);
}

// ---------- 6. DetailProvider / ChunkDelta ----------

#[test]
fn detail_materialize_deterministic_two_instances() {
    let ctx = GenCtx::new(SEED, 1, 0xC0FF_EE01, 1024, 1024);
    let p1 = HashDetailProvider;
    let p2 = HashDetailProvider;
    for &(cx, cy) in &[(0u32, 0u32), (5, 7), (31, 31)] {
        let k = ChunkKey::new(cx, cy);
        let v1 = p1.materialize_chunk(&ctx, k, None).unwrap();
        let v2 = p2.materialize_chunk(&ctx, k, None).unwrap();
        assert_eq!(v1, v2);
        assert_eq!(view_hash(&v1), view_hash(&v2));
        assert_eq!(p1.gen_hash(&ctx, k).unwrap(), p2.gen_hash(&ctx, k).unwrap());
        assert_eq!(p1.gen_hash(&ctx, k).unwrap(), view_hash(&v1));
    }
}

#[test]
fn detail_gen_hash_sensitive_to_seed_version_content() {
    let ctx = GenCtx::new(SEED, 1, 0xC0FF_EE01, 1024, 1024);
    let prov = HashDetailProvider;
    let k = ChunkKey::new(2, 3);
    let base = prov.materialize_chunk(&ctx, k, None).unwrap();
    let ctx_seed = GenCtx {
        world_seed: SEED ^ 1,
        ..ctx
    };
    let ctx_ver = GenCtx {
        gen_version: 2,
        ..ctx
    };
    let ctx_content = GenCtx {
        content_hash: 0xC0FF_EE02,
        ..ctx
    };
    let v_seed = prov.materialize_chunk(&ctx_seed, k, None).unwrap();
    let v_ver = prov.materialize_chunk(&ctx_ver, k, None).unwrap();
    let v_content = prov.materialize_chunk(&ctx_content, k, None).unwrap();
    assert_ne!(base, v_seed);
    assert_ne!(base, v_ver);
    assert_ne!(base, v_content);
    assert_ne!(view_hash(&base), view_hash(&v_seed));
    assert_ne!(
        prov.gen_hash(&ctx, k).unwrap(),
        prov.gen_hash(&ctx_ver, k).unwrap()
    );
}

#[test]
fn detail_summarize_matches_materialize() {
    let ctx = GenCtx::new(SEED, 3, 0x1234_5678, 512, 512);
    let prov = HashDetailProvider;
    let k = ChunkKey::new(4, 9);
    let view = prov.materialize_chunk(&ctx, k, None).unwrap();
    let sum = prov.summarize_chunk(&ctx, k).unwrap();
    let mut vh = Hasher64::new();
    let mut dh = Hasher64::new();
    for c in &view.cells {
        vh.write_u16(c.variant);
        dh.write_u16(c.decor);
    }
    assert_eq!(sum.variant_hash, vh.finish());
    assert_eq!(sum.decor_hash, dh.finish());
    assert_eq!(sum.cells, 1024);
    assert_eq!(sum.key, k);
}

#[test]
fn detail_out_of_bounds_rejected() {
    let ctx = GenCtx::new(SEED, 1, 0, 1024, 1024);
    let prov = HashDetailProvider;
    assert_eq!(
        prov.materialize_chunk(&ctx, ChunkKey::new(32, 0), None),
        Err(GenError::OutOfBounds)
    );
    assert_eq!(
        prov.materialize_chunk(&ctx, ChunkKey::new(0, 32), None),
        Err(GenError::OutOfBounds)
    );
    assert_eq!(
        prov.gen_hash(&ctx, ChunkKey::new(100, 100)),
        Err(GenError::OutOfBounds)
    );
}

#[test]
fn chunk_delta_roundtrip_encode_decode() {
    let key = ChunkKey::new(6, 7);
    let mut d = ChunkDelta::new(key);
    // 故意乱序/重复设置，验证规范化
    d.set(500, 1, 0xAAAA);
    d.set(3, 0, 0x1111);
    d.set(1023, 1, 0xFFFF);
    d.set(3, 0, 0x2222); // 覆盖
    d.set(3, 1, 0x3333);
    d.set(64, 0, 0x4444);
    d.edit_range = (10, 99);
    let enc = d.encode();
    let dec = ChunkDelta::decode(&enc).unwrap();
    assert_eq!(dec, d);
    assert_eq!(dec.encode(), enc);
    // 严格升序
    for w in dec.fields.windows(2) {
        assert!((w[0].cell, w[0].field) < (w[1].cell, w[1].field));
    }
    // mask 一致
    for f in &dec.fields {
        assert!(dec.is_cell_modified(f.cell));
    }
    assert!(!dec.is_cell_modified(1));
    assert_eq!(dec.fields.len(), 5);
}

#[test]
fn chunk_delta_apply_restores_edited_view() {
    let ctx = GenCtx::new(SEED, 1, 0xC0FF_EE01, 1024, 1024);
    let prov = HashDetailProvider;
    let key = ChunkKey::new(8, 9);
    let base = prov.materialize_chunk(&ctx, key, None).unwrap();
    let mut edited = base.clone();
    let mut delta = ChunkDelta::new(key);
    for &(cell, field, value) in &[
        (0u16, 0u8, 0xDEADu16),
        (1, 1, 0xBEEF),
        (511, 0, 7),
        (1023, 1, 9),
    ] {
        match field {
            0 => edited.cells[cell as usize].variant = value,
            _ => edited.cells[cell as usize].decor = value,
        }
        delta.set(cell, field, value);
    }
    // 编码往返后应用
    let dec = ChunkDelta::decode(&delta.encode()).unwrap();
    let rebuilt = prov.materialize_chunk(&ctx, key, Some(&dec)).unwrap();
    assert_eq!(rebuilt, edited);
    assert_ne!(rebuilt, base);
    assert_ne!(view_hash(&rebuilt), view_hash(&base));
    // 其他块不受影响
    let other = ChunkKey::new(8, 10);
    let ob1 = prov.materialize_chunk(&ctx, other, None).unwrap();
    let ob2 = prov.materialize_chunk(&ctx, other, Some(&dec)).unwrap_err();
    assert_eq!(ob2, GenError::BadDelta);
    assert_eq!(prov.materialize_chunk(&ctx, other, None).unwrap(), ob1);
    // delta 不影响 gen_hash（gen_hash 是纯生成基线指纹）
    assert_eq!(prov.gen_hash(&ctx, key).unwrap(), view_hash(&base));
}

#[test]
fn chunk_delta_decode_rejects_corruption() {
    let key = ChunkKey::new(1, 2);
    let mut d = ChunkDelta::new(key);
    d.set(10, 0, 1);
    d.set(20, 1, 2);
    let enc = d.encode();
    // 截断
    assert!(ChunkDelta::decode(&enc[..enc.len() - 1]).is_none());
    assert!(ChunkDelta::decode(&enc[..10]).is_none());
    // 坏 magic
    let mut bad = enc.clone();
    bad[0] = b'X';
    assert!(ChunkDelta::decode(&bad).is_none());
    // 尾部多字节
    let mut extra = enc.clone();
    extra.push(0);
    assert!(ChunkDelta::decode(&extra).is_none());
    // 非升序：交换两条 field 的 cell
    let mut unsorted = enc.clone();
    let base = 4 + 8 + 16 + 128 + 4;
    let c0 = unsorted[base..base + 2].to_vec();
    let c1 = unsorted[base + 5..base + 7].to_vec();
    unsorted[base..base + 2].copy_from_slice(&c1);
    unsorted[base + 5..base + 7].copy_from_slice(&c0);
    assert!(ChunkDelta::decode(&unsorted).is_none());
    // mask 清零（mask[0] 覆盖格 0..63，含被改的格 10/20）→ 拒绝
    let mut nomask = enc.clone();
    for b in &mut nomask[4 + 8 + 16..4 + 8 + 16 + 8] {
        *b = 0;
    }
    assert!(ChunkDelta::decode(&nomask).is_none());
    // 空 delta 往返
    let empty = ChunkDelta::new(key);
    let e = empty.encode();
    assert_eq!(ChunkDelta::decode(&e).unwrap(), empty);
}

// ---------- 7. CatchUpBatcher ----------

#[test]
fn catchup_oneshot_equals_framed_256() {
    let world = World::generate(256, 256, SEED);
    let pyr = build_pyr(&world);
    let plan = ExpansionPlan::new(256, 256, SEED);
    let macros = macros_from_pyramid(&pyr).unwrap();
    assert_eq!(macros.len(), 1);
    assert_eq!((plan.macro_gw, plan.macro_gh), (1, 1));
    let mut w_one = World::zeros(256, 256, SEED);
    let cells_one = expand_all_oneshot(&mut w_one, &plan, &macros);
    assert_eq!(cells_one, 256 * 256);
    let mut w_fr = World::zeros(256, 256, SEED);
    let mut b = CatchUpBatcher::new(plan.chunk_count(), 1024); // 1 chunk/tick
    assert_eq!(b.chunks_per_tick, 1);
    assert_eq!(b.pending_chunks(), 64);
    assert_eq!(b.ticks_remaining(), 64);
    let mut ticks = 0;
    while !b.is_done() {
        let rep = b.step(&mut w_fr, &plan, &macros);
        assert!(rep.cells <= 1024);
        assert_eq!(rep.cells, 1024);
        ticks += 1;
    }
    assert_eq!(ticks, 64);
    assert!(b.is_done());
    assert_eq!(w_one.cells, w_fr.cells);
    assert_eq!(w_one.hash(), w_fr.hash());
    verify_macro_totals(&w_fr, &plan, &macros).unwrap();
    // 精确守恒
    let t = w_fr.truth_total();
    assert_eq!(t.pop, macros[0].pop);
    assert_eq!(t.food, macros[0].food);
    assert_eq!(t.biomass, macros[0].biomass);
    // 与源世界的总量一致
    assert_eq!(macros[0].pop, pyr.top().sum_pop);
}

#[test]
fn catchup_budget_variants_all_equal() {
    let world = World::generate(256, 256, SEED);
    let pyr = build_pyr(&world);
    let plan = ExpansionPlan::new(256, 256, SEED);
    let macros = macros_from_pyramid(&pyr).unwrap();
    let mut w_ref = World::zeros(256, 256, SEED);
    expand_all_oneshot(&mut w_ref, &plan, &macros);
    for &(budget, exp_cpt, exp_ticks) in &[
        (1024u32, 1u32, 64u32),
        (4096, 4, 16),
        (16384, 16, 4),
        (65536, 64, 1),
    ] {
        let mut w = World::zeros(256, 256, SEED);
        let mut b = CatchUpBatcher::new(plan.chunk_count(), budget);
        assert_eq!(b.chunks_per_tick, exp_cpt);
        let mut ticks = 0;
        while !b.is_done() {
            let rep = b.step(&mut w, &plan, &macros);
            assert!(rep.cells <= budget);
            ticks += 1;
        }
        assert_eq!(ticks, exp_ticks);
        assert_eq!(w.cells, w_ref.cells, "budget={budget}");
    }
}

#[test]
fn catchup_pending_and_ticks_remaining() {
    let mut b = CatchUpBatcher::new(10, 2048); // 2 chunks/tick
    assert_eq!(b.chunks_per_tick, 2);
    assert_eq!(b.pending_chunks(), 10);
    assert_eq!(b.ticks_remaining(), 5);
    let world = World::zeros(256, 256, SEED);
    let pyr = build_pyr(&World::generate(256, 256, SEED));
    let plan = ExpansionPlan::new(256, 256, SEED);
    let macros = macros_from_pyramid(&pyr).unwrap();
    let mut w = world;
    let r1 = b.step(&mut w, &plan, &macros);
    assert_eq!((r1.chunks, r1.cells, r1.done), (2, 2048, false));
    assert_eq!(b.pending_chunks(), 8);
    assert_eq!(b.ticks_remaining(), 4);
    // 走到完成后再 step 为空操作
    while !b.is_done() {
        b.step(&mut w, &plan, &macros);
    }
    let r_end = b.step(&mut w, &plan, &macros);
    assert_eq!((r_end.chunks, r_end.cells, r_end.done), (0, 0, true));
    assert_eq!(b.pending_chunks(), 0);
    assert_eq!(b.ticks_remaining(), 0);
}

#[test]
fn catchup_conservation_and_pyramid_consistent_multi_macro() {
    // 1024² → L3 为 2×2 宏观区（4 个），验证多宏观区守恒与金字塔对拍
    let world = World::generate(1024, 1024, SEED);
    let pyr = build_pyr(&world);
    let plan = ExpansionPlan::new(1024, 1024, SEED);
    assert_eq!((plan.macro_gw, plan.macro_gh), (2, 2));
    let macros = macros_from_pyramid(&pyr).unwrap();
    assert_eq!(macros.len(), 4);
    // 分帧展开（budget=8192 → 8 chunks/tick → 128 ticks）
    let mut out = World::zeros(1024, 1024, SEED);
    let mut b = CatchUpBatcher::new(plan.chunk_count(), 8192);
    assert_eq!(b.ticks_remaining(), 128);
    while !b.is_done() {
        let rep = b.step(&mut out, &plan, &macros);
        assert!(rep.cells <= 8192);
    }
    verify_macro_totals(&out, &plan, &macros).unwrap();
    // 用展开结果重建金字塔：L3 各宏观区总量与原金字塔一致
    let mut pyr2 = SummaryPyramid::new(1024, 1024);
    pyr2.rebuild_full(&out);
    let l3_old = pyr.level(3);
    let l3_new = pyr2.level(3);
    for i in 0..4 {
        assert_eq!(l3_new.cells[i].sum_pop, l3_old.cells[i].sum_pop);
        assert_eq!(l3_new.cells[i].sum_food, l3_old.cells[i].sum_food);
        assert_eq!(l3_new.cells[i].sum_biomass, l3_old.cells[i].sum_biomass);
    }
    assert_eq!(pyr2.top().sum_pop, pyr.top().sum_pop);
    assert_eq!(pyr2.top().sum_food, pyr.top().sum_food);
    assert_eq!(pyr2.top().sum_biomass, pyr.top().sum_biomass);
    // 分帧 == 一次性
    let mut one = World::zeros(1024, 1024, SEED);
    expand_all_oneshot(&mut one, &plan, &macros);
    assert_eq!(one.cells, out.cells);
}

// ---------- 8. 确定性双实例 ----------

#[test]
fn deterministic_pipeline_two_instances_hash_equal() {
    let h1 = crate::bench::pipeline_hash(SEED);
    let h2 = crate::bench::pipeline_hash(SEED);
    assert_eq!(h1, h2);
    let h3 = crate::bench::pipeline_hash(SEED ^ 0x55);
    assert_ne!(h1, h3);
}
