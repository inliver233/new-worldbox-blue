#[path = "../../src/bench.rs"] mod bench;
#[path = "../../src/atlas.rs"] mod atlas;
#[path = "../../src/scene.rs"] mod scene;
#[path = "../../src/soft.rs"] mod soft;
use std::hint::black_box;
fn main() {
    let mut sc = scene::Scene::new(black_box(20000usize), 1, 640.0, 360.0);
    sc.update(1.0/60.0); sc.fill_keys(scene::SortMode::Y); sc.sort_radix();
    let ea = atlas::build_entity_page(0);
    let mut fb = vec![0u8; black_box(640*360*4)];
    let mut touched = 0u64;
    soft::test_part_sprites9(&mut fb, black_box(640), black_box(360), black_box(1), &ea, &sc, &sc.order, &mut touched);
    println!("{}", touched);
}
