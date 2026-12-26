fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(|s| s == "plugin" || s == "plugins").unwrap_or(false) {
        std::process::exit(taih::plugins::cli(&args[1..]));
    }
    if args.first().map(|s| s == "market").unwrap_or(false) {
        let mut sub = vec!["market".to_string()];
        sub.extend(args[1..].iter().cloned());
        std::process::exit(taih::plugins::cli(&sub));
    }
    std::process::exit(taih::agent::run(&args));
}