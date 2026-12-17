use weather_elem_bench::bench;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut only: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "--only" {
            if i + 1 < args.len() {
                only = Some(args[i + 1].clone());
                i += 1;
            }
        } else if let Some(v) = a.strip_prefix("--only=") {
            only = Some(v.to_string());
        }
        i += 1;
    }
    bench::run(only.as_deref());
}
