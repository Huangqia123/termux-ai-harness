use std::io::{self, BufRead, Write};

use crate::client::{self, Message};
use crate::config::{Config, DEFAULT_CHAT_SYSTEM};
use crate::plugins::PluginManager;

pub fn run(args: &[String]) -> i32 {
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("{}", crate::version_string("termuxai"));
        return 0;
    }

    let mut cfg = Config::from_env(DEFAULT_CHAT_SYSTEM, 0.2, 512);
    if let Err(e) = cfg.apply_cli(args) {
        eprintln!("error: {}", e);
        return 2;
    }
    cfg.system_prompt.push_str(&PluginManager::new().chat_prompt_addon());

    let mut once: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--once" => {
                i += 1;
                if let Some(p) = args.get(i) {
                    once = Some(p.clone());
                } else {
                    eprintln!("error: --once requires a prompt");
                    return 2;
                }
            }
            "--api-url" | "--model" => i += 1,
            _ => {}
        }
        i += 1;
    }

    if let Some(prompt) = once {
        let messages = vec![Message::system(&cfg.system_prompt), Message::user(prompt)];
        return match client::chat(&cfg, &messages, cfg.temperature, cfg.max_tokens) {
            Ok(answer) => {
                println!("{}", answer);
                0
            }
            Err(e) => {
                eprintln!("\x1b[31merror: {}\x1b[0m", e);
                1
            }
        };
    }

    println!("\x1b[36mTermux AI (Rust {})\x1b[0m", env!("CARGO_PKG_VERSION"));
    println!("endpoint: {}", cfg.api_url);
    println!("\x1b[36mcommands: /clear  reset history   /exit  quit\x1b[0m");

    let mut history: Vec<Message> = Vec::new();
    let stdin = io::stdin();
    let mut input = stdin.lock();

    loop {
        print!("\n\x1b[36mYou>\x1b[0m ");
        let _ = io::stdout().flush();
        let mut line = String::new();
        match input.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(e) => {
                eprintln!("error reading input: {}", e);
                break;
            }
        }
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() || line.starts_with(' ') || line.starts_with('\t') {
            continue;
        }
        match line {
            "/exit" | "/quit" | "exit" | "quit" => break,
            "/clear" => {
                history.clear();
                println!("history cleared");
                continue;
            }
            "/help" => {
                println!("commands: /clear  /exit");
                continue;
            }
            _ => {}
        }

        history.push(Message::user(line));
        let mut messages = Vec::with_capacity(history.len() + 1);
        messages.push(Message::system(&cfg.system_prompt));
        messages.extend(history.iter().cloned());
        match client::chat(&cfg, &messages, cfg.temperature, cfg.max_tokens) {
            Ok(answer) => {
                println!("\x1b[32mAI>\x1b[0m {}", answer);
                history.push(Message::assistant(answer));
            }
            Err(e) => {
                eprintln!("\x1b[31merror: {}\x1b[0m", e);
                history.pop();
            }
        }
    }
    println!("\nbye.");
    0
}