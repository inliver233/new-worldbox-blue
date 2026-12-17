use net_loopback_bench::sim::*;
use net_loopback_bench::world::PlayerOp;

fn main() {
    let c = SimConfig { peers: 2, delay: 2, hash_every: 50, latency: 0, ..Default::default() };
    let mut sim = Sim::new(c);
    sim.run_until(10);
    println!("after run_until(10): sim.now={} net.now={} peer1 state {:?} epoch {}", sim.now, sim.net.now, sim.peers[&1].state, sim.peers[&1].epoch);
    let op = PlayerOp::SetCell { x: 4, y: 5, value: 4 };
    {
        let p = sim.peers.get_mut(&1).unwrap();
        p.send_intent_with_seq(&mut sim.net, 100, op.clone());
        p.send_intent_with_seq(&mut sim.net, 100, op.clone());
        p.send_intent_with_seq(&mut sim.net, 100, op);
    }
    println!("unacked {} inflight {}", sim.net.unacked_count(), sim.net.inflight_count());
    sim.run_until(60);
    println!("host intents={} stale={} dup={} cmds={} rejects_sent={} acks_sent={}", sim.host.intents.len(), sim.host.stale_intents, sim.host.duplicates_seen, sim.host.command_log.len(), sim.host.rejects_sent, sim.host.intent_acks_sent);
    println!("peer rejects {:?} acks {:?}", sim.peers[&1].rejects, sim.peers[&1].acks);
    println!("log {:?}", sim.host.command_log.iter().map(|c| (c.seq, c.commit_tick, c.issuer, c.client_seq)).collect::<Vec<_>>());
    println!("net stats: sent={} dropped={} retrans={} delivered={} dup_drops={} unacked={}", sim.net.stats.frames_sent, sim.net.stats.frames_dropped, sim.net.stats.retransmits, sim.net.stats.delivered, sim.net.stats.duplicate_drops, sim.net.unacked_count());
}
