use net_loopback_bench::sim::*;
use net_loopback_bench::peer::PeerState;

fn main() {
    let c = SimConfig { peers: 2, delay: 2, hash_every: 50, latency: 1, ..Default::default() };
    let mut sim = Sim::new(c);
    sim.set_script(standard_script(2, 220, 25));
    sim.schedule(103, Injection::Tamper(1, TamperKind::Cell(17)));
    sim.run(220);
    println!("events: {:?}", sim.events);
    println!("host epoch {} applied_seq {} tick {} hash {}", sim.host.epoch, sim.host.applied_seq, sim.host.world.tick, sim.host.world.world_hash().short_hex());
    println!("snapshot records: {:?}", sim.host.snapshot_records);
    let p = sim.peers.get(&1).unwrap();
    println!("peer state {:?} epoch {} applied {} drained {} tick {} hash {} resync_count {} mismatch {} stale {}", p.state, p.epoch, p.applied_seq, p.drained_seq, p.world.tick, p.world.world_hash().short_hex(), p.resync_count, p.mismatches.len(), p.stale_dropped);
    println!("host log tail: {:?}", sim.host.command_log.iter().rev().take(8).map(|c| (c.seq, c.commit_tick, c.issuer, c.kind.tag())).collect::<Vec<_>>());
    println!("peer recent tail: {:?}", p.recent_commands.iter().rev().take(8).map(|c| (c.seq, c.commit_tick, c.issuer, c.kind.tag())).collect::<Vec<_>>());
    println!("host log len {} peer recent len {}", sim.host.command_log.len(), p.recent_commands.len());
    println!("peer last mismatches: {:?}", p.mismatches.iter().map(|m| (m.tick, m.reason, m.detected_by, m.diff_parts.clone())).collect::<Vec<_>>());
    println!("host last mismatches: {:?}", sim.host.mismatches.iter().map(|m| (m.tick, m.reason, m.detected_by, m.diff_parts.clone())).collect::<Vec<_>>());
    println!("peer cells diff at: {:?}", (0..1024).filter(|&i| p.world.cells[i] != sim.host.world.cells[i]).take(10).collect::<Vec<_>>());
    println!("peer units {} host units {}", p.world.units.len(), sim.host.world.units.len());
    let _ = PeerState::Synced;
}
