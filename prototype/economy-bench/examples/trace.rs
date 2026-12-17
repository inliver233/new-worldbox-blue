use economy_bench::goods::*;
use economy_bench::sim::*;

fn main() {
    let mut sim = Sim::new(SimConfig::new(0x5EED_E0C0_0001_0001, 2, 200, 100_000));
    let mut last_cycle = 0;
    for _ in 0..20_000 {
        sim.tick();
        let cycle = sim.tick / 40;
        if sim.tick % 40 == 0 && cycle >= 400 && cycle < 430 {
            let s = &sim.settlements[0];
            let m = &s.market;
            let meat = MEAT as usize;
            let hide = HIDE as usize;
            println!("c{} meat st={} p={} prod={} sup={} dem={} | hide st={} p={} prod={} sup={} dem={} orders={} inflight_hide={}",
                cycle, m.stock[MEAT], m.price[MEAT], s.produced_cycle[MEAT], m.supply[MEAT], m.demand[MEAT],
                m.stock[HIDE], m.price[HIDE], s.produced_cycle[HIDE], m.supply[HIDE], m.demand[HIDE],
                s.orders.len(), s.inflight_outputs[HIDE]);
            let _ = (last_cycle, meat, hide);
            last_cycle = cycle;
        }
    }
}
