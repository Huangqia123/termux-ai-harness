use std::io::{self, Write};
use std::process::Command;

use crate::client::{self, Message};
use crate::config::{Config, DEFAULT_AGENT_SYSTEM};
use crate::protocol::{self, ReplyKind};

pub fn run(args: &[String]) -> i32 {
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("{}", crate::version_string("termuxai-harness"));
        return 0;
    }

    let mut cfg = Config::from_env(DEFAULT_AGENT_SYSTEM, 0.1, 256);
    if let Err(e) = cfg.apply_cli(args) {
        eprintln!("error: {}", e);
        return 2;
    }
    let auto_retry = std::env::var("TERMUX_AI_AUTO_RETRY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let max_retry = std::env::var("TERMUX_AI_MAX_RETRY")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(2);

    println!("\x1b[36mTermux AI Harness (Rust {})\x1b[0m", env!("CARGO_PKG_VERSION"));
    println!("endpoint: {}", cfg.api_url);
    println!("mode: human in the loop (chat is answered, commands are shown and need y)");
    println!("commands: /exit  quit   /help  help");

    loop {
        print!("\n\x1b[36mTask>\x1b[0m ");
        let _ = io::stdout().flush();
        let mut line = String::new();
        match io::stdin().read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(e) => {
                eprintln!("error reading input: {}", e);
                break;
            }
        }
        let req = line.trim_end_matches(['\r', '\n']);
        if req.is_empty() || req.starts_with(' ') || req.starts_with('\t') {
            continue;
        }
        match req {
            "/exit" | "/quit" | "exit" | "quit" => break,
            "/help" => {
                println!("Describe what you want done in plain language, or just ask a question.");
                println!("Questions are answered directly. Commands are shown first; press y to run.");
                continue;
            }
            _ => {}
        }
        run_task(&cfg, req, auto_retry, max_retry);
    }
    println!("\nbye.");
    0
}

/// Execute one user task with the model, confirmation gate and retry loop.
pub fn run_task(cfg: &Config, prompt: &str, auto_retry: bool, max_retry: u32) -> i32 {
    let mut attempt: u32 = 0;
    let mut context = prompt.to_string();

    loop {
        let messages = vec![
            Message::system(&cfg.system_prompt),
            Message::user(context.clone()),
        ];
        let reply = match client::chat(&cfg, &messages, cfg.temperature, cfg.max_tokens) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("\x1b[31merror: {}\x1b[0m", e);
                return 1;
            }
        };
        let parsed = protocol::parse_reply(&reply);
        if parsed.body.is_empty() {
            println!("agent returned an empty reply");
            return 1;
        }

        if parsed.kind == ReplyKind::Text {
            println!("\n\x1b[32manswer>\x1b[0m\n{}", parsed.body);
            return 0;
        }

        let cmd = protocol::clean_cmd(&parsed.body);
        if cmd.is_empty() {
            println!("agent returned no command");
            return 1;
        }
        if protocol::is_dangerous(&cmd) {
            println!("\n\x1b[31m[blocked] dangerous pattern detected, command refused:\x1b[0m");
            println!("\x1b[33m{}\x1b[0m", cmd);
            return 2;
        }

        println!("\n\x1b[36mgenerated>\x1b[0m");
        println!("\x1b[33m{}\x1b[0m", cmd);

        let answer = if auto_retry {
            "y".to_string()
        } else {
            print!("run it? [y/N] ");
            let _ = io::stdout().flush();
            let mut line = String::new();
            match io::stdin().read_line(&mut line) {
                Ok(0) | Err(_) => return 0,
                Ok(_) => line.trim().to_string(),
            }
        };
        if !matches!(answer.as_str(), "y" | "Y" | "yes" | "YES") {
            println!("skipped");
            return 0;
        }

        println!("\n\x1b[90m--- output ---\x1b[0m");
        let result = run_shell(&cmd);
        print!("{}", result.output);
        if !result.output.ends_with('\n') {
            println!();
        }
        println!("\x1b[90m--- exit code: {} ---\x1b[0m", result.code);
        if result.success {
            return 0;
        }

        attempt += 1;
        if attempt > max_retry {
            println!("gave up after {} attempts", max_retry);
            return 1;
        }
        println!("\n\x1b[33mretrying with error context ({}/{})\x1b[0m", attempt, max_retry);
        context = format!(
            "{}\nThe previous command failed:\n{}\nIts output was:\n{}\nReply with a corrected command starting with CMD:.",
            prompt, cmd, result.output
        );
    }
}

struct ShellResult {
    success: bool,
    code: i32,
    output: String,
}

fn run_shell(cmd: &str) -> ShellResult {
    #[cfg(windows)]
    let output = Command::new("cmd").args(["/C", cmd]).output();
    #[cfg(not(windows))]
    let output = Command::new("bash").args(["-c", cmd]).output();

    match output {
        Ok(out) => {
            let code = out.status.code().unwrap_or(-1);
            let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
            let err = String::from_utf8_lossy(&out.stderr);
            if !err.is_empty() {
                if !text.is_empty() && !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str(&err);
            }
            ShellResult {
                success: out.status.success(),
                code,
                output: text,
            }
        }
        Err(e) => ShellResult {
            success: false,
            code: 127,
            output: format!("failed to run shell: {}\n", e),
        },
    }
}