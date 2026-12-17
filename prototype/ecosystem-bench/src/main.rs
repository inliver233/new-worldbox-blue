use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut only = "all".to_string();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--only" && i + 1 < args.len() {
            only = args[i + 1].clone();
            i += 2;
        } else {
            i += 1;
        }
    }
    ecosystem_bench::bench::run_all(&only);
}
