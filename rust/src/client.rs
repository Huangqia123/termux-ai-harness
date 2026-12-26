use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::config::Config;
use crate::http;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Message {
    pub role: String,
    pub content: String,
}

impl Message {
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".to_string(),
            content: content.into(),
        }
    }
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".to_string(),
            content: content.into(),
        }
    }
    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: "assistant".to_string(),
            content: content.into(),
        }
    }
}

/// Send a non-streaming OpenAI-compatible chat completion request and return the answer text.
pub fn chat(
    cfg: &Config,
    messages: &[Message],
    temperature: f32,
    max_tokens: u32,
) -> Result<String, String> {
    let mut body = json!({
        "messages": messages.iter().map(|m| json!({"role": m.role, "content": m.content})).collect::<Vec<_>>(),
        "temperature": temperature,
        "max_tokens": max_tokens,
        "stream": false,
    });
    if let Some(model) = &cfg.model {
        body["model"] = Value::String(model.clone());
    }
    let body_str = serde_json::to_string(&body).map_err(|e| format!("encode request: {}", e))?;
    let timeout = Duration::from_secs(cfg.timeout_secs);
    let resp = http::post_json(&cfg.api_url, &body_str, timeout)?;
    let text = resp.text();

    if resp.status < 200 || resp.status >= 300 {
        let detail = error_message(&text).unwrap_or_else(|| text.chars().take(300).collect());
        return Err(format!("server HTTP {}: {}", resp.status, detail));
    }

    let value: Value = serde_json::from_str(&text)
        .map_err(|e| format!("invalid JSON from server: {} (body: {})", e, text.chars().take(200).collect::<String>()))?;
    if let Some(err) = value.get("error") {
        return Err(format!("server says: {}", value_error_text(err)));
    }
    let answer = value
        .pointer("/choices/0/message/content")
        .and_then(|v| v.as_str())
        .or_else(|| value.pointer("/choices/0/text").and_then(|v| v.as_str()))
        .unwrap_or("")
        .to_string();
    if answer.is_empty() {
        return Err("no content in response".to_string());
    }
    Ok(answer)
}

fn error_message(text: &str) -> Option<String> {
    let value: Value = serde_json::from_str(text).ok()?;
    value.get("error").map(value_error_text)
}

fn value_error_text(err: &Value) -> String {
    if let Some(s) = err.as_str() {
        return s.to_string();
    }
    if let Some(s) = err.get("message").and_then(|v| v.as_str()) {
        return s.to_string();
    }
    err.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_helpers() {
        assert_eq!(Message::user("hi").role, "user");
        assert_eq!(Message::system("s").content, "s");
    }
}