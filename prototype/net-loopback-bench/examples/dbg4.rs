use net_loopback_bench::sim::*;
use net_loopback_bench::peer::PeerState;

fn main() {
    let c = SimConfig { peers: 2, delay: 2, hash_every: 50, latency: 1, ..Default::default() };
    let mut sim = Sim::new(c);
    sim.set_script(standard_script(2, 220, 25));
    sim.schedule(103, Injection::Tamper(1, TamperKind::Cell(17)));

    for _ in 0..220 {
        let t = sim.now;
        sim.step_tick();
        let p = sim.peers.get(&1).unwrap();
        let hh = sim.host.world.world_hash();
        let ph = p.world.world_hash();
        if (t >= 148 && t <= 160) || (t >= 196 && t <= 204) {
            println!("after tick {}: host tick {} seq {} hash {} | peer tick {} seq {} drained {} state {:?} epoch {} hash {} same={} pending={} reorder={} buf={} snap={:?}",
                t, sim.host.world.tick, sim.host.applied_seq, hh.short_hex(),
                p.world.tick, p.applied_seq, p.drained_seq, p.state, p.epoch, ph.short_hex(), hh == ph,
                p.pending_cmds.len(), p.reorder.len(), p.buffer_batches.len(),
                p.snapshot.as_ref().map(|s| (s.received, s.chunk_count, s.buffer.len())));
        }
        if t >= 154 && t <= 160 && hh != ph && p.world.tick == sim.host.world.tick {
            println!("  DIVERGE at same tick {}! host units {} peer units {}", sim.host.world.tick, sim.host.world.units.len(), p.world.units.len());
            println!("  host log tail {:?}", sim.host.command_log.iter().rev().take(4).map(|c| (c.seq, c.commit_tick)).collect::<Vec<_>>());
        }

        let _ = PeerState::Synced;
    }
}
