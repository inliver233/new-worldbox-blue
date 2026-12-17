use net_loopback_bench::net::{Net, Lane};
use net_loopback_bench::wire::{self, Msg};
use net_loopback_bench::world::*;

fn main() {
    let mut net = Net::new(1, Default::default(), 4);
    let msg = Msg::Intent(IntentEnvelope { client: 1, client_seq: 1, sent_tick: 0, epoch: 0, op: PlayerOp::Ping { cell: 3 } });
    let payload = wire::encode(0, &msg);
    println!("payload len {} first {:02x?}", payload.len(), &payload[..8]);
    match wire::decode(&payload) { Ok((e, m)) => println!("direct decode ok epoch {} {:?}", e, m), Err(e) => println!("direct decode ERR {}", e) }
    net.now = 0;
    net.begin_tick(0);
    net.send(1, 0, Lane::Control, payload.clone(), true);
    let msgs = net.deliver_due(0);
    println!("delivered {} msgs", msgs.len());
    for (f, t, p) in msgs {
        println!("from {} to {} len {} first {:02x?}", f, t, p.len(), &p[..p.len().min(8)]);
        match wire::decode(&p) { Ok((e, m)) => println!("decode ok epoch {} {:?}", e, m), Err(e) => println!("decode ERR {}", e) }
    }
}
