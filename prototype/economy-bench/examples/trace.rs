use economy_bench::goods::*;
use economy_bench::sim::*;

fn main() {
    let mut sim = Sim::new(SimConfig::new(0x5EED_E0C0_0001_0001, 2, 200, 100_000));
    for _ in 0..24_000 {
        sim.tick();
        let cycle = sim.tick / 40;
        if sim.tick % 40 == 0 && cycle >= 500 && cycle < 512 {
            let s = &sim.settlements[0];
            let m = &s.market;
            println!("c{} hide st={} p={} sup={} dem={} | meat st={} p={} | cloth st={} p={} | hide_target={}",
                cycle, m.stock[HIDE], m.price[HIDE], m.supply[HIDE], m.demand[HIDE],
                m.stock[MEAT], m.price[MEAT], m.stock[CLOTH], m.price[CLOTH], m.target[HIDE]);
        }
    }
}
