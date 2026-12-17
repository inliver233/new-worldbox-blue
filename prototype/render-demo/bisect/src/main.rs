#[path = "../../src/bench.rs"] mod bench;
#[path = "../../src/atlas.rs"] mod atlas;
#[path = "../../src/scene.rs"] mod scene;
fn main() {
    let t = atlas::build_tile_atlas();
    let mut sc = scene::Scene::new(100, 1, 640.0, 360.0);
    sc.update(0.016);
    sc.fill_keys(scene::SortMode::Y);
    sc.sort_radix();
    println!("{} {}", t.bytes(), sc.order.len());
}
