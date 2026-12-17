#[path = "../../src/bench.rs"] mod bench;
#[path = "../../src/atlas.rs"] mod atlas;
#[path = "../../src/scene.rs"] mod scene;
#[path = "../../src/soft.rs"] mod soft;
use std::hint::black_box;
fn main() {
    let ta = atlas::build_tile_atlas();
    let mut fb = vec![0u8; black_box(640*360*4)];
    let mut touched = 0u64;
    soft::test_blit(&mut fb, black_box(640), black_box(360), &ta, black_box(0), black_box(0), black_box(10), black_box(10), black_box(1), black_box(0), black_box(false), &mut touched);
    println!("{}", touched);
}
