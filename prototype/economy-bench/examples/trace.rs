use economy_bench::goods::*;
use economy_bench::sim::*;

fn main() {
    let mut sim = Sim::new(SimConfig::new(0x5EED_E0C0_0001_0001, 2, 200, 100_000));
    let mut hide_prod_total = 0i64;
    let mut hide_cons_total = 0i64;
    for _ in 0..60_000 {
        sim.tick();
        let cycle = sim.tick / 40;
        if sim.tick % 40 == 0 {
            let s = &sim.settlements[0];
            let m = &s.market;
            hide_prod_total += s.produced_cycle[HIDE] as i64;
            hide_cons_total += s.consumed_actual_cycle[HIDE] as i64 + s.inputs_used_cycle[HIDE] as i64;
            if cycle >= 500 && cycle < 520 {
                println!("c{} hide st={} p={} prod={} need={} act={} inp={} sup={} dem={} meat_p={} meat_st={} cloth_st={}",
                    cycle, m.stock[HIDE], m.price[HIDE], s.produced_cycle[HIDE], s.consumed_need_cycle[HIDE], s.consumed_actual_cycle[HIDE],
                    s.inputs_used_cycle[HIDE], m.supply[HIDE], m.demand[HIDE], m.price[MEAT], m.stock[MEAT], m.stock[CLOTH]);
            }
        }
    }
    println!("hide prod total={} cons total={}", hide_prod_total, hide_cons_total);
}
