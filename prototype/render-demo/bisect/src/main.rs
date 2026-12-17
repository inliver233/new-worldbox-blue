#[path = "../../src/bench.rs"] mod bench;
#[path = "../../src/atlas.rs"] mod atlas;
#[path = "../../src/scene.rs"] mod scene;
#[path = "soft_norun.rs"] mod soft;
fn main() {
    let l = scene::build_tile_layers(640, 360);
    let v = soft::soft_tiles_only(640, 360, &l);
    let _ = soft::make_scene_two_sprites();
    println!("{}", v.len());
}
