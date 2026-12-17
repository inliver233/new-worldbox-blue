use net_loopback_bench::sim::*;
use net_loopback_bench::peer::PeerState;

fn main() {
    let c = SimConfig { peers: 2, delay: 2, hash_every: 50, latency: 0, ..Default::default() };
    let mut sim = Sim::new(c);
    sim.set_script(standard_script(2, 120, 25));
    sim.run(120);
    let r = sim.report();
    println!("all_equal={} host_tick={} host_hash={:?} cmds={}", r.all_equal, r.final_host_tick, r.final_host_hash.short_hex(), r.commands);
    for (id, h, t, st) in &r.final_peer_hashes {
        println!("peer {} tick {} hash {:?} state {:?}", id, t, h.short_hex(), st);
    }
    println!("host log: {:?}", sim.host.command_log.iter().map(|c| (c.seq, c.commit_tick, c.issuer, c.kind.tag())).collect::<Vec<_>>());
    let p = sim.peers.get(&1).unwrap();
    println!("peer pending={} drained={} applied={} state={:?} stale={} late={} gaps={}", p.pending_cmds.len(), p.drained_seq, p.applied_seq, p.state, p.stale_dropped, p.late_commands, p.seq_gap_detected);
    println!("peer recent: {:?}", p.recent_commands.iter().map(|c| (c.seq, c.commit_tick, c.kind.tag())).collect::<Vec<_>>());
    println!("host mismatches {:?}, peer mismatches {:?}", sim.host.mismatches.len(), p.mismatches.len());
    println!("host hash history: {:?}", sim.host.hash_history.iter().map(|(t,(h,_))| (*t, h.short_hex())).collect::<Vec<_>>());
    println!("peer hash history: {:?}", p.hash_history.iter().map(|(t,(h,_))| (*t, h.short_hex())).collect::<Vec<_>>());
    println!("host reports received: {:?}", p.host_reports.len());
    println!("net stats: sent={} bytes={} delivered={} dropped={} retrans={}", sim.net.stats.frames_sent, sim.net.stats.bytes_sent, sim.net.stats.delivered, sim.net.stats.frames_dropped, sim.net.stats.retransmits);
    println!("events: {:?}", sim.events);
    println!("wire_errors={} host.intents={} stale_intents={} sessions={} hash_reports_in={} rejects_sent={} peer rejects={:?} acks={:?}", sim.wire_errors, sim.host.intents.len(), sim.host.stale_intents, sim.host.sessions.len(), sim.host.hash_reports_in, sim.host.rejects_sent, p.rejects, p.acks);
    println!("delivery log off; unacked={} inflight={}", sim.net.unacked_count(), sim.net.inflight_count());
    let _ = PeerState::Synced;
}
