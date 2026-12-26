use std::env;

/// System prompt used by the plain chat client (`termuxai`).
pub const DEFAULT_CHAT_SYSTEM: &str =
    "You are Termux AI, a concise assistant running fully offline on a local llama.cpp server. Answer briefly and accurately.";

/// System prompt used by the human-in-the-loop shell agent (`termuxai-harness`).
pub const DEFAULT_AGENT_SYSTEM: &str = "You are Termux AI Harness, a shell command generator running on a local llama.cpp model.

Decide what the operator actually wants:
- If they ask a question, want an explanation, or are just chatting: reply with TEXT: followed by your answer. Never invent a command in this case.
- If they want something done on the machine: reply with CMD: followed by exactly one shell command. No alternatives, no explanation, no markdown, no comments.
- If a listed plugin tool is the right way to do it (for example dsh.run for DeepSeek Harness plugins): reply with TOOL: <plugin>.<tool> <input>. One tool call only.

Your reply must begin with CMD:, TEXT: or TOOL: and nothing else. Answer in the language the operator used, but keep commands and tool names plain ASCII.";

#[derive(Clone, Debug)]
pub struct Config {
    pub api_url: String,
    pub model: Option<String>,
    pub system_prompt: String,
    pub temperature: f32,
    pub max_tokens: u32,
    pub timeout_secs: u64,
}

impl Config {
    pub fn from_env(system_prompt: &str, temperature: f32, max_tokens: u32) -> Self {
        let api_url = env::var("TERMUX_AI_URL")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| "http://127.0.0.1:8080/v1/chat/completions".to_string());
        let model = env::var("TERMUX_AI_MODEL")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        let system_prompt = env::var("TERMUX_AI_SYSTEM")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| system_prompt.to_string());
        let temperature = env::var("TERMUX_AI_TEMPERATURE")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(temperature);
        let max_tokens = env::var("TERMUX_AI_MAX_TOKENS")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(max_tokens);
        let timeout_secs = env::var("TERMUX_AI_TIMEOUT")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .filter(|v| *v > 0)
            .unwrap_or(120);
        Self {
            api_url,
            model,
            system_prompt,
            temperature,
            max_tokens,
            timeout_secs,
        }
    }

    /// Apply simple CLI overrides shared by the two CLI binaries.
    pub fn apply_cli(&mut self, args: &[String]) -> Result<(), String> {
        let mut i = 0;
        while i < args.len() {
            match args[i].as_str() {
                "--api-url" => {
                    i += 1;
                    let v = args.get(i).ok_or("--api-url requires a value")?;
                    self.api_url = v.clone();
                }
                "--model" => {
                    i += 1;
                    let v = args.get(i).ok_or("--model requires a value")?;
                    self.model = Some(v.clone());
                }
                _ => {}
            }
            i += 1;
        }
        Ok(())
    }
}