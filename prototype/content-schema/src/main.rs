use content_schema::pipeline;
use std::path::Path;

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "data".to_string());
    let p = pipeline::read_and_parse_dir(Path::new(&dir)).expect("read dir");
    let n_creatures = p.creature_raw.len();
    let n_rules = p.rules.len();
    let parsed_diags = p.diags.len();
    let loaded = pipeline::finish(p);
    println!("parsed creatures={n_creatures} rules={n_rules} parse_diags={parsed_diags}");
    for d in &loaded.diags {
        println!("{}", d.render());
    }
    println!(
        "resolved defs={} concrete={} rules={} parse={:?} resolve={:?} validate={:?} index={:?}",
        loaded.creatures.defs.len(),
        loaded.creatures.concrete.len(),
        loaded.rules.len(),
        loaded.resolve_time,
        loaded.resolve_time,
        loaded.validate_time,
        loaded.index_time
    );
}
